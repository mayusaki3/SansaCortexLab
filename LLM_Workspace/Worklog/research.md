# SansaCortexLab — Worklog

更新日: 2026-12-24

## 現在工程
AI基盤の基本設計・Azure検証環境整備。AZ-05-03/04承認済み、AZ-05-06実装・ローカル検証済み。AZ-05-07初回実機ライフサイクル・結果回収PASS、解放確認済み。カスタムSummary本文は未直接確認。公開用スナップショットはmainにマージ済み。HLDocS共通仕様14要素をGitHub mainから取得済み（取得時の公開目次上の最新版はv0.6.1-preview）。

## 決定事項・利用者要求
- 記録先は独立リポジトリ SansaCortexLab とする。
- 作業対象は develop。main は公開成果用とする。
- SansaVRM Studio AI は変更しない。
- オープンウェイトLLMの学習済み重み・内部構造の直接編集を研究する。追加学習を主手段としない。
- 軽量化および応答・倫理判断の調整を研究候補とする。
- 専門家LLMの協調を検討する。専門的思考法と基礎知識を保持し、詳細知識をすべてモデル内部に保持することは避ける。

## 確定したプロジェクト目的
- C案：人間の知的活動を模したAI基盤の構築・実現を最上位目的とする。研究自体は主目的ではなく、実現のための手段とする。
- A案（学習済みAIモデルの解析・直接編集）およびB案（思考能力と知識の分離）を目的達成のための研究手段とする。

## 確定した対象範囲
- C案（包括的知性）：思考、知識、記憶、専門性、協調、創造性、自己評価、価値判断、感情、自律性の全10項目を対象とする。
- 対象範囲と初期実装範囲は区別する。実装優先順位は未確定。

## 確定した開発方針
- C案：AI基盤全体の基本設計を行い、個々の知的機能を独立して検証しながら段階的に統合する。
- 既存LLMの能力を利用する機能と、LLM自体を改良する工程を分離して進められる構造を目指す。

## 確定した統括方式
- C案：プログラムとAIによる統括。知的判断と確実性が必要な実行制御を分離する。
- AIは目的理解、計画、専門家選定、評価、意思決定を担当する。プログラムは起動・停止、状態、権限、資源、実行制御を担当する。
- 統括AIは単一LLMに限定しない。
- 階層・分散協調型を正式採用する。

## 確定した専門家間の協調方式
- C案：管理下での直接協調型。専門家AIは独自に相談先を選定し、統括AIの個別承認を原則不要とする。
- 通信・呼び出し・権限・計算資源・循環呼び出しの管理は統括プログラムが担当する。

## 確定した基本構成・設計原則
- 階層・分散協調型を正式採用する。統括AI、統括プログラム、独立した専門家AI、知識・記憶・共通機能からなる概念構成とする。
- BP-01: 特定のLLMやAIアーキテクチャに依存しない。
- BP-02: 知的判断と実行制御を分離する。
- BP-03: 専門家AIは独立した思考能力を持つ。
- BP-04: 専門家AI間の自律的な協調を認める。
- BP-05: 通信・権限・計算資源はプログラムで管理する。
- BP-06: 個々の知的機能を独立して検証・交換できる構造とする。
- BP-07: 詳細知識をすべてAIモデル内部に保持することは避ける。
- BP-08: AIモデルの利用と改良を分離する。
- BP番号は整理用であり正式仕様識別子ではない。

## 確定した記憶管理構造
- C案：固有記憶・共有記憶併用型。統括AIおよび各専門家AIは固有記憶を持ち、必要な情報を共有記憶に登録・参照できる。
- 固有記憶と共有記憶は論理的に分離し、物理的な保存構成は限定しない。
- 外部専門知識データベースと活動を通じて蓄積する記憶は別機能として扱う。
- 保持方式は後述の確定方針に従う。具体的な保持期間、共有範囲、更新権限は未確定。

## 確定した実行系・開発編集系の構成
- C案：AI実行系と開発・編集系を分離し、論理的な共通モデル管理機能で連携する。物理的なモデル保存先は限定しない。
- 実行系は編集系なしでも動作でき、編集系は独立して解析・編集・評価できる。
- 既存モデルと編集済みモデルを共通の管理体系で扱い、実行環境は交換可能とする。
- モデル交換時にも固有記憶・共有記憶を維持できる構造とし、編集中のモデルが稼働中のモデルに直接影響しないよう分離する。
- 利用者追加要求：実行環境はLLM間の連携を可能にすることを必須とする。具体的な連携インターフェース、実行配置、通信方式は未確定。

