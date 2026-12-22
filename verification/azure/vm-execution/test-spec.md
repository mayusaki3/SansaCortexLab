[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > [状態遷移・復旧設計](design.md) > [内部インターフェース・データ契約](contract.md) > テスト仕様

# Azure VM実行検証・テスト仕様

状態: AZ-05-04 利用者承認済み（2026-12-23 JST）。AZ-05-05の先行テスト作成結果を追記。実機起動は別途承認。

## 1. 目的・前提

EX-01～EX-14、AZ-05-02承認済み設計、AZ-05-03契約案に対して検証する。GitHub ActionsからAzure CPU VMを起動・固定の環境確認・割り当て解除する制御の正当性を対象とする。LLMの導入・起動・評価は行わない。実装前にケースを確認しテストコードを先行する。

- ローカル単体検証のAzure CLI、時刻、sleep、Git読取はモックする。実際のAzure認証・VM起動・権限変更、GitHubへのpushを行わない。一時ローカルGitを使う結合試験もネットワークを使用しない。
- テストIDを関数名、pytest parametrization IDまたはケース対応表へ記載。各IDの追加パラメータは別テスト実行インスタンスとし、下記の基本項目数とは区別する。
- 各入力試験では正常値の他の条件を維持し対象要素だけを変える。異常系は期待する例外・状態・操作呼出し回数・順序・ログ非出力を検査する。
- モックで確認するのはプログラムの動作・判定でありAzureやGitHubの現実の障害復旧を保証するものではない。
- Workflow静的テスト、Python単体、ローカルGit結合、固定probeラッパー結合、発行側の手順試験、実機試験を区別する。テストコードのない現時点で実行済みとはしない。

## 2. ケース分類（102基本項目）

- W：Workflow静的検証（12件）
- J：JSON・設定・文脈（12件）
- G：Gitによる要求発行ゲート（11件）
- A：Azure CLI・属性照合（11件）
- P：ゲストprobe・応答解析（12件）
- S：ライフサイクル・期限（18件）
- O：出力・終了コード（10件）
- F：発行側の照合・復旧（手順試験）（8件）
- I：初回実機検証（別途承認）（8件）

## 3. テストケース

### Workflow静的検証（12項目）

実施先: test_workflow.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-W01 | EX-01,13 | developの固定request.jsonへのpushのみ。PR、schedule、workflow_dispatch、mainは対象外 | トリガー条件が完全一致 |
| AZ-05-04-W02 | EX-01,13 | 単一job、ubuntu-latest、30分、権限contents:read/id-token:writeのみ | 余分なジョブ・権限なし |
| AZ-05-04-W03 | EX-03 | AZ-04の固定concurrency groupと一致、cancel-in-progress=false | 同一VMのWorkflow排他設定一致 |
| AZ-05-04-W04 | EX-01,13 | checkoutは実行SHA、fetch-depth=0、persist-credentials=false | 履歴取得と認証情報非残留の設定一致 |
| AZ-05-04-W05 | EX-11 | 初回stepの単調時計記録、Python 3.12、期限の受渡し | 時計・準備設定が契約と一致 |
| AZ-05-04-W06 | EX-02,13 | preflight→OIDC login→runの順と成功条件・outcome受渡し | preflight失敗でloginしない。runで再検査 |
| AZ-05-04-W07 | EX-02,13 | 設定5項目・認証3Secretsの固定参照とpost/pre cleanup | 秘密実値を埋め込まない |
| AZ-05-04-W08 | EX-09,10,13 | run/Artifactのalways相当条件、固定Artifact名・result.jsonのみ、欠落error | 異常系の回収を試み、欠落を成功としない |
| AZ-05-04-W09 | EX-01,06 | イベント値のshell展開、任意操作・自由引数、外部取得の実行コードがない | 禁止構造なし |
| AZ-05-04-W10 | EX-13,14 | 全Actionsの完全コミットSHA、actionlint、YAML構文 | 固定SHA・静的検証PASS |
| AZ-05-04-W11 | EX-06,13 | probe.shは固定の薄いラッパー、書込・外部通信・source/eval・任意引数なし | 禁止構造なし |
| AZ-05-04-W12 | EX-13 | 生成result・一時ファイルはGit管理外。実際のrequest/releaseはテストで作成しない | リポジトリ汚染なし |

### JSON・設定・文脈（12項目）

実施先: test_input.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-J01 | EX-01 | 正常初回ID、次回ID、桁境界999→1000、最大値 | 正規IDのみ受理 |
| AZ-05-04-J02 | EX-01 | 0、000、余分なゼロ、桁超過、負数、Unicode数字、改行、空・型不正ID | 拒否 |
| AZ-05-04-J03 | EX-01 | schema_version欠落、未知版、bool、float、文字列 | 拒否 |
| AZ-05-04-J04 | EX-01 | requestの空・欠落・未知キー・重複キー・配列・null・複数文書 | 拒否 |
| AZ-05-04-J05 | EX-01 | 不正UTF-8、BOM、NaN/Infinity、サイズ4 KiB境界、読取失敗 | 不正を拒否、固定理由だけ |
| AZ-05-04-J06 | EX-01,10 | 正常RESULT・RECOVERY記録 | 全必須キー・値を受理 |
| AZ-05-04-J07 | EX-01,10 | releaseの欠落・未知・重複、disposition/basis不正、run_idの型・書式、RESULTのnull、RECOVERYのnull、SHA・時刻不正 | 厳密な構文検証。RECOVERYのnullのみ条件付き受理 |
| AZ-05-04-J08 | EX-02,13 | 固定5設定正常、大文字小文字UUID正規化 | 照合済み設定 |
| AZ-05-04-J09 | EX-02,13 | 各設定の未設定・空・型・UUID不正、RG/VM名不一致・オプション風文字列 | 全て拒否、値・部分文字列・長さ非出力 |
| AZ-05-04-J10 | EX-01,10 | 正しいrepo、push、develop、SHA、before/after、run_id、attempt=1 | 受理 |
| AZ-05-04-J11 | EX-01,10 | repo・ref・event・SHA不一致、forced/create/delete、attempt≠1、run_id不正、イベント未読・不正JSON | 拒否、変更操作なし |
| AZ-05-04-J12 | EX-11,13 | 単調時計値、Summary先、固定probe.shの前提欠落・不正 | preflight拒否、起動なし |

### Gitによる要求発行ゲート（11項目）

実施先: test_gate.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-G01 | EX-01 | 新規初回要求のみ、以前の履歴とreleaseなし、AZ-05-001 | 許可 |
| AZ-05-04-G02 | EX-01 | 初回ID不正、以前のrequest履歴あり（削除済み）、releaseだけが残る | 拒否 |
| AZ-05-04-G03 | EX-01 | 正常な前回requestと一致release、別commitに保存、次番号+1 | 許可 |
| AZ-05-04-G04 | EX-01,10 | 先行releaseなし・破損・古いID・別要求コミット・未解放記録 | 拒否 |
| AZ-05-04-G05 | EX-01 | 同一番号、逆行、飛び番、最大番号の次、要求削除 | 拒否 |
| AZ-05-04-G06 | EX-01 | releaseを新要求commitと同時変更、別ファイル混在、rename | 拒否 |
| AZ-05-04-G07 | EX-01 | checkoutとafter/SHA不一致、beforeが唯一の親でない、複数commit push | 拒否 |
| AZ-05-04-G08 | EX-01 | Gitコマンド失敗・期限超過・履歴不足・存在確認失敗 | 不存在として扱わず拒否 |
| AZ-05-04-G09 | EX-01,06 | Git argv固定、shell=False、固定パスのみ。異常な入力にコマンドを構成させない | 読み取りだけ、拒否・秘密非出力 |
| AZ-05-04-G10 | EX-01,10 | releaseのrun_id=nullかつRECOVERY、先行ID/commit一致 | 構文上許可。発行側の復旧確認責任を別試験 |
| AZ-05-04-G11 | EX-01,10 | 一時ローカルGitに2要求とreleaseの履歴を作成した結合試験 | 正しい順に許可、改変・削除・混在を拒否（ネット不要） |

### Azure CLI・属性照合（11項目）

実施先: test_azure.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-A01 | EX-02,06 | 6操作の固定argvを個別照合 | account以外は固定RG/VM/SUB。probeは固定@file。output/only-show-errors一致 |
| AZ-05-04-A02 | EX-02,06 | 未知操作・禁止引数・任意スクリプト・--no-wait | 拒否、呼出しなし |
| AZ-05-04-A03 | EX-11 | subprocess.runのshell=False、capture_output、期限上限30/240/180/300秒 | 残時間以下、残時間なしは呼び出さない |
| AZ-05-04-A04 | EX-02,11,13 | CLI非0、起動不能、TimeoutExpired、JSON不正・配列・重複・非標準数 | 固定エラー、stdout/stderr・例外原文を出さない |
| AZ-05-04-A05 | EX-02 | accountのtenantId/id/user.name/user.type一致と個別不一致・欠損・型不正 | 一致のみ許可、ログは固定理由 |
| AZ-05-04-A06 | EX-02 | VMのID/location/name/size/os/image/provisioningState一致と各不一致・欠損・型不正 | 一致のみ許可 |
| AZ-05-04-A07 | EX-04,05,10 | power 6種・未知・null・複数・欠損・型不正 | 各既知値またはnull。初期はdeallocatedのみ |
| AZ-05-04-A08 | EX-05 | VM Agent Readyコード一致、他コード、複数・欠損・型不正 | 一致のみtrue |
| AZ-05-04-A09 | EX-05,11 | runningだがAgent未準備→準備、読取例外→正常 | 期限内読取再試行により成功 |
| AZ-05-04-A10 | EX-05,10,11 | 待機の期限、残時間より長いsleepなし、期限到達時の応答 | 成功を期限外に認めない。状態変更再試行なし |
| AZ-05-04-A11 | EX-09,10 | start/deallocate正常終了の空stdout、異常終了、タイムアウト | 正常=COMPLETED相当、異常=UNKNOWN相当 |

### ゲストprobe・応答解析（12項目）

実施先: test_probe.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-P01 | EX-06,07 | probe.shの実際のPython本文を読み取り、モックしたos-release・CPU・メモリ・disk・uidから生成 | 固定3行フレーム、7値、schema/status、1024バイト以下 |
| AZ-05-04-P02 | EX-06,07 | os-releaseの引用符、対象外キー、必要キー欠損・重複・読み取り失敗 | 実行・sourceなし。異常時は固定ERROR |
| AZ-05-04-P03 | EX-06,07,13 | CPU=None/不正、sysconf/statvfs/uid例外、型・範囲不正、禁止文字 | 固定ERROR。生例外・生パス・環境変数なし |
| AZ-05-04-P04 | EX-07,08 | 公式例およびAZ-03観測メッセージに基づく正常value/code/level/messageと3行フレーム | 検証済み値に解析 |
| AZ-05-04-P05 | EX-08 | value欠損・空・複数・型不正、code/level不一致、message非文字列 | PROBE_UNKNOWN |
| AZ-05-04-P06 | EX-08 | Enable succeeded/ stdout/ stderrの欠損、重複、順序不正、stderr非空、余分なstdout | PROBE_UNKNOWN |
| AZ-05-04-P07 | EX-08 | 開始・終了マーカー欠損、切り詰め、複数フレーム、1024バイト境界、末尾空行 | 規定内の完全フレームのみ受理 |
| AZ-05-04-P08 | EX-07,08 | JSONフィールド欠損・余分・重複、schema/status不正、bool/float/null、非標準数 | PROBE_UNKNOWN |
| AZ-05-04-P09 | EX-07,08 | 文字列64文字境界・禁止文字、整数の0・負数・64bit上限、必須型 | 契約範囲のみ受理 |
| AZ-05-04-P10 | EX-07,08 | 完全な明示ERROR＋固定理由、ERRORの未知理由・余分なキー | 前者はCOMPLETED/検証FAIL、後者UNKNOWN |
| AZ-05-04-P11 | EX-07,14 | Ubuntu/24.04/x86_64/2/6〜8GiB/空き>0/UID0の一致・各値個別不一致・メモリ境界 | 型正常値のみ保持し期待値判定 |
| AZ-05-04-P12 | EX-06,14 | 実際のprobe.shをローカルでbash -nと制御環境実行（非Azure） | 薄いラッパーと本文の連携、固定形式・read-only、環境差を期待値判定と区別 |

### ライフサイクル・期限（18項目）

実施先: test_lifecycle.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-S01 | EX-02,04 | preflight失敗、OIDC失敗、account不一致、VM不一致、初期読取失敗 | 一切の変更・probeなし。RECOVERY_REQUIRED |
| AZ-05-04-S02 | EX-04 | 初期running/stopped/starting/stopping/deallocating/不明 | start/probe/deallocateすべて0回。RECOVERY_REQUIRED |
| AZ-05-04-S03 | EX-09,10 | 正常経路：初期deallocated→start→ready→probe→deallocate→deallocated | 各変更CLI1回、順序厳守、PASS/CONFIRMED/CLEAR |
| AZ-05-04-S04 | EX-05,09,10 | start非0・タイムアウト・応答欠落・呼出し時例外 | start試行扱いUNKNOWN、probe0回、解除1回試行。解除確認できてもRECOVERY_REQUIRED |
| AZ-05-04-S05 | EX-05,09,10 | start完了、running/Agentの準備期限切れ | probe0回、解除試行。終結・解除確認時NOT_RUN/CONFIRMED/CLEAR候補 |
| AZ-05-04-S06 | EX-06,09,10 | 正常終結probeだが値不一致 | FAIL/CONFIRMED/CLEAR候補、再試行なし |
| AZ-05-04-S07 | EX-06,09,10 | 正常終結probeで明示ERROR | FAIL/CONFIRMED/CLEAR候補、再試行なし |
| AZ-05-04-S08 | EX-06,08,09,10 | probe非0・期限超過・ラッパー不正・切り詰め・例外 | FAIL/CONFIRMED（解除成功時）/RECOVERY_REQUIRED、probe再試行なし |
| AZ-05-04-S09 | EX-09,10 | 正常probe、deallocate非0・タイムアウト・例外。その後deallocated観測 | PASS/UNCONFIRMED/RECOVERY_REQUIRED。瞬間観測で解除確定しない |
| AZ-05-04-S10 | EX-09,10 | deallocate成功応答後、stopped/running/遷移中/読取不明のまま期限切れ | UNCONFIRMED/RECOVERY_REQUIRED |
| AZ-05-04-S11 | EX-09,10 | deallocate成功後に一時読取失敗→有効deallocated | 期限内確認でCONFIRMED。先行UNKNOWNがあればRECOVERY_REQUIRED |
| AZ-05-04-S12 | EX-09,13 | 起動試行直前とその後の予期しない内部例外、出力時例外 | 起動未試行なら解除しない／試行後は解除試行。出力は解除後 |
| AZ-05-04-S13 | EX-11 | 準備期限5分の直前・到達・超過、時計欠落・異常・残予算不足 | 不足時startしない |
| AZ-05-04-S14 | EX-11 | start/ready段階5分、probe3分、cleanup8分の境界 | 単調時刻に基づき上限厳守 |
| AZ-05-04-S15 | EX-11 | probe開始前に残予算不足 | probeしない、起動試行後の解除優先 |
| AZ-05-04-S16 | EX-09,11 | 各操作中例外でもcleanup開始、cleanup内例外でも最終読取を試行 | 期限内かつ追加変更CLIなし、未確認ならFAIL |
| AZ-05-04-S17 | EX-10,12 | 起動なしでゲート・照合・初期deallocated確認済みの確定的失敗 | NOT_RUN/NOT_ATTEMPTED/CLEAR候補、変更なし |
| AZ-05-04-S18 | EX-09,12 | runner中断・キャンセル・API遮断を発行側から模擬（結果欠落/未完了） | 自動解放を保証せず、次要求停止、明示復旧へ |

### 出力・終了コード（10項目）

実施先: test_result.py

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-O01 | EX-08,13 | 正常result全必須キー・型・4phase順・相関ID/commit/run/attempt・UTC、上限32KiB | スキーマ一致 |
| AZ-05-04-O02 | EX-08,10 | operations三種、初期/最終状態、検証/解除/次要求/実行判定の全必要分岐 | 組合せと判定が契約どおり |
| AZ-05-04-O03 | EX-08,13 | 失敗・未実行phase理由、複数エラー、diagnostics重複除去 | 固定理由コードのみ、SKIP/PASSはNONE |
| AZ-05-04-O04 | EX-07,08,13 | environmentは7値またはnull。型不正・機密入力混入・Azure生応答 | 未検証・秘密値を出力しない |
| AZ-05-04-O05 | EX-08 | Job Summaryの固定項目・値、Markdown注入試行 | 決まった書式と安全な内容 |
| AZ-05-04-O06 | EX-08,09 | 出力処理は解除試行後、Summary成功後に原子的JSON配置 | 順序一致 |
| AZ-05-04-O07 | EX-08,09,13 | 古いresult残存、除去成功／除去不能、ディレクトリ・一時ファイル作成／書込／置換失敗 | 古いPASSを再利用しない、除去不能はAzure操作禁止、出力障害3 |
| AZ-05-04-O08 | EX-08,13 | Summary書込失敗、JSON書込失敗、cleanup中例外 | 公開resultなしまたは非合格、固定診断のみ |
| AZ-05-04-O09 | EX-08,14 | mainのpreflight/run、未知引数、終了コード0/1/2/3、不正ID時結果なし | 契約に一致 |
| AZ-05-04-O10 | EX-08,10,13 | 結果欠落・相関不一致・矛盾・上限/型不正の例 | 発行側で非合格かつRECOVERY_REQUIRED |

### 発行側の照合・復旧（手順試験）（8項目）

実施先: 手順表・模擬run/Artifact

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-F01 | EX-01,03 | 前回runが未完了、同時要求・リラン・外部操作が進行中 | 発行禁止 |
| AZ-05-04-F02 | EX-08,10 | 要求とcommit/run/attempt一致、job成功、Artifact・post cleanup確認、result全PASS/CLEAR | RESULT記録後に新要求承認可能 |
| AZ-05-04-F03 | EX-10 | 検証FAILでも既知の失敗、解放・終結確認、Artifact/認証後処理正常 | RESULT記録可能。原因確認と再承認が必要 |
| AZ-05-04-F04 | EX-08,10,12 | キャンセル、runner消失、結果欠落/期限切れ、別runのArtifact、矛盾、後処理不明 | RESULT禁止、手動復旧 |
| AZ-05-04-F05 | EX-10,12 | start/probe不明でdeallocated観測、活動ログ未反映・未終結 | 単一観測で復旧しない。発行保留 |
| AZ-05-04-F06 | EX-04,10 | 初期runningで他者利用中 | 勝手に停止・解除しない。担当者確認待ち |
| AZ-05-04-F07 | EX-10,12 | 利用者が現状態と全関連操作終結を確認、必要なら別途承認の解除、deallocated再確認 | Worklog記録→RECOVERY release。確認未完了なら記録不可 |
| AZ-05-04-F08 | EX-01,10 | release記録の別commit、新要求は次番号・requestだけ・明示承認 | 未解決要求を飛ばさない |

### 初回実機検証（別途承認）（8項目）

実施先: GitHub Actions + Azure

| ID | 要件 | 条件・操作 | 期待結果 |
| --- | --- | --- | --- |
| AZ-05-04-I01 | EX-01,03 | 承認済みAZ-05-001・developの固定パス単一コミット・他runなし | 正しいrun ID/commit/attempt |
| AZ-05-04-I02 | EX-02,04 | preflight・OIDC・VM属性・初期deallocated | 全確認成功 |
| AZ-05-04-I03 | EX-05 | start完了、running、VM Agent Ready | 実機観測成功（期限内） |
| AZ-05-04-I04 | EX-06,07,08 | 固定probe1回・完全フレーム・7値・期待値・実行時間 | 検証PASS |
| AZ-05-04-I05 | EX-09,10 | deallocate完了・最終deallocated | CONFIRMED・CLEAR候補 |
| AZ-05-04-I06 | EX-08,13 | JSON ArtifactとJob Summary、workflow/job完了、認証post cleanup | 結果相関・全段階成功・SECRET非出力。Summary本文の直接確認可否も記録 |
| AZ-05-04-I07 | EX-10,14 | チャットで結果回収・判定・前回解放記録を作成可能 | 全観測一致、結果と解放を別判定 |
| AZ-05-04-I08 | EX-03,06,13,14 | 対象VM以外の操作なし。Azure構成変更なし、main/Studio AIの変更なし | 固定検証のみ、次要求を勝手に投入しない |

## 4. 結果JSON例（正常時の模擬値）

次の値はテストfixture用でありAzureの実測値ではない。時刻・コミット・run IDは架空の形式例である。

~~~json
{
  "schema_version": 1,
  "request_id": "AZ-05-001",
  "request_commit": "1111111111111111111111111111111111111111",
  "run_id": "123456789",
  "run_attempt": 1,
  "started_at": "2026-12-22T00:00:00Z",
  "finished_at": "2026-12-22T00:03:00Z",
  "verification": "PASS",
  "release": "CONFIRMED",
  "next_request": "CLEAR",
  "execution_status": "PASS",
  "initial_power": "deallocated",
  "final_power": "deallocated",
  "operations": {
    "start": "COMPLETED",
    "probe": "COMPLETED",
    "deallocate": "COMPLETED"
  },
  "phases": [
    {"phase": "PRECHECK", "status": "PASS", "reason": "NONE"},
    {"phase": "STARTING", "status": "PASS", "reason": "NONE"},
    {"phase": "VERIFYING", "status": "PASS", "reason": "NONE"},
    {"phase": "CLEANUP", "status": "PASS", "reason": "NONE"}
  ],
  "environment": {
    "os_id": "ubuntu",
    "os_version": "24.04",
    "machine": "x86_64",
    "logical_cpus": 2,
    "memory_bytes": 8053063680,
    "root_free_bytes": 60000000000,
    "effective_uid": 0
  },
  "diagnostics": []
}
~~~

このJSON自体はrunnerでのPASS候補。GitHub側のjob/Artifact/認証後処理、要求との相関確認が別途必要。未終結操作がある場合は解除がCONFIRMEDでもnext_requestはRECOVERY_REQUIREDとする。

## 5. 異常復旧手順（利用者操作、実行しない）

1. 対象要求ID/commit/run ID/attempt、開始時刻、最後の確認済み状態を特定し、それ以降の新要求と過去runのリランを止める。結果が不明なままWorkflowを繰り返さない。
2. GitHub Actionsの対象runとjobの状態、ログ、Artifact、認証後処理を確認する。まだ進行中なら新規操作は行わない。キャンセルしてもAzure側の操作取消しを意味しない。
3. 利用者のAzure PortalまたはCloud Shellで、正しいテナント・サブスクリプション・RG/VMを確認。VM概要の電源状態、Instance View、対象VMのActivity Logを確認する。以下は利用者が正しいアカウントで実施する読み取り専用コマンド例であり、本工程では実行しない。

~~~bash
# AZ-05-04-REC-01: 対象の確認（読み取り専用）
RG="rg-sansacortexlab-dev"
VM="vm-sansacortexlab-cpu"
az account show --query "{Subscription:id,Tenant:tenantId}" --output table
az vm show --resource-group "$RG" --name "$VM" \
  --query "{Name:name,Location:location,Size:hardwareProfile.vmSize,State:provisioningState}" --output table
az vm get-instance-view --resource-group "$RG" --name "$VM" \
  --query "instanceView.statuses[?starts_with(code, 'PowerState/')]" --output table
~~~

4. 対象リソースIDと問題発生前からのUTC時間範囲に限定し、Activity Logの開始・終了イベントや相関IDを調べる。読み取りだけでは操作が未実行・終結済みであることを完全には保証できない。ログ反映の遅れや欠落、Run CommandのVM内処理の継続に注意する。権限不足や状態不明なら復旧保留とする。Azureへの追加権限は自動化IDに付与しない。

~~~bash
# AZ-05-04-REC-02: Activity Log確認（読み取り専用）
# START_UTCは問題が発生する前のUTC時刻に利用者が置き換える。
# 確認済みのサブスクリプション・RG・VMを使用する。
VM_ID=$(az vm show --resource-group "$RG" --name "$VM" --query id --output tsv)
START_UTC="YYYY-MM-DDTHH:MM:SSZ"
# VM_IDと時刻が有効な場合のみ実行する。
if [ -n "$VM_ID" ] && [ "$START_UTC" != 'YYYY-MM-DDTHH:MM:SSZ' ]; then
  az monitor activity-log list --resource-id "$VM_ID" \
    --start-time "$START_UTC" --max-events 200 \
    --query "[].{Time:eventTimestamp,Operation:operationName.value,Status:status.value,Correlation:correlationId}" \
    --output table
else
  echo 'Confirm VM ID and set START_UTC before querying.'
fi
~~~

5. 既知の利用中セッションがある場合はその利用者の操作を終了させない。未終結のstart/probe/deallocateがあるか不明な場合には、Azure側の関連操作の完了を確認できるまで待機または管理者確認する。Run CommandはローカルCLIタイムアウトで取消しできない。時間経過、ログイベントがないこと、瞬間的なdeallocatedだけを根拠に解除済みとしない。
6. 専用VMに不要な割り当てが残り、関連操作と他者利用がないことを確認できた場合に限り、利用者の**別途明示承認**でAzure Portalの停止（割り当て解除）または既存のaz vm deallocateによる手動解除を行う。実行後はREC-01の読み取りでPowerState/deallocatedを確認する。失敗や応答不明では再試行を自動化しない。
7. 関連操作終結、最終deallocated、対象要求との対応、利用者の確認時刻をWorklogに記録。回復確認が成立した場合にだけ、発行側がRECOVERYのrelease.jsonを別コミットで保存する。結果ファイルが消失していても証拠不足を自動的に免除しない。次の実行には新要求の明示承認を得る。未確認なら保留継続。
8. 取得したログ原文やAzure識別子の実値を公開リポジトリへ転載しない。確認根拠は固定の説明と必要最小限の相関情報に限定する。

Azure VMのディスク・IPなどの継続費用はVMがdeallocatedでも発生し得る。ユーザー割り当てIDの権限範囲は変更しない。独立監視や絶対的な自動解除保証は今回の範囲外。

## 6. テスト実行・総合合格条件

### 実装前の準備

既存AZ-04のPython 3.12、pytest、pytest-cov、coverage、PyYAML、actionlintの方式を踏襲する。実装準備時に最新の固定依存バージョン、Action SHA、Node警告、テストツールの入手経路を確認する。テストコードを先に用意し、対象実装未作成により未実行／想定の失敗がある場合は明示する。テスト用リポジトリ・出力は一時ディレクトリ内に閉じ、実際のrequest/releaseを更新しない。

### 実装後・ローカル合格

- W/J/G/A/P/S/Oの86項目のうち、S18/O10は発行側手順試験であり、残る84項目とその指定パラメータをコードで全件PASS。actionlint、bash -n、依存関係確認PASS。既存AZ-04回帰テストも実行し、既存範囲の100%を維持する。
- verify.pyとprobeの実際のPython本文のステートメントおよび分岐カバレッジ各100%。Python本文は、probe.shに存在するそのままの本文を対象にテストモジュールとして測定し、対応する本体と同一であることを確認する（コピーして改変しない）。本文のカバレッジと非Azureの実際のラッパー結合試験を区別。固定のシェル構文は静的確認と結合検証でカバーする。
- ローカル検証でAzure操作・秘密情報流出・GitHub要求発行がない。F01～F08とS18/O10の手順試験は仮想run/結果に対して[チェックリスト](tests/operator-checklist.md)の適否を記録する。
- カバレッジ不足・異常系の抜けはテストケースを先に追加してから実装修正を行う。項目数と実際のpytest件数は分けて報告する。

### 初回実機合格

- 別の利用者承認によりI01～I08を実施する。実行要求の作成自体によりVMが起動し得ることを事前に告知する。
- 正しい要求に対応するOIDCと属性照合、固定probeの値、解除確認、JSON回収・相関、認証後処理等が全て一致すること。Job Summary本文の取得可否を確認・記録する。全項目に必要な観測が揃わない場合は未確認項目を明示し、全項目合格にはしない。
- Run Command応答ラッパーの想定・時間上限・メモリ範囲は現時点で未実測の判定案。初回実機で未対応形式や超過が出た場合は解除を優先し非合格、結果不明なら明示復旧。テスト先行で再設計し、不用意に再実行しない。
- 実機で異常操作を故意に発生させず、正常経路を対象とする。異常動作はモックおよび手順試験の結果と区別する。

## 7. AZ-05-05 テストコード先行作成結果（2026-12-23）

利用者の明示承認により契約・テスト仕様を確定し、先行テストを作成した。102基本項目のうち84項目を7テストファイルの番号付きケースに割り当てた。S18/O10とF01～F08の10項目は[発行側手順検証表](tests/operator-checklist.md)に割り当てる。I01～I08は実機検証（別途承認）とし、実施しない。

| 確認項目 | 結果 |
| --- | --- |
| Python環境 | 3.12.16 |
| pytest / pytest-cov / coverage / PyYAML | 8.4.2 / 7.0.0 / 7.10.6 / 6.0.3（AZ-04固定値を再利用） |
| Python構文検査 | PASS（conftestと7テストファイル） |
| IDの照合 | 全84コード対象IDをテスト関数名で確認 |
| pytest --collect-only | 352インスタンス収集成功 |
| 実装前実行（RED） | 2 failed、1 passed、349 errors、終了1。verify.py/probe.sh/Workflow未作成により失敗・セットアップエラー。W12の生成物除外設定のみPASS |
| 新規AZ-05のカバレッジ | 測定不可（対象本体未作成）、100%達成は未確認 |
| pip check | PASS |
| 既存AZ-04回帰 | 133 passed、ステートメント166/166、分岐60/60（100%） |
| actionlint | 1.7.7、既存AZ-04 PASS。新規Workflow未作成につき未検証 |
| 手順試験・実機試験 | 未実施 |

既存AZ-04のローカル7対象ファイル（verify.py、4テスト、Workflow、requirements.txt）はdevelopから取得した内容と照合済み。初回の回帰実行はactionlintがPATHに含まれず1件失敗したが、PATHに既存ツールを追加して再実行し133件全PASS。新規テストは対象未実装で失敗することを確認したものであり、実装の正当性やテストの全期待値が成立することを確認したものではない。カバレッジ100%と全ケースPASSは本体実装後の合格条件。

ローカルの実Azure CLI呼出しを禁止し、一時Gitとモックのみを使用する。probe本文は実物のheredocから同一の一時ファイルに抽出して測定する。未実装のverify.py、probe.sh、Workflow、request.json、release.jsonは追加せず、Azureに接続しない。

### 実装後の実行方法

テスト依存（requirements.txt）とPATH上のactionlintを用意し、リポジトリルートから新規テストを個別実行する。AZ-04と新規テストには同名テストファイルがあるため、別pytestプロセスで実行する。verify.pyと正確に抽出されたprobe本文のステートメント・分岐を別対象として測定し、両方の100%を確認する。実測コマンド・対象・件数はAZ-05-06の結果に記録する。

## 8. AZ-05-06 実装・ローカル検証結果（2026-12-23）

利用者の進行承認に基づき、AZ-05-05の先行テストを変更せず、verify.py、probe.sh、新規Workflowを実装した。先行352件が全PASSした後、未網羅の境界／異常系およびレビューで確認した厳密なフレーミング・OS releaseの引用符・機密を含まない固定診断を補うC01～C16（19インスタンス）を追加した。C13～C16の6件は修正前FAILを確認した後に本体を修正した。既存の期待値は緩和していない。

| 追加ID | 内容 |
| --- | --- |
| AZ-05-06-C01/C02 | Git非通常ファイル、コミット上の要求欠落・不一致拒否 |
| AZ-05-06-C03/C04/C05 | 起動・probe前の時計進行、probe応答の期限超過 |
| AZ-05-06-C06 | 最終状態読取の内部例外時の復旧保留 |
| AZ-05-06-C07/C08 | 出力サイズ上限・一時ファイル作成失敗 |
| AZ-05-06-C09/C10/C11/C12 | preflight期限切れ、出力後の消去失敗、内部障害の終了コード、実入口の拒否 |
| AZ-05-06-C13/C14/C15/C16 | os-releaseの不正引用符、非改行区切り、固定分類の非機密ログ、CRLFを含む実バイト数上限 |

| 確認項目 | 結果 |
| --- | --- |
| AZ-05 pytest | 371 passed（先行352 + 追加19、84既定コード対象ID + 16追加ID） |
| verify.py ステートメント | 446/446 (100%) |
| verify.py 分岐 | 178/178 (100%) |
| probe.sh内の実Python本文 ステートメント | 28/28 (100%) |
| probe.sh内の実Python本文 分岐 | 12/12 (100%) |
| ローカルprobe実体結合試験（P12）、bash -n、actionlint 1.7.7、pip check | PASS |
| AZ-04同一実装・Workflowの照合と回帰 | 133 passed、ステートメント166/166、分岐60/60（100%） |
| 発行側手順試験 | S18/O10/F01～F08の10項目、模擬机上照合PASS（Worklog参照） |
| 初回実機試験 | I01～I08未実施。Azureへの接続・状態変更なし |

測定環境: Python 3.12.16およびAZ-05-05と同一の固定テスト依存。リポジトリルートで新旧テストを別々に実行する。下記は依存・actionlintを準備済みの環境における再現コマンド。coverageは実際のheredocを抽出したprobe_exact.pyを含める。GitHub Actionsのrunner動作やAzureの実応答をこのカバレッジは保証しない。

~~~bash
python -m coverage run --branch --include='*/vm-execution/verify.py,*/probe_exact.py' -m pytest -q verification/azure/vm-execution/tests
python -m coverage report -m
python -m coverage run --branch --include='*/oidc/verify.py' -m pytest -q verification/azure/oidc/tests
python -m coverage report -m
actionlint .github/workflows/azure-oidc-verification.yml .github/workflows/azure-vm-execution.yml
bash -n verification/azure/vm-execution/probe.sh
python -m pip check
~~~

新規WorkflowはAZ-04で動作確認した4 Actionの同一SHAを使用した。各公式リポジトリの固定commitでaction.ymlを取得し、4件とも node20 指定を確認した。既存のNode20移行警告は解消済みとはしない。初回実機でrunner互換性・実際の警告、Run Commandのラッパー形式、時間値、使用メモリ判定範囲、Summary本文取得可否を確認する。runner喪失や強制終了時の自動解除保証はない。古いresultの消去不能時は操作せず終了コード3とし、発行側は仮にArtifactが存在しても成功記録・解放確定に使用しない。

| Action | 固定commit（公式action.yml） |
| --- | --- |
| checkout | [11d5960](https://github.com/actions/checkout/blob/11d5960a326750d5838078e36cf38b85af677262/action.yml) |
| setup-python | [a26af69](https://github.com/actions/setup-python/blob/a26af69be951a213d495a4c3e4e4022e16d87065/action.yml) |
| azure/login | [514eba5](https://github.com/Azure/login/blob/514eba5804f0f7e4d1ff10eb33856fe14bc5f3f2/action.yml) |
| upload-artifact | [ea165f8](https://github.com/actions/upload-artifact/blob/ea165f8d65b6e75b540449e92b4886f43607fa02/action.yml) |

## 9. AZ-05-07 初回実機検証結果（2026-12-23）

利用者の実機起動承認により初回要求AZ-05-001のみを発行した。developの実装コミット直後の1コミットでrequest.jsonのみ追加。既知のAZ-04 runは終了済み、先行request/release不在を確認。実行結果、Artifact、認証後処理が一致し、実機ライフサイクルはPASS、解除はCONFIRMED。データ契約に基づく解放記録をRESULTとして別コミットで保存する。独立したAzureポータルからの再観測は行っていない。

| 項目 | 実測・確認結果 |
| --- | --- |
| 要求 | AZ-05-001、schema_version=1 |
| 要求コミット | [d562b69](https://github.com/mayusaki3/SansaCortexLab/commit/d562b697dfaf3173ba0ecf4a682f5d705c7d23b3) |
| Workflow run | [51097230807 (#1)](https://github.com/mayusaki3/SansaCortexLab/actions/runs/51097230807)、完了/success、結果run_attempt=1 |
| job | [157782518214](https://github.com/mayusaki3/SansaCortexLab/actions/runs/51097230807/job/157782518214)、完了/success、全step success |
| Artifact | [17561359982](https://github.com/mayusaki3/SansaCortexLab/actions/runs/51097230807/artifacts/17561359982)、azure-vm-execution、ZIP 613 bytes、SHA-256照合PASS、result.json単一エントリ |
| SHA-256 | sha256:d575f7717fb4d5f0104541728aea38ddb00ac93adac0b68ac5ec97dde14a706a |
| 検証コントローラ開始／終了（UTC） | 2026-12-22T15:33:54Z / 2026-12-22T15:36:19Z、145秒（2分25秒） |
| Workflow全体 | 2分42秒（公開run画面）、job 2分35秒 |
| 起動前／終了時power | deallocated / deallocated |
| start / probe / deallocate | COMPLETED / COMPLETED / COMPLETED |
| PRECHECK / STARTING / VERIFYING / CLEANUP | 全PASS、理由NONE、diagnostics空 |
| verification / release / next_request / execution_status | PASS / CONFIRMED / CLEAR / PASS |
| OIDC認証後処理 | Post Authenticate using OIDC success、az account clear実行ログあり |
| Job Summary | 出力処理成功（実装はSummary成功後にJSON置換）。公開runページのSuccess・Artifact・警告を直接確認。未ログイン表示ではカスタムSummary本文未直接確認 |
| 警告 | Node20指定4 ActionがNode24で実行された旨、Azure CLI version解析警告。いずれもrun成功。依存の更新は未実施 |

| 環境値 | 実測 |
| --- | --- |
| OS | ubuntu 24.04 |
| machine | x86_64 |
| logical_cpus | 2 |
| memory_bytes | 8317911040（約7.75 GiB） |
| root_free_bytes | 63461560320（約59.10 GiB） |
| effective_uid | 0 |

相関情報、全固定キー、厳密JSON（重複キーなし・UTF-8・上限内）、7環境値、全phase、全操作終結、Artifact digest、workflow/job/post cleanupを照合した。Run Commandの想定ラッパーと期待メモリ範囲は初回現環境で成立。個別phaseの実測時間は成果物にないため、合計時間と期限内成功のみ確認。取得ログ内で既知の3つのAzure設定識別子の生値が出現しないことを確認。秘密値や生ログを文書に転載しない。

| 実機テストID | 判定・証拠 |
| --- | --- |
| I01 | PASS：承認済み一要求、コミット・run・attempt相関、既知先行run終了 |
| I02 | PASS：preflight/OIDC成功、対象照合・初期deallocated |
| I03 | PASS：STARTINGとstart完了、running/Agent Readyをコードの成功条件として確認 |
| I04 | PASS：固定probe完了・期待7値・期限内判定 |
| I05 | PASS：deallocate完了、最終deallocated、CONFIRMED/CLEAR |
| I06 | 処理PASS、カスタムSummary本文のみ未直接確認：JSON・全step・認証後処理成功、ログの既知設定識別子非出力。公開runページはSuccess |
| I07 | PASS：チャットからArtifact回収・照合、検証と解放を独立判定、RESULT記録作成 |
| I08 | PASS（操作経路・変更差分の確認範囲）：固定対象VMのみを扱うコード実行。追加Azureリソース/設定変更、main/Studio AIへの操作なし、次要求は未発行 |

総合：実機ライフサイクル・解除・結果回収はPASS。I06のカスタムSummary本文の目視確認だけは未実施であり、その直接確認まで完了したとは扱わない。初回正常経路以外のAzure実機異常・runner強制終了に対する解除保証は未実証。VM停止時もディスク/IP等の継続費用があり得る。

## 10. 次工程

初回実機検証経路は確立した。今後の具体的LLM検証・任意処理・追加導入は別工程の要件とテストを先に確定する。新規要求は都度利用者承認を要する。

## 参照

- [要件 EX-01～EX-14](README.md)
- [状態遷移・復旧設計](design.md)
- [内部インターフェース・データ契約](contract.md)
- [AZ-04テスト仕様・結果](../oidc/README.md)
- [Azure VM状態と課金](https://learn.microsoft.com/azure/virtual-machines/states-billing)
- [Azure Activity Log CLI](https://learn.microsoft.com/ja-jp/cli/azure/monitor/activity-log)
- [Azure Action Run Command for Linux](https://learn.microsoft.com/ja-jp/azure/virtual-machines/linux/run-command)
- [GitHub Actionsの取り消し処理](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-cancellation)

---

[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > [状態遷移・復旧設計](design.md) > [内部インターフェース・データ契約](contract.md) > テスト仕様
