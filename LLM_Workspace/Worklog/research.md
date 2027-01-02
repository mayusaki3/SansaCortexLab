# SansaCortexLab — Worklog

更新日: 2027-01-02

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

## RT-03 最小AI実行環境・要件定義（承認済み）

- 利用者の進行指示により、RT-01/RT-02のC案と既存の確定原則をもとに[最小AI実行環境・要件定義案](../../docs/runtime/requirements.md)を作成した。RT-R01～RT-R12、RT-S1単一LLM→RT-S2同一LLM共有→RT-S3異なるLLM連携の3段階を規定する案。
- 初期は生成専任・評価専任の固定割り当て、各専門家のコンテキスト分離、共通推論・通信入口、実行制御・異常終了・資源管理、結果相関と回収を検証する。逐次推論を許容し、品質/性能の固定値や動的役割切替・恒久記憶・外部知識検索・モデル編集・GPU/分散は初期必須としない。
- 要件案・実装範囲の利用者承認待ち。モデル・推論エンジン、具体的なインターフェース、テスト仕様は未確定。設計と番号付きテスト仕様・テストコードを実装より先行する。プログラム・Azure実行・既存AZ-05のWorkflow/要求/解放記録・main・Studio AIの変更なし。次段階の実機操作は別途承認を要する。

- RT-03承認: 利用者の「進めて」により要件案を確定（2026-12-25 JST）。要件定義書の承認状態を更新。RT-R01～RT-R12の内容、段階・対象範囲を変更しない。

## RT-04 最小AI実行環境・基本設計（承認済み）

- [基本設計案](../../docs/runtime/basic-design.md) を作成。Rustの統括プログラム、専門家レジストリ／活動状態、共通通信基盤、共通推論環境・モデル管理、バックエンドアダプタ、結果回収、検証ドライバの責任を分離する。初期は単一ホスト・1活動ずつ・1推論ずつ、物理サービス分割を必須としない。
- Aの生成、Bの評価要求／応答を固定シナリオで共通通信基盤経由で実証する。評価待ちのAは推論資源枠を占有しない。RT-S2/S3で専門家処理・通信方式を変えず、割当モデルを変更する。専門家別・活動別コンテキスト、成果物／評価結果の対応、実使用モデル、状態・権限・呼出し予算を識別する設計案。
- タイムアウト時は停止確認と待機終了を区別し、終了未確認の実行枠は再利用しない案。循環制御対象は新規呼出しであり、対応応答は除く。具体的な状態遷移・データ契約・上限数値・モデル／推論エンジン選定は後続工程で確定する。
- 基本設計の承認待ち。テスト仕様・テストコード・プログラム作成・モデル導入・Azure操作なし。既存AZ-05の固定probe・Workflow・要求／解放記録、main、Studio AIは変更しない。

- RT-04承認: 利用者の「進めて」により基本設計を確定（2026-12-25 JST）。設計書の承認状態のみ変更。

## RT-05 最小AI実行環境・内部インターフェースと状態制御（承認済み）

- [内部契約案](../../docs/runtime/internal-contract.md) を作成。専門家・モデル・活動・要求・成果物・推論操作の識別、役割とRouteの許可、実行中設定の固定、共通要求応答・推論・結果の論理型を定義する案。Rust内部APIとし、外部通信・転送仕様は未確定。
- R1=呼出元→Aの生成、R2=A→Bの評価（parent=R1、生成物Gを参照）。AはWAITING_CHILDに移行して推論枠を返し、Bの相関済み応答で終了する。生成物・評価結果を別に保持し、評価失敗時も生成物は部分結果として回収できる。S2/S3で共通処理を使用し、S3の異なる実モデルを照合する。
- 活動・要求・推論枠・解放状態を区別する。期限超過／キャンセル時は後続を停止し、有限時間で停止・解放を確認する。終了未確認ならUNKNOWN、枠QUARANTINEDで自動再利用しない。実行終結・資源解放の実証方法はエンジン選定後に詳細化する。
- 上限の初期案：活動／推論／常駐モデル各1、S1要求数・深さ1/1、S2/S3は2/2。制作条件・専門家指示各4KiB、生成／評価結果各8KiB、構成テキスト32KiB。期限の設定可能範囲を提案したが、モデルと実測に依存する具体的な時間・トークン・メモリ制限は未確定。数値は品質や速度の保証ではない。
- 内部契約案の承認待ち。次工程は初期推論エンジン／モデルの候補と選定（能力・実物照合・資源・終了確認・利用条件）。番号付きテスト仕様、テストコード、実装は後続。VM操作、モデル取得、Workflow／AZ-05要求・解放記録、main、Studio AIの変更なし。

- RT-05承認: 利用者の「進めて」により内部契約を確定（2026-12-26 JST）。契約書の承認状態のみ変更。モデル依存の具体値はRT-06以降。

## RT-06 推論エンジン・初期モデル選定（B案承認済み）

- [選定案](../../docs/runtime/backend-selection.md) を作成。Ollama連携（A）、llama.cpp単一モデル用サーバをRustが監督（B、推奨）、ライブラリ／FFI（C）を比較。RT-05の終了・モデル解放確認、文脈分離、実使用モデル照合を優先し、B案を提案。llama.cpp v1.2.0（7b923e60af99239b876f33c192b736623ab573cf、MIT）の公式リリース・固定版サーバ仕様を確認。使用ビルド・依存ライブラリは未選定／未取得。
- M1=Qwen2.5-1.5B-Instruct GGUF Q4_K_M（公式掲載1.12 GB）、M2=Qwen2.5-0.5B-Instruct GGUF Q4_K_M（491 MB）、両方Apache-2.0。公式ファイルページのSHA-256を選定案へ記録。S1=A/M1、S2=A/M1・B/M1、S3=A/M1・B/M2。実物は未取得・未照合であり、重みや品質の実測なし。0.5Bは評価連携経路用、史実の知的品質を保証しない。
- 初期は推論要求ごとに単一モデル用プロセスを起動・終結させ、同じモデルでも文脈を持ち越さない。UNIXドメインソケット・専用cgroup v2による停止／終了証拠を候補にする。CPUのみ・1スロット、2,048コンテキスト／384出力トークン、活動900秒／操作300秒／解放60秒、推論用4 GiB予算は未実測の設定案。実機適合性・監督・取得方式と詳細契約は後続で確定。数値は性能保証ではない。
- 選定案・暫定設定の承認待ち。公式情報源は選定書に記載。テスト仕様・テストコード・実装・モデル／依存物取得・Azure操作なし。既存AZ-05のWorkflow・要求／解放記録、main、Studio AI変更なし。

- RT-06承認: 利用者の「B」によりllama.cpp＋Rust方式と初期モデルM1/M2の選定案を承認（2026-12-26 JST）。初期設定値は未実測の暫定値のまま。

## RT-07 バックエンド詳細設計（承認済み）