## 確定した開発言語方針
- C案：AI実行系はRustを標準とし、必要に応じてC++を利用する。AI開発・編集系はPythonを標準とし、必要に応じてC++を利用する。
- 独自推論環境もRustを優先し、C++は既存ライブラリ活用や低レベル処理など必要性が明確な場合に採用する。
- 言語間の連携は明確なインターフェースを介し、C++やPythonへの依存を実行系全体に波及させない。
- 性能を理由とした言語変更は原則として実測に基づく。
- 個別ライブラリ、推論環境、FFI方式は未確定。

## 確定した実行環境の抽象化方針
- C案：共通実行環境インターフェースは推論API、モデル管理、能力情報を抽象化する。
- すべての実行環境に同一機能を要求せず、モデルおよび実行環境の能力・制約に基づいて利用する。
- LLM間連携を特定モデルや推論環境固有の機能に依存させない。
- 個別の能力情報項目、API仕様、未対応機能の代替方式は未確定。

## 確定したLLM間通信構造
- C案：共通通信基盤を経由し、専門家AI同士が自律的に通信する。統括AIの個別承認は原則不要。
- CM-01: 通信主体の識別。
- CM-02: 通信先の探索・解決。
- CM-03: メッセージの配送。
- CM-04: 要求と応答の対応付け。
- CM-05: 通信権限の管理。
- CM-06: 通信状態の管理。
- CM-07: タイムアウト・キャンセル。
- CM-08: 循環呼び出し・過剰呼び出しの制御。
- 通信基盤は知的判断を行わない。通信主体の識別と物理配置を分離し、将来の分散実行を妨げない。初期実装で分散実行は必須としない。
- 通信プロトコル、ライブラリ、具体的なメッセージ仕様は未確定。CM番号は整理用。

## 確定した専門家AIとLLMの関係
- C案：専門家AIとLLMを独立させ、専用・共有の双方を可能とする。
- AG-01: 専門家AIはLLMとは独立した識別情報を持つ。
- AG-02: 専門家AIごとに役割・専門性・固有記憶・活動状態を保持する。
- AG-03: 複数の専門家AIが同一のLLMを利用できる。
- AG-04: 専門家AI専用のLLMを割り当てられる。
- AG-05: 専門家AIの識別情報や記憶を維持したままLLMを交換できる。
- AG-06: 同一LLMを共有しても専門家AI間の推論コンテキストは分離する。
- AG番号は整理用。複数モデルの使い分けは後述の確定方針に従う。

## 確定した専門家AIのモデル利用方式
- C案：主LLMを設定し、必要に応じて補助LLMを利用できる。
- ML-01: 専門家AIに主LLMを設定できる。
- ML-02: 専門家AIに複数の補助LLMを設定できる。
- ML-03: 補助LLMを必要に応じて呼び出せる。
- ML-04: 補助LLMの推論結果を主LLMが評価・利用できる。
- ML-05: 補助LLMの利用を必須としない。
- ML-06: 補助LLMと独立した専門家AIを区別する。
- 補助LLMは独立した活動主体ではなく、知的処理の構成要素とする。ML番号は整理用。具体的なモデル選定・呼び出し方式は未確定。

## 確定したモデル選択権限
- C案：利用者が利用可能範囲を設定し、その範囲内でAIが選択する。
- MS-01: 利用者が利用可能なLLMの範囲を設定できる。
- MS-02: 利用者が特定のLLMを固定指定できる。
- MS-03: 統括AIが許可範囲内で主LLMを選択・変更できる。
- MS-04: 専門家AIが許可範囲内で補助LLMを選択できる。
- MS-05: モデルの能力情報に基づいて選択できる。
- MS-06: 統括プログラムが利用権限と実行可能性を確認する。
- 主LLMの変更条件は後述の確定方針に従う。具体的な選択アルゴリズムは未確定。MS番号は整理用。

