[SansaCortexLab](../../../README.md) > Azure OIDC検証・内部設計／テスト仕様

# Azure OIDC検証・内部設計／テスト仕様

## 目的と範囲

AZ-04-H5-03の承認内容を具体化し、AZ-04-H5-04で実装に先行してテストを作成する。対象はSansaCortexLabのdevelopのみ。CPU検証VMを起動せずに、GitHub ActionsのOIDC認証とAzureの読み取り権限を確認する。SansaVRM Studio AI、main、Azureリソースは変更しない。

## 内部インターフェース

実装先: `verification/azure/oidc/verify.py`。AZ-04-H5-05で実装済み。

| 関数 | 入出力・責任 |
| --- | --- |
| load_request(path) | JSONを読み、正規化不要の検証済みの辞書を返す。欠落・不正形式はValueError。 |
| load_config(environ) | 指定5項目を検証し、設定辞書を返す。不足・不正はInputValidationError（ValueError派生）として固定診断を返す。 |
| run_azure_cli(operation, config) | 固定操作account / vm / powerのみ。JSONオブジェクトを返す。不許可操作はValueError、処理失敗は生の診断情報を含まないRuntimeError。 |
| verify_account(account, config) | テナント・サブスクリプション・主体（A02～A04）を照合。 |
| verify_vm(vm, config) | VM属性（A06～A11）を照合。 |
| verify_power_state(payload, test_id) | test_idは実行時番号12または13。状態コードのPowerState/deallocatedを照合。複数・欠落・型不正はFAIL。 |
| execute_verification(request, config, oidc_outcome) | A01～A13の実行結果行を番号順に返す。 |
| build_result(request_id, rows) | 結果JSON用辞書を構成する。 |
| write_result(path, result) | JSONを保存する。 |
| write_summary(path, result) | Markdown形式のSummaryを追記する。 |
| main(argv=None, environ=None) | preflight / runを処理し終了コードを返す。引数なしではプロセスのargv、環境変数を利用する。 |

モジュール定数 REQUEST_PATH、RESULT_PATH はスクリプトのディレクトリにある request.json、result.json を指す。テストでは一時ディレクトリ（pytestのtmp_path）を利用し、本番ファイルや利用者のAzure環境を使用しない。

### 入力

要求は `{"schema_version":1,"request_id":"AZ-04-H-001"}` の2項目のみ。schema_versionは真偽値や浮動小数点を含まない整数1、request_idはASCII正規表現 `AZ-04-H-[0-9]{3,}` の完全一致。重複キー、未知フィールド、不正JSON、不正エンコーディングは拒否する。

環境変数は AZURE_CLIENT_ID、AZURE_TENANT_ID、AZURE_SUBSCRIPTION_ID、AZURE_RESOURCE_GROUP、AZURE_CPU_VM_NAME。前三者はUUID形式、後二者は空・オプションに見える値・不正文字を拒否する。GITHUB_STEP_SUMMARYはSummary出力先、OIDC_OUTCOMEは認証ステップの実際のoutcome。preflightは認証前に要求・設定を確認して終了し、認証やVM読み取りは行わない。

### AZ-04-H6-02 入力診断（A案）

利用者承認により、入力・設定不正時は標準エラーに固定項目名と固定理由のみを出力する。設定5項目の不正を一括列挙し、有効な設定の値、長さ、部分文字列は出力しない。UUIDの形式確認のみで、認証の成立やUUIDの実在は保証しない。

- 要求不正: request.json: FAIL (invalid or missing request)
- 未設定・空: 所定の項目名 + : FAIL (missing or empty)
- UUID形式不正: 所定のSecrets名 + : FAIL (invalid UUID format)
- リソース名形式不正: 所定のVariables名 + : FAIL (invalid resource name format)
- runのSummary未設定: GITHUB_STEP_SUMMARY: FAIL (missing or empty)

要求不正時は設定検証に進まない。設定検証は固定5項目のみ。専用InputValidationError（ValueError派生）以外のValueErrorは従来の固定メッセージにする。正常preflightは無出力。終了コード2、後続Azure認証・読み取りの禁止、JSON Artifactの扱いに変更なし。

### Azure照合

操作は次の固定argvのみ。subprocess.runをshell=False、capture_output=True、text=True、タイムアウト30秒以内で実行する。JSON出力がオブジェクト以外、CLI異常、タイムアウトなら失敗。入力の自由なコマンド指定は受け付けない。

- account: az account show --output json --only-show-errors
- vm: az vm show --resource-group RG --name VM --subscription SUB --output json --only-show-errors
- power: az vm get-instance-view --resource-group RG --name VM --subscription SUB --output json --only-show-errors

