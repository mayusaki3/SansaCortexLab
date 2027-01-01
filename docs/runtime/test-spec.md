[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [内部インターフェース・状態制御](internal-contract.md) > 最小AI実行環境・テスト仕様

# 最小AI実行環境・テスト仕様

状態: RT-08 テスト仕様承認済み（利用者の「進めて」により承認、2026-12-27 JST。承認時点の全項目未実施）。2026-12-30 JST、RT-REV-R03 B案に基づくRT-U19／I02の合格条件を明確化。2027-01-02 JST、RT-T05-02でU19のテストコードを追補、[固定runner再検証準備PASS](../../verification/runtime/test-first-evidence/t05-02-result.md)（218件BLOCKED、製品未実装）。RT-T05-04でI02-024～026とI系観測・coverage gateを追補し[固定runner再検証準備PASS](../../verification/runtime/test-first-evidence/t05-04-result.md)（I74全BLOCKED）。現行単体722、結合74、計796。製品実装・実測coverageは未実施。

## 1. 適用範囲・合格基準

[RT-03](requirements.md)、[RT-04](basic-design.md)、[RT-05](internal-contract.md)、[RT-06](backend-selection.md)、[RT-07](backend-design.md)をテストの正本とする。[ビルド準備](build-preparation.md)に従う。初期の単一活動・逐次推論・固定Route、S1～S3を対象とし、専門家の知的品質、モデル改変、分散、永続記憶は合格条件に含めない。テスト番号は実行時結果およびテストコードと対応させる。

| 分類 | 目的 | 実行環境 |
| --- | --- | --- |
| P | ビルド・依存・計測前提の準備試験 | 独立ビルド環境 |
| U | 共通Runtimeの単体試験 | 模擬Backend・仮想時計等 |
| A | llama.cppアダプタ・監督の単体試験 | 模擬HTTP、OS、ファイル、時計等 |
| I | 結合試験 | 模擬Backend実装・実UNIXソケット、独立した安全なOS試験環境 |
| V | 実機事前条件／実モデル契約の確認 | 別承認の固定AI検証経路 |
| S | RT-S1～S3の実モデル実証 | 既存Azure CPU VM、各段階別の承認 |

全単体の行・region・関数・分岐100%と実行箇所の網羅を[計測方針](build-preparation.md#4-coverage方針試験仕様に共通)に従い検証する。テスト項目の網羅率とコードカバレッジは別である。実機未実施の項目を模擬試験結果でPASSにしない。未実行・不合格・測定不能は区別する。

## 2. 共通フィクスチャ・記法

- expert A=creator（GENERATEのみ）、B=reviewer（EVALUATEのみ）。M1/M2はRT-06の正式ファイル識別と期待SHA-256。模擬試験用指紋（F1、F2）は実物を示す値ではない。固定RouteはA→B/EVALUATE、root→A/GENERATEのみ。S1はA、S2はA/B=M1、S3はA=M1/B=M2。
- 共有条件・専門家指示はRT-07 §5。模擬Gの例「夕暮れの市場に行灯がともる。木造の店に品物が並ぶ。」、Eの例「木造の店と行灯は条件と整合する。」。否定評価フィクスチャも使用する。A/B私的情報に異なる識別文字列を置き、正しいデータ境界を検査する。
- 仮想時刻を明示操作し、待機時間に実CPU推論時間を使わない。初期の通常期限300秒・活動900秒・解放猶予60秒は設定値として検査し、仮想時刻のdeadline-1ms、deadline、deadline+1msを使う。実時間試験は有限の外側監督期限を持つ。
- 正常な模擬Backendは要求ID・使用モデル・LOAD/INFER/UNLOADの記録と終結証拠を返す。異常は各テストの指定位置で注入し、未確認状態を正常に補完しない。無関係な状態・ID・プロセスを変更していないことも記録する。
- 表の「各」は各入力を独立のケースとして実行し、実装時に例えば RT-U01-01 のような一意な接尾番号を付ける。境界値の各値、異常の各種類、各操作の組合せを独立に記録する。
- バイト数の境界はUTF-8のバイトで判定（ASCIIとマルチバイトの各ケース、上限を跨ぐ文字を含む）。トークン列の境界は実効コンテキスト設定で検査。模擬の実モデル識別は実機の証拠に使わない。
- 略記: outcome/release。CONFIRMEDは実行・解放証拠が揃う場合のみ。特に異常注入がCONFIRMEDを期待するケースでは、別途正常な停止・解放証拠を与える。疑義が残る場合は常にUNKNOWN/UNKNOWN。

## 3. 準備試験

| テスト番号 | 操作・入力 | 合格条件 |
| --- | --- | --- |
| RT-P01 | 独立OS、ツールチェーン、CPU、実際の版を照合 | 実体がmanifestと一致。欠落や違う版では固定ビルドを開始しない。 |
| RT-P02 | 直接版と実推移依存、features、lock、checksum、ライセンス、既知の脆弱性確認 | 全依存を照合、未解決の重大な問題なし。yank・不一致・取得不能を記録し採否保留。 |
| RT-P03 | 確認用crateのstableビルドとlocked/frozen再ビルド | 解決の変更なし。UNIX socket・固定HTTP・JSON厳格解析とSHA-256の必要APIを確認。 |
| RT-P04 | coverage既知の片側／両側分岐を別々に実行 | 片側は不合格、両側と全実行箇所は合格。計測対象、branch母数、未実行数を確認。 |
| RT-P05 | llama.cpp固定commit、CMakeCache、コンパイル命令、バイナリ照合 | RT-07設定・対象CPU・依存の適合をビルド記録で照合、想定外の機能なし、版/helpとhashを記録。VM適合の最終判定はV01。 |

## 4. 共通Runtime単体試験

| テスト番号 | 入力・条件（各を個別実行） | 合格条件 |
| --- | --- | --- |
| RT-U01 | expert/model/backend ID: 1、64、0、65文字、空白、記号、非ASCII、同種重複、大小文字違い | 有効形式のみ許可、重複拒否、大小区別。 |
| RT-U02 | Expertの役割: Gのみ、Eのみ、両方、空、未知、未登録モデル | 正当な集合・割当のみ受理。 |
| RT-U03 | Model設定: 無効、利用禁止、未知backend、テキスト/分離能力なし、版なし | 設定不正・モデル不在・能力不適合を明示、推論開始なし。 |
| RT-U04 | S1正常、S2同一モデル、S3別実体、S2別ID、S3同一実体別名、同じexpert_id、固定Route不備 | 正当構成のみ受理。モデル名だけでS3成立にしない。 |
| RT-U05 | activity/request/artifact/operation IDの開始、連番、上限u64、加算失敗、別活動/別実行 | 0・巻戻り・再利用なし、境界超過拒否、組で相関。 |
| RT-U06 | 活動受付後に設定変更要求、同時活動、推論枠BUSY/QUARANTINED | スナップショット不変、他活動はREJECTED/NOT_STARTED、所有中の資源に干渉しない。 |
| RT-U07 | 制作条件と専門家指示、各4095/4096/4097 byte、空、空白、不正UTF-8境界 | 有効上限内のみ受理、拒否時はBackend.beginなし。 |
| RT-U08 | G/E各8191/8192/8193 byte、空、空白、不正UTF-8、構成合計32767/32768/32769 byte | 不正成果物を登録せず、過大な入力は拒否、切捨てなし。必要なら契約境界単体で合成入力を使用。 |
| RT-U09 | 有効なroot許可とA→B、別送信者・宛先・役割・未登録Route・root偽装 | 完全一致以外拒否。拒否は配送・件数消費なし。 |
| RT-U10 | targetなし/未知/別活動/評価物/不正所有者/共有不可、生成要求に評価target | 評価は正規Gだけ、誤った参照・入力制約違反を拒否。 |
| RT-U11 | parentありのroot、不正parent、別活動、終了済みparent、受信者が親系列に存在 | 正しい親系列だけ受理。循環はCYCLE_DENIED。 |
| RT-U12 | S1総数/深さ1、S2/S3 2、総数と深さ各上限丁度と上限超過を独立に注入 | 拒否後にBackend呼出し・予算消費・自動再試行なし。応答は件数に加算しない。 |
| RT-U13 | 正常応答、未知ID、重複、別実行/活動、逆方向、誤った成果物、終了済み、誤った主体 | 正常だけ一度相関。R1解除を重複させず、新規呼出ししない。 |
| RT-U14 | Aの入力、Bの入力を観測、A/B私的文字列、前活動の状態、評価対象G | Bはshared・G・B指示のみ。A私的情報と他活動Contextは混入なし。 |
| RT-U15 | LLMがコマンド、Route、ID、モデルパスのような文字列を返す | データとして扱う。権限・固定Route・OS操作・実モデル割当・識別子は変わらない。 |
| RT-U16 | G/E登録、target相関、評価本文に別ID・書換え指示・否定評価 | G不変、Eは独立の評価Artifact、対象IDはRuntime側で確定。否定意見だけでシステム失敗にしない。 |
| RT-U17 | S1正常 | 1回のLOAD→INFER→UNLOAD、Gのみ、A成功、SUCCESS/CONFIRMED。 |
| RT-U18 | S2/S3正常 | R1→R2→R1応答、WAITING_CHILD中に枠なし、A解放後B開始、各モデル指紋とG/Eの相関、追加推論なし。 |
| RT-U19 | A/Bのinspect、LOAD、INFER、UNLOAD各異常、開始した可能性あり/なし | 実登録snapshot・受理event・実呼出しの順序と最終Gを照合、後続禁止、Aの失敗時予定されるBはSKIPPED／NOT_EXECUTED。AのINFER正常受理・G登録後のUNLOAD失敗時も同一のGのみ部分保持（未受理・不正Gは登録しない）。B失敗時は既存のGのみ部分保持。通常のUNLOAD異常は解放確認済みFAILED／CONFIRMED、未確認UNKNOWN／UNKNOWN・QUARANTINED。原原因保持。 |
| RT-U20 | 実行前取消、実行中取消、WAITING_CHILD・最終確定前取消、確定後取消 | 確定前は新規処理停止、必要時停止要求と解放確認、CANCELLED/CONFIRMED等。確定後は結果不変。 |
| RT-U21 | 期限前/等値/超過、各操作/活動/結果受理/全体確定、同時取消 | 境界等値はTIMED_OUT、同時取消でも期限優先。後着成功を成果物にしない。 |
| RT-U22 | 期限値1/最大/0/最大+1ms、活動残時間超の操作期限、解放猶予1/300000/0/300001ms | 正の許可範囲、残時間以下。設定不正は拒否、オーバーフローで期限延長なし。 |
| RT-U23 | poll中の停止、停止受付・遅着開始、停止失敗、解放猶予前/等値/超過、終結証拠欠落 | 受付だけでは解放しない。猶予一度、延長なし、証拠不足はUNKNOWN/UNKNOWN・QUARANTINED。 |
| RT-U24 | UNKNOWN後の次活動、Runtime再起動のみ、照合不足の復旧 | 自動再利用禁止。後続復旧確認の責任境界を保持。 |
| RT-U25 | 全予定タスクの成功/一部失敗/未実行、必須Artifact欠落、相関誤り、最終解放不明 | SUCCESSは全条件とCONFIRMEDが揃う場合だけ。UNKNOWN優先し元の原因を保持。 |
| RT-U26 | 結果の時間、メモリ、ストレージ値、0と未取得、秘密/私的文脈/生エラー | 単位と対象明示、未取得は0でない、公開記録に不許可情報なし。 |
| RT-U27 | 別のBackend代替実装、同じS2/S3設定と結果契約 | Runtime/Routerにllama.cpp固有分岐なし。同じ処理と相関、失敗・停止契約も同じ。 |

## 5. バックエンド・監督単体試験

各模擬OS/HTTP入力に対し、外部操作履歴を検査する。A01～04の既定原因分類は[補強計画 §3.5](test-reinforcement-plan.md#35-r05-原因分類承認済みの粒度)に従う。RT-T05-03のA06-014/015を追加し、独立した時刻・操作・完了証拠・枠遷移の相関を先行テストに反映。[固定runner再検証](../../verification/runtime/test-first-evidence/t05-03-result.md)は準備PASS（A系362件BLOCKED、Iの追補は後段）。RT-A01～A06/A18～A23も製品コードのカバレッジ母数に含める。

| テスト番号 | 入力・条件 | 合格条件 |
| --- | --- | --- |
| RT-A01 | 正常manifest、欠落、誤SHA、異なる版、版/配布物識別不一致 | 実物一致のみ採用、異常は開始拒否。 |
| RT-A02 | 通常ファイル、symlink（ファイル/途中ディレクトリ）、ディレクトリ、管理ルート外、書換え可能な経路、途中取得ファイル、読取り失敗 | 許可済みの不変実体以外を使用しない。 |
| RT-A03 | SHA-256既知ベクトル（空、abc、複数読取りブロック）、1 byte変更 | 独立した既知期待値と一致、不一致を拒否。空ファイルのハッシュ計算成功と有効モデルは区別。 |
| RT-A04 | CPU/依存確認不一致、GPU設定、RAM5 GiB-1/丁度/+1、必要ディスク不足、取得不能値 | 開始条件不一致は拒否。不明を充足扱いしない。 |
| RT-A05 | systemd user manager、cgroup v2/memory、専用範囲、固定ユーザー、実効制限あり/なし | 必須条件不足ならサービスを作成しない。非特権・認証情報なし。 |
| RT-A06 | 固定service名/引数/環境、未許可の一般名キー・許可キー上書き（014/015）、新規/衝突/不明ユニット、予算、残時間 | 固定argvのみ、起動環境の信頼済みキー・値の完全集合（重複なし）、外部文字列注入不可、名前再利用拒否。独立監督の上限とメモリ制限を確認。 |
| RT-A07 | 正常起動後ready、準備中→ready、health異常・無応答・期限到達 | 読取りready pollのみ許可、期限内に終了。不正および非readyをLOAD成功にしない。 |
| RT-A08 | propsのmodel_path/build_info/n_ctx/slotsと実unit識別・cgroupの正常/各不一致/不明 | 全一致のみLOAD成功、起動CLI成功だけでは不足。 |
| RT-A09 | 固定UNIX socket/HTTP1、任意ネットURL、redirect、proxy設定、切断、外部由来パス | 固定入力以外拒否、proxy/redirect/retryなし、許可外通信なし。 |
| RT-A10 | HTTP本文262143/262144/262145 byte、Content-Length欠落/虚偽、分割読取り、切断、エラーstatus | 新たな読取り領域を無制限に拡張しない。超過/不完全/失敗を拒否。 |
| RT-A11 | 必須JSON項目の欠落・重複（同値/異値）・型違い・null、余分なキー、非UTF-8、不正JSON、末尾データ、配列 | 各APIの必須項目を型付き検証。未知付加情報のみ許容、異常拒否。 |
| RT-A12 | 固定テンプレート、A/B別のsystem/user、予約表記、BOS/EOSの欠落/重複、実データ内制御トークン | 許可対象のみ、レシピ不一致・制御表記偽装はINFER拒否。モデル実体のレシピはV03で確定。 |
| RT-A13 | tokenizeの有効列、空/負数/非整数/範囲外ID、入力1663/1664/1665 tokens（出力384、ctx2048） | 有効列のみ、入力+384が2048超は拒否。検査済み列そのものを送信、再tokenizeなし。 |
| RT-A14 | /completion要求の項目を観測 | promptは単一のID列、n_predict=384、stream/cache_prompt/ignore_eos=false、追加stopなし、temperature=0候補、暗黙補正なし。 |
| RT-A15 | completion正常、model mismatch、設定不一致、stop_type=eos/limit/none/word/未知、truncated=true | 正常契約だけ成功。切捨て・上限・不明を成果物にしない。 |
| RT-A16 | content=空/空白/不正UTF-8/8191/8192/8193 byte、JSON不完全、tokens_evaluated等の不一致 | 正常条件＋非空上限内のみ認める。actual APIの項目はV03で照合、不適合を無視しない。 |
| RT-A17 | 各APIの期限前/到達、取消、遅着、応答接続切断・no retry | 期限以下の通信設定、独立停止監督が動作、結果を採用しない、切断だけで終結扱いしない。 |
| RT-A18 | A/B同一・別モデル、UNLOAD前後の開始要求、古いPID/ソケット/InvocationID | 新規の専用service/socket。先行UNLOADの完全証拠受理・READY・解放報告後の実順序でのみ次LOAD。 |
| RT-A19 | 正常停止・起動/停止ジョブ未完・遅着起動・生きた子プロセス | 全ジョブ終結・所有範囲populated=0等・クライアント終了・後処理の実完了が揃い、所有・時刻・順序を独立観測して猶予末端未満にのみCONFIRMED／READY／報告。 |
| RT-A20 | cgroupパス消失、親slice消失、サービス名不存在、所有証拠不明、cgroup.events異常 | 不存在またはCLI成功だけで解放しない。証拠不足UNKNOWN。 |
| RT-A21 | supervisorの失敗、CLI応答待ち・HTTP待ち、停止受付のみ、cleanup猶予切れ | 独立監督の期限応答を保ちUNKNOWN、枠隔離、再開始なし。遅着処理は同一所有・操作への再停止と最新証拠の観測対象。原原因をcleanup errorと分離。 |
| RT-A22 | OOM、空きRAM不足、swap設定不備、記録不能、ホスト/プロセス値、キャッシュ | 資源不足と異常を明記、OOMと単なる通信異常を混同しない。メモリ・swap・時間単位と未取得値区別。 |
| RT-A23 | socket/予約資源後処理失敗、完全終了、他活動/無関係cgroup | 所有対象だけに固定操作。後処理不明時UNKNOWN、無関係プロセスを停止しない。 |

## 6. 結合試験

| テスト番号 | 操作 | 合格条件 |
| --- | --- | --- |
| RT-I01 | Runtime＋模擬BackendでS1/S2/S3 | 実際の型・インターフェースを通るR1/R2/G/E/モデル相関・Context分離・処理順。 |
| RT-I02 | 異常応答・入力・評価失敗・期限・解放不明、AのINFER正常受理後のUNLOAD異常（解放確認済み／未確認）を各注入 | U19～U25の全体outcome、部分成果物、停止、次活動拒否がモジュール境界でも成立。AのUNLOAD異常では同一Gの部分保持、B未配送・SKIPPED／NOT_EXECUTED、評価Eなし、原原因と解放状態を個別に確認する。 |
| RT-I03 | 実UNIX socketで模擬HTTPサーバ、正常5 endpoint、redirect/分割/超過/切断/遅延の各例 | 実クライアントの固定URI、HTTP1、タイムアウト、本文上限、無再試行、相関。外部TCPサービスを立てない。 |
| RT-I04 | 独立した安全なLinux試験環境で固定の無害なテストプロセスと子プロセスをsystemdで開始・停止・異常停止 | 開始・停止ジョブ、所有scope・実効制限、populatedと子プロセス終結を実測確認。外部の無関係なプロセスに影響しない。必要機能がない環境では未実行／評価保留。 |
| RT-I05 | 起動遅延、監督中断、通信中断、終了証拠欠落を模擬または隔離したI04環境で検証 | 誤ったCONFIRMEDなし、終了未確認の枠隔離。強制中断からの外部復旧の実機検証は別途設計。 |
| RT-I06 | stableと計測用toolchainで同一単体テスト、全自作ファイルの計測 | 同じテスト条件で正常、単体別カバレッジ100%と母数・未計測状態を確認。既存AZ-05回帰は別に実行し影響なしを確認。 |

## 7. 実機確認・実モデル実証（別承認、未実施）

専用固定AI実行経路の外部設計・試験・承認後に実施する。AZ-05の固定probe・要求／解放記録・Workflowを変更しない。Azure操作とRuntime内の解放状態を別管理し、開始前・終了後にVM状態を確認する。チャットへの結果回収契約・VM異常停止時の復旧については別文書で規定し追加番号を付ける。

| テスト番号 | 操作 | 合格条件 |
| --- | --- | --- |
| RT-V01 | CPUフラグ・RAM/ディスク・OS/libc/systemd/cgroup・実効ユーザー権限、対象バイナリ照合 | デプロイ前に期待条件を満たす。用意できない場合は実行中止・別承認。 |
| RT-V02 | M1/M2取得・固定リビジョン・サイズ/hash・ライセンス照合と保護領域導入 | RT-06期待SHA-256一致、未完/書込み可能な実体は利用しない。 |
| RT-V03 | 各モデルで固定API実応答・chat template、予約表記、BOS等、token ID列渡し、境界、終了情報を確認 | RT-07との一致。モデルごとの実際のレシピと検証項目を固定し、差異は修正案・承認後再試験。仕様未確認状態でS1～S3を実行しない。 |
| RT-V04 | 各モデルで実サービス開始/停止、専用cgroup・資源値、socketの後処理確認（承認済みの無害な条件） | プロセスとVMの終了確認を区別。未確認なら次段階禁止。 |
| RT-S01 | S1: A=M1で固定描写を生成 | 実体照合済みのM1による一推論、非空正常G、R1相関、SUCCESS/CONFIRMED。評価なし。 |
| RT-S02 | S2: A=M1、B=M1で同じ条件と評価依頼 | 別専門家・別サービス/Context、同一実体モデル、R1/R2/G/Eの相関、A解放後B、SUCCESS/CONFIRMED。 |
| RT-S03 | S3: A=M1、B=M2、S2と同じ役割／ルート／指示 | 実使用の異なるモデル指紋、同一通信契約、R1/R2/G/E相関、SUCCESS/CONFIRMED。 |

段階ごとに合否・解放・次回許可を確認。出力の同一性や内容が肯定的であることは技術合格条件でない。舞台設定逸脱、日本語の不自然さ、評価の根拠・誤り等は品質観察欄に別記し、評価精度を保証しない。時間・メモリ・swap・CPU等は測定可能な範囲で記録し、計測不能は明記。初期設定が実測で不適切な場合は勝手に緩和しない。

## 8. 要件追跡表

| 要件 | 主な試験番号（RT-接頭辞略） |
| --- | --- |
| RT-R01 共通推論入口 | U17～19,U27,A07～17,I01,I03,S01～03 |
| RT-R02 モデル管理 | U03～04,A01～04,A08,V02～03,S01～03 |
| RT-R03 専門家の独立性 | U01～06,U14,U18,I01,S02～03 |
| RT-R04 コンテキスト分離 | U06,U14,U18,A12,A18,I01,S02～03 |
| RT-R05 共通通信 | U05,U09～13,U18,U27,I01～02,S02～03 |
| RT-R06 通信権限・実行制御 | U02,U09～12,U15,A05～06,A09,I02～05 |
| RT-R07 異常系・終了制御 | U06,U11～13,U19～25,A07,A17～23,I02～05,V04 |
| RT-R08 資源管理 | U06,U18,U22,A04～06,A18～23,I04,V01,V04,S01～03 |
| RT-R09 生成・評価分担 | U02,U04,U09,U14,U16～18,I01,S02～03 |
| RT-R10 生成・評価結果区別 | U10,U13,U16,U18～19,U25,I01～02,S02～03 |
| RT-R11 実行記録・検証可能性 | U05,U16,U25～26,A01,A08,A22,P01～05,I06,V01～04,S01～03 |
| RT-R12 検証経路・実行境界 | A05～06,A09,A19～23,I04～06,V01～04,S01～03、および後続外部経路の追加試験（未設計） |

### RT-T05-04: I追加ケースと独立証跡条件

2027-01-02 JST、利用者の承認により既存I01～06の条件を[補強計画](test-reinforcement-plan.md)に従い追補する。既存71番号の条件・意図を維持する。

| 番号 | 刺激 | 合格条件 |
| --- | --- | --- |
| RT-I02-024 | AのINFER正常受理後UNLOAD失敗、解放確認済 | Gが受理後UNLOAD前に1回だけ登録され、同一Gのみ保持。B未配送、SKIPPED/NOT_EXECUTED、Eなし、FAILED/CONFIRMED、READY、原原因保持 |
| RT-I02-025 | 024の解放未確認、次要求 | 同一Gのみ保持、B未配送・未実行、Eなし、UNKNOWN/UNKNOWN、QUARANTINED、原原因保持、次要求REJECTED/NOT_STARTED、Backend.beginなし |
| RT-I02-026 | Bの応答expertのみ改変、その他正規 | RESPONSE_MISMATCH、同一Gのみ保持、Eなし、B追加実行なし、FAILED/CONFIRMED、READY |

I01/I05はowner・operation・時刻／実順序・全終結証拠とREADY/報告/次処理の因果を独立観測、I02は実登録Gと生応答改変・配送・予算を確認する。I03は生通信と独立単調時計、I04は事前固定の実環境driver・PID起動時刻等を照合（前提不足はNOT_RUN）、I06は単体722名の完全一致・独立承認inventoryと同一run証拠hashを必須とする。詳細は[先行作成 §12](test-implementation.md)。実環境とカバレッジはこの工程では未実施。

## 9. 結果記録と次工程

テスト番号（パラメータ別接尾番号含む）、対象commit、ビルドmanifest、入力fixture、期待・実測結果、判定（PASS/FAIL/NOT_RUN/BLOCKED）、時刻、証跡への参照を保持する。適用外と未実施を混同しない。秘密・不必要な内部推論情報を保持しない。外部公開用結果は別途契約。

RT-08承認済み。2026-12-27 JST、[RT-P01準備試験結果](../../verification/runtime/build-preparation/p01-result.md)は初回FAIL、検査修正後PASS。[RT-P02結果](../../verification/runtime/build-preparation/p02-result.md)は初回のpreflight検査不備でFAIL、厳格再検証でPASS。[RT-P03結果](../../verification/runtime/build-preparation/p03-result.md) は初回PASS（固定stable、locked/frozen別targetで各17ケース、依存83＋fixtureのコンパイル、入力hash不変）。2026-12-28 JST、[RT-P04結果](../../verification/runtime/build-preparation/p04-result.md) は初回のHTML証跡検査FAIL、修正後PASS（片側分岐1/2を不合格、両側2/2・全4指標100%を合格、4種の測定異常を区別）。[RT-P05結果](../../verification/runtime/build-preparation/p05-result.md) は初回隔離経路検査FAIL、検査修正後全7番号PASS（固定CPUビルド、ELF/依存・CLI・証拠確認）。準備試験P01～P05完了。利用者承認により[テストコード先行作成](test-implementation.md)を開始し、[RT-T01結果](../../verification/runtime/test-first-evidence/t01-result.md)でU01～U08の142独立テストを登録・固定Rustでコンパイル・収集、fixture 5件PASS、gate control 7件PASS。製品接続未実装のため142件全BLOCKED（製品アサーション未実行、合格0、coverage未測定）。[RT-T02結果](../../verification/runtime/test-first-evidence/t02-result.md)でU09～U27の218独立テストを登録・固定環境でコンパイル・収集、fixture 6件、gate control 7件PASS。218件全BLOCKED。RT-T01/02でU01～U27の27番号・計360件（全BLOCKED、製品アサーション未実行、coverage未測定）。[RT-T03結果](../../verification/runtime/test-first-evidence/t03-result.md)でRT-A01～A23の最終360独立テストを固定環境でコンパイル・収集、fixture6、gate7 PASS、全BLOCKED（初回359件PASS、刺激強化後再検証）。U/Aの全50番号・計720件。製品assertion未実行、coverage未測定。[RT-T04結果](../../verification/runtime/test-first-evidence/t04-result.md) で I01～I06の71独立結合/計測テストコード・実UNIX試験器・固定親子プロセスfixture・実測coverage証拠gateを整備、固定環境でコンパイル・収集、fixture6、未接続判定gate7、coverage対照19 PASS、71件全BLOCKED。U/A/I全56親番号・計791件。製品assertion／coverage、実systemd、AZ-05回帰、V/Sは未実施。統合レビューとその承認が次工程。全対象テストコードの作成・レビューと実装前確認→製品実装→単体・結合検証→別承認の実機検証の順。ビルド準備の不足や実際のAPI/OS契約の差異が判明したときは該当する設計と試験をレビューし、勝手に仕様を変更しない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [内部インターフェース・状態制御](internal-contract.md) > 最小AI実行環境・テスト仕様