## 確定した主LLMの変更条件
- C案：活動中でも知的処理の区切りで変更可能とする。
- MC-01: 推論処理中の主LLMを直接変更しない。
- MC-02: 活動状態を維持した主LLMの変更を可能とする。
- MC-03: 固有記憶・専門性・識別情報を維持する。
- MC-04: 変更先のLLMの能力と利用権限を確認する。
- MC-05: 主LLMの変更に失敗した場合、変更前の構成を維持する。
- 活動継続に必要な情報は可能な限りLLM外部で管理する。活動状態の保存形式と引き継ぎ方式は未確定。MC番号は整理用。

## 確定した記憶の保持・管理方式
- C案：分類ごとに基本保持条件を設定し、AIが重要度に応じて分類変更を判断する。
- MM-01: 作業記憶（活動終了まで）、短期記憶（一定期間）、長期記憶（長期間）、永続記憶（明示的削除まで）の4分類を可能とする。
- MM-02: 分類ごとに基本保持条件を設定できる。
- MM-03: AIが記憶の重要度を判断できる。
- MM-04: 重要度に応じて分類を変更できる。順次移行は必須としない。
- MM-05: プログラムが保持条件を適用する。
- MM-06: 永続記憶をAIの重要度判断だけで削除しない。
- MM-07: 固有記憶・共有記憶の双方に適用する。
- 具体的な期間、評価方法、忘却条件、登録・更新・削除権限は未確定。MM番号は整理用。

## Azure検証環境の確定事項・進捗
- 利用者承認によりAzureを採用。チャットからGitHub Actionsを経由して検証する構成を目指す。
- AZ-01: Japan EastのSKU・クォータ確認済み。AZ-02: rg-sansacortexlab-dev作成済み。
- AZ-03: Standard_B2ms CPU VM（vm-sansacortexlab-cpu）、Ubuntu 24.04 LTS、64 GiB Standard SSD、専用VNet/subnet/NSG/NIC/Public IP構成。インターネットからの新規着信を拒否。Run Command、DNS、GitHub HTTPS疎通確認済み。OS・実行ユーザーの詳細確認は出力切り詰めにより保留。VM割り当て解除確認済み。
- AZ-04-B～D: ユーザー割り当てマネージドID id-sansacortexlab-github と develop 限定のOIDCフェデレーション資格情報 fic-sansacortexlab-develop を作成・確認済み。
- AZ-04-E/F: C案採用。SansaCortexLab VM Test Operator カスタムロール（VM read、instanceView/read、start/action、deallocate/action、runCommand/action）をCPU VM単体に割り当て、定義と直接割り当てを確認済み。Run CommandはVM内の特権実行能力を持つ。
- AZ-04-G: 利用者報告によりSecrets 3項目（AZURE_CLIENT_ID、AZURE_TENANT_ID、AZURE_SUBSCRIPTION_ID）、Variables 2項目（AZURE_RESOURCE_GROUP、AZURE_CPU_VM_NAME）の登録完了。値の有効性は未検証。
- AZ-04-H: OIDC認証と読み取り専用VM情報取得の検証を次に行う。mainは変更しない。GPU VM未作成。認証識別子の実値は公開作業記録に記載しない。

- AZ-04-H2: 利用者承認によりC案採用。初期はdevelopへの特定パスのpushで検証を起動し、将来workflow_dispatchに対応する。mainは変更しない。具体的なワークフロー設計・テストケースは検討中。

- AZ-04-H3: 利用者承認済み。ワークフロー .github/workflows/azure-oidc-verification.yml、要求 verification/azure/oidc/request.json（schema_version、request_id）。developの要求ファイル変更で起動、GitHub-hosted Ubuntu、contents: read、id-token: write、5分タイムアウト、同一検証の並列実行禁止、VM状態変更・任意コマンド入力・PR起動なし。ログ、Job Summary、JSON Artifact、Job終了状態で結果を取得する。読み取り専用はワークフロー上の制限でありRBACによる強制ではない。
- 次工程: AZ-04-H4テストケース定義の確認。Actionsのバージョン・SHAは未選定。