認証成功の場合、account → power（開始時）→ vm → power（終了時）と読み取る。accountのtenantId、id、user.name、user.typeを照合し、主体はクライアントID及びservicePrincipalと一致させる。サービスプリンシパル認証時にAzure CLIがusernameからuser.nameを構成することを公式ソースで確認したが、実環境での値はAZ-04-H本検証で確認する。認証・account照合失敗時は後続VM読み取りをSKIP。VMの属性不一致または読み取りエラーはFAILとし、後続の電源状態確認は認証が有効であれば行う。いかなる結果でもVM操作・復旧は行わない。

照合対象は検証済み構成（Standard_B2ms、Linux、Canonical:ubuntu-24_04-lts:server:24.04.202612110、Succeeded、PowerState/deallocated）。電源状態の前後比較は観測時点の確認であり、間の全状態を監視するものではない。

### 出力

JSONはschema_version、request_id、status、summary（total、passed、failed、skipped）、testsの各項目で構成する。testsの各行はtest_id、status、expected、actual。実行時IDはAZ-04-H-A01～A13。全13件PASSのみ全体PASS、1件でもFAIL/SKIPなら全体FAIL。ID照合等は真偽値（SKIPはnull）を記録し、認証識別子実値、トークン、CLI stdout/stderr原文、例外原文は出力しない。

終了コードは0=成功、1=検証FAIL/SKIP、2=入力・設定不正、3=内部・出力失敗。認証失敗時でも入力が正常ならA01=FAIL、A02～A13=SKIPとして結果を生成する。入力不正時は有効な要求IDを保証できないため、結果ファイルの生成を保証しない。WorkflowのArtifact欠落はエラーとする。runの開始時は既存のresult.jsonを削除し、古い成功結果を再利用しない。Summaryの出力先がない場合は入力不正（2）としてAzure読み取りを行わない。

## Workflowの固定契約

- パス: .github/workflows/azure-oidc-verification.yml。ワークフロー自体の追加では起動せず、developの要求ファイルpushのみで起動する。
- 単一job verify、ubuntu-latest、5分。権限 contents: read / id-token: write。固定concurrency group「sansacortexlab-azure-oidc-verification」、cancel-in-progress: false。同時実行を防止するがFIFOを保証せず、初期検証は1要求ずつ実施する。
- ステップID順: checkout、python、preflight、login、verify、artifact。
- checkoutはpersist-credentials=false、setup-pythonは3.12。checkout、setup-python、azure/login、upload-artifactは検証済みの完全SHAで固定（本書の「依存関係・実装時の固定値」参照）。
- preflightとverifyのrunはそれぞれ「python verification/azure/oidc/verify.py preflight」「python verification/azure/oidc/verify.py run」。両ステップに5設定を固定バインドし、verifyにOIDC_OUTCOMEを追加する。
- azure/loginはpreflight成功時のみOIDCログイン、client-id、tenant-id、subscription-idをSecretsから渡す。AZURE_CORE_OUTPUT=none、AZURE_LOGIN_PRE_CLEANUP=true、AZURE_LOGIN_POST_CLEANUP=trueをjob環境に設定。verifyとartifactはalways()で認証失敗時も実行を試みる。
- artifactはazure-oidc-verificationという名前でresult.jsonのみをアップロードし、欠落時はerror。ジョブの強制中断等による結果欠落は成功扱いにしない。
- Azure CLIの操作権限はRBACで読み取りのみに限定されていないので、上記のソフトウェア上の制限は必須。外部変更のないことやpost cleanupの実行結果は実際のActionsで別途確認する。

## テスト仕様（45の基本項目）

