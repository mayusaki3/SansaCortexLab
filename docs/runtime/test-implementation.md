[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > Runtimeテストコード先行作成

# Runtimeテストコード先行作成

状態: 利用者の進行承認（2026-12-28 JST）。RT-08の番号と合格条件を変更しない。

## 1. 作成順序と境界

[RT-05内部契約](internal-contract.md)、[RT-07詳細設計](backend-design.md)、[RT-08テスト仕様](test-spec.md)が正本。準備試験RT-P01～05 PASS後、テストコードを段階的に作る。最初のRT-T01でU01～U08（識別・設定・上限・実行入口）の具体的なテストを独立したRustテスト専用crateに作成する。次にU09～U27（通信・状態・終了）、A01～A23（adapter/監督）、I01～I06（結合・計測）を整備し、全対象のテストコードのレビュー・確認完了後に製品コードの実装へ移る。V/Sは別承認・実機の段階とする。今回製品コード、Azure、実モデル、Studio AI、mainは対象外。

## 2. テストの責任分界

- [contract-tests](../../verification/runtime/contract-tests/Cargo.toml)は標準ライブラリだけのテスト専用crate。固定Rust 1.101.0、--frozen、独自の依存なしCargo.lock。RT-P02の製品候補依存lockを変更・代替するものではない。
- `tests/support/mod.rs`は刺激・記録・固定フィクスチャ。生のID、役割、入力bytesは無加工で渡す。F1/F2は模擬指紋。専門家指示・共有条件・正常G/EはRT-07/08に従う。fixture生成処理は製品の検証ロジックを持たない。
- `tests/support/target.rs`はテスト側の接続点で、現状は全入口が明示的に `RT_BINDING_UNAVAILABLE` で停止する。製品APIや実装ではない。後続の製品実装時に実インターフェースへ結線し、実際の戻り値、記録用Backend、状態・資源観測に基づきtest observationへ変換する。期待値、テスト番号、期待エラーなどは接続点へ渡さない。接続点で入力の妥当性判定、ID生成、エラー補正、結果の合成、成功を返す模擬Runtimeを作成しない。
- `tests/runtime_u01_u08.rs`に製品の期待値をアサーションとして置く。正規入力、異常入力を独立したRust #[test]として登録する。期待結果とactualを比較するテストであり、テスト専用型は製品のAPI名・内部データ表現を固定しない。実装時は論理契約とテストを維持し、接続点の適合をレビューする。
- テストに必要な入力境界（不正UTF-8を型変換前に渡せる入口）、IDカウンタのテスト専用seed、進行中の停止可能な決定論的同期点、記録用Backendは製品実装のテスト可能性のための要求。一般利用APIからのseedや内部状態書換えを許可しない。模擬Backendは実際の開始/停止操作履歴を捕捉し、終結証拠を明示提供する。テスト側で実結果を算出してはならない。
- 受理可否を示すだけの登録検査と、実行入口での前提検査を区別する。RT-U03では利用可否・能力を独立模擬値として供給する。RT-U06は既存活動を明示的な同期点で保持して競合操作だけの影響を比較し、RT-U07/08は正常終結を返す模擬Backendを用いる。不正GのときB未開始、不正EのときG部分保持、入力不正時は全Backend.beginなしを検査。合計32KiBは個別項目上限と独立に、すでに構成したテキストの合成値で検査する。
- エラー分類が設計で一意に規定された場合はその値を、エラーの分類の粒度が未確定の入口検査はRT-05の限定された適合分類を許容する。拒否の有無・無操作・相関の合格条件を緩めない。製品実装時に分類を確定し、必要な修正は承認済み仕様と照合する。

## 3. RT-T01の番号対応

[case-index.json](../../verification/runtime/contract-tests/case-index.json)がサブ番号と実行テスト名の対応。次の件数はテストコードの件数であり製品テスト合格数ではない。

| 元番号 | サブ番号 | 件数 | 観測対象 |
| --- | --- | ---: | --- |
| RT-U01 | 001～033 | 33 | 3種IDごとの長さ、文字、重複、case、戻り値のID集合 |
| RT-U02 | 001～007 | 7 | 役割、許可集合と割当、未知役割・モデル、開始なし |
| RT-U03 | 001～009 | 9 | 模擬モデル実体の利用可否、能力・指紋、開始なし |
| RT-U04 | 001～011 | 11 | S1～3正常割当、同一／別モデルID、別名同指紋、担当・Route不備 |
| RT-U05 | 001～016 | 16 | 4種IDの開始・連番・最大値/枯渇、実行/活動のスコープ、子ID分離 |
| RT-U06 | 001～005 | 5 | 指示/割当変更、競合活動、BUSY/QUARANTINED、先行所有者不変 |
| RT-U07 | 001～033 | 33 | shared/A/B指示の4095/4096/4097 byte、ASCII・UTF-8、空/空白/不正UTF-8、原文保持 |
| RT-U08 | 001～028 | 28 | G/Eの8191/8192/8193 byte、空/空白/不正UTF-8、部分結果、構成合計32767/32768/32769 byte、原文保持 |
| 合計 | | 142 | |

RT-T01ではU09～U27、A/I/V/Sはコード作成対象外。製品カバレッジは未測定。テストコード項目数を製品コードのカバレッジ100%と混同しない。

## 4. RT-T01実装前確認手順

| 番号 | 実行内容と判定 |
| --- | --- |
| RT-T01-01 | RT-P01固定runner image、9実行物hash、libc、Rust 1.101.0 commit/host照合。 |
| RT-T01-02 | 依存なしcrate、固定lock、metadata、入力hash確認。 |
| RT-T01-03 | 空targetで cargo test --frozen --no-run（当該test target）成功。製品コードは含まない。 |
| RT-T01-04 | --list 全142番号＋5 fixture control を完全照合。 |
| RT-T01-05 | fixture control RT-T01-H01～05（境界長、UTF-8、ID、生のシナリオ、構成合計）全成功。実製品向け142件は全件個別に欠落接続点のmarkerで停止。exit 101かつ全個別結果・panicを照合、製品判定BLOCKED、assertion実行0。想定外の失敗・成功・未収集は準備FAIL。 |
| RT-T01-06 | 結果検査gateの陽性1/陰性6（無関係panic、誤成功、欠落、重複marker、exit不一致、総数不一致）を確認。入力hash不変と証跡保存。 |

[検証Workflow](../../.github/workflows/runtime-test-first.yml)はdevelopの固定要求ファイル変更pushのみで起動。contents read、Azure OIDCなし、依存なしcrateの--frozen実行、モデルや外部サービス不要。テストの赤結果を製品FAILやPASSとせずBLOCKEDとして保存する。固定テストの収集/コンパイル/fixture/証跡gateの準備試験のみPASS可能。製品実装後は実テストを通常の成功基準で実行し、RT-08に従い単体の行・region・関数・分岐100%と測定漏れを確認する。

## 5. 実装前確認結果

[RT-T01-001結果](../../verification/runtime/test-first-evidence/t01-result.md) PASS（準備試験のみ）。142件の全番号・名称が収集結果と一致、fixture 5件、gate control 7件PASS。142件は接続点の未実装markerで個別に停止、BLOCKED（製品合格0・coverage未測定）。固定P01環境・Rust 1.101.0、--frozen・依存0・入力hash不変、証跡ZIPと内部13ファイルを照合。警告6件は未接続のため使用されない観測型・操作フィールド等および正常フィクスチャの未使用引数。実結線時に警告を再評価する。この結果の次工程としてU09～U27を追加した。製品実装はまだ開始しない。

## 6. RT-T02: U09～U27の通信・状態・終了テスト

[contract-tests-u09-u27](../../verification/runtime/contract-tests-u09-u27/Cargo.toml)を独立した依存なしテスト専用crateとして追加し、RT-T01のcrateおよび実行証跡を変更しない。RT-T01の刺激型と固定フィクスチャをソース参照で再利用する。テスト専用の型・操作入口は製品APIの名称を固定しない。

[case-index.json](../../verification/runtime/contract-tests-u09-u27/case-index.json)は元番号ごとの連番・テスト名の対応。今回218件、RT-T01との合計360件。製品コードは含まない。

| 元番号 | サブ番号 | 件数 |
| --- | --- | ---: |
| RT-U09 | 001～019 | 19 |
| RT-U10 | 001～010 | 10 |
| RT-U11 | 001～010 | 10 |
| RT-U12 | 001～010 | 10 |
| RT-U13 | 001～014 | 14 |
| RT-U14 | 001～004 | 4 |
| RT-U15 | 001～008 | 8 |
| RT-U16 | 001～004 | 4 |
| RT-U17 | 001～001 | 1 |
| RT-U18 | 001～002 | 2 |
| RT-U19 | 001～031 | 31 |
| RT-U20 | 001～011 | 11 |
| RT-U21 | 001～038 | 38 |
| RT-U22 | 001～017 | 17 |
| RT-U23 | 001～010 | 10 |
| RT-U24 | 001～003 | 3 |
| RT-U25 | 001～016 | 16 |
| RT-U26 | 001～005 | 5 |
| RT-U27 | 001～005 | 5 |
| 合計 | | 218 |

- 刺激と観測を分離し、Routerの正規実行主体と外部指定値、Route・役割・相関、操作履歴、成果物、イベント、状態、停止要求と解放証拠を観測する。期待値はアサーションにのみ置く。テスト接続点は実製品・記録用Backendから観測し、補正・合成しない。
- 循環検査用の三者構成はテスト刺激であり製品シナリオの追加ではない。同一/別モデルや別Backendで同一の論理契約を確認する。正常時の実行・活動・セッション等の識別子は実戻り値から観測する。
- 期限検証は決定論的仮想時計で行い、期限前・等値・超過を区別する。停止受理と解放確認は別物であり、期限までに解放が確認できない場合は未確認として扱う。遅着は停止後の刺激とし、正常結果として採用しない。実時計での待機時間そのものを今回の準備確認で測定しない。
- RT-REV-R03 B案（2026-12-30 JST承認）により、RT-U19-010～013のAのUNLOAD異常ケースは、INFER正常受理済みのGを完全一致で保持することをassertする追補対象とする。登録がUNLOADより先であること、Bへの新規配送・開始なし、BのSKIPPED／NOT_EXECUTED、Eなし、既存のoutcome・解放・隔離・原原因の判定を維持する。未受理の出力にGを作らない既存条件も維持する。2027-01-02 JSTのRT-T05-02でテストコードを補強し、[再検証結果](../../verification/runtime/test-first-evidence/t05-02-result.md)は準備PASS（全製品向け218件BLOCKED、fixture6、補強対照23、gate7合格）。
- RT-T05-02ではU19-010～013の元の異常刺激・番号を保ち、生成本文だけを個別canaryへ変更。U19の共通検査は正規Gと登録時の完全なsnapshot（実行／活動・artifact ID・要求・主体・kind・本文・targetなし）、登録event、最終成果物を比較する。AのINFER正常受理event（主体・要求・operation）と実呼出しを、INFER begin → 受理 → G登録 → UNLOAD beginの一意の順序で検査する。登録後の更新・削除、重複登録、不正・未受理出力の登録を拒否。A失敗時は実配送記録と受理event・受理回数からB未配送、実呼出し・入力からB未実行、予定BのSKIPPED／NOT_EXECUTEDを確認する。正常U17/18等の同じG境界、B失敗時の正規G保持も同一検査を利用する。既存の原因・解放・隔離・停止判定を維持。
- テスト専用共有型`RunObserved.artifact_registrations`（実登録ごとの完全snapshot）、`delivered_requests`（実配送ごとの要求）、`Event::InferAccepted`（相関・妥当性・期限等の確認後の実受理）、`ArtifactUpdated`／`ArtifactRemoved`（実更新／削除）を追加。既存`ArtifactRegistered(Ref)`は型・意味を維持し、同じ実登録のIDイベントとsnapshotを順序付きで1対1対応させる。bindingは同じ独立spyの実観測を無損失変換し、report・expected・刺激から観測を作らない。Iの既存共有型利用は静的に確認し、I実収集はRT-T05-04で実施する。
- RT-T05-02の独立対照は下記の23件。既存H01～06のfixtureと区別し、製品218件および全791件へ加算しない。各Hは製品側で使う同じ検査関数を実行し、合成観測の異常は対応する拒否結果で検査する。

| 対照番号 | RT-T02 H番号 | 観測条件 |
| --- | --- | --- |
| RT-T05-C16-01 | H07 | 正規G・相関・登録順の受理（観測部分のみ、inventoryは後段） |
| RT-T05-C04-01～08 | H08～15 | 実行、活動、artifact ID、生成要求、生成主体、kind、本文、targetをそれぞれ単独改変。同じ観測値で報告も改変しても独立期待値で拒否 |
| RT-T05-C06-01～04 | H16～19 | G消失、最終本文差替え、重複登録、B実配送 |
| RT-T05-C06-05～09 | H20～24 | UNLOAD後登録、受理欠落、受理前登録、登録snapshot欠落、受理operation相関違い |
| RT-T05-C06-10～14 | H25～29 | 登録後更新、削除、B受理、予定B未SKIPPED、snapshotを1件のまま登録event重複 |

- RT-T02-01～06はRT-T01と同一の固定環境・依存なし・入力hash・コンパイル・収集・明示BLOCKED・gateの手順を適用する。RT-T02-H01～06はRouter、循環、応答、シナリオ、時計、別Backend刺激の独立fixture control。RT-T05-02ではH07～29を追加し、gateが6 fixture、23補強対照、218製品名の完全な集合を区分して検査する（Workflow自体は不変）。製品assertionの実行とカバレッジは実結線後。
- [専用Workflow](../../.github/workflows/runtime-test-control.yml)はdevelopの専用要求ファイルのみで起動し、RT-T01、Azure、モデル、Studio AIには触れない。

## 7. RT-T02実装前確認結果

[RT-T02-001結果](../../verification/runtime/test-first-evidence/t02-result.md) PASS（準備試験のみ）。固定環境、入力11hash、依存0、コンパイル、全218番号＋6 fixtureの収集、fixture 6/6、gate 7/7 PASS。218件は個別に明示未実装markerで停止してBLOCKED。ZIP・内部13hash一致。未接続観測型・刺激フィールド等の警告12件は実結線時に再評価。RT-T01との合計360件、U01～U27全番号の先行テストコード整備。製品合格0、coverage未測定。次工程としてA01～A23を整備した。I01～I06は後続。製品コードの先行実装なし。

## 8. RT-T03: A01～A23 バックエンド・監督機構の単体テスト

利用者承認により、[RT-07](backend-design.md)と[RT-08](test-spec.md)から独立した[テスト専用crate](../../verification/runtime/contract-tests-a01-a23/Cargo.toml)を作成する。RT-T01/02、製品コード、実機は変更しない。標準ライブラリのみ、固定Cargo.lock、実OS／実HTTP／モデルには接続しない。[番号対応](../../verification/runtime/contract-tests-a01-a23/case-index.json)。

| 元番号 | サブ番号 | 件数 |
| --- | --- | ---: |
| RT-A01 | 001～007 | 7 |
| RT-A02 | 001～015 | 15 |
| RT-A03 | 001～006 | 6 |
| RT-A04 | 001～012 | 12 |
| RT-A05 | 001～009 | 9 |
| RT-A06 | 001～015 | 15 |
| RT-A07 | 001～009 | 9 |
| RT-A08 | 001～012 | 12 |
| RT-A09 | 001～012 | 12 |
| RT-A10 | 001～017 | 17 |
| RT-A11 | 001～111 | 111 |
| RT-A12 | 001～010 | 10 |
| RT-A13 | 001～011 | 11 |
| RT-A14 | 001～002 | 2 |
| RT-A15 | 001～014 | 14 |
| RT-A16 | 001～012 | 12 |
| RT-A17 | 001～031 | 31 |
| RT-A18 | 001～009 | 9 |
| RT-A19 | 001～010 | 10 |
| RT-A20 | 001～013 | 13 |
| RT-A21 | 001～010 | 10 |
| RT-A22 | 001～010 | 10 |
| RT-A23 | 001～005 | 5 |
| 合計 | | 362 |

- A01～A06: 承認manifestと実体情報、経路構成要素・ファイル読み取り、独立したSHA-256既知ベクトル、資源可否、systemd/実効制限、実起動argv・環境・所有範囲を独立刺激／観測とする。モデルパスや名前は合成データ。実ファイル・シェル・サービスを作らない。独立上限は活動残時間を超えないこと。候補値の適合確認は実機工程。
- A07～A11: 仮想時間付きhealth/props、OSの実行識別、固定HTTP経路、デコード後本文の境界・分割読み取り・上限超過後の読取り停止、APIごとの必須JSON項目の欠落・同値／異値（同型）重複・型不正を生バイトで供給する。接続点で先にデコード、型補正、結果合成しない。未知付加情報は許可。実際のHTTP呼出し・保持本文サイズは記録用I/Oから取得する。
- A12～A16: 固定版[llama.cppサーバ仕様](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/tools/server/README.md)とRT-07の論理契約に基づく模擬レシピ。BOS/EOS、予約表記、トークンID列・語彙範囲はテスト専用固定値であり、Qwenの実レシピの確定ではない。例示するJSONの実項目・設定の取得可否はV03で実物照合。検査済み列と送信列の同一性、追加tokenizeなし、正常終了と成果物の上限を検査。
- A17～A23: 単調時計、停止要求と実解放の別管理、実行ID・ソケット・所有範囲、開始/停止ジョブ、cgroup.events、子プロセス、クライアント、後処理を独立に注入する。サービス／leaf消失だけでは確認せず、維持する所有親範囲の全証拠で判定する。猶予等値は期限到達として扱う。遅着起動は再停止対象。実時刻や実systemdの動作は検証しない。計測対象・単位・未取得値・OOM分類・他活動への操作禁止を確認。
- RT-T05-03（2027-01-02 JST利用者承認、[再検証準備PASS](../../verification/runtime/test-first-evidence/t05-03-result.md)）: A01～04は[補強計画 §3.5](test-reinforcement-plan.md#35-r05-原因分類承認済みの粒度)の承認済み単一分類／限定集合を個々に検査し、従来の禁止副作用を維持。A03のhash値・一致flagとA15/16の既定条件は変更しない。
- R04: A05-009、A06正常起動（001/007/008/010、013の起動分岐等）で信頼済み起動設定と実launch環境のキー・値の完全な集合を比較し、欠落・余分・上書き・重複を拒否する。模擬許可集合はLANG=C.UTF-8およびLC_ALL=C.UTF-8のみ。これは試験専用の独立刺激であり製品の実効OS環境を決めない。RT-A06-014は通常名の未許可キーEXTRA_FEATUREと無害値、015は外部LANG上書き。両者の固定argv、権限、資源制限は既存の検査を維持。
- R01: A18～21/A23の共有テスト観測型に時刻・実観測順の`ReleaseTrace`を追加。活動ID、操作ID、unit、scope、InvocationID、socketの一致を検査する。実停止要求・scope確認・socket削除要求/完了・reservation解放要求/完了・raw proof到着・終結証拠受理・枠遷移・報告・後続LOADを別々に取得し、完了証拠は操作の発行だけで代用しない。証拠のscope・owner・親保持・job終結・populated=0・子/クライアント終結・後処理の全条件、到着時刻と独立刺激、実操作と停止journalの一致を確認。CONFIRMED/READY/報告の因果順（同時刻も実順）・猶予末端未満、未確認UNKNOWN/QUARANTINED、後続LOADは先行解放報告後のみ。遅着時は同じ対象の再停止・再観測。A21境界等には独立原因刺激を付加し、原原因とcleanup errorを分離して保持する。実OSの適合性やI05側の補強は別工程。
- RT-T05-03の独立合成対照は以下43件（正規/期待状態7、異常36）。旧H01～06と区別し、製品向け362件には加算しない。各Hは同じ検査関数を実行し、対応した受理／拒否結果を確認する。

| 対照 | RT-T03 H番号 | 観測 |
| --- | --- | --- |
| C16-02/03 | H07/H11 | 猶予前全証拠・同時刻の報告後の次LOADを受理 |
| C01-01～03、04～10、11 | H08～10、H12～18、H48 | 早期READY/報告/次LOAD、活動・操作・InvocationID・scope誤り、原原因差替え、操作journal不一致、報告時刻前倒し |
| C02-01～10、11 | H19～28、H49 | socket/reservation完了欠落・順序逆転、部分証拠、原証拠不一致、遅着未再停止、時刻誤り、scope誤り、populated重複、完了より早いsnapshot |
| C03-01～02 | H29～30 | 猶予等値／超過のCONFIRMED拒否 |
| C16-04/05 | H31～32 | 猶予等値UNKNOWN/隔離、遅着後再停止・最新証拠受理 |
| C07-01～06 | H33～38 | 一般名の余分キー、許可キー上書き、重複、欠落、認証情報・proxy継承 |
| C16-06 | H39 | 正規許可集合を順序非依存で受理 |
| C08-01～06 | H40～45 | model/RAM/disk誤分類、manifest誤分類、正分類でも禁止副作用、誤成功 |
| C16-07/08 | H46～47 | 正しい単一原因・承認済み限定集合受理 |

- 型と入口はtest-onlyであり製品API名・実パス・metric名を固定するものではない。実接続時には観測を意味的に対応づけ、期待判定を接続点に移さない。警告抑制はテスト専用の観測語彙に限定し、製品のカバレッジや警告を隠さない。
- RT-T03-01～06は固定P01環境、依存0、入力hash、コンパイル、完全収集、未実装BLOCKEDの個別理由、gate対照検証。RT-T03-H01～06は識別・ホスト・通信・レシピ・監督証拠・時間/計測fixtureの検査。RT-T05-03はH07～49補強対照43件と362製品名をgateの完全な集合に追加する（固定Workflow・依存・未接続target不変）。[専用Workflow](../../.github/workflows/runtime-test-backend.yml)はdevelopの専用要求ファイル変更時のみ、Azure OIDCなし。

## 9. RT-T03実装前確認結果

[RT-T03結果](../../verification/runtime/test-first-evidence/t03-result.md)。001初回PASS（359件、fixture6、gate7）、レビューで同型異値の重複刺激13件を強化しRT-A10-017（上限超過後の読取り停止）を追加、002再検証PASS（360件＋fixture6、gate7）。警告16件の冗長mut、上書き、未使用fixtureを解消、002のコンパイルログ警告0。未接続テスト型のみdead_code許可、製品コードの警告や測定を抑えるものではない。両回入力10hash・ZIP・内部13hashを照合し全28テキスト証跡を保全。最終360件全BLOCKED、製品assertion・PASS 0、coverage未測定。RT-T01/02の360件と合わせU/A全50番号・720件のテストコードを整備。次工程としてRT-I01～I06を整備した。製品実装はまだ開始しない。

[RT-T05-03結果](../../verification/runtime/test-first-evidence/t05-03-result.md): RT-T03-003準備PASS（固定環境、362件＋6旧fixture＋43補強対照、gate7、警告0）。旧360件の名前・個別判定不変、A06-014/015追加。全362件はBLOCKED、製品assertion／coverage未測定。現在U/A計722件、既存結合71件と合わせ793件。旧T03-001/002を維持し、新証跡を別保全。

## 10. RT-T04: I01～I06 結合・計測テストコード

利用者承認により[RT-08 §6](test-spec.md#6-結合試験)をテストコードに展開する。[独立テスト専用crate](../../verification/runtime/contract-tests-i01-i06/Cargo.toml)、[番号対応](../../verification/runtime/contract-tests-i01-i06/case-index.json)。既存U/Aの固定fixture/番号対応を読み取り専用で再利用する。実製品・実モデル、Azure、Studio AI、既存AZ-05を変更しない。

| 元番号 | サブ番号 | 件数 |
| --- | --- | ---: |
| RT-I01 | 001～006 | 6 |
| RT-I02 | 001～023 | 23 |
| RT-I03 | 001～019 | 19 |
| RT-I04 | 001～006 | 6 |
| RT-I05 | 001～012 | 12 |
| RT-I06 | 001～005 | 5 |
| 合計 | | 71 |

- I01: 実Runtimeの各モジュールを通過するR1/R2/G/E、モデル実体指紋、処理順、A/B私的文脈・別活動の分離、評価の否定とシステム成功の独立性を観測する。同じ型のUテストのbindingは使わない。I02: 生の相関異常、生成／評価処理異常、期限、取消、証拠欠落、次活動拒否を注入し、元の原因、部分成果物、停止、実解放を区別。相関改変はS2のB側境界、重複は正常応答後の重複配送を表す。
- RT-REV-R03 B案のI02追補予定: AのINFER正常受理後のUNLOAD異常を解放確認済み／未確認の独立ケースで検査する。既存番号は維持し、同一Gの部分保持、Bへの新規配送・開始なし、予定タスクのSKIPPED／NOT_EXECUTED、Eなし、原原因と解放状態（未確認時隔離・次活動拒否）を観測する。番号割当・コード追加・再検証は次段階。現在の件数表は既存試験記録のまま。
- I03: [unix_fixture.rs](../../verification/runtime/contract-tests-i01-i06/tests/unix_fixture.rs)の実UnixListenerは新規0700専用ディレクトリだけにbind、実要求行・HTTP/1.1・長さframing本文を捕捉し、固定の生応答（分割・長さなし・過大・切断・遅延・redirect）を返す。無関係パス・TCPサービス・シェルを使用しない。HTTP fixtureは長さframingのみの狭い試験用受信器で製品パーサではない。read/write／外側期限、不要な追加要求の記録、所有socketだけ後処理。論理timeoutと外側有限監督を分離する。redirect先は起動しない（loopbackの非待受け先を使用、製品実試験は外部通信を遮断した独立環境）。準備段階のH02～04は標準UnixStreamによるfixture単体の実送受信だけであり、実製品HTTPクライアントではない。
- I04: [fixture_process.py](../../verification/runtime/contract-tests-i01-i06/fixture_process.py)は引数不可、root拒否、固定の無害な親・子（各20秒で自発終了）だけ。systemd操作は行わない。利用者が後に承認した独立環境の専用非特権ユーザー／所有scopeでのみ固定fixtureを起動し、開始・停止ジョブ、実効制限、PID、親scope維持、populated、クライアント、後処理、別活動canaryの実測を結線する。子生存中は未確認、その後全証拠が揃えばCONFIRMED。環境不足の入口拒否を実行済みI04のPASSにしない。今回py_compileのみでプロセス・systemdを作成しない。
- I05: 仮想時計による遅着起動（追加停止）、監督／通信中断、証拠欠落、猶予の前・等値・後、原原因の保持、隔離と次活動禁止。外部復旧は別途。I04/I05の実OS適合・証拠は後続。
- I06: [verify-unit-coverage.py](../../verification/runtime/contract-tests-i01-i06/verify-unit-coverage.py)は固定P04のLLVM JSON schema 3.1.0、cargo-llvm-cov 0.9.1、stable 1.101.0、nightly-2026-12-07。承認済720単体名を含む一意な選択、stable/計測の実libtest行・入力commit/target/features/lock/ソースhashの一致、独立したレビュー済み全製品ソースinventoryと実ファイル集合、LLVMのファイル同一性・行/region/関数/分岐母数と未実行数・branch方向・総計、raw/HTML/textの存在を検査。製品のソース一覧・除外根拠・ビルド／実行driverの確定は実装後。母数0のファイル、未計測の判断、未知のschemaや集計不整合は無条件成功にせずINVALID（別途原因レビュー）。review完了・未計測なしの証拠を別途必要とし、カバレッジ報告自身からinventoryを作らない。exit 0=全条件、1=実測未達、2=欠落・異常。AZ-05回帰は別承認済み経路・別結果（今回未実施）。
- RT-T04-01～06は従来と同じ固定環境、依存0、入力hash、完全収集、個別未接続BLOCKED、gate対照。H01～06は登録・実UNIX fixture・上限・時計刺激の検査。RT-T04-07は固定P04 full/partial原JSON（較正結果のみ）と意図した不正入力、720テスト名ログ対照および合成ソースinventory対照（C01～C19、製品測定ではない）。[専用Workflow](../../.github/workflows/runtime-test-integration.yml)はdevelopの専用要求ファイルのみ、Azure OIDCなし。

## 11. RT-T04実装前確認結果

[RT-T04-001結果](../../verification/runtime/test-first-evidence/t04-result.md) 初回PASS（準備試験のみ）。固定環境、依存0、入力20hash、コンパイル警告0、71製品向け番号＋6 fixtureを完全収集。fixture 6/6（実UNIX GET・POST分割・追加要求検知を含む）、未接続判定gate 7/7、coverage gate対照19/19（期待PASS/FAIL/INVALIDと一致）。71件は個別未接続markerでBLOCKED。ZIPと内部14hash、再検査結果一致、15テキスト証跡保全。製品I01～I06、実systemd・製品coverage・AZ-05回帰は未実施。U/A/Iの全56親番号・791独立テストコード（720単体＋71結合/計測）を作成済み。次は利用者承認後、全テストコード統合レビューと実結線計画の整合確認。その完了・承認前に製品実装を開始しない。

## 12. RT-T05-04 I01～06の補強・計測gate改版

2027-01-02 JST、利用者の「OK」によりRT-T05-04を開始。既存I71件の名前・付番を維持し、RT-I02-024～026（承認済み）を追加。I74、U360/A362と合わせ796（単体722）を予定する。製品コード、実OS、実モデル、Azureを変更しない。固定runner再検証要求RT-T04-002は準備PASS。承認名の完全一致（修飾名も未承認なら拒否）、全checkoutファイルinventory、tool実体hashおよびI03異常時の実送信byte検査を追加し、RT-T04-003で再検証する。

- I01/I05: 実owner/operation（活動、主体、unit、scope、InvocationID、socket）、独立時計の順序付き操作、raw cgroup events、子、ジョブ、client終結、socket/reservation完了、証拠受理、READY、報告、次LOADを独立記録。遅着起動後の再停止と最新証拠、猶予60099/60100/60101ms境界、UNKNOWN隔離と元原因を検査。正常I01のA解放→B開始も実journalで比較する。
- I02: 実G登録snapshot・ID・生成者・本文と報告の完全一致、再登録/更新/削除なし、AのINFER受理→G登録→UNLOAD順序、BのSKIPPED/NOT_EXECUTEDと実配送・予算・開始なしを確認。R2生応答の改変前後、受理判定、呼出し予算、重複拒否、R1解除回数を独立観測する。誤operation/activity/request/expertはRESPONSE_MISMATCH、誤modelはMODEL_MISMATCH、存在しないartifact参照はINVALID_REFERENCE。I02-024/025はA UNLOAD失敗のG部分保持とCONFIRMED/UNKNOWN分離、025の次要求拒否を検査する。
- I03: Unix fixtureが受けた生request header/bodyと書込み済みresponse bytesを記録する。transportに直接渡したbodyのbytes照合であり、JSON直列化のキー順序を製品要求にしない。外側単調時計はbinding外で開始、上限は事前固定（各要求timeout × 要求数 + 1000ms）。実外部watchdogへの結線は後段。
- I04: 独立driverからの承認済み実scope・fixture SHA・外側期限を実行前に取得し、実PID＋起動時刻、所属scope/InvocationID、親子、実ジョブ、cgroup events、終了・後処理、実効制限、canaryと照合。実環境の前提不足はNOT_RUN marker（実機driverが記録、成功にしない）、004～006は意図的拒否の実probeを別扱い。OS driver・実環境の具体値・終了watchdogは未結線であり別途決定。
- I06: U/Aのcase-indexの全722名を照合（件数下限を撤去）。独立承認済scopeと実測driver manifestを別々の外部SHA-256で固定する。全checkoutのRust/Cargo・その他の分類済ファイルinventory、各ソース・Cargo.toml/Cargo.lock・除外理由とレビューhash、未計測判断の独立記録を検査。固定toolchain/LLVM/ツール実体hash、commit、target/features、実argv、実行名・終了、run ID、raw/HTML/text/logのhashを照合。製品の実測wrapperや承認済みinventoryは未作成。使用方法は `verify-unit-coverage.py gate SCOPE APPROVED_SCOPE_SHA ROOT EVIDENCE DRIVER_MANIFEST_SHA`（0=計測上100%、1=不足、2=不正）。外部SHAは測定対象archive自身の自己申告から取得しない。レビュー未解決・母数0はINVALID。
- 独立合成対照は従来H01～06に加えてH07～40（34件）。旧coverage C01～19を維持し、C11～16に対応する26件を追加。旧C02の部分カバレッジFAILは意図した結果。個別の対照名はコードと実行証跡に記録する。

| 対照 | 内容 |
| --- | --- |
| H07～17 | C01～03/C16、解放順序・期限、後処理、再停止、異owner、後続、子残存と原因保持 |
| H18～24 | C04/C06/C16、G一致、異活動/生成者/本文、消失・再登録・更新 |
| H25～30 | C05/C08、重複実配送・拒否・予算、実expert改変単独 |
| H31～36 | C09/C10/C16、独立期限、実OS合成planとPID再利用/InvocationID/所属 |
| H37～40 | C05/C06/C08、親解除、B配送/予算、誤分類 |
| C11～16（Python） | 外部pin、レビュー、Cargo入力、commit/features/argv、run/log/raw、完全単体集合、別crate/build.rs、未計測判断の対照 |

[契約型](../../verification/runtime/contract-tests-i01-i06/tests/contract.rs)、[独立検査](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs)、[I実装前テスト](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs)、[coverage gate](../../verification/runtime/contract-tests-i01-i06/verify-unit-coverage.py)。この段階の合成証拠は製品実測を表さない。固定runnerの[最終準備結果](../../verification/runtime/test-first-evidence/t05-04-result.md)はPASS（RT-T04-002/003、74件BLOCKED、旧fixture6、補強対照34、gate7、旧coverage19、最終補強coverage26、警告0）。旧71名・個別判定一致。入力21hash、内部14hashとZIP、再検査結果一致。実測coverageは未実施。RT-T05-05の[統合再レビュー](test-integration-re-review.md)完了（構造・証跡PASS、残留検出力HOLD）。RT-T05-06は利用者の「OK」により設計具体化を開始。[残留補強設計・対照試験仕様](test-residual-reinforcement-plan.md)を利用者が承認。既存796件の製品向けテストは維持。RT-T05-06-BのA側補強は次節。固定runner起動は未実施。


## 13. RT-T05-06-B RR02 A側全操作観測・対照試験補強

2027-01-02 JST、利用者の「OK」により[残留補強設計・対照試験仕様 §2.3/3.1](test-residual-reinforcement-plan.md)を承認しA側を補強。基準develop `2e2c05c7df72a2dbd5c9bd05cea5931871748d6f`。実行前の静的差分確認まで実施。製品実装、U/I、既存case-index、target、依存、要求ファイル、Workflow、main、Azure、Studio AIは変更しない。

- [A観測契約](../../verification/runtime/contract-tests-a01-a23/tests/contract.rs)に独立の全開始記録 `OperationStart`（観測窓で一意なid・時刻・owner・call）、`CleanupStarted`、`Operation{id,call}`、`HttpFinished{id,api,disposition}` を定義。既存の `CleanupObserved.calls`／`SessionObserved.decision.calls`、実開始境界の `operation_starts`、因果journalを独立採取する義務を明示。IDはテスト専用観測相関であり製品APIではない。actual owner/時刻は接続点で実観測し、fixtureの期待値をコピーしない。
- [A検査](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs)の `verify_operation_journal` が全開始を無抽出で照合。`verify_release_trace` が実時刻・同一時刻内の記録順、cleanup境界、所有、実operation開始、HTTP終結、解放証拠を検査。cleanup中の全HTTP・CreateUnit・ReadFile/HashRead・Retryを拒否し、所有範囲の必要な確認（InspectUnit/InspectCgroup）、停止・後処理のみ許容。停止前のHTTPの終結は開始id/owner/apiと相関、遅着結果の消費を拒否。完全証拠受理時の未終結clientを排除し、UNKNOWN報告後の独立したdiscard観測は報告時刻・状態を変更しない。既存の初期原因・猶予・全証拠・再停止の検査を維持。
- A18のsession共通経路でも全開始記録を照合。開始前拒否でread-only preflightを許容（既知の候補の照合のみ、開始・停止・通信を許可しない）。正常な先行解放の完全証拠・READY・報告後の正規次所有に限り、実次LOAD境界とCreateUnitを両方要求。後続開始を単なるラベルで代用しない。次開始の観測窓はfirstの解放と次startupの実操作まで。
- 旧対照H01～49の名前と検査意図を保持。H07～32/H48～49の合成記録の境界・ID・必要な位置指定を更新。H10/11は正常次LOAD対照であるため、先行fixtureのDeadline原因を正常原因なしに修正し、markerに加えて実CreateUnitと独立開始記録を追加（異常cleanup後の再開始は承認済み契約に反する）。H32の遅着再停止対照も独立開始記録を追加。旧証跡には変更なし。
- 新H50～58は設計の完全名・刺激に一致。H50正規cleanup（所有InspectUnitの許容含む）、H51停止前HTTPの破棄（完全証拠前とUNKNOWN報告後の2合成経路）、H52～56は5 endpointそれぞれ停止後の新規開始、H57新CreateUnit、H58独立記録欠落の各方向。負対照は正規fixtureの受理を先に確認し、各異常の具体的な拒否理由を要求する。H52～57は3記録に同じ不正開始を入れた上で拒否させる。
- [A準備gate](../../verification/runtime/contract-tests-a01-a23/verify-preimplementation.py)はREINFORCEMENTの完全名集合だけを追補（43→52）。既存製品362、fixture6、補強52、総収集420予定。合成対照は製品PASSを表さない。
- [静的照合スクリプト](../../verification/runtime/test-first-evidence/t05-06-b/static-review.py)と[ログ](../../verification/runtime/test-first-evidence/t05-06-b/static-review.log)を保全。既存362名・テスト本体byte一致、旧H49名維持、新9名一致、case-index、target/fixture/依存/要求/Workflow byte一致、gate ASTのREINFORCEMENT以外不変・Python構文検査、A cleanup/session共通検査への接続を確認。実行環境にRust compiler/Cargoがないこと、また今回の承認は静的確認までであることからRustのコンパイル、対照実行、固定runner、新規製品assertion／coverageは未実施。実際の独立開始／HTTP終結記録の採取は実結線段階に確認する。次工程RT-T05-06-Cの実行結果は次節。

## 14. RT-T05-06-C RR02 A側固定runner再検証結果

[RT-T05-06-C結果](../../verification/runtime/test-first-evidence/t05-06-c-result.md) 準備PASS（要求RT-T03-004、run 53245038451）。固定環境、--frozen、依存0、収集420件、fixture6/6、旧補強43/43、新H50～58の9/9（正規2・異常7）、gate7/7、警告0。旧製品362名・個別判定JSON byte一致、全BLOCKED（exit101）、製品PASS／実assertion 0、製品coverage未測定。入力10hash、ZIP公式digest／内部13hash、独立gate再実行の全14ファイル一致を確認して別保全。RT-T05-06-DのI側RR01/03/04/05/06補強コード・独立対照67件は確認待ち。実結線・製品実装への移行はHOLD継続。


## 15. RT-T05-06-D RR01/03/04/05/06 I側テスト補強（静的照合）

利用者の「OK」「進めて」により、[承認済み残留補強設計・対照試験仕様](test-residual-reinforcement-plan.md) §2.2/2.4～2.7、§3.2に限定して作成。基準develop `42e2dfa04ce10ef624e33fdebe226a8062dc5719`。製品向け74件（全体796、単体722）と製品番号・期待結果・case-index・未接続targetを維持する。

- RR01: I05の完全証拠を時刻・raw値付き計画／完全証拠なし／非固定観測として区別。実配達・欠落probe・遅着起動と証拠readのID・順序を対応付け、追加／欠落／改変、受理前の因果順、期限末端以降の確定変更を拒否する。正常／異常の共通解放検査では、停止・完全証拠・後処理・READY・報告を区別し、正常解放報告の前または異常解放の後の次開始を拒否する。
- RR03: 実R1の参照・信頼済みRoute・期限・受理予算・実配送・Gの登録履歴、A異常時のB非実行を比較。実LOAD／owner割当、cleanup起点と固定猶予、時刻付き停止記録、解放・活動報告、次Backend.beginを照合する。未開始の確認と開始不明を区別し、開始不明をPASSにしない。
- RR04: R2配送・親子／G相関とA解放後のB開始、実B送信の原本・候補の独立未割当／割当観測・受信変異・重複受理と親解除を検査する。report tasks/artifacts/responses/inferenceは一意キー・全記録一致（並べ替え可）、実配送・登録・呼出し・inference観測は順序を維持する。
- RR05: 固定OS driverの実停止、親の異常刺激の実配達と終了状態、同じscope/InvocationID/プロセス開始時刻、親子・ジョブ終結、子の途中生存／未確定状態、後処理と報告を区別する。既存の意図的拒否と環境不足NOT_RUN、および外部canary確認を維持。
- RR06: Unix fixtureの実write accepted byte・offset・単調時刻記録を結合し、独立受信spyのheader・展開済みprefix・境界byte・取得数・保持量・終端／拒否理由と比較する。宣言長超過の早期拒否と長さなし分割の上限+1実取得を区別する。不完全本文と正常終端も分離。

テスト専用型の追加、共有検査器の明示的拒否理由、H41～107（正規15・異常52）の合成記録。異常対照は正規記録を同じ検査器で先に受理し、個別のmutationを指定理由で拒否する。旧H02/H03は実write記録の照合を追加。旧H07～17は異常遅着・再停止経路と正常次開始の対照を分離（異常解放後の次開始を正規としない）；旧番号を維持。

[静的照合スクリプト](../../verification/runtime/test-first-evidence/t05-06-d/static-review.py)・[ログ](../../verification/runtime/test-first-evidence/t05-06-d/static-review.log)：既存74製品名・本体byte一致、旧H01～40名維持、新67名の承認仕様一致、gateのREINFORCEMENTのみ34→101、Python gate構文・AST照合、固定入力の不変、製品向け共有検査への接続を確認。総収集予定181件（製品74、fixture6、旧補強34、新補強67）。本段階ではRust compiler/Cargoが利用できず、実コンパイル・収集・対照実行・固定runner・製品coverage未実施。結果はRT-T05-06-Eで別に保全する。実OS driverの方式・権限・独立HTTP受信観測の実現性は実結線前に別途確認が必要。製品実装移行HOLD継続。


## 16. RT-T05-06-E I側固定runner再検証結果

[RT-T05-06-E結果](../../verification/runtime/test-first-evidence/t05-06-e-result.md) 準備PASS（要求RT-T04-004、run 53265226415）。固定環境、--frozen、依存0、収集181件、fixture6/6、旧補強34/34、新H41～107の67/67（正規15・異常52）、gate7/7、coverage旧19/19＋補強26/26期待一致、警告0。旧製品74名・個別判定JSON byte一致、全BLOCKED（exit101）、製品PASS／実assertion 0、製品coverage未測定。入力21hash、ZIP公式digest／内部14hash、両gate独立再実行の全15ファイル一致を確認して別保全。RT-T05-06-F統合再レビューは確認待ち。実結線・製品実装への移行はHOLD継続。


## 17. RT-T05-06-F 統合再レビュー

[統合再レビュー結果](test-residual-reinforcement-review.md)。基準develop 8c5c7ccec993c3bc4051069b80ff344fa0c350c7。現行250ファイルのGit blob、12 runの延べ163入力hash・160内部証跡hash、保存gate独立再実行のbyte一致、全796製品名・最新fixture23/23・補強176/176・gate28/28・coverage対照45/45を照合。従前RR01～06の具体的反例に対する補強は確認したが、FR01（R2実配送のA解放との順相関不足）、FR02（正常停止の異常配達重複を不在扱い）、FR03（HTTP受信journalの別操作漏れ）の静的反例を記録。構造・証跡PASS、残留検出力HOLD。製品796/796 BLOCKED、実assertion 0、製品coverage未測定。追加Rust実行・新規Actionsなし。限定再補強の設計案確認待ち、製品実装移行HOLD。



## 18. RT-T05-07-A FR01～03限定再補強設計・対照試験仕様案

利用者の「OK」によりFR01～03に限定した再補強設計に着手。基準develop `7be820ed76f4aa2edb3fde1df10cfeaaa8a9428f` の最新設計・レビュー・観測型・共通検査・対照・gate・固定WorkflowをGit treeと照合。[限定再補強設計・対照試験仕様案](test-fr-reinforcement-plan.md)を作成。FR01の実配送時点のI専用観測と既存受理・解放・開始境界の相関、FR02のmode別の禁止0件／必須1件、FR03の全操作受信終端journal（status/close/timeoutの実観測を含む）の全件照合を提案。H108～140の33独立名（正規10、異常23）、I側補強101＋33＝134、74製品＋6fixture＋134補強＝214収集予定。既存796製品名・旧176補強対照・合格条件・U/A共有・固定runner・旧証跡維持。本文詳細承認後にRT-T05-07-Bのテストコードを作成、Cの固定runnerは別途承認。製品実装移行HOLD。本段階のコード変更・新規Actions・Rust/実OS実行なし。



## 19. RT-T05-07-B FR01～03限定再補強テストコード

利用者の「OK」により[RT-T05-07-A詳細設計・H108～140対照試験仕様](test-fr-reinforcement-plan.md)を承認し、Bを開始。基準develop `6f2f694ff061fdb42ea6fe93426507bcdc1142f1` の正本とGit blobを照合。変更はI側contract/checks/integrationの共有検査・合成観測・追加対照、準備gateのREINFORCEMENT名集合に限定。

- FR01: I専用RequestDelivery実配送列（Request全項目、単調時刻、Event/解放traceの記録済み件数）を追加。既存route検査の末尾と入口拒否分岐からdelivery_resultを呼ぶ。Aの正常解放証拠・後処理・ProofAccepted/Ready/Reported、旧Event、B受理・開始の境界前後を照合。確定境界の一意性と反復可能なraw proof readを区別し、従来のrelease_resultを併用。次活動拒否の追加配送も照合。合成fixtureは実配送/受理/NextBeginを順に構成し、A解放101ms、R2配送102ms、B開始103ms（同時刻対照のR2は101ms）。旧調整値102msのB開始のみを合成時系列上で移動し、製品時間条件は不変。
- FR02: os_lifecycle_resultで全kind件数を区別、禁止kindは0件、必須は1件の取得を確認し、旧mode別の内容・順序・所有・時刻・拒否理由を維持。
- FR03: WireObserved.receivesを操作毎の全終端journalとして、wire_journal_resultで所属・重複・欠落・直列順序及び独立write/実受信内容を共用検査。テスト専用StatusRejected/ClosedBeforeResponseを追加、Timeoutを維持。0 byteの実終端記録と無観測を区別。従来200系wire_receive_result/本文上限検査・外側期限・全実送信・結果の照合は維持。
- H108～140の33独立名（FR01 12件、FR02 8件、FR03 13件、正規10・異常23）。正規fixtureの受理及び個別mutationの指定理由をコード化。既存H01～107及び製品I74の試験関数本体はbyte一致。旧補強101＋新33＝134、fixture6、製品74、総214収集予定。共用検査器を製品向けhelper及び対照の両方に接続。

[静的照合スクリプト](../../verification/runtime/test-first-evidence/t05-07-b/static-review.py)・[ログ](../../verification/runtime/test-first-evidence/t05-07-b/static-review.log)：796製品名、74製品本体、旧107 H本体、33追加名、gate AST（REINFORCEMENT以外不変）、Python構文、共有型・固定runner入力・未結線target・coverage gate・fixture・case-indexの不変、共用検査への構造上の接続を確認。Rust compiler/Cargo未利用かつ実行前確認工程につきRustコンパイル、収集、正負対照実行、固定runner・製品実assertion・製品coverageは未実施。実観測可能性は未確認。本工程で製品成功とは判定しない。RT-T05-07-C（候補要求RT-T04-005）の実行承認待ち、製品実装移行HOLD。


---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > Runtimeテストコード先行作成