- [詳細設計案](../../docs/runtime/backend-design.md) を作成。llama.cpp固定コミットのソースからUbuntu 24.04 x86_64 CPU向けllama-serverをビルドする方式を提案。公式固定CMake定義・サーバ仕様を確認した。リリースの実アセット・バイナリハッシュは未確認、ソース／モデル／依存物取得・ビルド・実機操作は未実施。
- Rust標準＋serde/serde_json、sha2、reqwest blocking（UNIXソケット）を依存候補にし、実際の版・feature・Rustツールチェーン・Cargo.lock・依存ライセンスを後続準備で固定する。モデル／実行物ハッシュ、CPU適合・依存照合、書込み不可の管理領域を規定する案。
- 初期は非特権のユーザーsystemd一時サービス、専用cgroup v2で推論単位のプロセス起動・停止・終結確認を行う案。固定service起動、独立した監督、起動停止ジョブ終結と専用管理範囲のpopulated=0等の確認を要求。ユーザーマネージャ・memoryコントローラ委譲等の実機利用可否は未確認。不可なら停止し、別途設計承認。終了不明なら枠を隔離。
- LOADのhealth/props照合、INFERのapply-template/tokenize/completionによるトークン列検査、出力状態・サイズ・異常の検証、UNLOADの確定を設計。1推論ごとに同一モデルでもプロセスを新規化。HTTP本文256 KiB上限を追加候補。初期条件はRT-06暫定値を引継ぐ。
- 架空の港町を題材とする共有条件・生成A・評価Bの固定フィクスチャ案を記載。モデル品質と通信・実行の合否を分離する。公式の固定版ソース、reqwest等API、systemd v255/cgroup仕様への参照を設計書に記載。
- RT-07承認待ち。次にビルド・依存関係の準備と番号付きテスト仕様、その後テストコード・実装を行う。既存AZ-05 Workflow／要求・解放記録、main、Studio AIは変更しない。

- RT-07承認: 利用者の「OK」により詳細設計案を承認（2026-12-27 JST）。設計書の承認状態のみ変更。初期設定・実機適合性は引き続き未実測。

## RT-08 ビルド準備・番号付きテスト仕様（承認済み）

- [ビルド・依存関係準備案](../../docs/runtime/build-preparation.md)を作成。stable Rust 1.101.0、serde 1.0.230、serde_json 1.0.157、sha2 0.11.3、reqwest 0.13.5（default-features=false、blocking）を準備試行の候補とし、上流公開資料の掲載版・一部MSRVを確認した。固定ツールチェーン/依存実体・lock・features・推移依存・既知脆弱性・ライセンス・成果物互換性は未検証。ローカル作業環境の確認ではDebian 13/x86_64、gcc/g++あり、PATH上にRust/Cargo/CMake/coverageツール等なし。Ubuntu 24.04独立ビルド環境を想定（方式未決定）、VMではビルドしない。
- Rustの通常stableと分岐計測用nightlyを分ける案。cargo-llvm-cov 0.9.1／nightly-2026-12-07は候補、実取得・対応コンポーネント・分岐計測の較正未実施。単体行/region/関数・分岐100%、自作製品モジュール全体を対象にし、計測不能を100%扱いしない。
- [番号付きテスト仕様案](../../docs/runtime/test-spec.md)を作成。P01～P05（準備5）、U01～U27（共通Runtime単体27）、A01～A23（adapter/監督単体23）、I01～I06（結合6）、V01～V04（実機前提4）、S01～S03（実モデル3）の計68親テスト番号を用意。各境界・異常は独立の接尾番号を付与する。RT-R01～R12への追跡、S1～S3と品質観察の分離、終了不明・隔離・再開始拒否を記載。外部検証経路の具体的な契約・試験番号は後続。
- RT-08案承認待ち。準備試験・依存取得・ビルド・テストコード／製品コード作成・カバレッジ計測は未実施。承認後、独立環境で依存・計測の準備試験を確認し、テストコード→製品実装の順とする。VM起動・モデル導入・実行要求発行なし、既存AZ-05 Workflow／要求・解放記録、Azure権限、main、Studio AI変更なし。

