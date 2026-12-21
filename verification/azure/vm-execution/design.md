[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > 状態遷移・復旧設計

# Azure VM実行検証・状態遷移・復旧設計

状態: AZ-05-02 利用者承認済み（2026-12-22 JST）

## 目的・前提

[確定要件 EX-01～EX-14](README.md)に基づき、A案（1要求単位の起動・固定検証・割り当て解除、異常時の手動復旧）を具体化する。既設CPU VM・OIDC・VM単体RBACを利用する。追加Azureサービス、常駐監視、任意コマンド入力、VM内部の永続設定、LLM導入は扱わない。実機起動は別途利用者承認が必要。

## 1. 実行制御と責任分界（EX-01～EX-06、EX-09、EX-13）

- 要求発行側（チャットと利用者）: 前回要求の終了・結果・復旧確認、一意の新規要求の承認と発行、最終結果回収。過去要求のリランは禁止する。
- GitHub Actions: developの専用request.json変更pushだけを入口とし、認証、job期限、同時実行制御、結果登録、認証後処理を担う。PR・schedule・workflow_dispatch・要求なしの起動は不可。GitHub run_attemptが1以外なら変更操作を行わない。
- Python 3.12の専用実行制御: 入力照合、状態遷移、固定Azure CLI操作、期限、割り当て解除の試行と確認、構造化結果。読み取り検証と処理を混在させない。
- VM側: 固定の短時間・読み取り専用スクリプトを一度だけ実行し、必要最小限の結果を返却。
- 同一VMを扱う既存AZ-04と新AZ-05で同じ固定concurrency groupを使用する（既存グループ sansacortexlab-azure-oidc-verification を再利用する案）。cancel-in-progress=false。待ち行列に依存せず、前回結果確認まで新要求を発行しない。GitHub外部のVM操作を排他する機構ではないため、セッション中の手動・他サービス操作を禁止する。
- 実行制御では初期状態確認後に起動操作を試みる直前から後処理義務を保持する。通常例外でもfinally相当で後処理を実施する。runner強制終了でメモリ内状態・後処理が失われ得るため、後述の要求発行ゲートを併用する。

## 2. 実行状態（EX-02～EX-06、EX-09～EX-12）

Azure PowerStateと本制御の状態は独立とする。下記の状態は1要求内の処理段階であり、サーバー上の永続状態機械を追加しない。

| 状態 | 処理 | 次状態 |
| --- | --- | --- |
| PRECHECK | 要求・前回解放記録・設定・OIDC主体・VM属性・初期電源状態を確認 | 有効かつdeallocatedのみSTARTING。それ以外はFINALIZING（Azure変更なし） |
| STARTING | 起動試行フラグを立て、固定VMへのstartを1回実行。成功応答、running、VM Agent Readyを確認 | 全確認成功でVERIFYING。失敗・期限・例外はCLEANUP |
| VERIFYING | 固定スクリプトをRun Commandで1回実行し、応答と必要項目を判定 | 成否にかかわらずCLEANUP |
| CLEANUP | 起動試行済みならdeallocateを1回試行し、インスタンスビューで最終状態を確認 | 成否にかかわらずFINALIZING |
| FINALIZING | 検証結果と解放状態を独立に記録。JSON・Summary生成、Artifact登録、認証後処理 | 終了 |

- PRECHECKでrunning/stopped/遷移中/不明なら起動せず、Run Command・deallocateも呼ばない。初期状態不正を理由に他者のVM利用を停止しない。
- startは完了を待つCLI操作を使用する。正常完了が確認できなければ（応答喪失・CLI失敗・期限超過を含む）起動結果不明とし、再startせずCLEANUPへ進む。runningだけではVM Agentの実行準備を保証しない。
- RUNは同期のAction Run Command（RunShellScript）を1回だけ呼ぶ。不正出力・応答欠落・タイムアウトで再実行しない。ローカル待ち終了はAzure側実行の取消しではない。
- CLEANUPはstart試行後に無条件で処理を試みる。deallocate完了応答を待ち、その後PowerState/deallocatedを確認する。失敗時も時間内に状態を確認するが、状態変更CLIは自動再試行しない。PowerState/stoppedは解放としない。
- 起動・Run Command・割り当て解除の結果が不明なときは、瞬間的にdeallocatedが観測されても自動的に次回許可しない。遅れて到着する起動要求、実行中の処理、Azure側の未完了操作を考慮する。
- PowerStateやAgent状態に重複、欠落、型不正があれば不明として扱う。待機中の一時的な読取失敗は期限内の次回読取を許すが、不明状態を成功に置換しない。

## 3. 結果と解放状態（EX-07～EX-10、EX-12、EX-14）

| 項目 | 値・条件 |
| --- | --- |
| 検証結果 | PASS / FAIL / NOT_RUN。固定スクリプトの有効な応答が全条件を満たす場合のみPASS |
| VM解放結果 | NOT_ATTEMPTED（起動試行なし）/ CONFIRMED（解放CLI成功およびdeallocated確認）/ UNCONFIRMED（起動試行後の未確認、不明応答を含む） |
| 次要求許可判定 | CLEAR / RECOVERY_REQUIRED。検証失敗それ自体と解放未確認を区別する。CLEARは正常完了した起動操作とRun Commandの終結、解放確認が揃った場合、または起動試行なしで初期deallocatedを有効に確認でき、操作なしの終了が記録された場合に限る |
| 総合結果 | PASSは検証PASSかつ解放CONFIRMED、次要求判定CLEAR、結果出力・Artifact登録・job終了成功・認証後処理確認がすべて揃った場合のみ。それ以外は非合格。結果欠落時はUNKNOWNとして扱う |

VM側出力は固定フォーマットでOS ID・バージョン、アーキテクチャ、論理CPU数、物理メモリ認識容量（バイト）、ルートファイルシステム空き容量（バイト）、実行UIDを取得。出力は全体1 KiB以下を設計上の目標とし、開始・終了マーカー、全項目、型・範囲を検査する。秘密値・ホスト名・IP・CLI診断原文は格納しない。結果には要求ID、実行コミット、run ID/attempt、各段階の結果、最終電源状態、固定理由コード、UTC時刻を記録する。GitHubでのArtifact登録・job結論はArtifact自身では確定できないので要求発行側で確認する。具体的な出力スキーマ・判定値・テストケースは後続設計で確定する。

## 4. 時間制限案（EX-11）

以下は初回のCPU環境確認用の暫定設計値であり実測値ではない。各期限は単調時計で管理し、待機やCLI呼び出しを含む段階全体の時間とする。新規呼び出しの制限は段階残時間以下とする。

| 段階 | 上限 |
| --- | --- |
| job全体（GitHub Actionsの強制上限） | 30分 |
| checkout・Python準備・入力・OIDC・事前確認 | 起動試行前にjob開始から5分以内（超過時に起動を禁止） |
| start完了およびrunning/Agent Ready確認 | 5分（start CLIは最大4分、残時間内で読取） |
| Run Commandと出力解析 | 3分 |
| deallocateと状態確認 | 8分（deallocate CLIは最大5分、残時間内で読取） |
| 結果生成・登録・認証後処理 | 2分目標 |
| 全体上限までの余裕 | 上記合計23分との差の7分 |

読み取りCLIは1回30秒以下、状態の再取得は10秒間隔を基本とし、期限を超えて待たない。準備上限を過ぎたら起動しない。後処理用の8分と結果処理時間を残せない状況では起動・Run Commandを新規に開始しない。job全体の強制終了は後処理の完了を保証しない。外部のActions準備・Artifact登録等の完了時間は保証できず、2分は目標である。実測後に必要なら設計値を見直す。

## 5. 次要求の発行ゲートと復旧（EX-01、EX-03、EX-10、EX-12）

C案のような独立監視サービスや永続DBは設けない。既存のGitHubを利用した明示的な解放記録を使う案とする。これにより次のチャットでも未完了要求が識別できる。

- 初期の要求ファイルはschema_versionと連番の一意なrequest_idのみとする案。固定パスに1件の最新要求を維持し、削除・再利用・順序逆行・手動リランは禁止する。新規要求のpushは毎回、利用者の承認後に行う。
- 先行要求が存在する場合、要求発行側は前回のrun、コミット、結果Artifact、job完了を照合し、次の要求を登録する**前に**専用release.jsonへ前回の要求ID・実行コミット・run ID・解放判定・確認根拠（正常結果または利用者承認済み復旧）を記録する。詳細スキーマは後続設計で確定する。release.jsonの更新だけではWorkflowを起動しない。
- 新要求のWorkflowはpush前のrequest.json（イベントのbeforeコミット）とその同一コミットに存在するrelease.jsonを読み、先行要求との一致、解放済み記録、新要求IDの前進を事前確認する。確認不能・欠落・未解放・不一致なら起動しない。初回のみ先行要求がなく、予約した初回IDと一致する条件で許可する。履歴取得に失敗した場合は拒否。新要求コミットで同時に解放記録を書き換えることは許可しない。
- 要求発行側は前のWorkflowが終了していないうちに要求を発行しない。前回結果が消失・欠落・期限切れの場合は未確認として復旧へ進む。要求ファイルを更新せず、同じ要求を再発行しない。
- 正常解放確認済みであれば検証内容のFAIL後でも原因確認と利用者の新要求承認により再試験可能。解放未確認、開始操作不明、Run Command結果不明、runner消失、キャンセル、初期状態不正の場合は、明示復旧確認まで発行を禁止する。
- 復旧は利用者がAzure PortalまたはCloud Shellで対象VMの状態と関連操作の進行・終了を確認して実施する。未完了の起動・実行・解除がないことを確認し、必要な場合に限り利用者の許可で割り当て解除し、最終的にdeallocatedを確認する。不明な他者のVM使用は勝手に終了しない。操作完了を確認できない場合は解放記録を作らず、再実行しない。利用者が確認した復旧内容・対象要求・確認時刻をWorklogと解放記録に残す。詳細な操作手順はテスト・実機検証前に用意する。
- このゲートは信頼されたdevelopの発行手順とファイル検査を組み合わせた誤操作防止であり、developへ書き込める主体による改変やGitHub外からの操作を防ぐ権限境界ではない。追加のAzure権限は要求しない。

## 6. 承認範囲・後続工程

利用者の承認によりAZ-05-02の状態遷移、暫定時間、解放結果の分離、復旧・次要求発行制御を確定した。AZ-05-03では[内部インターフェース・データ契約案](contract.md)を確認し、承認後にテスト仕様を設計する。その後、番号付きテストを先に作成してから実装する。テストはAzureを変更しないモックと静的検証でステートメント・分岐100%を要求する。実機起動およびリソース変更はこの設計承認に含めない。

## 参照

- [確定要件](README.md)
- [既存のOIDC検証仕様](../oidc/README.md)
- [Azure CLI az vm](https://learn.microsoft.com/en-us/cli/azure/vm)
- [Azure Action Run Command (Linux)](https://learn.microsoft.com/ja-jp/azure/virtual-machines/linux/run-command)
- [Azure VMの電源状態と課金](https://learn.microsoft.com/azure/virtual-machines/states-billing)
- [GitHub Actions concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)
- [GitHub Actionsのワークフロー取り消し](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-cancellation)

---

[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > 状態遷移・復旧設計