| ID | 確認内容 | テストファイル |
| --- | --- | --- |
| S01 | YAML構文・actionlint | test_workflow.py |
| S02 | develop pushのみ | test_workflow.py |
| S03 | 要求ファイルパスのみ | test_workflow.py |
| S04 | 最小GitHub権限 | test_workflow.py |
| S05 | OIDC認証設定 | test_workflow.py |
| S06 | runner・5分制限 | test_workflow.py |
| S07 | 同時実行排除 | test_workflow.py |
| S08 | Azure変更処理なし | test_workflow.py、test_azure.py |
| S09 | 任意コマンド・任意ステップなし | test_workflow.py |
| S10 | 認証情報直接出力なし | test_workflow.py |
| R01 | 正常要求 | test_request.py |
| R02 | 不正JSON・重複キー・不正構造 | test_request.py |
| R03 | ファイル欠落 | test_request.py |
| R04 | バージョン欠落 | test_request.py |
| R05 | 未対応バージョン | test_request.py |
| R06 | バージョン型不正 | test_request.py |
| R07 | ID欠落 | test_request.py |
| R08 | ID空 | test_request.py |
| R09 | ID型不正 | test_request.py |
| R10 | 未知フィールド | test_request.py |
| R11 | ID書式不正 | test_request.py |
| A01 | OIDC成功・設定・読取順 | test_azure.py |
| A02 | tenant照合 | test_azure.py |
| A03 | subscription照合 | test_azure.py |
| A04 | 主体照合 | test_azure.py |
| A05 | VM取得・CLI異常・操作制限 | test_azure.py |
| A06 | VM名 | test_azure.py |
| A07 | RG名 | test_azure.py |
| A08 | サイズ | test_azure.py |
| A09 | OS | test_azure.py |
| A10 | イメージ | test_azure.py |
| A11 | provisioning状態 | test_azure.py |
| A12 | 開始時の電源状態 | test_azure.py |
| A13 | 終了時の電源状態 | test_azure.py |
| O01 | 結果番号 | test_result.py |
| O02 | 集計 | test_result.py |
| O03 | JSONスキーマ | test_result.py |
| O04 | 要求ID | test_result.py |
| O05 | Summary生成 | test_result.py |
| O06 | Artifact設定 | test_workflow.py |
| O07 | 成功終了 | test_result.py |
| O08 | 失敗終了・例外 | test_result.py |
| O09 | 認証失敗時SKIP | test_result.py |
| O10 | 後処理設定 | test_workflow.py |
| O11 | トークン・認証識別子非出力 | test_result.py |

基本45項目のうち、異常系は複数のパラメータを持つ。pytestの実行件数や実行時JSONの13件とは区別する。Workflow静的検証と模擬Azure検証は実環境検証を代替しない。

## テスト実行と合格条件

Python 3.12の環境にrequirements.txtの依存関係を導入し、actionlintをPATHに配置した状態で、リポジトリルートから実行する。

```bash
python -m pytest verification/azure/oidc/tests \
  --cov=verify --cov-branch \
  --cov-report=term-missing --cov-fail-under=100
```

coverageの対象はverifyモジュール。AZ-04-H5-05では対象が正しく認識されたことを確認済み。単体のステートメントと分岐100%、全45基本項目、実環境の認証・読み取り、Artifact取得、VM状態変更なし、機密情報漏洩なしを合格条件とする。カバレッジ不足が判明した場合には、実装の期待動作を確認して追加テストを先行作成する。

## 依存関係・実装時の固定値

検証プログラム本体はPython標準ライブラリのみを利用する。テスト依存関係は requirements.txt に固定する。

- Python: 3.12（実測3.12.16）
- pytest 8.4.2 / pytest-cov 7.0.0 / coverage 7.10.6 / PyYAML 6.0.3
- actionlint 1.7.7（公式Linux amd64リリースのSHA-256を配布元チェックサムと照合済み）
- actions/checkout v4: `11d5960a326750d5838078e36cf38b85af677262`
- actions/setup-python v5: `a26af69be951a213d495a4c3e4e4022e16d87065`
- Azure/login v2（v2.3.2）: `514eba5804f0f7e4d1ff10eb33856fe14bc5f3f2`
- actions/upload-artifact v4: `ea165f8d65b6e75b540449e92b4886f43607fa02`

ActionのSHAは2026-12-21時点の公式リポジトリのタグ参照を取得し、注釈付きタグはコミットに解決した。これはバージョン固定の確認であり、第三者Actionの全ソース監査または脆弱性不在の保証ではない。

## AZ-04-H5-05 ローカル実装検証結果

| 項目 | 結果 |
| --- | --- |
| pytest（パラメータ化・追加異常系を含む） | 124 passed |
| ステートメント | 156 / 156（100%） |
| 分岐 | 56 / 56（100%） |
| actionlint 1.7.7 | PASS |
| pip check | PASS |
| Azure実接続 | 未実施 |
| request.json / result.json のリポジトリへの追加 | なし |

H5-04の45基本項目を変更せず、エスケープされた改行、欠損・重複電源状態、account取得失敗、不正CLIモード、Summary出力先欠落、不正結果行、古い結果の残存、デフォルト引数・CLIエントリポイントなどの異常系テストを実装前に追加した。

次工程では予約した要求ファイルのpushで初回のGitHub Actions実行を行い、13件の実際の結果、ジョブ終了状態、Artifact、認証後処理を確認する。ローカルテストPASSは、実OIDC認証の成功やAzureの応答一致を意味しない。

