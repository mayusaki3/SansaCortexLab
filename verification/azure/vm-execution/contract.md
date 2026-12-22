[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > [状態遷移・復旧設計](design.md) > 内部インターフェース・データ契約

# Azure VM実行検証・内部インターフェース・データ契約

状態: AZ-05-03 利用者承認済み（2026-12-23 JST）

## 1. 対象と配置

[EX-01～EX-14](README.md)および[AZ-05-02承認済み設計](design.md)を実装可能な契約に具体化する。既存AZ-04の検証済み設計に倣い、Python標準ライブラリ、Azure CLI、GitHub Actionsを使用する。実行環境やLLM本体の言語選定とは独立した検証用コードであり、既存のRust/Pythonを標準とし必要に応じてC++を利用する開発方針を変更しない。専用検証であって共通実行フレームワークは作成しない。

| パス（リポジトリルートから） | 用途 |
| --- | --- |
| .github/workflows/azure-vm-execution.yml | 新規専用Workflow |
| verification/azure/vm-execution/verify.py | 要求ゲート、固定CLI、検証、後処理、出力 |
| verification/azure/vm-execution/probe.sh | VM内で1回実行する固定読み取り専用スクリプト |
| verification/azure/vm-execution/request.json | 承認された最新要求のみ。初回実機検証の別途承認後に初めて作る |
| verification/azure/vm-execution/release.json | 発行側が前回解放確認後に保存。Workflowは読み取りのみ |
| verification/azure/vm-execution/result.json | runner上で生成しArtifactに登録。Gitに登録しない |
| verification/azure/vm-execution/tests/ | 先行作成する番号付き単体・静的検証 |
| verification/azure/vm-execution/requirements.txt | テスト依存関係 |
| verification/azure/vm-execution/.gitignore | result.json等の生成物を除外 |

AZ-04と同じ固定concurrency groupを使用するため、既存Workflowの変更は不要。既存の認証・読み取りロジックと契約を参考にし、AZ-04は変更しない。

## 2. データ共通規約

JSONはUTF-8、トップレベルobject、schema_versionは厳密な整数1、必須・許容フィールドは表記されたもののみ。重複キー、未知キー、欠落、NaN/Infinity、型不一致、余分な文書、BOM、不正UTF-8は拒否する。整数値にbool/floatを許容しない。request/releaseは各4 KiB以下、resultは32 KiB以下。時刻はUTCのYYYY-MM-DDTHH:MM:SSZ（秒精度）。コミットSHAは小文字16進40桁。GitHub run IDは正の十進数文字列（先頭ゼロなし、最大20桁）。要求IDはAZ-05-に続く正の十進整数を3桁以上（最小3桁ゼロ埋め、最大9桁、余分なゼロなし）で表す。初回AZ-05-001、次回AZ-05-002。上限到達時は新規発行せず契約見直しを行う。個別ファイルから自由なファイルパス、CLI引数、VM識別子、スクリプト、秘密を受け取らない。

## 3. request.json（入力）

| フィールド | 型・制約 |
| --- | --- |
| schema_version | 整数1 |
| request_id | 前述の要求ID |

形式例（未登録・起動指示ではない）。

~~~json
{
  "schema_version": 1,
  "request_id": "AZ-05-001"
}
~~~

新規要求の発行は、利用者が対象要求を承認した場合のみ、developの先頭を確認したうえでrequest.jsonのみを変更する1コミットのpushで行う。既存要求ファイルの削除・番号再利用・飛び番・複数コミットのまとめpush・force push・リランは実行入口として認めない。release.jsonの確認／保存と要求登録は別コミット。GitHub上の先行要求が実行中または結果／復旧確認待ちなら発行しない。

## 4. release.json（先行要求の解放記録）

| フィールド | 型・制約 |
| --- | --- |
| schema_version | 整数1 |
| request_id | 解放確認した先行要求ID |
| request_commit | 先行要求ファイルを登録したコミットSHA |
| run_id | 対応するGitHub run ID文字列。RECOVERYに限り、run自体を特定できない場合null |
| disposition | 固定文字列CLEAR |
| basis | RESULT（確認済み実行結果）または RECOVERY（利用者確認済み復旧） |
| confirmed_at | UTC確認時刻 |

RESULTは前回の正しい要求コミットに対応した終了済みrun（初回attempt）の正しいArtifactを照合し、結果のnext_requestがCLEAR、出力・Artifact登録・認証post cleanupの確認が済んだときのみ発行側が作成できる。検証失敗でも、判明している失敗であり解放・終結が確認でき、結果が正常回収できた場合には可能。jobの非成功が検証失敗によるものか別の障害かを確認する。キャンセル、強制終了、欠落、矛盾、出力失敗はRESULTとして扱わない。

RECOVERYはAzure側関連操作の終結とdeallocatedを利用者が別途確認し、復旧内容・結果欠落の有無・対象要求・時刻をWorklogへ記録した場合のみ発行側が作成する。run IDを特定できない場合にnullを許すのは、先行要求コミットのWorkflow生成失敗・履歴欠落等からの明示復旧のためであり、自動免除ではない。release.jsonは確認済みレコードのみ保存し、未確認は書かず、以前の要求の記録を残す。先行要求とのID不一致によって未確認を判定する。履歴はGitとWorklogに残るので複数レコードの管理DBは設けない。

### 発行ゲートの前提・判定

1. Workflowの環境・イベントを確認する。固定repo、push、refs/heads/develop、attempt=1、event.before/afterが有効なSHA、forced=false、削除・新規ブランチイベントでないことを要求する。
2. checkoutは実行SHAと一致すること、イベントbeforeが実行SHAの唯一の親であること、before→afterの差分がrequest.jsonの追加または変更だけであることをGitで確認する。履歴確認失敗は拒否する。checkoutはfetch-depth=0、persist-credentials=false。Gitの固定読取コマンドだけを使用する。
3. beforeの固定パスをgit ls-tree等で確認する。不存在を確認できる場合と読み取り失敗を区別する。初回は要求履歴が存在せず、releaseも存在せず、AZ-05-001の新規追加の場合のみ許可。不正な要求の過去削除を初回扱いしない。
4. 2回目以降はbeforeのrequest.jsonとrelease.jsonを厳密検証し、先行要求ID・先行要求登録コミット（beforeからrequest.jsonの最終変更コミットを確認）・dispositionが一致するか確認する。新要求は連番+1。releaseの変更は新要求コミットに混在してはならない。
5. 前回のrunやArtifactの実在と承認根拠の照合は発行側の責任。Workflowは信頼済みGit記録を照合する。actions:read等の追加権限や常駐監視を必要としない。信頼されたdevelop操作の誤操作防止であり、改変権限を持つ主体への独立した認可境界ではない。

## 5. 固定Azure CLIと構成

既存Secrets 3項目およびVariables 2項目をそのまま使う。入力形式はAZ-04と同じ、RG/VMはさらにrg-sansacortexlab-dev/vm-sansacortexlab-cpuの固定値と完全一致させる。accountはtenantId、id、user.name、user.type=servicePrincipalを既存設定と照合し、VMのID（subscription/resource group/VM）、location=japaneast、名前、サイズ=Standard_B2ms、OS=Linux、イメージ=Canonical:ubuntu-24_04-lts:server:24.04.202612110、provisioningState=Succeededを確認する。UUIDは大文字小文字を正規化して照合。Azure応答の生値は結果へ出力しない。

全CLIはargv配列、shell=False、capture_output、段階残時間で制限。起動・解除は完了応答を待つ（--no-waitを指定しない）。RBACの追加はしない。

| 操作識別子 | 固定コマンド（共通引数は後述） | 結果型・上限 |
| --- | --- | --- |
| account | az account show | JSON object / 30秒 |
| vm | az vm show | JSON object / 30秒 |
| power | az vm get-instance-view | JSON object / 30秒 |
| start | az vm start | 終了コードのみ / 240秒 |
| probe | az vm run-command invoke --command-id RunShellScript --scripts @固定probe.sh | JSON object / 180秒以内 |
| deallocate | az vm deallocate | 終了コードのみ / 300秒 |

account以外には固定設定の--resource-group、--name、--subscriptionを付加する。JSON取得操作は--output json、start/deallocateは--output noneを明示する。全て--only-show-errorsを付加する。probe.shはcheckout済みの本書指定パスからのみ渡す（CLIの@ファイル指定）。--parameters、任意操作、強制解除、VM変更等の追加引数は受け付けない。コマンド生成・呼び出し失敗時は固定エラー種別だけを返す。Azure CLI内部の再試行挙動までは保証できないため、アプリケーションからの状態変更コマンド再呼出しを禁止する。

powerはinstanceView.statuses中のPowerState/で始まるコードを一意に抽出する。許容観測値はdeallocated、running、starting、stopping、stopped、deallocating、不明（null）。実行前はdeallocatedのみ許可。start正常終了後はrunning、instanceViewのVM Agent状態のProvisioningState/succeeded（既存AZ-03で観測したReady）を両方確認する。多重・欠落・型不正は不明。文字列メッセージを認証判断に使わない。

## 6. VM側probeと応答形式

固定probe.shはUbuntuの既存python3と標準ライブラリを用いる短時間の読み取り処理を想定する。別途検証用PythonパッケージやOS設定は導入しない。/etc/os-releaseのID・VERSION_IDをデータとして読取り（source/evalしない）、os.uname().machine、os.cpu_count()、os.sysconfのページ数×ページサイズ、os.statvfs("/")のf_bavail×f_frsize、os.geteuid()を使用する。外部通信、ファイル書き込み、環境変数列挙、認証情報取得、システム設定変更は禁止。初回VMのカーネル認識メモリを測るので、Azureの公称8 GiBとは一致しない場合がある。

標準出力を開始行 SCL_PROBE_V1_BEGIN、単一行JSON、終了行 SCL_PROBE_V1_END の3行に固定する。全体1024バイト以下、ASCIIまたは厳密UTF-8。正常取得時JSONは以下のキー（schema_version=1、status=OK）を持つ。

| フィールド | 型 | 初回の期待値 |
| --- | --- | --- |
| os_id | 短いASCII文字列 | ubuntu |
| os_version | 短いASCII文字列 | 24.04 |
| machine | 短いASCII文字列 | x86_64 |
| logical_cpus | 正の整数 | 2 |
| memory_bytes | 正の整数 | 6 GiB以上8 GiB以下（6×2^30～8×2^30） |
| root_free_bytes | 非負整数 | 1以上（容量計測、LLM導入容量の合否ではない） |
| effective_uid | 非負整数 | 0 |

整数は64bit符号なし範囲内、文字列は英数字・ピリオド・下線・ハイフンのみ64文字以内。取得不能を捕捉できる場合はschema_version=1、status=ERROR、reason=PROBE_READ_FAILEDの3キーのみで完全なフレームを返し、固定エラーとして終了する（CLIの終了コードが非成功なら結果不明扱い）。生の例外は出力しない。python3自体の欠落等でフレームが返らない場合に備え、フレーム欠落は不明扱い。上記CPU・メモリ・OS値は既存環境の実測（2 CPU、7.7 GiB）と既定イメージに基づく暫定判定値である。

Action Run Commandの応答JSONにはAzure側の状態とメッセージが含まれる。Azure REST仕様（RunCommandResult.value = InstanceViewStatus配列）、MicrosoftのLinux CLI応答例およびAZ-03で取得したメッセージを基に、valueが要素1件の配列、要素がobject、code=ProvisioningState/succeeded、level=Info、messageが文字列、メッセージの先頭が「Enable succeeded:」、続いて一意の[stdout]・[stderr]区切りを要求する案とする。stdoutは完全な3行フレームのみ（Azureラッパー追加の末尾空行を許容）、stderrは空白・改行のみとする。displayStatusとtimeは判定に使用しない。Azureの応答ラッパー全体はAZ-03で未採取であるため、初回実機検証で期待ラッパー形式を機密を含まない固定診断（コード種別・マーカー有無・サイズ判定のみ）により確認する。実際の応答が未対応形式なら非合格として解放し、確認のうえテスト先行で修正する。形式不明を成功にしない。フレームからのみ抽出した検証済み値をresultへ格納する。AzureのCLI成功かつ終結が明確で完全なフレームを取得した場合のみprobe操作をCOMPLETEDとする（値不一致や明示ERRORでも検証はFAIL）。CLI失敗・期限超過・ラッパー不正・欠落・切り詰めはUNKNOWNとし、再実行せず復旧ルートに進む。

## 7. result.json（runner生成）

トップレベルの固定必須キーを下記とする。1要求の結果のみで過去ファイルを再利用しない。無効な要求・実行識別子の場合は正しい相関情報を生成できないため結果欠落を許容するが、成功扱いはしない。

| キー | 値 |
| --- | --- |
| schema_version | 整数1 |
| request_id | 有効な要求ID |
| request_commit | 実行SHA |
| run_id | GitHub run ID文字列 |
| run_attempt | 正整数（実行許可は1のみ） |
| started_at / finished_at | UTC開始／終了時刻 |
| verification | PASS / FAIL / NOT_RUN |
| release | NOT_ATTEMPTED / CONFIRMED / UNCONFIRMED |
| next_request | CLEAR / RECOVERY_REQUIRED（runner観測に基づく候補であり、発行側の確定許可ではない） |
| execution_status | PASS / FAIL（runner内判定。Artifact・job・post cleanupを含む総合結果とは区別） |
| initial_power / final_power | power観測値またはnull（実際の読取結果、final未読ならnull） |
| operations | object: start、probe、deallocateの3キー。各値は NOT_ATTEMPTED / COMPLETED / UNKNOWN |
| phases | 4要素配列: PRECHECK、STARTING、VERIFYING、CLEANUPの順。各要素はphase、status、reasonの3キー |
| environment | 検証済みのprobe取得値object（schema_versionとstatusを除いた7項目、値の期待不一致時も型が正常なら保持）、またはnull |
| diagnostics | 固定理由コードの配列。重複なし、追加情報や実値を格納しない |

phases.statusはPASS / FAIL / SKIP。PASSとSKIPはreason=NONE、FAILは下記のいずれか。FINALIZINGはJSONを生成する段階であり、自分自身の登録完了をJSONで保証できないためphasesに含めない。execution_status=PASSの必要十分条件は全4 phaseがPASS、verification=PASS、release=CONFIRMED、next_request=CLEAR。それ以外はFAIL。総合判定は要求発行側がJSON相関・schema・workflow/job結論・Artifact登録・認証後処理を確認して決める。

| 固定理由コード | 意味 |
| --- | --- |
| INVALID_REQUEST / INVALID_CONTEXT / INVALID_GATE / INVALID_CONFIG | 要求、GitHub/Git履歴、解放ゲート、設定確認不正 |
| AUTH_FAILED / ACCOUNT_MISMATCH / VM_MISMATCH | 認証、主体等、VM属性不一致 |
| AZURE_READ_FAILED / INITIAL_POWER_INVALID | Azure読取失敗、起動前状態不正 |
| TIME_BUDGET_EXCEEDED | 割当時間不足または段階期限 |
| START_UNKNOWN / READY_NOT_CONFIRMED | 起動終結不明、runningおよびAgent準備未確認 |
| PROBE_UNKNOWN / PROBE_READ_FAILED / PROBE_VALUE_MISMATCH | 実行終結不明、明示取得失敗、期待値不一致 |
| DEALLOCATE_UNKNOWN / RELEASE_NOT_CONFIRMED | 割り当て解除の応答不明、最終状態未確認 |
| INTERNAL_ERROR / OUTPUT_ERROR | 内部例外、出力失敗（出力不能時は固定診断のみ） |

全コードは機密値を持たない固定語彙として扱う。各phaseに複数の異常がある場合は最初の理由をphaseに、その他の観測済み理由をdiagnosticsに格納する。未実行phaseはSKIP。STARTING内で起動CLIを試行する直前にoperations.start=UNKNOWNを設定し、成功応答後のみCOMPLETEDへ。probe/deallocateも同様。例外後でも起動試行済みならCLEANUPへ進む。CONFIRMEDはdeallocate完了かつfinal_power=deallocatedの場合のみ。未確定のstart/probe/deallocateがあれば、releaseがCONFIRMEDであってもnext_request=RECOVERY_REQUIRED。起動なしのCLEARは事前ゲート・認証・対象照合と初期deallocatedの確認が済み、変更操作なしで終わったと明示できる場合のみ。起動済みのCLEARはstartがCOMPLETED、probeがCOMPLETEDまたはNOT_ATTEMPTED（未実行と確定）、releaseがCONFIRMEDかつ内部処理に未終結操作の疑いなしをすべて満たす場合のみ。STARTINGの準備待ちだけが失敗してprobe未実行の場合も、起動・解放の終結を確認できればCLEAR候補となる。その他はRECOVERY_REQUIRED。結果欠落または発行側照合失敗は常にRECOVERY_REQUIRED。出力の例はテスト仕様で用意する。

## 8. 内部インターフェース（実装案）

| 関数 | 入力／戻り値・責務 |
| --- | --- |
| load_json(path, limit) | 固定パス、上限から厳密JSON object。入力不正は固定理由のInputError |
| load_request(path) / load_release(path) | それぞれの契約で検証済み辞書 |
| load_config(environ) | 固定5設定の照合済み辞書。値を診断に含めない |
| load_context(environ, event) | 信頼実行文脈（repo/ref/SHA/before/run_id/attempt、時刻等） |
| check_gate(context, request) | Git履歴と前回解放記録確認。成功時None、失敗はInputError |
| build_argv(operation, config) | 固定識別子・照合済み構成からargv。未知操作拒否 |
| run_cli(operation, config, deadline) | 固定CLI。JSON objectまたは状態変更の成功時None、固定理由のCliError |
| verify_account(payload, config) / verify_vm(payload, config) | 一致ならNone、不一致は固定エラー |
| read_power(payload) / agent_ready(payload) | 固定power観測値またはnull、Agent準備の真偽 |
| wait_state(config, expected, require_agent, deadline) | 期限内の有効な状態観測を返す。失敗は固定エラー。読取だけ再試行 |
| parse_probe(payload) | 対応Azureラッパー・フレームを厳密検証。検証可能な値または明示ERROR、形式不明は固定エラー |
| evaluate_probe(probe) | PASS/FAILと固定理由。期待値不一致は検証FAIL |
| execute(request, context, config, preflight_outcome, oidc_outcome, job_start) | 同一プロセスでPRECHECK→STARTING→VERIFYING→CLEANUPを実施し結果を構築。起動試行後はfinally相当で後処理 |
| write_result(path, result) / write_summary(path, result) | JSONの一時ファイル→置換、Markdown Summary追記。出力失敗を成功にしない |
| main(argv=None, environ=None) | preflight/runのみを受付け、固定終了コードで終了 |

時刻／sleep／CLI／Git読取はテストで置換可能とし、外部呼出しなしで分岐検証できるようにする。拡張可能な任意コマンドAPI、外部サービス、永続状態機械を作らない。状態は単一runnerプロセス内の変数で保持する。例外やタイムアウトで出力処理に移る前に後処理を実施する。強制終了では結果がない可能性を残す。

終了コードは0=runner内PASSかつJSON/Summary書込成功、1=検証・認証・起動・解放等のFAIL、2=入力・実行文脈・ゲート・構成不正、3=内部・出力障害。1～3のどの場合も新要求の許可は終了コード単独で判定しない。出力失敗時は既存resultを成功記録として回収させない。runの開始時（Azure操作前）から古いresultを消し、消去不能なら操作禁止とする。CLEANUP後にSummaryを書き、成功した場合のみresultを一時ファイルから原子的に置換する。出力失敗時は公開用resultと一時ファイルを除去試行する。

### AZ-05-05 テスト側で固定した内部接続点

下記は承認済みの責務・制約を具体化するテスト用接続点であり、外部公開APIや新規Azure機能ではない。実装で相違が必要になった場合は仕様・テストを先に確認する。

- パス定数: REPO_ROOT、REQUEST_PATH、RELEASE_PATH、RESULT_PATH、PROBE_PATH。テスト時のみ一時ディレクトリへ置換。Git読取はREPO_ROOTの固定パスで実行する。
- load_context(environ, event)のeventは検証前のJSON object。mainがGITHUB_EVENT_PATHの読取りを担当。GITHUB_RUN_ATTEMPT等の形式を厳密に検査する。時刻の鮮度と期限判定はpreflight/runで実施する。
- 実行時環境変数 SCL_JOB_START（runner単調時計の秒数）、PREFLIGHT_OUTCOME、OIDC_OUTCOME。Pythonのtime.monotonic/time.sleepとsubprocess.runをテストで置換可能にする。
- InputError/CliErrorは固定理由を伝える例外。verify_account/verify_vm/check_gateの成功はNone、agent_readyはbool、read_power/wait_state成功は観測されたpower文字列。parse_probeは厳密検証済みのprobe JSON object（schema_version/statusを含む）を返し、形式不明はCliError。evaluate_probeは(status, reason)の2項目（正常はPASS/NONE、失敗は固定理由）。
- Workflowの固定step IDはclock、checkout、python、preflight、login、run、artifact。preflight/runは既存方式と同様固定パスのPython入口を使用。checkoutのrefはgithub.shaを指定する。
- probe.shは単一のリテラルheredoc（python3 - <<'PY'）を使用する薄いラッパー。単体テストはそのPython本文を一回だけ完全同一の一時ファイルに抽出、compileして実行し、カバレッジ測定時に同一ファイルへ集約する。ラッパー自体の構文・連携は静的検証と実際のローカル実行で別途検証する。
- 要求発行側は別のプログラムを追加しない。S18/O10/F01～F08は手順検証表で扱い、実機I01～I08とは区別する。

## 9. Workflow契約

- develop/request.jsonのpushのみ、単一job、ubuntu-latest、timeout-minutes=30、contents: read / id-token: write、既存AZ-04と同じconcurrency groupおよびcancel-in-progress=false。
- 初回stepでrunner上の単調時刻を記録し、後続Pythonプロセスへ専用環境変数で渡す。起動前5分の期限と各段階の期限をこの時計で検査する。GitHubのjob開始から初stepまでの時間は測定対象外なので、30分ハード上限と7分予備を別に確保する。時刻欠落・不正・残時間不足でstart禁止。値は暫定で実機確認後見直す。
- 順序: 時計記録→checkout（fetch-depth=0、persist-credentials=false、実行SHA）→Python 3.12準備→preflight（実行文脈・Gitゲート・設定・Summary出力先・固定スクリプトが読めることを確認）→OIDC login（preflight成功時のみ）→run（always相当、preflight/認証の結果を固定環境変数で渡す。再度入力・ゲート等を確認し失敗時はAzure変更なし）→Artifact登録（always相当、欠落error）→loginのpost cleanup。
- Azure/loginの認証秘密3項目、AZURE_CORE_OUTPUT=none、AZURE_LOGIN_PRE_CLEANUP=true、AZURE_LOGIN_POST_CLEANUP=trueをAZ-04と同じ方式で設定。Settings値とOIDC_OUTCOME等は環境変数として渡し、イベント値をshellコードに展開しない。許可されたスクリプト入口以外のコマンド実行は追加しない。
- Artifact名azure-vm-execution、内容result.jsonのみ。Summaryは要求ID・各段階の固定理由・検証値・解除・次回判定候補のみ。GitHub側の実際の登録状態・結論・post cleanupを確認して発行側が最終結果を判定する。
- 使用Actionは完全コミットSHA固定。AZ-04で実績のある4 Actionを第一候補とし、実装準備時にバージョン・SHA・警告を確認する。既存のnode移行警告を未確認のまま解消済みとしない。
- 事前確認期限・段階期限はAZ-05-02に従い、必要な後処理時間を確保できない場合に起動・probeを新規実行しない。runner中断時の実際の割り当て解除を保証しない。利用者が確認する復旧手順はAZ-05-04のテスト仕様とともに具体化する。

## 10. 後続工程

AZ-05-03契約および[AZ-05-04番号付きテスト仕様・合格条件・復旧手順](test-spec.md)は利用者承認済み。AZ-05-05にて先行テストを作成した。AZ-05-06の実装へは利用者の進行承認後に進む。テストコード作成を先行し、その後にverify.py、probe.sh、Workflow等を実装する。単体のステートメント・分岐カバレッジ100%・静的検証・模擬異常系を必須とする。シェルは固定probe起動の薄いラッパーとし、VM側のPython処理も単体テスト・カバレッジ対象に含める。AZ-05-06で実装およびローカル検証済み。固定Run Command応答の不正時はCLIや例外原文を出力せず、ログに ENVELOPE / MARKERS / FRAME / SIZE / SCHEMA の固定分類のみを記録する（resultでは既存のPROBE_UNKNOWN）。初回実機起動はAZ-05-07で別途承認を要する。AZ-05-05ではテストコードとテスト依存設定のみを作成し、要求ファイル・解放記録・実装本体・Workflowを作成しない。

## 参照

- [確定要件](README.md)
- [状態遷移・復旧設計](design.md)
- [既存OIDC検証の設計・テスト・結果](../oidc/README.md)
- [Azure CLI az vm](https://learn.microsoft.com/en-us/cli/azure/vm)
- [Azure CLI az vm run-command invoke](https://learn.microsoft.com/ja-jp/cli/azure/vm/run-command)
- [Azure REST RunCommandResult](https://learn.microsoft.com/en-us/rest/api/compute/virtual-machines/run-command?view=rest-compute-2025-04-01)
- [MicrosoftのCLI応答例](https://techcommunity.microsoft.com/blog/itopstalkblog/how-to-run-scripts-on-azure-virtual-machines-with-the-run-command/292446)
- [Azure Linux Action Run Command](https://learn.microsoft.com/ja-jp/azure/virtual-machines/linux/run-command)
- [GitHub Actions環境変数](https://docs.github.com/en/actions/reference/workflows-and-actions/variables)

---

[SansaCortexLab](../../../README.md) > [Azure OIDC検証](../oidc/README.md) > [VM実行検証・要件](README.md) > [状態遷移・復旧設計](design.md) > 内部インターフェース・データ契約