- RT-08承認: 利用者の「進めて」によりビルド準備計画と番号付きテスト仕様を承認（2026-12-27 JST）。68親番号は変更なし。候補版は準備試行の入力であり実物適合は未検証。
- RT-P01実施方針: 公開リポジトリの標準GitHub-hosted runner（ubuntu-24.04/x64）を独立ビルド環境に選択。ローカル再確認はDebian 13.7/x86_64、gcc/g++ 14.2.0、glibc 2.41、Rust/Cargo/CMake等未導入。専用workflowはdevelopのverification/runtime/build-preparation/p01-request.jsonのpushのみをトリガーとし、権限なし（permissions: {}）、Azure OIDC/Secrets/Variables参照なし、checkout不要、固定コマンド、最大12分。前提条件・固定stable/nightly＋LLVM tools・公式ソース接続を確認する。製品ビルド・依存グラフ解決・モデル取得は今回対象外。workflow定義はactionlintおよび5ステップのbash -nにPASS。実行結果は別途記録する。
- 根拠: [GitHub-hosted runner公式](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)、[Workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)、[rustup toolchain](https://rust-lang.github.io/rustup/concepts/toolchains.html)。

- RT-P01-001: [run 52056869865](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52056869865)、request commit 9a5e4dee275658dfd3338c945bc5ca189da94a92。OS/CPU確認PASS、P01-02 FAIL。CMake/Ninja実行可能だがdpkg未登録を一律FAILとしていた検査不備。残り3ステップSKIPPED。実行ファイルの解決済みパスとSHA-256を確認する検査へ修正（492e90dd51e9719bd0fe42af922dae77e45f8086）。actionlint 1.7.7、bash -n全5 PASS。
- RT-P01-002: [run 52056937720](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52056937720)、job 160960845781、attempt=1、request commit aa4f57454801de33ddafb06c774461323070f9b0、completed/success、全5ステップPASS、commit/run/attemptとログ判定照合PASS。[実測manifest・結果](../../verification/runtime/build-preparation/p01-result.md)。Ubuntu 24.04.5/image 20261129.29.1、x86_64/AMD EPYC vCPU4、gcc/g++13.3.0、CMake3.31.6、Ninja1.13.2、glibc2.39、stable Rust1.101.0／nightly-2026-12-07（1.102.0-nightly）/LLVM23.1.7、crates.io疎通・llama.cpp v1.2.0固定commit一致を確認。
- RT-P01 PASS。GitHub-hosted runnerは一時環境なので後続ジョブでimage・ツール等再照合必須、VMのCPU命令互換は未確認。crate依存解決・Cargo.lock・依存ライセンス/監査・独立crateビルド・cargo-llvm-cov較正・llama.cppビルドは未実施（P02～P05）。製品コード・Runtimeテストコード・モデル取得・Azure VM操作なし。既存AZ-04/05、main、Studio AI変更なし。

- RT-P02実施: 利用者OKで[番号付き実施手順](../../verification/runtime/build-preparation/p02-procedure.md)と独立runner専用workflow、確認用空crate、取得・index/lock/OSV証跡確認コードを登録。初回[run 52075096006](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52075096006)、commit 67fdd1216cead64533ba1026f07895c4544768c7、run successだがG++ checksumを62桁に転記したため検査行が警告で除外されたことをログレビューで検出。RT-P02-01・全体FAILと判定し、初回の候補lockと証跡を保持。
- RT-P02-002: 公式P01実測hashを正確に転記してsha256sum --strict -c、初回と同じlockを再解決せず再取得する修正（fcdf7eff26ede04a44f63f90a273c454c7c51da0）。[run 52075436347](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52075436347)、request commit 05c9dd87a1f457b21919e2bc654a7922bf841cc7、job 161019631056、attempt=1 completed/success、9実行ファイルhashすべてOK、stable1.101.0 commit一致。Artifact 17961763941、117244 byte、ZIP SHA-256 6faf150c859d6ce14e8ba2897088a3c98cdcf7a6af1c71290337c711da15ecf2、内側10hash・ID/lock/manifest/OSV相関PASS。初回・再検証のlock、manifest、summary、graph treeがバイト一致。[詳細結果と証跡](../../verification/runtime/build-preparation/p02-result.md)。
- RT-P02 PASS: 直接4版候補通り、全96 registry package、Linux83、全96 index/lock/archive SHA-256一致、yank 0、OSV非withdrawn該当0（陽性control RUSTSEC-2022-0051確認）、全96ライセンス宣言・同梱文書候補とSHA-256記録。実際の配布条件・通知集約は後続、ライセンス決定なし。固定Cargo.lock SHA-256 ec9c8baa8073f70343dbe1c16e97293f71a595c656cfbcab4b5d7f4fa18e556c。reqwest blockingのみ。Linux宣言MSRV最高1.88、未宣言9件はP03で確認。既知脆弱性なしは調査時点。固定checkout/upload-artifactのNode20指定→Node24強制警告・非推奨警告あり。
- P03 locked/frozen・API実ビルド、P04計測、P05 llama.cpp実ビルド、モデル取得・製品コード・Runtimeテストコード、Azure操作なし。既存AZ-04/05、main、Studio AI変更なし。

- RT-P03実施承認（利用者OK）、[番号付き手順](../../verification/runtime/build-preparation/p03-procedure.md)を先行記録し、17件の確認用APIテスト、専用workflowを追加。actionlint 1.7.7、bash -n全6 PASS。固定request pushのみ、contents read、Azure OIDCなし。
- RT-P03-001 [run 52079857524](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52079857524)、request commit dc7fde8bb75ab04eab5845c269ac56ce54bca404、job 161033788546、attempt 1 completed/success。P01の9実行物hash・image・Rust一致、P02 manifest/lock/feature tree一致。別空targetでlocked/frozen各17 PASS（0失敗・0ignored、各2.33sテスト）、各84 packageの名称・版集合がP02 Linux metadataに一致。MSRV未宣言9件も固定stableで実コンパイル。入力hash不変。
- RT-P03 PASS: JSON厳格解析、SHA-256、reqwest blocking実UNIX socket・HTTP1.1・代表異常/期限/上限読取りを確認。[結果・証拠](../../verification/runtime/build-preparation/p03-result.md)。Artifact 17964530056、8244 byte、ZIP SHA-256 230315efba4d21ad93649eaf6cf78300bd40b63d56f5b5119e9fba277e5507f4、内側7 hash・ID一致、全8テキストGit登録。固定actions Node20→24と非推奨警告あり、Rust compiler warningなし。製品試験・カバレッジ・P04/P05・実機適合・モデル取得・Azure操作なし、既存AZ-04/05、main、Studio AI変更なし。

- RT-P04実施承認（利用者OK、2026-12-28 JST）。[番号付き手順](../../verification/runtime/build-preparation/p04-procedure.md)先行登録、独立依存なしfixture・2番号付きテスト・測定gate・専用workflow。actionlint 1.7.7、bash -n全6、Python構文PASS。Azure認証なし。
- RT-P04-001 [run 52216548558](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52216548558)、request commit 966cc5ab35929c9354298e4754d20d466a1e5212、job 161472382629、attempt 1。P04-01～05 PASS、片側gate exit 1・両側exit 0。実HTML生成先が partial-html/html/index.html であるのに検査期待が1階層浅く、P04-07 FAIL、P04-06未実行、全体FAIL。Artifact 18019051052、20653 byte、ZIP SHA-256 6ebfb008161b8c88bc120bea2188ba0a55102bbbfa945be6f859bb5baf5027d9、内部27hash照合PASS。
- RT-P04-002 [run 52216740138](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52216740138)、request commit c9a6f66465054196bc1245e7f81746f8a396bfb5、job 161472994200、attempt 1、completed/success。HTML確認位置修正、取得済み上流asset/hash固定、同じfixture・版・基準で再検証。P01環境9hash、stable1.101.0、nightly-2026-12-07/LLVM23.1.7一致。cargo-llvm-cov 0.9.1 archive SHA-256 b3f68e625481fed9b16444174f3fa5ebcdbde4a1878803a35eabe2dcefcdc41a、binary SHA-256 d8334c0e109a983ea8ecc25b6146cfebbd295a9a71b4f8027e20a68fa2f1dcd4、公式immutable release digest一致。
- RT-P04 PASS: 片側・両側のstable/nightly各同一テスト名（1/2件成功）、片側行4/5・region4/5・関数1/1・分岐1/2（exit 1）、両側5/5・5/5・1/1・2/2（exit 0）。JSON schema3.1.0、方向[1,0]/[1,1]、欠落等4 controlのexit 2。Artifact 18018556564、24516 byte、ZIP SHA-256 2ca799d7d287308fd312a40d88ca12e605a742277c201d3702c2622b7ea8e704、内部32hash/P04-001とのtool/fixture/JSON/テキスト同一性確認。全33報告・証跡と初回hash/ID保存。[結果](../../verification/runtime/build-preparation/p04-result.md)。--branch unstable・固定actions Node20→24警告あり。製品カバレッジ・P05・製品コード・Runtime本テスト・モデル取得・Azure操作なし、既存AZ-04/05、main、Studio AI変更なし。

- RT-P05実施承認（利用者OK、2026-12-28 JST）。[番号付き手順](../../verification/runtime/build-preparation/p05-procedure.md)・固定設定・専用workflowを登録。Python構文、actionlint、bash -n PASS。Azure認証・VM操作・モデル取得なし。
- RT-P05-001 [run 52276014970](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276014970)、request commit 7a72d6d6d875e274d45b3d435eb0b61286bcbcd2、job 161664370489、P05-01/02 PASS、P05-03前提のroute検査FAIL、P05-04～07未実施。証跡18041837383、182110 byte、ZIP SHA-256 b7d1174211ef40617927a32a1c3bb31a040ad3bfef2b5c63c8c32675e1afa9ab、内部11hash一致。固定commit/tree・5233追跡エントリを照合済み。binaryなし。
- RT-P05-002 [run 52276181071](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276181071)、request commit c1334b3c31c95e88847f63d92b77b6d675862a07、job 161664939957。IPv4/IPv6全経路の検査とUI生成時点を修正し、同じ合格条件・固定設定で再検証し、completed/success、全7番号PASS。[P05結果](../../verification/runtime/build-preparation/p05-result.md)。

- RT-P05 PASS: fixed image・9hash、commit/tree・全204 compile unit（CPU16）／Ninja対象plan照合。UID1001、lo DOWNのみ、IPv4/IPv6全経路空、Ninja190/190、UI assets0、source不変。ELF64 x86-64、NEEDED5、上位ISA兆候0、version1.2.0 build1 7b923e6、必要CLI/offloadなし。binary 19899440 byte SHA-256 3790a8bceaab70023fb5b8ba26cb2a8780135a176646d3d0825eba1992b63430。証跡18043111041（228486 byte、ZIP 5b0861a91a4bc6b841d5f148b81356602def4560ec4741db2a904af27be991b6）・binary 18041539950（7854826 byte、ZIP 4a5da958455eec8d2c7615143df516d39c2ae6dc201b0d5170884cee4c536265）、両ZIP・内部40hash・binary実体一致。主要21証跡Git保全。実体artifact30日。UI assets無し・Node20→24警告。Azure実機適合・モデル取得/推論・製品コード・製品カバレッジ未実施、main、Studio AI、既存AZ-04/05変更なし。

- RT-T01実施承認（利用者OK）。[テストコード先行作成](../../docs/runtime/test-implementation.md)・RT-U01～U08の142独立サブケース、5 fixture control、test-only境界・未実装binding・gate、専用workflowを追加（コードcommit e020de111680900ef67585f222f0b8353128c36e）。U/A/I全コード完成・実装前確認に向け段階分割。製品コード・実モデル・Azure操作なし。
- RT-T01-001 [run 52321301632](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52321301632)、request commit 868ca0eebcebe1af9bf9dbdfba2b8fa505b3c0c5、job 161816468739、attempt 1、completed/success。2026-12-28T15:02:18Z～15:02:21Z（JST 12-29 00:02）。P01環境9hash・Rust1.101.0固定、--frozen依存0。収集142＋5、fixture 5/5 PASS、gate control 7/7 PASS。142/142は明示RT_BINDING_UNAVAILABLE停止でBLOCKED、製品アサーション/合格0、coverage未測定。Artifact 18061272157、14153 byte、ZIP SHA-256 acb020cc3f7db1d0ff58aa1c29cad3303238bdc6217c9591f505db3f06caea2c、内部13hash、実行入力9hash一致。未接続型・フィールド等のRust警告6、固定actions Node20→24・punycode警告。結果・証跡をGit登録、[詳細](../../verification/runtime/test-first-evidence/t01-result.md)。main、Studio AI、既存AZ-04/05変更なし。

- RT-T02実施承認（利用者OK）、U09～U27の218独立ケース・6 fixture control・共通刺激型再利用の独立test-only crate・専用Workflow追加（コードcommit 12269b8126571b2473a8e0a4cd229e915a11f456）。P01固定環境、製品コードなし。
- RT-T02-001 [run 52332595129](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52332595129)、request commit 1d57c014d2859e2cc849898ec7c1c14e48c392d1、job 161855224946、attempt 1、completed/success。2026-12-28T16:04:31Z～16:04:47Z（JST 12-29 01:04）。収集218＋6、fixture6/6、gate7/7 PASS。218/218 BLOCKED（製品合格・アサーション0、coverage未測定）。Artifact 18066265983、21501 byte、ZIP SHA-256 4e8da76973eb4cd0e5760aefd2e892c73bee245987d4f6d325e1b233abfcea0a、内部13hash、入力11hash一致。Rust警告12、実結線時再評価。全14証跡テキストGit保全、[詳細](../../verification/runtime/test-first-evidence/t02-result.md)。main、Studio AI、既存AZ-04/05、実モデル変更なし。

- RT-T03利用者承認。A01～A23の359独立ケース、6 fixture control、依存なし独立test-only crate・専用Workflow追加（コードcommit 5fbe391d7e4aae19ef28976accc2f7e58465f169）。RT-07/08と固定版llama.cpp文書に基づく模擬OS/HTTP/仮想時計・レシピ。製品コード・実モデル・Azure操作なし。
- RT-T03-001 [run 52399591234](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52399591234)、request commit 9caef1b03e9c5ff44193527362ef2834a0ad5897、job 162084352248、attempt 1、completed/success。2026-12-28T22:30:46Z～22:31:07Z（JST 12-29 07:30～31）。359件全BLOCKED、fixture6/6・gate7/7 PASS、コンパイル警告16。Artifact 18092929029、26418 byte、ZIP 6d9e94299b8208c8b403f8a53b2e6104a2a53d085ede467a1a438c5430cfdca7、内部13hash、入力10hash一致。
- RT-T03-002 レビューにより同型異値重複刺激13件を強化しA10-017を追加、警告修正（コードcommit baa4739e66a52c5e7276fc34c62b1049ee226f48）。[run 52399924698](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52399924698)、request commit 5405f2bf1a6fa7ffaba3c8659f77216a35bba88d、job 162085473582、attempt 1、completed/success。2026-12-28T22:32:48Z～22:33:04Z（JST 12-29 07:32～33）。360件全収集・全BLOCKED（製品PASS・assertion 0、coverage未測定）、fixture6/6、gate7/7 PASS、コンパイル警告0（test-only語彙dead_code許可）。Artifact 18093907397、23104 byte、ZIP ca7b7245cb104b91f005d6565d36c93a66a3ef56e2f139a71a6f86ddaa63f6ec、内部13hash、入力10hash一致、gateローカル再実行一致。両回28テキスト証跡をGit保全。[詳細](../../verification/runtime/test-first-evidence/t03-result.md)。main、Studio AI、既存AZ-04/05、実モデル変更なし。

- RT-T04利用者承認。RT-I01～I06独立71ケース、既存U/A型・番号索引参照、実UnixListener試験器、固定非特権親子プロセスfixture、I06全source/単体名/固定toolchain/branch/raw report証拠gate、依存なし専用crate/Workflow追加（コードcommit 83ee88833eff69a9457f00ae54d6680ff03fbecf）。実製品・systemd・Azure操作なし。
- RT-T04-001 [run 52405086798](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52405086798)、request commit 510dbcbd132eec7f17d689e2dd9af9da76874a15、job 162102930710、attempt 1、completed/success。2026-12-28T23:06:09Z～23:06:35Z（JST 12-29 08:06）。P01固定環境・Rust1.101.0、依存0、コンパイル警告0（test-only語彙dead_code許可）、全71番号＋6 fixture、fixture6/6、未接続判定gate7/7、coverage対照19/19期待一致。全71 BLOCKED、製品合格／assertion 0、coverage未測定。Artifact 18094982735、9768 byte、ZIP SHA-256 68ef6d3b13d6241743ee3fa4c9cc2d6355ade006e7742a44fa48c14959f5d7c2、内部14hash・入力20hash一致、gateとcoverage対照ローカル再検査一致。全15テキスト証跡Git保全、[詳細](../../verification/runtime/test-first-evidence/t04-result.md)。実製品I01～I06、systemd、AZ-05回帰、V/S未実施。main・Studio AI・既存AZ-04/05・実モデル変更なし。

## RT-T統合レビュー（2026-12-29 JST、実装移行保留）

- 利用者の「OK」により統合レビューを実施。基準develop fa86c38e650ba0d02da5890d9268fd930ceccb08。121ファイルのGit blob照合、現行4回分入力50hash・証跡53hash一致。56親番号・791サブケースの番号、ソース、実行一覧、結果、明示的BLOCKEDを静的照合。単体720、結合71、製品PASS・assertion 0、coverage未測定。既存準備PASSの判定を変更しない。
- [統合レビュー・実結線計画案](../../docs/runtime/test-integration-review.md) を登録。終結時刻・解放の因果、異常時成果物/応答相関、AのUNLOAD失敗時G登録境界、固定起動環境、原因分類、実結線/独立OS観測、coverage証跡の7件を指摘。テスト修正と再レビューを提案し、製品実装移行は保留。
- 統合レビュー結果と読み取り専用照合スクリプト/出力のみ追加。既存仕様の確定事項、テストコード、Workflow、Azure、main、Studio AI、実モデルは変更なし。

## RT-REV-R03 生成成果物登録境界（2026-12-30 JST、B案承認済み）

- 利用者の「B」によりAのINFER正常受理時（期限・取消・内容・相関を確認）にGを登録する。以後のUNLOAD異常時にも正規の同一Gを部分保持する。Aの失敗時には評価Bを開始せず、予定されるBはSKIPPED／NOT_EXECUTED。通常のUNLOAD異常は解放確認済みFAILED／CONFIRMED、未確認UNKNOWN／UNKNOWN・QUARANTINED。結果と解放状態を分離し原原因を保持する。B側失敗時の既存契約を変更しない。
- RT-04/05/07、RT-08、[テストコード先行作成](../../docs/runtime/test-implementation.md)、[統合レビュー](../../docs/runtime/test-integration-review.md) の関連箇所へ反映。U19-010～013のassertion強化とI02の追補が次工程。既存791件の実行・証跡は歴史記録として維持し、追加テストはまだ作成しない。製品実装、Azure、main、Studio AIは未変更。

## RT-T05 テスト補強計画（2026-12-31 JST作成、2027-01-01 JST承認）

- 利用者の「B」により、R01～R07の補強計画作成を進めた。[RT-T05計画案](../../docs/runtime/test-reinforcement-plan.md) を登録。現行番号791件を維持し、A06-014/015とI02-024～026の5件を追加する案（単体722、結合74、合計796予定）。終結証拠・G相関/重複応答・R03 B案・環境固定・原因分類案・独立観測・coverage証跡を整理。準備検証RT-T05-01～05と検出力対照C01～16を計画。
- 利用者の「OK」により詳細計画・原因分類を承認。RT-T05-01の基準142件再確認のみ開始（既存RT-T01ワークフロー、要求RT-T01-002、旧証跡を保全）。実環境の許可集合、OS適合・外側期限の実値、製品inventoryは後続で確定。テストコード、case-index、Workflow、製品、main、Azure、Studio AIは未変更。旧791件の証跡と判定は維持。

## RT-T05-01 基準再検証（2027-01-01 JST、準備PASS）

- 要求commit 7a935e919e8f091e785b00427a1c43ac5cac52ad、RT-T01-002、[run 53140960423](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53140960423)、job 164558373605、attempt 1、success。固定runner image 20261129.29.1／Rust1.101.0、既存ソース等8入力hash不変（変更は要求ファイルのみ）。
- U01～08の142件＋fixture5件を全収集。製品アサーション0、全142 BLOCKED、fixture5/5、gate7/7、製品coverage未測定。旧収集一覧・各ケース判定・集計はバイト一致。既存コンパイラ警告6件は維持。
- Artifact 18401259972、14152 byte、ZIP SHA-256 25ccc03a0b2a71cbb1c87a7f1031365a3b760aadb77947fddcfddf4b6d941074。内部13hash・入力9hash・gate独立再実行一致。全14証跡を旧T01とは別に保全。[詳細](../../verification/runtime/test-first-evidence/t05-01-result.md)。テストコード・Workflow・製品・main・Azure・Studio AIは未変更。RT-T05-02の確認待ち。

## RT-T05-02 U09～27補強（2027-01-02 JST、準備PASS）

- 利用者の「OK」によりRT-T05-02を開始。既存218名、case-index、依存、Workflow、未接続targetを維持。U19-010～013のA UNLOAD異常（本文canaryを個別化）を中心にGの全項目、登録snapshot、A INFER実受理とUNLOAD開始の順序、更新・削除・再登録なし、Bの実配送／受理／実行なしとSKIPPEDを検査。早期A失敗・B失敗・正常Gの共通検査も補強。
- テスト専用共有観測型を加法的に拡張。既存Iの参照と既存Event型の互換性は静的確認、Iのコンパイル・再収集はRT-T05-04。正規観測1・C04の8異常・C06の14異常（H07～29）を独立対照とし、旧H01～06・gate7と製品218名から分離する。詳細は[先行作成 §6](../../docs/runtime/test-implementation.md)。
- RT-T02-002、要求commit 56d8e68720bd263c9b329ffe3e932e39959e9d70、[run 53166806318](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53166806318)、job 164639598010、attempt 1、success。固定runner image 20261129.29.1／Rust1.101.0、入力11hash一致（旧から4入力変更、7不変）。218製品名・個別判定は旧と一致、全BLOCKED・製品PASS/実assertion 0、coverage未測定。fixture6/6、補強対照23/23（正規1、異常22）、gate7/7。コンパイラ警告12件は旧同数。Artifact 18411624272、21907 byte、ZIP SHA-256 b51bb85aff84e66856adfbe14cc6ad06d70b2c7199738cb9d49a5add15a851ca、内部13hash・入力11hash・gate独立再実行一致。全14証跡を旧T02とは別に保全。[詳細](../../verification/runtime/test-first-evidence/t05-02-result.md)。製品コード、main、Azure、Studio AI、A/Iのソースと命名、旧証跡を変更しない。

## RT-T05-03 A01～23補強（2027-01-02 JST、準備PASS）

- 利用者の「OK」によりRT-T05-03を開始。既存360名・付番維持、A06-014/015を追加し362件。R01のA18～21/A23の時刻付き実観測・release/READY/report/次LOAD・後処理完了・相関・原因保持・遅着後再停止を検査。R04の完全許可集合、R05の承認済み原因分類・禁止副作用を検査。実環境設定は未確定。
- 独立対照43件（C01/C02/C03/C07/C08とC16の観測部分、H07～49、正規等7・異常36）。旧H01～06・gate7と製品向け362件から区別。詳細は[先行作成 §8](../../docs/runtime/test-implementation.md)。製品コード、Iのテストコード/coverage gate、Uのテストコード、Workflow、依存、main、Azure、Studio AIを変更しない。
- RT-T03-003、要求commit 6c018cb6fd8761ba339f897ef2d230d4ba120fc4、[run 53168830524](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53168830524)、job 164646004995、attempt 1、completed/success。固定runner image 20261129.29.1／Rust1.101.0、入力10hash、旧から6変更・4不変、旧360名・個別判定維持、A06-014/015追加。全362 BLOCKED、製品PASS/実assertion 0、coverage未測定。fixture6/6、補強対照43/43（正規等7・異常36）、gate7/7、コンパイラ警告0。Artifact 18413925505、24273 byte、ZIP SHA-256 c91f08355b4255a562ec320001d9955dde2796457da49f0ad62a3813c8660cef、内部13hash・入力10hash・gate独立再実行一致。旧実行とは別に全14証跡保全。[詳細](../../verification/runtime/test-first-evidence/t05-03-result.md)。単体722、既存結合71、合計793件。

## 未確定事項
- 生成系・評価系の構成はRT-02 C案確定。初期の割当・権限制御はRT-05承認済み。知的評価方法等は未確定。
- 初期実装範囲はRT-03、基本設計はRT-04、内部契約はRT-05、モデル／推論エンジンはRT-06 B案承認済み。RT-07詳細設計は承認済み。RT-08準備計画・テスト仕様は承認済み。実機適合性と実測設定、実機権限、外部知識方式、専門家構成、評価指標、SansaCortexLabのライセンスは未確定。
- 直接編集による思考能力と知識の分離の実現性は未検証。
- 倫理判断の具体的な適用範囲と評価基準は未確定。

## 最新正本
- README.md / README_en-US.md（公開向け概要）
- 本Worklog（作業状態）
- HLDocS: https://github.com/mayusaki3/HLDocS/tree/main/docs/ja-JP/仕様

## 最新検証結果
RT-P01独立ビルド環境・RT-P02依存取得／照合PASS（各再検証）、RT-P03固定依存API実ビルドPASS（初回）。RT-P04カバレッジ較正PASS（再検証）。RT-P05上流CPU固定ビルドPASS（再検証）。RT-T01準備PASS（U01～U08テストコード142件、全BLOCKED、fixture5/5）。RT-T02準備PASS（U09～U27テストコード218件、全BLOCKED、fixture6/6、gate7/7）。U全27番号計360件。RT-T03準備PASS（A01～A23最終360ケース、全BLOCKED、fixture6/6、gate7/7、警告0）。U/A全50番号計720ケース。RT-T04準備PASS（I01～I06 71ケース全BLOCKED、fixture6/6、未接続判定gate7/7、coverage対照19/19、警告0）。U/A/I全56親番号・791ケース。RT-T05-01の基準142件再検証準備PASS（全BLOCKED、fixture5/5、gate7/7、旧結果一致）。RT-T05-02の218件補強・再検証準備PASS（全BLOCKED、fixture6/6、補強対照23/23、gate7/7、旧製品番号・判定一致）。RT-T05-03の362件補強・再検証準備PASS（全BLOCKED、fixture6/6、補強対照43/43、gate7/7、警告0、旧360名・判定一致）。RT-T05-04の74件補強・再検証準備PASS（全BLOCKED、fixture6/6、補強34/34、gate7/7、旧coverage19/19・追補26/26、警告0）。RT-T05-06-CのA側RR02再検証準備PASS（収集420、全362 BLOCKED、fixture6/6、補強52/52、gate7/7、警告0、旧362個別判定一致）。現行全796件（単体722、結合74）。モデルの技術検証、製品coverageは未実施。Azure検証環境の進捗は上記参照。

## RT-T05-04 I01～06補強（2027-01-02 JST、準備PASS）

- 利用者の「OK」によりRT-T05-04を開始。I既存71件維持、I02-024～026追加。I74、U360/A362と計796（単体722）。R01/R02/R03/R05/R06/R07の独立観測／比較、および独立承認SHA・実run SHAを要求するcoverage gateを追補。[先行作成 §12](../../docs/runtime/test-implementation.md)。
- 固定runner要求RT-T04-002は準備PASS（I74 BLOCKED、H40/40、旧coverage19と追補23の期待結果一致、入力21hash・ZIPと内部14hash一致）。I06完全名比較と全checkout inventory・実tool hash、I03実送信証拠を追加しRT-T04-003で再検証する。初回証跡は別記録として保全。RT-T04-003の要求commit 116098e1b918fedf850c39d7ef504a07b264c7c2、[run 53171492308](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53171492308)、job 164654448284、attempt 1、completed/success、固定runner image 20261129.29.1、警告0。I74 BLOCKED、H40/40（補強34）、gate7/7、旧coverage19/19・補強26/26期待一致。実入力21hash、内部14hash、ZIP SHA-256・再検査一致、旧71名・判定一致。初回/最終の証跡各15ファイルと[結果](../../verification/runtime/test-first-evidence/t05-04-result.md)を保全。実製品・実OS・Azure・モデル実行なし。RT-T05-05承認・再レビュー結果は後述。

## RT-T05-05 統合再レビュー（2027-01-02 JST、構造・証跡PASS／検出力HOLD）

- 利用者の「OK」により基準develop f422f34413ad99ec97a5e4596060398adc373785 の静的統合再レビューのみ実施。[詳細](../../docs/runtime/test-integration-re-review.md)。関連211ファイルblob、旧版を含む10実行の履歴・入力132hash、内部証跡133hash、ゲート出力の独立再検査一致。全56親番号、旧791名保持＋5名追加、796件の一致、最新4回の入力51/内部53hash、既存fixture23、補強100、gate28、coverage対照19+26を確認。製品全796 BLOCKED、実assertion 0、coverage未測定。
- RR01～06の残留検出力（I解放刺激、A停止後操作、I G/B・要求/応答相関、I OS異常とwire上限刺激）を静的反例付きで記録。製品実装移行HOLD。RT-T05-06として限定補強する提案の確認待ち。テストコード、仕様の合格条件、Workflow、製品、main、Azure、Studio AIは変更しない。新規Actions・Rust製品アサーションは実行せず、保存証跡のPython gateだけ独立再検査した。

## RT-T05-06-A 残留補強設計・対照試験仕様案（2027-01-02 JST、詳細確認待ち）

- 利用者の「OK」により残留指摘RR01～06に限定した補強の具体化を開始。develop 6d0dad2a3584b025e39c5bf56dee34e1f810e110 の最新RT-05/07/08、レビュー、A/I/Uテスト観測型・検査・gate・Workflowを参照し、[残留補強設計・対照試験仕様案](../../docs/runtime/test-residual-reinforcement-plan.md)を作成。独立観測（固定刺激と実配達、開始と遅着、登録とreport、実OS固有イベント、HTTP送信と実受信）を相関する方針。製品向け796名・旧証跡・既存要件と合格条件は不変。
- 追加独立対照76名案（A H50～58: 9、I H41～107: 67、正規17・異常59）。旧補強100名を維持するため合計176予定。実装前のA/I準備再検証、統合再レビューを段階化。実OS driver・HTTP読取境界の実結線の観測可能性は別途確認。詳細設計・試験仕様案の確認待ち。テストコード、製品コード、Workflow、case-index、要求ファイル、main、Azure、Studio AIは変更せず、新規Actions・実OS・実モデル実行はなし。製品実装移行HOLDを維持。

## RT-T05-06-B A側RR02テスト補強（2027-01-02 JST、静的照合完了・実行未実施）

- 利用者の「OK」でRT-T05-06-A詳細設計・対照試験仕様を承認、RT-T05-06-Bを開始。基準develop 2e2c05c7df72a2dbd5c9bd05cea5931871748d6f の正本をGit blobで照合。[先行作成 §13](../../docs/runtime/test-implementation.md)参照。Aの全操作開始spy・因果journal・実call一覧を相関し、cleanup中の新規LOAD/HTTPを拒否、停止前の開始と遅着破棄を区別し、正常な解放報告後のA18次LOADのみ許可する観測型・検査を作成。旧H10/11の正常次LOAD対照はDeadline原因なし・実次CreateUnit付きへ修正、旧番号・履歴は維持。
- H50～58の9件（正規2、異常7）を追加。静的に362製品名とテスト本体byte一致、旧H01～49名維持、gate名集合一致（fixture6、旧補強43＋新9=52、総420予定）、Python gate構文・AST一致（名集合以外不変）、target・fixture・case-index・依存・要求・Workflow不変を確認。[静的ログ](../../verification/runtime/test-first-evidence/t05-06-b/static-review.log)。Rust compiler/Cargo未利用かつ実行前確認段階のためコンパイル・Rust対照実行・新規Actions未実施、製品coverage未計測。U/I・製品・main・Azure・Studio AIは変更しない。RT-T05-06-C固定runner起動（候補要求RT-T03-004）確認待ち、製品実装移行HOLD維持。

## RT-T05-06-C A側固定runner再検証（2027-01-02 JST、準備PASS）
- 利用者の「OK」により固定runnerのみ実行。基準a910b0770360ed4dc618a739d71b51e9756a6591、要求RT-T03-004のみのcommit c58747ace664434a993eda824dc9c27e3f85e6b6、[run 53245038451](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53245038451)、job 164888958000、attempt 1、completed/success。固定runner image 20261129.29.1、Rust1.101.0、依存0、警告0。420件収集（製品362、fixture6、補強52）、fixture6/6、旧補強43/43、新H50～58 9/9、gate7/7。旧362個別判定JSON byte一致・全BLOCKED（exit101）、製品PASS/実assertion 0、coverage未測定。
- Artifact 18443029302、24,445 byte、ZIP SHA-256 6e3486273211276290062a5ecf2921c9ea0ed4ad6ad3a632e47337ae62c9af61、内部13hash、入力10hash（6不変・4変更）、Git blobと独立gate再実行・全14ファイル一致。旧証跡とは別に[結果と証跡](../../verification/runtime/test-first-evidence/t05-06-c-result.md)を保全。Workflow・テストコード・U/I・製品・main・Azure・Studio AIは変更しない。RT-T05-06-D（I側RR01/03/04/05/06補強・独立対照67件）確認待ち、製品実装移行HOLD継続。


## RT-T05-06-D I側RR01/03/04/05/06テスト補強（2027-01-02 JST、静的照合完了・実行未実施）

- 利用者の「OK」「進めて」によりRT-T05-06-Dを開始。基準develop `42e2dfa04ce10ef624e33fdebe226a8062dc5719`、正本のGit blob照合。承認済み[残留補強設計](../../docs/runtime/test-residual-reinforcement-plan.md)に沿いI側の固定刺激と実配達、R1/R2・G/B、解放owner/trace、独立原本と候補、report一意キー、OS lifecycle、wire送信／受信相関を補強。[先行作成 §15](../../docs/runtime/test-implementation.md)参照。
- H41～107の67件（正規15、異常52）を追加。既存I74名・テスト本体byte一致、旧H01～40名維持、gate集合一致（fixture6、旧補強34＋新67=101、総181予定）、Python gate構文・AST一致（REINFORCEMENT以外不変）、U/A共有入力・target・case-index・依存・OS fixture・coverage gate・要求・Workflow不変を確認。[静的照合ログ](../../verification/runtime/test-first-evidence/t05-06-d/static-review.log)。Rust compiler/Cargo未利用かつ静的確認工程のためコンパイル・新規Actions・対照実行未実施、製品実assertion／coverage未計測。main、Azure、Studio AI、U/Aテスト、製品コード、旧証跡を変更しない。RT-T05-06-E固定runner再検証（候補要求RT-T04-004）確認待ち。製品実装移行HOLD。

## RT-T05-06-E I側固定runner再検証（2027-01-02 JST、準備PASS）

- 利用者の「OK」により固定runnerのみ実行。基準8e6dbec2368b07a5413179ca22c27eca9c4f1f6a、要求RT-T04-004のみのcommit 6ba691116839c8e54c358f49d27358c8497c7819、[run 53265226415](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53265226415)、job 164953046282、attempt 1、completed/success。固定image 20261129.29.1、Rust1.101.0、依存0、警告0。181件収集（製品74、fixture6、補強101）、fixture6/6、旧補強34/34、新H41～107 67/67、gate7/7、coverage旧19/19＋補強26/26期待一致。旧74個別判定JSON byte一致・全BLOCKED（exit101）、製品PASS/実assertion 0、coverage未測定。
- Artifact 18451669962、12,029 byte、ZIP SHA-256 b9b4c8e5fb5b79e64969bd0632e23ad03ca500f8f7cc81e819b240a077112701。内部14hash、入力21hash（15不変・6変更）、Git blob照合、両gate独立再実行・全15ファイル一致。旧証跡とは別に[結果と証跡](../../verification/runtime/test-first-evidence/t05-06-e-result.md)を保全。テストコード、Workflow、U/A、製品、main、Azure、Studio AIは変更しない。RT-T05-06-F統合再レビュー確認待ち、製品実装移行HOLD継続。


## RT-T05-06-F 統合再レビュー（2027-01-02 JST、構造・証跡PASS／残留検出力HOLD）

- 利用者の「OK」で統合再レビューを実施。develop 8c5c7ccec993c3bc4051069b80ff344fa0c350c7の現行250ファイルをGit blob照合。過去含む12 runの163入力hash・160内部証跡hash、実行時のcommit/tree、Python準備gate出力byte一致を独立監査。全796名（元791＋承認5）、最新4 runのfixture23/23、補強176/176（旧100＋新76）、gate28/28、coverage対照45/45期待一致。C/Eの製品個別判定は旧基準とbyte一致、製品796/796 BLOCKED。実assertion 0、coverage未測定。
- [統合再レビュー](../../docs/runtime/test-residual-reinforcement-review.md)に従前のRR01～06反例の補強確認と、再残留FR01～03を記録。FR01はR2実配送とA完全解放・受理の境界相関不足、FR02は正常停止の異常配達重複が不在扱い、FR03はwire受信journalの別操作をfilterで無視する静的反例。追加Rust対照未実行。構造・証跡PASS、残留検出力HOLD。既存対照PASSの取消しなし。限定再補強設計案の確認待ち。製品実装移行HOLD。新規Actions、テストコード、Workflow、製品、main、Azure、Studio AI、旧証跡変更なし。
- [監査ログ](../../verification/runtime/test-first-evidence/t05-06-f/audit.log)、[スクリプト](../../verification/runtime/test-first-evidence/t05-06-f/review-audit.py)、[現行blob対応](../../verification/runtime/test-first-evidence/t05-06-f/current-blobs.json)、[実行入力対応](../../verification/runtime/test-first-evidence/t05-06-f/run-inputs.json)を保全。



## RT-T05-07-A FR01～03限定再補強設計・対照試験仕様案（2027-01-02 JST、詳細確認待ち）

- 利用者の「OK」でFR01～03の限定再補強設計に着手。基準develop `7be820ed76f4aa2edb3fde1df10cfeaaa8a9428f` の正本・観測型・検査・対照・gate・固定WorkflowをGit treeと照合。[限定再補強設計・対照試験仕様案](../../docs/runtime/test-fr-reinforcement-plan.md)作成。FR01はI専用の実配送時刻・Event/解放trace境界・全Request相関、FR02はmode別に禁止0件と必須1件を分離、FR03は全operationの実受信終端journalを一対一・順序照合し、実status/EOF/timeoutと記録欠落を区別する案。
- H108～140の33名（FR01:12、FR02:8、FR03:13、正規10・異常23）。従来101補強＋33＝134、I収集214予定（74製品、6fixture、134補強）。全796製品名・旧176補強・合格条件維持。RT-T05-07-A詳細承認→B I側テストコード＋gate名集合・静的照合→C 固定runner別途承認・証跡→D 限定再レビューを提案。実観測の実現性、OS運用・実結線、製品coverageは別段階。テストコード、製品、Workflow、要求ファイル、main、Azure、Studio AI、旧証跡は変更せず、新規Actionsなし。詳細承認待ち、製品実装移行HOLD。



## RT-T05-07-B FR01～03限定再補強テストコード（2027-01-02 JST、静的照合完了・実行未実施）

- 利用者の「OK」でRT-T05-07-A詳細設計・対照試験仕様を承認、RT-T05-07-B実施。基準develop `6f2f694ff061fdb42ea6fe93426507bcdc1142f1` の最新正本・Git blobを照合。FR01のI専用実配送全Request/時刻/Event・解放traceカーソル相関、FR02のmode別禁止0件・必須1件、FR03の全operationの実受信終端（status/close/timeout含む）と独立送信の照合を追加。H108～140の33名（正規10・異常23）。[先行作成 §19](../../docs/runtime/test-implementation.md)参照。
- [静的照合](../../verification/runtime/test-first-evidence/t05-07-b/static-review.log)で796製品名、I74試験本体・旧H107試験本体byte一致、33追加名とgate集合一致、I収集214予定（製品74、fixture6、補強134）、gate AST（REINFORCEMENT以外不変）、Python構文、共有型・固定要求・依存・Workflow・未接続target・fixture・coverage gate・case-index不変を確認。Rust compiler/Cargo未利用かつ実行前確認工程につきコンパイル・収集・実行・新規Actionsなし、製品assertion・実coverage未測定。RT-T05-07-C固定runner（候補RT-T04-005）実行確認待ち。製品実装移行HOLD。U/A、製品、main、Azure、Studio AI、旧証跡変更なし。


## 次工程
AZ-05-07実機ライフサイクルと結果回収PASS、RESULTで解放確認済み。カスタムSummary本文の直接確認は未実施。今後の実機要求は別途承認を得る。
RT-01、RT-02ともC案承認済み。RT-03要件・RT-04基本設計・RT-05内部契約・RT-06 B案承認済み。RT-07バックエンド詳細設計承認済み。RT-08ビルド／依存関係準備計画・番号付きテスト仕様承認済み。独立runnerでRT-P01～P05 PASS。RT-T01（U01～U08）、RT-T02（U09～U27）、RT-T03（A01～A23）、RT-T04（I01～I06）準備PASS。全791テストコードの統合レビュー実施済み（要補強・実装移行保留）。R03の仕様B案を承認・文書化済み。RT-T05テスト補強計画承認済み。RT-T05-01で基準142件を条件不変で再確認し準備PASS。RT-T05-02（U09～27の218件、U19のG完全一致・登録順序補強）は準備PASS。RT-T05-03（A01～23、362件、R01/R04/R05対照）は準備PASS。RT-T05-04（I01～06、74件、結合観測・単体coverage gate厳格化）は準備PASS。RT-T05-05（全796件の統合再レビュー・静的照合）構造・証跡PASS、残留検出力HOLD。RT-T05-06-A（RR01～06限定補強設計・対照試験仕様）承認済み。RT-T05-06-B（A側テスト補強・対照9件）静的照合完了、RT-T05-06-C（A固定runner）準備PASS・全証跡保全完了、RT-T05-06-D（I側補強・対照67件）静的照合完了。RT-T05-06-E（I側固定runner再検証・証跡保全）準備PASS・全証跡保全完了。RT-T05-06-F（統合再レビュー）実施完了（構造・証跡PASS、従前の反例補強確認PASS、FR01～03による残留検出力HOLD）。RT-T05-07-A（FR01～03限定再補強設計・対照試験仕様）承認済み。RT-T05-07-B（I側補強33件）静的照合完了・実行未実施。RT-T05-07-C固定runner実行確認待ち。利用者の承認前にrunnerや製品実装を始めない。記憶の保持期間、共有範囲、更新権限は保留中。

## 次成果物
RT-T05-01の再検証記録（準備PASS、全142 BLOCKED）を保全済み。RT-T05-02の補強・再検証結果を保全済み（準備PASS、全218 BLOCKED、補強対照23/23）。RT-T05-03結果・証跡を保全済み（準備PASS、全362 BLOCKED、補強対照43/43）。RT-T05-04結果・初回/最終証跡を保全済み（準備PASS、74 BLOCKED、補強34/34、coverage追補26/26）。RT-T05-05結果・監査ログ・監査スクリプト・blob/実行入力対応を保全済み。RT-T05-06-Aの補強設計・対照試験仕様を承認。RT-T05-06-BのA補強コード・静的照合記録を登録。RT-T05-06-CのA側再検証結果と全14証跡ファイルを保全（準備PASS、全362 BLOCKED、補強52/52）。RT-T05-06-DのI補強コード・静的照合記録を登録。RT-T05-06-Eの固定runner再検証結果・全15証跡ファイルを保全（準備PASS、全74 BLOCKED、補強101/101、coverage対照45/45期待一致）。RT-T05-06-F統合再レビューと監査証跡を保全。[RT-T05-07-A限定再補強設計・H108～140対照試験仕様](../../docs/runtime/test-fr-reinforcement-plan.md)承認済み。RT-T05-07-BのI補強コード、[静的照合ログ](../../verification/runtime/test-first-evidence/t05-07-b/static-review.log)、[再現スクリプト](../../verification/runtime/test-first-evidence/t05-07-b/static-review.py)を登録。C固定runnerの実行確認待ち。実結線計画案は統合レビューに記録済み。