## AZ-04-H6 初回実接続検証結果

- 要求ID AZ-04-H-001、developの要求ファイル登録コミット [d6189b4](https://github.com/mayusaki3/SansaCortexLab/commit/d6189b44b35dcd3e5cf45b053f3d5b5a0716d167)。
- [GitHub Actions run #1](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50827419287)（run ID 50827419287、job ID 156865565604）：2026-12-21、completed/failure。要求ファイル変更のpushから実際に起動でき、対象コミットをcheckoutしたことを確認。
- checkout、Python準備は成功。preflightは入力・設定不正（終了コード2）で失敗。認証ステップはSKIP、verifyも終了コード2、Artifact登録は対象JSON欠落で失敗。Artifact一覧は0件。Azure認証及びVM読み取りは実施されていない。
- 対象コミットの要求JSONは仕様に一致。ジョブログ上のRG・VM名は登録予定値と一致し形式も正常。Secrets 3項目は空表示ではなくマスク表示。マスクはUUID形式・値の正しさを保証しない。
- 現実装は要求不正と設定不正のログを同一固定メッセージにしており、失敗項目を特定できない。Secretsのいずれかの形式不正等が候補だが原因確定ではない。機密実値を取得・記録しない。
- H6総合判定は未合格。チャットからGitHub Actionsを起動し、ジョブ結果とログを取得する経路は確認済み。Azure認証、13件の読み取り照合、結果JSON、認証後処理の実行確認は保留。今回のWorkflowによるVM変更はない（外部のVM状態は未確認）。
- 次対応候補：要求・設定項目のうち不正な項目名と固定理由のみを出力する診断の追加、または利用者による3 Secretsの再登録。診断追加の場合はテスト先行、値・長さ・部分文字列を出力せず、修正後の再検証は新要求IDで行う。利用者判断待ち。

## AZ-04-H6-02 診断追加・ローカル検証

A案を採用。下記6基本診断項目（9テストインスタンス）を実装前に追加し、旧実装で7件FAIL・2件PASSを確認後、verify.pyを修正した。

| ID | 確認内容 |
| --- | --- |
| H6-D01 | 同時不正5設定・preflight/runの固定診断、値・注入文字列の非出力 |
| H6-D02 | 3 SecretsそれぞれのUUID形式不正識別 |
| H6-D03 | 要求不正の固定診断、要求本文非出力 |
| H6-D04 | Summary出力先未設定の固定診断 |
| H6-D05 | 想定外のValueErrorの機密情報非出力 |
| H6-D06 | 正常preflightで無出力、Azure操作・結果書込なし |

全133件PASS、ステートメント166/166、分岐60/60（100%）、actionlint PASS。ワークフローの権限・起動条件・Azureコマンドは変更なし。新要求AZ-04-H-002で実診断を予定。

### AZ-04-H6-02 実診断結果（run #2）

- 要求 AZ-04-H-002、登録コミット [a953a58](https://github.com/mayusaki3/SansaCortexLab/commit/a953a588dc4b17d4a5b50d028fcaf3d9bb4add94)。[Actions run #2](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50828373204)（job ID 156868904792）。
- checkout・Python準備PASS、preflight/verify終了コード2、Azure OIDC認証SKIP、JSON Artifactは0件。
- 固定診断（preflight・runの両方）: `AZURE_CLIENT_ID: FAIL (invalid UUID format)` のみ。他4項目の形式不正は検出されず、実値の正当性は未確認。入力診断の実環境動作を確認。
- AZURE_CLIENT_IDの登録値についてUUID形式不正を確認。実値・不正の詳細は取得しない。原因は未修正。
- AZ-04-H6-03: 利用者がAzureマネージドIDのclientIdを取得し、GitHubのRepository Secret AZURE_CLIENT_IDのみを再登録。完了報告後に新要求IDで再検証する。認証識別子の実値はチャット・公開リポジトリに記載しない。

### AZ-04-H6-03 実認証結果（run #3）

- 利用者が AZURE_CLIENT_ID の再登録完了を報告。要求 AZ-04-H-003、登録コミット [c62b0fc](https://github.com/mayusaki3/SansaCortexLab/commit/c62b0fc2ef07a5461f7d75d273e7a859d791ea5b)。
- 2026-12-22 JST、[Actions run #3](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50830515583)（job ID 156876225157）。preflight PASS、OIDC login FAIL（AADSTS700213）、verify FAIL（終了コード1）、Artifact登録 PASS、login post cleanup PASS。VM読み取りはなし。
- Artifact（ID 17449772501）をダウンロードしてZIP内のresult.jsonを解析した。schema_version=1、request_id=AZ-04-H-003、status=FAIL、total=13、passed=0、failed=1、skipped=12。A01 FAIL、A02～A13 SKIP、実値なし。Summary生成はverify.pyの実行結果から確認できるがSummary表示内容の直接取得は未実施。
- ログ上のissuerは https://token.actions.githubusercontent.com、audienceは api://AzureADTokenExchange。実subjectは `repo:mayusaki3@11896526/SansaCortexLab@1481496640:ref:refs/heads/develop`。AZ-04-Dの登録報告にあった旧形式 `repo:mayusaki3/SansaCortexLab:ref:refs/heads/develop` と不一致。GitHubリポジトリメタデータの所有者ID、リポジトリID、2026-12-03作成日時と一致。GitHub公式OIDC [immutable subject claims](https://docs.github.com/en/actions/reference/security/oidc) は2026-07-15後作成リポジトリの新形式を説明。旧形式を指定した設計時の見落とし。
- 次工程 AZ-04-H6-04: 利用者が既存のfic-sansacortexlab-developの現設定を確認し、subjectのみを実測の完全一致値へ変更する。issuer/audience・develop限定・マネージドID・RBAC範囲を維持。Azure CLIの[更新コマンド](https://learn.microsoft.com/ja-jp/cli/azure/identity/federated-credential)に従う。修正完了報告後に新要求IDで再試験。設定変更は未実施。

### AZ-04-H6-04 実認証・読み取り成功（run #4）

- 2026-12-22 JST、利用者が既存フェデレーション資格情報のsubject更新完了を報告。要求 AZ-04-H-004、登録コミット [621a3ce](https://github.com/mayusaki3/SansaCortexLab/commit/621a3ceb6208e5ae01cda976990ccf2ea49883b3)。
- [Actions run #4](https://github.com/mayusaki3/SansaCortexLab/actions/runs/50834257948)（job ID 156889258579）: completed/success。checkout、Python準備、preflight、OIDC login、verify、Artifact登録、login post cleanup全PASS。ログでAzure CLIアカウントキャッシュ消去処理を確認した。
- Artifact（ID 17452132020）をダウンロードし、ZIP内容がresult.jsonのみであること、schema_version=1、request_id=AZ-04-H-004、status=PASS、summary total=13/passed=13/failed=0/skipped=0、各test_idの順序とstatus/expected/actualの値が全13件正常であることを照合した。
- A01認証・account取得、A02 tenant、A03 subscription、A04実行主体、A05 VM取得、A06 VM名、A07 RG、A08 Standard_B2ms、A09 Linux、A10指定Ubuntuイメージ、A11 Succeeded、A12/A13 前後PowerState/deallocated、全PASS。実行したWorkflowにはVM状態変更操作なし。電源状態の前後観測であり連続監視ではない。
- GitHub公開実行ページのStatus Success、所要27秒、Artifact 1件を直接確認。verify.pyの正常終了によりJob Summaryへの書込み成功と判定したが、公開画面（未ログイン）でカスタムSummary本文の直接表示は確認できなかった。結果JSONは完全照合済み。
- 注意: ActionsのNode.js 20廃止により対象4 ActionsはNode.js 24で実行された旨、およびazure/loginのAzure CLIバージョン解析警告が表示された。今回の検証は成功したが、今後のAction更新時には公式リリース・SHA確認と回帰検証が必要。機密実値は作業記録に掲載しない。
- AZ-04-H：主要目的であるチャットからGitHub Actions・OIDC・Azure読み取り・JSON結果取得・認証後処理の実経路を確認し、読み取り検証合格。全体の合格条件に含めたカスタムSummary本文の直接取得は保留。開発環境のインストール、VM start/deallocate、Run CommandをGitHub Actionsから実施する検証は未実施。次は利用者承認の上、VMを必要時だけ起動してRun Commandで最小の環境観測を行い、終了時に割り当て解除する工程を設計する（本工程では起動しない）。

## 参照

- [作業記録](../../../LLM_Workspace/Worklog/research.md)
- [Azure CLI VMコマンド](https://learn.microsoft.com/ja-jp/cli/azure/vm)
- [Azure CLIの認証プロファイル実装](https://github.com/Azure/azure-cli/blob/dev/src/azure-cli-core/azure/cli/core/_profile.py)
- [Azure Login Action](https://github.com/Azure/login)
- [GitHub Actions workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- [GitHub Actions concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)

---

[SansaCortexLab](../../../README.md) > Azure OIDC検証・内部設計／テスト仕様
