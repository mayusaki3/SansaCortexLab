[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [推論エンジン・初期モデル選定](backend-selection.md) > バックエンド詳細設計

# 最小AI実行環境・バックエンド詳細設計

状態: RT-07 承認済み（利用者の「OK」により承認、2026-12-27 JST）

## 1. 適用範囲

RT-06承認済みB案（llama.cpp v1.2.0＋Rust、Qwen2.5-1.5B／0.5B公式GGUF）を、[RT-05内部契約](internal-contract.md)に適合させる。単一ホスト、1活動、1推論、1モデルの初期検証用。モデル・エンジンの変更は要求しない。RT-S1～S3の共通Runtimeはエンジンに依存せず、下記はllama.cppアダプタに限定した設計とする。

## 2. 開発・ビルド構成

| 対象 | 設計案 |
| --- | --- |
| Runtime | Rust、Linux x86_64を初期実機対象とする。OS非依存の要求・応答・状態・制限と、Linux固有のプロセス監督・アダプタを論理モジュールとして分離する。 |
| JSON | serde（derive）、serde_json。型の検証を行う。 |
| SHA-256 | sha2。モデルファイルを分割読取りしてハッシュ化する。 |
| ローカルHTTP | reqwestのblockingクライアント（UNIXソケット対応版）、標準機能を必要最小限に制限しHTTP/1を使用。プロキシ、リダイレクト、自動再試行を禁止する。 |
| プロセス管理 | Rust標準のプロセス・時刻・スレッド・チャネル・ファイル操作と、承認されたホストのsystemd／cgroup v2。LLMの出力からコマンドを構築しない。 |
| ビルドと依存性 | Rustの固定ツールチェーン、直接依存バージョン、Cargo.lock、ライセンス、ビルド環境をテストコード作成前の準備で照合・固定する。単体テストはダミーの時刻／通信／OS操作で検証可能とする。 |

reqwest等は依存候補。公開APIの存在は確認済みだが、利用版のビルド・MSRV・依存グラフ・必要feature・ライセンスは未検証。未確認のバージョンを固定済み扱いしない。生HTTPパーサ、専用FFI、分散サービスなどは初期には作らない。

### 2.1 llama.cppの取得・ビルド

- RT-06記録の公式ソースコミット 7b923e60af99239b876f33c192b736623ab573cf（v1.2.0）を使用する。外部配布バイナリの実際のアセット・ハッシュまでは確認できていないため、公式配布ソースからのビルドを第一候補にする。
- ビルドはVM上ではなく、承認済みのUbuntu 24.04 x86_64ビルド環境で行う案。固定したC/C++コンパイラ・CMake・依存パッケージ、ソース／サブモジュールの実際のコミットを記録する。公式ソースのCMake定義に従ってReleaseのllama-serverターゲットだけをビルドする。
- ビルド設定候補：LLAMA_BUILD_COMMON=ON、LLAMA_BUILD_TOOLS=ON、LLAMA_BUILD_SERVER=ON、LLAMA_BUILD_APP=OFF、LLAMA_BUILD_TESTS=OFF、LLAMA_BUILD_EXAMPLES=OFF、BUILD_SHARED_LIBS=OFF、GGML_BACKEND_DL=OFF、GGML_NATIVE=OFF、GGML_CUDA=OFF、GGML_VULKAN=OFF、GGML_BLAS=OFF、LLAMA_OPENSSL=OFF。ほかのアクセラレータ・外部接続機能も確認して不要なものは無効にする。ON/OFFは候補であり、対象ターゲットの依存解決と実際のCMakeCache照合をビルド検証で行う。
- x86命令は前回VMで確認されたSSE4.2、AVX、AVX2、FMA、F16C、BMI2の範囲を候補とし、実機のCPUID相当情報を再確認する。AVX512、AVX-VNNI、AMX等を必要としないビルドにする。GGML_NATIVE=OFFだけで全CPU互換と判断しない。
- ビルド出力のSHA-256、必要な共有ライブラリの一覧、ビルド環境・設定のmanifestを登録する。静的な内部ライブラリ指定だけで全依存が静的とみなさない。VM上の実行前にファイルハッシュ・依存・識別・CPU条件を照合する。ビルド、配布、取得、導入は承認後の別工程で行う。

### 2.2 モデルと配置

M1/M2のファイル名・期待SHA-256・ライセンスはRT-06を唯一の参照元とする。取得と検証を実行とは分離する。取得時のHFリビジョンを記録し、内容不一致は拒否。モデルと実行バイナリは承認済みインストール処理が管理し、Runtime・推論サービスから書込み不可の固定領域とする。パスの正規化、通常ファイルの確認、置換可能な経路やsymlinkの拒否、実行前ハッシュ照合を行い、初期の信頼境界はホストの信頼済み管理者とする。

作業領域は承認済み固定ルート配下の実行ID別ディレクトリ。成果物・モデル実体・ビルドキャッシュをGitへ格納しない。モデル取得時の書込み途中ファイルは検証完了まで利用しない。作業領域の具体パス、容量、データ保持、配布経路は実機検証設計と整合させる。

## 3. プロセス監督（Linux）

初期はOS標準機構を利用し、推論ごとのプロセス作成・終了を独自デーモンなしで管理する。systemdのユーザーマネージャによる一時サービス＋専用cgroup v2を第一案とする。Linuxホスト上で必要なユーザーマネージャ、委譲済みmemoryコントローラ、対象サービスの制御可否を事前確認する。既存VMにこれらが整備済みとは仮定しない。不可の場合は実行を開始せず、権限構成等の変更案を別途承認に付す。

- 固定の非特権検証用ユーザーでRuntimeとllama-serverを実行する。Azure認証やRun Commandの権限、管理者資格情報を推論サービスに渡さない。サービスの起動・停止は信頼済みコードの固定操作だけとする。
- 1活動専用の識別済み管理範囲（slice等）を確保し、他の利用者や処理を含めない。各推論をその配下の一意な単一モデル用一時serviceとして起動する。systemdに実行とcgroup配置を行わせ、推論開始後に別cgroupへ手動移動する方式は採らない。
- Type=exec、Restart=no、KillMode=control-group、SendSIGKILL=yes、TimeoutStopSec=10秒、MemoryMax=4 GiB、MemorySwapMax=0、MemoryAccounting=yesを第一候補とする。実効設定を確認できなければ実行しない。RuntimeMaxSecは独立した安全上限として活動残時間を超えない値を設定し、Runtime側の各操作期限は別管理する。
- systemd起動CLIの正常終了はLOAD成功ではない。対象ユニットの実行識別（InvocationID等）、cgroup所属、起動処理の終結とサーバのready状態を照合する。ユニット名の再利用・不明な既存ユニットへの接続はしない。固定操作に引数配列を使用し、シェル展開・外部由来のコマンド文字列を許さない。
- 操作監督はHTTPの応答待ちと独立した制御経路を持つ。有限の期限で各CLI／HTTP処理を監督する。停止要求後は後続ロード・推論を禁止し、遅れて成功した起動操作を含め管理範囲の全操作の終結を確認する。自動再試行なし。
- 解放CONFIRMEDは、当該サービスの開始・停止ジョブが終結し、当該管理範囲に未終了処理がなく、生きたプロセスがないこと（維持している専用cgroupのpopulated=0等）、監督側のクライアント処理終結、ソケット・予約資源の後処理を確認した場合に限る。一時サービスのcgroupが自動削除される場合に備え、活動の専用管理範囲を確認完了まで維持する案とする。単なるサービス名・パスの不存在やsystemctlの終了コードだけでは確認としない。
- 60秒の解放猶予を超過、操作所有範囲／終結証拠不明、または必要な権限・計測を失った場合はRT-05のUNKNOWN／QUARANTINEDとする。別活動を開始しない。異常に終了したRuntimeの再起動だけで解除せず、先行要求と管理範囲の照合・承認済み復旧を外部実機検証経路で扱う。

ユーザーマネージャ方式の実機可否、親管理範囲の維持、停止ジョブの追跡方法と権限設定はホストのバージョンに依存する。公式systemd 255文書を基準に設計するが、実機バージョンは未確認。実際の仕様と合わなければ設計変更を行う。推論サービスも監督プロセスも公開サービスにはしない。

## 4. llama-server専用アダプタ

### 4.1 起動設定

単一モデル用起動。固定引数の論理設定: モデルファイル（-m）、識別用alias、--hostに実行ディレクトリ内のユニークな.sock、--parallel 1、--threads 2、--threads-batch 2、--ctx-size 2048、--device none、--n-gpu-layers 0、--no-context-shift、--no-webui。ローカルモデル以外のロード、モデルルータ、外部ツール・通信・トンネル機能は使用しない。環境変数等による設定上書きを防ぐ。固定版のオプションは資料で確認したが、実際のビルドでの適合性は未検証。

### 4.2 操作対応

| 操作 | アダプタ処理 |
| --- | --- |
| inspect | 固定manifest、ファイルハッシュ、CPU条件・空き資源、利用許可・能力を照合。 |
| LOAD | 所有する単一モデルサービスの起動、/healthのready確認、/propsのmodel_path・build_info・実効n_ctx・total_slotsを照合。読み取りのreadyポーリングだけを期限内で許可。 |
| INFER | 専門家固有のsystem指示と条件／評価対象を信用境界に沿って構成し、/apply-template、/tokenize、/completionを順に呼ぶ。各操作は同じサービス位置・operation_idに結び付ける。 |
| UNLOAD | 対象サービスの停止を要求し、開始／停止の終結・専用cgroupの空状態・クライアント終結・作業ソケット後処理を確認。 |
| request_stop / confirm_quiescent | HTTP処理と独立して対象サービスの停止を要求。上記UNLOADと同じ終結証拠を使用する。停止要求受付は証拠にしない。 |

初期の各推論で新しいサービス／ソケットと専用コンテキストを使い、固定モデルの再ロードを許容する。S2でもAのUNLOADが正常完了し解放を確認した後にBを開始する。S3はS2と同じ流れでM2を割り当てる。AのINFER正常受理後のG登録はRuntimeの責任であり、UNLOAD失敗による資源解放の判定と分離する。失敗時にGを保持してもBを開始しない（[RT-05 §5.1](internal-contract.md#5-要求の配送と状態)、RT-REV-R03 B案）。

### 4.3 HTTP契約

- privateなUNIXソケット専用のクライアントを用い、同一サービス内でのみ利用する。HTTPメソッドとURIは固定（GET /health, GET /props, POST /apply-template, POST /tokenize, POST /completion）。ネットワークURLやモデルパス等をLLM出力や制作条件から受け付けない。
- タイムアウトは単調時計の操作残時間以下。各HTTP要求・応答本文は最大256 KiBの初期案（展開済みバイト数、Body全体を無制限に読み込まない）。不正UTF-8、壊れたJSON、必要フィールドの欠落・重複・型不正、相関・設定不一致を拒否。固定APIの付加情報は無視し、必要フィールドを明示検証する。
- /apply-template: 当該専門家のsystemとuserメッセージのみにテンプレート適用。/tokenize: テンプレート適用後のpromptをモデル対応の特殊トークンとして解析し、BOS等はモデルの固定テンプレート・メタデータと照合して重複や欠落がない方式を採る。元の制作条件・評価対象が制御用トークン列を偽装できないよう、モデル固有の予約表記を検証する（モデル実体の取得後に予約表記・トークン化を確認）。
- /completion: 事前検証した単一トークンID列をそのままpromptとして送信する（文字列再トークン化なし）。入力＋384出力予算が実効コンテキスト以下であることを確認し、実装の境界挙動をテストする。n_predict=384、stream=false、cache_prompt=false、ignore_eos=false、追加stop文字列なし、temperature=0を初期候補とする。設定を暗黙に補正しない。temperature=0でも再実行の完全一致は合格条件としない。
- 正常応答は正常HTTP応答、単一オブジェクト、相関するモデル別名と確認済み実体の対応、実効設定、stop_type=eos、truncated=false、非空かつ8 KiB以下のcontentを要する。limit、none、想定外のword、切捨て、途中切断は正常成果物にしない。固定版の実際の戻り値型・tokens_evaluated等は模擬テストと実機の契約検証で確認する。
- HTTP／JSON応答はモデル実行結果の証拠の一部であり、プロセス終結の証拠ではない。HTTP接続を途中で閉じても、実行操作終了とはみなさない。

### 4.4 エラー対応

| 状況 | RT-05分類 |
| --- | --- |
| 実体のハッシュ・割当・実ロード不一致 | MODEL_MISMATCH |
| 機能／コンテキスト確認未対応 | CAPABILITY_UNSUPPORTED |
| 入力・出力上限超過 | LIMIT_EXCEEDED（出力切捨て・不正結果を正常扱いしない） |
| 空・形式・終了理由不正 | INVALID_OUTPUT |
| 空き資源／予算不足・確認済みOOM | RESOURCE_UNAVAILABLE |
| 起動・通信・API異常 | BACKEND_FAILURE |
| 期限切れ／取消 | DEADLINE／CANCELLED |
| 終了・所有資源の確認不能 | TERMINATION_UNKNOWN |

具体的なエラーはRuntimeの全体outcomeと解放状態から独立して記録する。HTTP成功でも成果物の条件を満たさない場合は失敗。エンジンの生ログ、私的コンテキスト、秘密・内部パス等は公開結果に含めない。

## 5. 固定シナリオ（初期フィクスチャ案）

史実の品質検証と連携テストを切り分けるため、架空の時代設定を作り、全段階で同じ共有条件・専門家指示を使用する。

- shared: 「架空の時代を舞台とする港町。夕方の市場。木造の店と行灯がある。電灯と自動車は存在しない。」
- A（生成専任、expert_id=creator）: 「指定された舞台の短い描写を日本語2～3文で作成する。共有条件を守る。」
- B（評価専任、expert_id=reviewer）: 「生成された描写を共有条件と照合し、日本語で整合する点・不整合点を簡潔に指摘する。描写を書き換えない。」
- Bのuser入力はsharedと生成物G（データとして区別）のみ。Aの固有指示・作業用文脈は渡さない。評価結果EはGと別の成果物として回収する。
- データ経路の合格判定はRT-03のS1～S3、RT-05の契約による。生成・評価本文の完全一致、評価が肯定的か否定的か、史実としての正解は合格条件にしない。明白な出力品質問題は実機結果の別項目に記録する。異常系・権限・文脈分離の証明は制御可能な模擬バックエンドで行い、実モデルの内容比較だけに依存しない。

## 6. 計測・初期設定

RT-06の暫定設定を初期検証の候補値として引き継ぐ。CPU2スレッド以下、1スロット、2048コンテキスト、384出力、活動900秒・通常操作300秒・解放猶予60秒、推論サービス予算4 GiB、ホストの利用可能メモリ5 GiB以上を開始条件の案とする。時間はミリ秒、メモリはbyteで記録。モデルハッシュ照合、ロード、推論、解放の時間を区別し、cgroupのピークメモリ、OOM情報、swap利用、利用可能ホストRAM等を取得可能な範囲で記録する。未取得はnull相当、推論速度・RAM必要量の実測はまだない。

## 7. 検証・残工程

- 本書はRT-07設計案であり、テスト仕様やテストコード、実装ではない。固定ビルド成果物・Rustバージョン／Cargo.lock・モデル実体・実機権限・cgroup適合性を確認する後続工程が残る。
- 承認後、依存関係とビルド準備、番号付きテスト仕様（入力・権限・通信・相関・モデル切替・文脈・期限・異常停止・解放確認・資源・結果の正常／異常系、S1～S3を対応付け）、テストコード、プログラム実装の順に進める。単体ステートメント／分岐カバレッジ100%を計測する。
- VMでの初回導入・実行には別途承認を得る。AZ-05既存固定probeと要求／解放契約は変更せず、専用固定検証経路を別途設計する。main・Studio AIは変更しない。

## 参照資料

- [RT-05 内部契約](internal-contract.md)／[RT-06 選定](backend-selection.md)
- llama.cpp固定ソース：[CMakeLists.txt](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/CMakeLists.txt)、[ggml/CMakeLists.txt](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ggml/CMakeLists.txt)、[tools/server/CMakeLists.txt](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/tools/server/CMakeLists.txt)、[ビルド文書](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/docs/build.md)、[サーバ仕様](https://github.com/ggml-org/llama.cpp/blob/v1.2.0/tools/server/README.md)
- [reqwest blocking ClientBuilder](https://docs.rs/reqwest/latest/reqwest/blocking/struct.ClientBuilder.html)、[serde](https://docs.rs/serde/latest/serde/)、[serde_json](https://docs.rs/serde_json/latest/serde_json/)、[sha2](https://docs.rs/sha2/latest/sha2/)
- systemd公式v255：[systemd-run](https://www.freedesktop.org/software/systemd/man/255/systemd-run.html)、[systemd.service](https://www.freedesktop.org/software/systemd/man/255/systemd.service.html)、[systemd.kill](https://www.freedesktop.org/software/systemd/man/255/systemd.kill.html)、[リソース制御](https://www.freedesktop.org/software/systemd/man/255/systemd.resource-control.html)
- [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [推論エンジン・初期モデル選定](backend-selection.md) > バックエンド詳細設計