- AZ-04-H4: 利用者承認済み。静的検証 S01～S10（YAML、ブランチ、パス、権限、OIDC、タイムアウト、同時実行、変更処理なし、任意コマンドなし、認証情報出力なし）、要求形式 R01～R11（正常、JSON不正、欠落、バージョン欠落・未対応・型不正、ID欠落・空・型不正、未知フィールド、不正ID）、Azure接続 A01～A13（認証、tenant、subscription、主体、VM取得、名前、RG、サイズ、OS、イメージ、provisioning、開始時・終了時電源状態）、結果出力 O01～O11（番号、集計、JSON、要求ID、Summary、Artifact、成功・失敗終了、認証失敗時SKIP、後処理、トークン非出力）の計45件。全件PASS、単体ステートメント・分岐カバレッジ100%、VM状態変更なし、認証情報漏洩なし、main変更なし、ChatGPTから結果取得・判定可能を総合合格条件とする。異常系は可能な限りモックを利用する。
- 次工程: AZ-04-H5実装準備、テストコード作成を実装より先行する。

- AZ-04-H5-01～02: 利用者承認済み。Python 3.12、pytest、pytest-cov、PyYAML、actionlint、Azure CLI、unittest.mockを使用。verification/azure/oidc/ に verify.py、requirements.txt、request.json、tests/test_workflow.py、test_request.py、test_azure.py、test_result.py を配置する。GitHub Actionsは起動・OIDC認証・時間制限・同時実行制御・Artifact登録・認証後処理、Pythonは要求解析・CLI呼び出し・判定・JSON/Summary生成を担当する。共通フレームワーク化は行わない。依存バージョン未選定。
- AZ-04-H5-03: 利用者承認済み。内部インターフェース・固定CLI操作（account show / vm show / vm get-instance-view）、要求形式、出力形式、終了コードを確定。認証失敗時は後続VM読み取りをSKIPし、状態変更は行わない。具体的契約は [Azure OIDC検証・内部設計／テスト仕様](../../verification/azure/oidc/README.md) を参照。
- AZ-04-H5-04: 45の基本確認項目をカバーする4テストファイル（test_workflow.py、test_request.py、test_azure.py、test_result.py）と内部設計／テスト仕様を実装前に作成。Python 3.12で構文検査全ファイル成功。pytest・actionlint未導入、verify.pyおよびWorkflow未作成のためテスト実行・カバレッジ測定は未実施。要求ファイルは作成せず、Azure操作は未実施。
- AZ-04-H5-05: 利用者承認により実装。verify.py（標準ライブラリのみ）、requirements.txt、.github/workflows/azure-oidc-verification.ymlを作成。公式タグの完全コミットSHAで4 Actionsを固定。先行テストに異常系を追加し、Python 3.12.16、pytest 8.4.2、pytest-cov 7.0.0、coverage 7.10.6、PyYAML 6.0.3、公式actionlint 1.7.7で124件PASS、ステートメント156/156・分岐56/56（100%）、actionlint/Python依存関係確認PASS。実装・固定値・検証結果は [仕様書](../../verification/azure/oidc/README.md) を参照。request.json/result.json未作成、Azure実接続・状態変更なし。
- AZ-04-H6-01: 利用者承認により要求AZ-04-H-001をdevelopへ登録（d6189b44b35dcd3e5cf45b053f3d5b5a0716d167）。[Actions run #1](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50827419287) 起動、対象commit checkout・Python準備PASS、preflight終了コード2でFAIL、OIDC SKIP、verify終了コード2、Artifact欠落でFAIL。要求JSON・RG/VM名は正しいことを確認、Secrets 3項目はマスク表示につき形式不明。実認証・VM読取なし。初回検証未合格。詳細は [仕様書](../../verification/azure/oidc/README.md) 参照。
- AZ-04-H6-02: 利用者承認によりA案採用。固定項目名・固定理由のみを出力する診断（専用InputValidationError、設定不正一覧）を追加。H6-D01～D06の9テストインスタンスを先行作成（旧実装で7FAIL/2PASS）、修正後133件全PASS、ステートメント166/166・分岐60/60（100%）、actionlint PASS。Secret実値・長さ・部分文字列出力なし。認証・Azure操作・Workflow権限に変更なし。詳細は[仕様書](../../verification/azure/oidc/README.md)参照。
- AZ-04-H6-02実診断: 要求AZ-04-H-002（a953a588dc4b17d4a5b50d028fcaf3d9bb4add94）、[Actions run #2](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50828373204)。preflight/verifyで固定診断 `AZURE_CLIENT_ID: FAIL (invalid UUID format)` のみを取得。残り4設定は形式不正なし（実値妥当性は未確認）。OIDC SKIP、VM読取なし、Artifactなし。診断追加の実動作確認成功、実認証は保留。
- AZ-04-H6-03: 利用者報告によりSecretを修正。要求AZ-04-H-003（c62b0fc2ef07a5461f7d75d273e7a859d791ea5b）、[Actions run #3](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50830515583)。preflight PASS、OIDC FAIL（AADSTS700213）、verify終了コード1、Artifact登録・認証post cleanup PASS。Artifactのresult.json取得・解析成功（A01 FAIL、A02～A13 SKIP、13/0/1/12）。実際のsubjectは所有者・リポジトリID付きのimmutable形式で、AZ-04-Dの旧形式と不一致。公式仕様とGitHubメタデータで確認。詳細は[仕様書](../../verification/azure/oidc/README.md)参照。VM読取・変更なし。
- AZ-04-H6-04: 利用者がsubject更新完了を報告。要求AZ-04-H-004（621a3ceb6208e5ae01cda976990ccf2ea49883b3）、[Actions run #4](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50834257948) completed/success。preflight・OIDC login・verify・Artifact登録・login後処理全PASS。Artifact 17452132020のresult.jsonを取得・解析、要求ID一致、A01～A13全PASS（13/13/0/0）。電源状態前後deallocated、VM変更操作なし。Azure読み取り検証合格。公開実行ページでSuccessを確認。Custom Summary書込みは正常終了から確認、画面本文の直接取得は保留。Node.js 20移行およびAzure CLI version解析の警告あり。詳細は[仕様書](../../verification/azure/oidc/README.md)参照。
- AZ-05-01: 利用者の進行承認により [VM実行検証・要件案](../../verification/azure/vm-execution/README.md) を作成。EX-01～EX-14の14要件案。初期deallocated・排他利用、固定の読み取り専用環境確認、有限待機、起動試行後の割り当て解除の試行・確認を規定。強制終了やAPI障害で後処理不能となる可能性を明記。A案（1要求内自動起動・検証・割り当て解除＋手動復旧）推奨、B（手動）、C（独立監視追加）比較。利用者の方式・要件承認待ち。VM起動・Azure変更・Workflow追加は未実施。

- AZ-05-01承認: 利用者の「A案で進めて」によりEX-01～EX-14とA案（1要求内自動起動・固定検証・割り当て解除＋手動復旧）を確定。
- AZ-05-02: [状態遷移・復旧設計案](../../verification/azure/vm-execution/design.md) を作成。PRECHECK→STARTING→VERIFYING→CLEANUP→FINALIZING、起動試行後の後処理、検証結果・VM解放結果・次要求可否を分離。暫定job上限30分、準備5分、起動5分、固定検証3分、解除8分、出力2分目標、余裕7分。既存OIDC Workflowと同一concurrency group、先行要求の確認済み解放記録（release.json）を次要求発行前に保存する案。起動／実行結果不明時は再試行せず、瞬間的なdeallocated観測のみで自動復旧としない。追加Azureサービス・Azure変更なし。利用者の設計承認待ち。時間値は未実測。実装・テストコード・要求登録なし。

- AZ-05-02承認: 利用者のOKにより状態遷移、暫定時間制限、release.jsonによる次要求発行管理、明示復旧方針を確定。
- AZ-05-03: [内部インターフェース・データ契約案](../../verification/azure/vm-execution/contract.md) を作成。requestはschema_version＋連番IDのみ、releaseは先行要求ID/コミット/run ID/CLEAR/確認根拠/時刻、resultは相関情報・検証/解放/次要求候補・phase/固定理由・環境値。単一要求コミット、before履歴照合、先行解放記録、リラン拒否を具体化。既存Secrets/Variables・RBAC・concurrency再利用、固定6種Azure CLI、固定probe、30分job、内部関数・終了コードを提案。Run Commandの生ラッパーは未採取につき初回実機で対応形式を検証する。メモリ期待6～8 GiB等と時刻制限は暫定。利用者承認待ち。テスト仕様は次工程、実装・要求ファイル・解放記録・Azure操作なし。

## 公開用スナップショット準備（2026-12-22）
- 利用者指示により、Project Sansaへの掲載準備としてREADME.mdとREADME_en-US.mdを整備する。確定した構想、研究の位置づけ、SansaVRM Studio AIとの関係、Rust/Pythonの開発方針、Azure検証実績と未実装範囲を日英で記載する。
- 今回のmainへのマージは開発途中の公開スナップショットであり、正式リリース、AZ-05-03の設計承認、実機起動承認、ライセンス決定を意味しない。develop→mainのPRによるマージ結果はGitHubの記録を参照する。ProjectSansa本体・Studio AI・Azure構成・実装には変更を加えない。

## 開発再開・AZ-05-04案
- README日英整備後の公開スナップショットは[PR #1](https://github.com/mayusaki3/SansaCortexLab/pull/1)によりmainへマージ済み（fd66c44d06614c88da66abdc18e18958d6ffbe81）。developで継続する。
- 利用者の再開指示により、AZ-05-03契約案をもとに[AZ-05-04テスト仕様・復旧手順案](../../verification/azure/vm-execution/test-spec.md)を作成。基本項目102件（W12、J12、G11、A11、P12、S18、O10、F8、I8）。ローカル単体・静的・結合検証、発行側の手順検証、別途承認後の実機検証を区別。単体ステートメント/分岐100%、起動試行後の解除、UNKNOWN時の次要求停止、ログ欠落時の復旧保留、固定probe出力と秘密非出力を検証する。契約案・テスト仕様案の明示確認待ち。テストコード・実装・request/release作成・Azure操作・main変更なし。

- AZ-05-03/04承認: 利用者の「承認 OK」により内部契約・テスト仕様を確定（2026-12-23 JST）。
- AZ-05-05: [テスト仕様・先行作成結果](../../verification/azure/vm-execution/test-spec.md) に基づきconftest.py、7テストファイル、発行側手順検証表、requirements.txt、.gitignoreを作成。102基本項目のうち84コード対象IDを352 pytestインスタンスに展開、10手順項目（S18/O10/F01～08）と8実機項目は未実施。Python構文検査・収集PASS、実装前実行は1 passed/2 failed/349 errors（本体未作成、W12のみPASS）。新規カバレッジは未測定。既存AZ-04を最新developと内容照合し回帰133件PASS、ステートメント166/166、分岐60/60（100%）。初回回帰はactionlint PATH不足で1件FAIL、PATH設定後再実行全PASS。pip check、既存actionlint PASS。新規実装・VM起動・要求登録・解放記録・main変更なし。

- AZ-05-06: 利用者の進行承認によりverify.py、固定probe.sh、専用Workflowを実装。先行352件全PASS、追加C01～C16の19インスタンスを含め371件全PASS。verify.py 446/446ステートメント・178/178分岐、実probe Python本文28/28・12/12（両方100%）。追加C13～C16は修正前6FAIL→修正後PASS。actionlint 1.7.7、bash -n、pip check、AZ-04回帰133件（166/166、60/60）全PASS。既存実装・Workflowは変更なし。4 Actionの公式固定commitのaction.ymlでnode20指定を再確認、移行警告は未解消。Azure実応答・時間・runner互換性は未検証。request/release/result未登録、VM操作・認証・課金リソース追加なし。main・Studio AI変更なし。[ローカル試験結果](../../verification/azure/vm-execution/test-spec.md#8-az-05-06-実装ローカル検証結果2026-12-23)。
- AZ-05-06手順試験: 2026-12-23 JST、実施者ChatGPT、[発行側手順検証表](../../verification/azure/vm-execution/tests/operator-checklist.md)、契約・復旧設計、模擬result fixtureとテスト結果を照合。以下は架空の条件に対する机上判定であり、実run/利用者復旧確認ではない。
  - S18: 中断、cancelled、通信遮断、結果欠落、run未終了の各例は相関・終結証拠不足→次要求禁止、復旧待ち。PASS。
  - O10: 結果なし、異なるID/SHA/run/attempt、32KiB超過、不正型、PASS＋UNKNOWN矛盾、未知キーの各例は契約不一致→拒否。PASS。
  - F01: queued/running、他者操作、同一要求リランの各例→発行しない。PASS。
  - F02: 終了済み初回run・正しい相関・全PASS/CLEAR・Artifact/post cleanup成功→RESULT候補、次回承認待ち。PASS。
  - F03: 環境値不一致FAILだが既知終結・CONFIRMED/CLEAR・登録/後処理成功→原因照合後RESULT候補。PASS。
  - F04: 強制終了、cancelled、結果欠落・期限切れ・矛盾、post cleanup未確認→RESULT禁止。PASS。
  - F05: 操作終結不明かつ一度だけdeallocated、Activity Logなし→復旧保留。PASS。
  - F06: 初期runningまたは他者利用→自動解除しない。PASS。
  - F07: 全関連操作終結、別承認の手動解除（必要時）、最終deallocated、利用者確認が揃う場合のみWorklog＋RECOVERY候補。不足時禁止。PASS。
  - F08: release別commit、現HEAD照合、正しい連番、要求のみ変更、別途承認が揃う場合のみ発行可能。模擬判定のみ、発行なし。PASS。

- AZ-05-07: 利用者のOKによりAZ-05-001を単独要求コミット(d562b697dfaf3173ba0ecf4a682f5d705c7d23b3)で発行。[実run](https://github.com/mayusaki3/SansaCortexLab/actions/runs/51097230807) completed/success、全step成功、Artifact 17561359982 ZIP 613バイト、SHA-256照合・厳密JSON解析・相関照合PASS。開始/終了 2026-12-22T15:33:54Z/2026-12-22T15:36:19Z、145秒。初期/最終deallocated、start/probe/deallocate全COMPLETED、全phase PASS、verification/execution_status PASS、release CONFIRMED、next_request CLEAR。ubuntu24.04/x86_64/2 CPU、memory_bytes=8317911040、root_free_bytes=63461560320、euid=0。OIDC post cleanup成功、既知3設定識別子の生値はログに出現せず。公開runページSuccess・Artifact・警告を確認、カスタムSummary本文は未直接確認（ログインなし）、個別phase実測時間なし。Node20指定ActionのNode24強制実行・Azure CLI version解析警告あり。I01～I08の判定は[実機結果](../../verification/azure/vm-execution/test-spec.md#9-az-05-07-初回実機検証結果2026-12-23)。RESULT/CLEARの解放記録を要求とは別commitで保存（確認時刻UTC 2026-12-22T15:39:19Z）。新規要求、追加Azure資源・権限・構成変更、main/Studio AI変更なし。正常経路の実証のみ、強制終了時の解除保証なし。

## 最小AI実行環境の初期検証範囲（C案確定）

- RT-01: 利用者の進行指示を受け、初期検証の範囲を検討。既存のBP/CM/AG/ML/MS/MC/MMの確定方針を変更しない。
- A案: 単一LLMの推論のみを検証する。推論バックエンドの導入確認には有効だが、専門家AI間通信とモデルの独立性は未検証。
- B案: Aに加え、同一LLMを共有する2つ以上の独立した専門家AIの識別・役割・コンテキストの分離と要求応答を検証する。専門家連携は検証できるが異なるモデル間連携は未検証。
- C案（利用者のC回答により採用）: Bに加え、同じ通信・実行インターフェースで異なるLLMを割り当てた専門家AI間の連携を検証する。A→B→Cの段階ごとに合格を確認する。2つのモデルを同時常駐させることや物理分散は必須としない。CPU VMでの逐次ロード・切替・推論を許容する。
- 要件候補: ①推論の共通入口とバックエンド交換可能性、②専門家ID・モデル識別・推論コンテキストの分離、③専門家間の要求応答・相関、④プログラムによる通信許可・有限待機・キャンセル・呼出し上限・循環制御、⑤生成担当から評価担当への結果送付と評価応答の利用（役割は検証用で恒久的な専門家分類は未確定）、⑥モデル情報・実行結果・エラー・所要時間・資源利用の記録。初期の役割・主モデルは固定設定による検証でよく、AIによる動的選択・統括計画・補助モデル・永続記憶・外部知識検索の本格実装は後工程。将来機能を禁止するものではない。
- 検証先: 既存のCPU VM（2 vCPU、実測7.75 GiB RAM）を想定する。モデル・推論エンジン・量子化等の選定は未実施。GPU VM増設、モデル取得、実機起動、既存Workflowの変更、プログラム実装、main/Studio AI変更は行わない。
- RT-01承認: C案を初期検証範囲として確定。機能分担等の残りの要件を確定後、設計、番号付きテスト仕様・テストコード、実装の順で進める。Azureでの導入・実行には別途承認を得る。既存AZ-05の固定probe・実行経路を任意コマンド実行に拡張しない。

## 専門家AIの生成系・評価系の機能分担（C案確定）

- RT-02: 利用者の生成系・評価系という視点を、専門分野（歴史、服飾等）、活動主体（専門家AI ID）、推論モデル（LLM）と独立した処理上の役割として整理する案。
- A案: 生成専門家と評価専門家を別の活動主体に固定する。役割と責任が明確だが、同一専門家の調査・自己評価や役割切替に制約が生じる。
- B案: 各専門家の内部で生成処理と評価処理を分離する。同一主体による自己評価は可能だが、別の専門家に評価を依頼する構成を別途考慮する必要がある。
- C案（利用者のC回答により採用）: 生成・評価を処理上の役割として定義し、同一または異なる専門家AIへ割り当てられるようにする。生成物・評価対象・評価結果を区別する。生成/評価の役割を特定のLLMや専門家の恒久的分類に固定しない。評価者は同一モデルの共有も専用モデルも可能。自己評価と第三者評価を区別できる構成とする。
- 初期検証では異なる専門家IDを持つ生成担当と評価担当を固定設定し、生成物を共通通信基盤経由で評価担当へ送り、評価結果を生成担当または呼出元へ返す。第2段階は同一モデル・別コンテキスト、第3段階は異なるモデルを利用する。初期は役割切替、自律的評価者選定、評価尺度、再生成ループ、複数評価者の合議を必須にしない。最終判断や応答特性の具体的規定は未確定。
- RT-02承認: C案を採用。利用者の確認事項として、ある時代背景の描写を扱う活動で専門家Aを生成専任（生成100%・評価0%）、専門家Bを評価専任（生成0%・評価100%）に割り当て可能と明記。生成のみ、評価のみ、両方の役割を許容する。割合は役割の分担を表し、正確なトークン数や計算時間の比率の制御を要求するものではない。評価専任でも指摘・根拠等の評価結果を返すことは評価処理に含む。役割の割当単位・権限制御等の詳細は設計時に具体化する。
- モデル選定・実装・Azure操作は行わない。次工程で最小実行環境の要件をまとめる。

## RT-03 最小AI実行環境・要件定義（案・承認待ち）

- 利用者の進行指示により、RT-01/RT-02のC案と既存の確定原則をもとに[最小AI実行環境・要件定義案](../../docs/runtime/requirements.md)を作成した。RT-R01～RT-R12、RT-S1単一LLM→RT-S2同一LLM共有→RT-S3異なるLLM連携の3段階を規定する案。
- 初期は生成専任・評価専任の固定割り当て、各専門家のコンテキスト分離、共通推論・通信入口、実行制御・異常終了・資源管理、結果相関と回収を検証する。逐次推論を許容し、品質/性能の固定値や動的役割切替・恒久記憶・外部知識検索・モデル編集・GPU/分散は初期必須としない。
- 要件案・実装範囲の利用者承認待ち。モデル・推論エンジン、具体的なインターフェース、テスト仕様は未確定。設計と番号付きテスト仕様・テストコードを実装より先行する。プログラム・Azure実行・既存AZ-05のWorkflow/要求/解放記録・main・Studio AIの変更なし。次段階の実機操作は別途承認を要する。

## 未確定事項
- 生成系・評価系の構成はRT-02 C案確定。割当単位・権限制御・評価方法等の詳細は未確定。
- 初期実装範囲、モデル選定、外部知識方式、専門家構成、評価指標、ライセンス。
- 直接編集による思考能力と知識の分離の実現性は未検証。
- 倫理判断の具体的な適用範囲と評価基準は未確定。

## 最新正本
- README.md / README_en-US.md（公開向け概要）
- 本Worklog（作業状態）
- HLDocS: https://github.com/mayusaki3/HLDocS/tree/main/docs/ja-JP/仕様

## 最新検証結果
モデルの技術検証は未実施。Azure検証環境の進捗は上記参照。

## 次工程
AZ-05-07実機ライフサイクルと結果回収PASS、RESULTで解放確認済み。カスタムSummary本文の直接確認は未実施。今後の実機要求は別途承認を得る。
RT-01、RT-02ともC案承認済み。RT-03の最小AI実行環境・要件案の利用者承認待ち。承認後に最小構成の設計へ進む。記憶の保持期間、共有範囲、更新権限の検討は保留中。その後、初期実装範囲と開発優先順位を検討する。必要な設計文書を整備する。

## 次成果物
RT-03要件承認記録および最小AI実行環境の設計案。
