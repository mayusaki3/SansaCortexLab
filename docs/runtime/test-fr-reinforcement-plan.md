[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05-06-F 統合再レビュー](test-residual-reinforcement-review.md) > RT-T05-07-A FR01～03 限定再補強設計・対照試験仕様

# RT-T05-07-A FR01～03 限定再補強設計・対照試験仕様

作成日: 2027-01-02 JST  
状態: 利用者の「OK」によりFR01～03の限定再補強設計に着手し、2027-01-02 JST、利用者の「OK」により本文の補強設計・H108～140対照試験仕様を承認、RT-T05-07-Bに進行。I側のテスト専用型・共通検査・33件の対照・gate名集合を変更し、[静的照合](../../verification/runtime/test-first-evidence/t05-07-b/static-review.log)完了（Rust実行未実施）。RT-T05-07-C固定runner実行確認待ち。  
基準: [develop 7be820ed76f4aa2edb3fde1df10cfeaaa8a9428f](https://github.com/mayusaki3/SansaCortexLab/tree/7be820ed76f4aa2edb3fde1df10cfeaaa8a9428f)、tree `26861513b26e9c8cbd8dfc7f4b91f493b3b5bea3`、main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。  
判定: 製品実装移行HOLD。

## 1. 目的・変更範囲

[RT-T05-06-F §4](test-residual-reinforcement-review.md)で記録した静的反例FR01～03に限定する。[RT-05内部契約 §5](internal-contract.md)、[RT-07バックエンド詳細設計 §4.3](backend-design.md)、[RT-08テスト仕様](test-spec.md)、[RT-T05-06補強設計 §2.1、2.5～2.7](test-residual-reinforcement-plan.md)の製品要件、合格条件、原因分類・期間・上限は変更しない。

- 既存製品用796件（U360、A362、I74、単体722）、親56群、既存補強対照176件（U23、A52、I101）、fixture23件、準備gate28件、coverage gate対照45件、旧証跡を維持する。
- 後続の変更範囲はI専用観測型、共通検査器、合成対照fixtureの追補、追加H試験、準備gateのH名集合のみ。U共有型、A/Uテスト、製品用case-indexと個別試験関数本体、未接続target、依存、固定Workflow、coverage gate本体、実OS fixture、Azure、Studio AI、mainは不変。
- 実配送・実OS刺激・HTTP受信の独立観測を、実際の境界で取得する。入力予定、最終report、送信側write、他の観測結果から欠落観測を生成してはならない。今回の正負対照は合成記録による検査器の準備試験だけで、実製品・実OSの合格ではない。
- 合成対照は対象検査器を直接呼び出し、正規記録が受理されることを先に確認してから、指定の一箇所又は一種の異常だけを独立に変え、明示的拒否理由を検査する。複数mutationは毎回正規fixtureから作り直す。別のpanicや未接続markerによる拒否を合格にしない。

## 2. 観測契約・検査設計（案）

### 2.1 FR01 — R1/R2実配送時点の相関

対象: I01の正常S1/S2/S3およびI02の正常・異常経路で使用する `route_result`／`verify_normal`／`failure`。入口拒否とA失敗の非配送も保持。基準: [I route_result L287–367](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L287-L367)、[I activity_release_result L371–440](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L371-L440)、[U共用観測 L241–265](../../verification/runtime/contract-tests-u09-u27/tests/contract.rs#L241-L265)。

#### 2.1.1 I専用配送記録

`ActivityObserved` に実配送の記録列を追加する案。新設する論理型の名称は仮。U側の `RunObserved.delivered_requests` と `Event` を変更しない。

| 項目 | 意味 |
| --- | --- |
| request | 実際にRouterの要求配送境界に到達した完全なRequest原本（実行・活動・要求参照、sender、recipient、kind、target、parent、deadlineなど） |
| at_ms | release_traceと同じ単調時計の実配送時刻 |
| events_before | 実配送の直前までに記録済みのEvent件数（0-originの境界位置） |
| trace_before | 同時点までに記録済みのTimedEvent件数（0-originの境界位置） |

- 配送は従来 `delivered_requests` が意味する実Router要求配送境界とし、要求の予定作成やreport内taskとは区別する。ここでの受理は既存 `Event::RequestAccepted` の観測境界。Routerでの受理前の要求搬入と受理後の専門家起動・配送が別である場合は混同しない。R2はどちらの意味でもAの完全解放より前に発行・開始してはならない。実結線で境界が異なる場合は既存内部契約に整合する観測点を別途確認し、仕様を勝手に再解釈しない。
- 時刻と二つの位置は同一観測domainの配送フックにて不可分な順序として採取する。記録列をsort、補完、Eventの受理位置や最終traceから逆算しない。単一観測domainが得られなければ未確認/HOLDとする。配送前後に同じmsを許容するが、境界位置で順が区別できること。
- 記録列は全実配送の完全な順序列。first活動の実行・活動参照と完全Request一致を照合し、入口拒否及びUNKNOWN後の次活動拒否に実配送が混入しないことを検査する。後者の観測を捨ててfirstの正常列だけにしない。

#### 2.1.2 共用検査判定

配送列の件数と順序を既存 `delivered_requests` と全項目一致させ、参照は一意・同一実行活動とする。既存のルート、R1/R2、G、report、実Call等の検査と併用。追加検査は既存route条件を通過してから呼び、従前のH59～70/80～89の個別拒否理由を変えない。入口拒否の既存分岐にも件数0の共用判定を明示的に適用する。

位置 `k` はjournalの先頭からk件が観測済みを意味する。index j のEventが配送前に存在する条件は j < k、配送後の条件は k <= j。同じ規則をrelease_traceにも適用する。

| 条件 | 判定 |
| --- | --- |
| 件数 | 正常S1又はA異常はR1のみ、B受理済み経路はR1/R2、入口拒否及び拒否された次活動は0。既存ルートの配送件数と一致 |
| 相関 | 配送全Request、参照、順序と既存原本一致。欠落、重複、別活動、改変は拒否 |
| cursor | 0～各journal長の範囲内、配送列で時刻と両位置が逆行しない。release_traceの配送前最後の行の時刻 <= 配送時刻 <= 配送後最初の行の時刻（片端がなければ該当比較なし）。境界が不明なら拒否 |
| R1 | R1の実配送の後にR1受理。他のルートの追加を禁止 |
| R2 | R1受理、正規Gの登録、AのReleaseConfirmedイベントが既出。同じA ownerの完全証拠・後処理・ProofAccepted・READY・Reported(CONFIRMED, None)が独立trace上で実配送前までに一意に確認できること。既存activity_release_resultでその整合を別途検査 |
| R2後続 | R2実配送→R2受理→B LOAD呼出し。AのtraceにB Load operationに対応するNextBeginが存在する場合はR2実配送後でなければならない。実B開始の所有・時刻相関は従前の解放検査を維持 |
| A異常等 | 後処理でAがCONFIRMEDになってもR2配送せず。B開始がないこととR2配送がないことを別々に検査 |

例: 合成H112ではG登録後、Aの正常解放確定前にR2配送だけを置き換え、旧受理Event・Call・他trace・reportは変えない。H109は同一msで正規の前後関係が成立する場合。H113はReleaseConfirmedイベントだけが既出でも実trace全完了より前なら拒否する対照であり、時刻同一だけでは受理しない。

明示的拒否理由（案）: `route.delivery.count`、`route.delivery.identity`、`route.delivery.payload`、`route.delivery.cursor`、`route.delivery.time`、`route.delivery.release`、`route.delivery.order`。検査順は件数、参照/重複、原本、位置範囲/逆行、時刻、R2解放、受理/開始の順を基本とし、反例は他の条件を満たすよう構成する。R1/R2両配送と受理の相関は先行既存検査のPASSを前提とする。

### 2.2 FR02 — mode別の独立OSイベント件数

対象: I04-001～003の `os_lifecycle_result`。[現行L491–534](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L491-L534)。I04-004～006の意図的拒否／環境不足NOT_RUN区別は不変。実OS操作は行わない。

`find` の単独取得の結果Noneを用いて不在を判定しない。境界kindの件数を全行で数え、禁止（0件）と必須一意（1件）を別々に判定する。件数だけではなく従前の所有・内容・時刻・順序判定も全て行う。kind別件数は行の内容が異なっても同じkindで集計する。正規停止時に外部異常配達を重複記録して正常とすることは不可。

| kind | NormalStop | ParentAbnormal | ChildAliveAtCheck |
| --- | ---: | ---: | ---: |
| 共通: StartTerminal / Stop / StopTerminal / ParentExited / ChildExited / Complete / SocketRemoved / ReservationReleased / Confirmed / Ready / Reported | 各1 | 各1 | 各1 |
| AbnormalDelivered | 0 | 1 | 0 |
| ChildInterim | 0 | 0 | 1 |
| 合計 | 11 | 12 | 12 |

- 禁止行1件でも2件以上でも拒否。ParentAbnormalの異常配達欠落又は重複、ChildAliveAtCheckの途中観測欠落又は重複も拒否する。NormalStopの正常な停止操作によるexit reasonの既存許容範囲を変更しない。
- 上記3mode以外を実行済み生命周期として検査する必要が生じた場合は誤った合格を作らず、`os_case` で既存の拒否経路を維持する。模式表はテスト用の観測kindのスキーマであり、製品の内部poll数・システムイベント数を1回に制限する仕様ではない。実記録から重複した確定・配達を削って整形しない。
- 禁止理由（案）: `os.abnormal.forbidden`、`os.interim.forbidden`。必須kindの欠落・重複は従前の一意取得拒否理由を維持（§3.2）。禁止kindは先に明示検査する。H93～98等の既存理由は不変。

### 2.3 FR03 — HTTP受信journalを操作全体で照合

対象: I03-001～019の `wire_case`、[I03 L255–319](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L255-L319)、[wire_receive_result L550–579](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L550-L579)、[WireReceive](../../verification/runtime/contract-tests-i01-i06/tests/contract.rs#L274-L283)、[Unix fixture](../../verification/runtime/contract-tests-i01-i06/tests/unix_fixture.rs)。

#### 2.3.1 全件・順序観測

既存 `WireObserved.receives` を実操作単位の**受信終端記録**の完全列と定義する。1レコードは1回のHTTP実操作に対し、実際の受信結果・読取り終端/拒否根拠の観測。分割read単位の件数ではない。実EOFやtimeoutでheaderを全く受信しない場合でも、実際に到達した終端を0 byteの観測として記録する。予定のtimeout・closeを観測の代替にしない。

- `wire_case` と合成対照の双方から使用する共用 `wire_journal_result`（仮称）を作成する。独立のrequests/replies、実socket accepted write（既存write検査を維持）、observed results、全receives、上限・固定timeoutを受け取る。
- 要求operationは一意。各要求・reply・実server logが1対1で対応すること、受信終端記録のoperation集合が一致すること、各1行で欠落なし、要求順に並ぶことを確認する。単一操作の一致filterで未知operationを除外しない。先に全受信行の所属・重複、次に欠落・順序、その後に各行の証拠を検査する。複数操作に同じ正常な受信記録を再使用しない。
- 現行I03の複数操作は直列の5 API（I03-006）。順序判定はこの既存試験条件であり、一般の非同期HTTPに新たな製品順序制約を置くものではない。
- `WireEnd` に受信側の実status拒否（例: StatusRejected）／応答前close（例: ClosedBeforeResponse）を表すテスト専用variantを追加する案。Timeoutは既存。Otherをこれらの代用にしない。製品公開Error列挙は変えない。観測が不可能なら実結線HOLDであり、書込み側ログから受信終端を捏造しない。

#### 2.3.2 終端別の受理条件

| 既存I03 | 終端観測の条件 |
| --- | --- |
| 001～006、009、010、014、016、017（正常200） | 既存wire_receive_resultをそのまま適用。実header、本文prefix全体、正常終端、結果operation・本文一致、保持量以下 |
| 011（不完全本文） | 既存wire_receive_result。宣言長、実取得本文、Incomplete、結果なし |
| 018（宣言長上限超） | 既存wire_receive_result。DeclaredLimit又はBodyLimitの独立根拠、結果なし。本文の不要な全受信を要求しない |
| 019（長さなし上限超） | 既存wire_receive_result。262144＋1 byteの実取得根拠とBodyLimit、結果なし |
| 007/008（302）・013（500） | 実受信status行（少なくともCRLFまで）を独立write原本の先頭と照合し、StatusRejected、結果なし。headerの途中で拒否した場合は実取得prefixを許容、未受信headerの生成は禁止。全headerがある場合は実header全体と一致。本文を実取得した場合は完全headerが前提で送信prefixと一致、本文・取得数・保持量の既存上限を維持。body full-readを要求しない |
| 012（応答前切断） | 独立server logの応答writeなし、実接続のEOF/切断観測、ClosedBeforeResponse、header/prefix空、境界byteなし、取得数・保持量0、結果なし |
| 015（期限後応答） | 独立server logの応答writeなし（現行fixture条件）、実timeout観測、Timeout、header/prefix空、境界byteなし、取得数・保持量0、結果なし。外側期限、各操作timeoutと既存エラー有無の検査を維持 |

status行の照合は計画上のstatusだけでなく実際の送信prefixを基準とする。実status拒否に対して取得していない残りheader/bodyは要求しない。status拒否で既存fixtureの小さな本文を取得した場合も実prefixとdecoded_count（境界byteなし）、retained_peak/全体peakの上限と整合を確認する。status/close/timeoutの実終端種別はクライアント側の観測であり、予定reply属性から代入してはならない。I03-018/019における宣言長/本文上限拒否の既存判定をこれらの汎用拒否で緩和しない。

明示的拒否理由（案）: `wire.journal.input`（入力や独立log対応不整合）、`wire.journal.operation`（未知operation）、`wire.journal.duplicate`、`wire.journal.missing`、`wire.journal.order`、`wire.journal.reason`、`wire.journal.empty`、`wire.journal.status`（status行不足・status不一致）、`wire.journal.payload`（実送信prefix不一致）。従来200系の理由は `wire_receive_result` の返値を保つ。status検査は終端種別→実status行→raw prefix→本文・保持整合の順。close/timeoutは終端種別→0 byte整合の順。既存のwire_caseの外側期限・試行回数・TCP/プロキシ禁止・送信相関・成功/失敗結果・fixture write検査は削らない。

## 3. 追加独立対照試験仕様（案）

現行I側H01～107に続いてH108～140の33名を提案する。FR01: 12名、FR02: 8名、FR03: 13名。正規（受理）10名、異常（拒否）23名。各名はRustの独立test、括弧内の各独立mutationはその中の検証数でありtest名総数には加えない。正規fixtureは合成記録で、製品結線を意味しない。

### 3.1 全追加ケース一覧

| 番号 | 指摘 | Rustテスト名 | 刺激・変更 | 期待判定/理由 |
| --- | --- | --- | --- | --- |
| RT-T04-H108 | FR01 | `rt_t04_h108_delivery_two_valid` | 正規S2のR1/R2。A解放完了の後、R2実配送、R2受理、B LOADの順 | 受理 |
| RT-T04-H109 | FR01 | `rt_t04_h109_delivery_equal_clock` | AのREADY・解放報告、R2配送、R2受理が同一msでも境界位置が正規 | 受理 |
| RT-T04-H110 | FR01 | `rt_t04_h110_delivery_root_only` | S1正常およびA異常（CONFIRMED/UNKNOWN）のR1のみ。B未配送 | 受理 |
| RT-T04-H111 | FR01 | `rt_t04_h111_delivery_not_started` | 入口拒否のNOT_STARTEDで実配送・受理・開始なし | 受理 |
| RT-T04-H112 | FR01 | `rt_t04_h112_delivery_before_release` | G登録後、A完全解放より前にR2実配送。旧受理journalは正規のまま | 拒否: route.delivery.release |
| RT-T04-H113 | FR01 | `rt_t04_h113_delivery_before_trace_complete` | AのReleaseConfirmed eventは既出だが、同一msの解放traceでREADY又は正常解放報告より前にR2を配置（各独立mutation） | 拒否: route.delivery.release |
| RT-T04-H114 | FR01 | `rt_t04_h114_delivery_after_accept` | R2実配送境界をR2受理の後に変更。旧配送・受理配列は正規 | 拒否: route.delivery.order |
| RT-T04-H115 | FR01 | `rt_t04_h115_delivery_missing` | R1又はR2の実配送記録だけを削除（各独立mutation） | 拒否: route.delivery.count |
| RT-T04-H116 | FR01 | `rt_t04_h116_delivery_extra_or_foreign` | 余分な行を追加、同数のR2行をR1重複に差替え、同数のR2行を別活動IDに差替え（各独立mutation） | 拒否: route.delivery.count / route.delivery.identity |
| RT-T04-H117 | FR01 | `rt_t04_h117_delivery_payload_mismatch` | 同一R2 IDの独立配送記録の送信元、宛先、親、種別、target、期限のいずれかだけを変更（各独立mutation） | 拒否: route.delivery.payload |
| RT-T04-H118 | FR01 | `rt_t04_h118_delivery_invalid_cursor` | event/trace範囲外、配送間cursor逆行、時刻逆行、trace境界時刻と矛盾（各独立mutation） | 拒否: route.delivery.cursor / route.delivery.time |
| RT-T04-H119 | FR01 | `rt_t04_h119_delivery_forbidden_child` | B未配送のA失敗、入口拒否、UNKNOWN後の次活動拒否の各正規記録に、禁止された活動／R2の実配送行のみ追加（各独立mutation） | 拒否: route.delivery.count |
| RT-T04-H120 | FR02 | `rt_t04_h120_os_mode_counts_valid` | NormalStop、ParentAbnormal、ChildAliveAtCheckの全3モードで件数と内容が正規 | 受理 |
| RT-T04-H121 | FR02 | `rt_t04_h121_os_normal_abnormal_single` | NormalStopにAbnormalDelivered 1行追加 | 拒否: os.abnormal.forbidden |
| RT-T04-H122 | FR02 | `rt_t04_h122_os_normal_abnormal_duplicate` | H90相当のNormalStopに同一親の異常配達2行、停止前の同一時刻で追加（FR02反例） | 拒否: os.abnormal.forbidden |
| RT-T04-H123 | FR02 | `rt_t04_h123_os_child_abnormal_forbidden` | ChildAliveAtCheckに異常配達1行又は2行追加（各独立mutation） | 拒否: os.abnormal.forbidden |
| RT-T04-H124 | FR02 | `rt_t04_h124_os_parent_abnormal_duplicate` | ParentAbnormalの正規異常配達を複製 | 拒否: os.abnormal |
| RT-T04-H125 | FR02 | `rt_t04_h125_os_interim_forbidden` | NormalStop又はParentAbnormalにChildInterim 1行又は2行追加（各独立mutation） | 拒否: os.interim.forbidden |
| RT-T04-H126 | FR02 | `rt_t04_h126_os_interim_duplicate` | ChildAliveAtCheckで正規の中間観測行を複製 | 拒否: os.interim.missing |
| RT-T04-H127 | FR02 | `rt_t04_h127_os_common_cardinality` | NormalStopで11共通必須kindの各々を1件削除又は1件複製（各独立mutation） | 拒否: 既存kind別拒否理由（§3.2） |
| RT-T04-H128 | FR03 | `rt_t04_h128_wire_journal_five_valid` | 5操作の正規終端が実操作順に一対一、本文照合も正規 | 受理 |
| RT-T04-H129 | FR03 | `rt_t04_h129_wire_journal_status_valid` | 302 local/tcp redirect、500の実status行を受信して拒否。status行のみ／全header／実body prefixありの正当な記録 | 受理 |
| RT-T04-H130 | FR03 | `rt_t04_h130_wire_journal_close_valid` | 実接続の本文・header未受信、実EOF／切断による正規拒否。終端記録1行 | 受理 |
| RT-T04-H131 | FR03 | `rt_t04_h131_wire_journal_timeout_valid` | 応答遅延が期限超、実受信0 byte、実timeoutによる正規拒否。終端記録1行 | 受理 |
| RT-T04-H132 | FR03 | `rt_t04_h132_wire_journal_foreign` | H128相当へ未要求operationの受信記録1行だけを追加（FR03反例） | 拒否: wire.journal.operation |
| RT-T04-H133 | FR03 | `rt_t04_h133_wire_journal_duplicate` | 正規の同一operation記録を複製 | 拒否: wire.journal.duplicate |
| RT-T04-H134 | FR03 | `rt_t04_h134_wire_journal_missing` | 正規5操作のうち1行、又はstatus/close/timeoutの唯一の終端行を削除（各独立mutation） | 拒否: wire.journal.missing |
| RT-T04-H135 | FR03 | `rt_t04_h135_wire_journal_reordered` | 5操作の正規終端行2行の順を交換。操作集合・個々の内容は正規 | 拒否: wire.journal.order |
| RT-T04-H136 | FR03 | `rt_t04_h136_wire_journal_wrong_end` | status/close/timeoutの判定根拠を別の終端種別に変更（各独立mutation） | 拒否: wire.journal.reason |
| RT-T04-H137 | FR03 | `rt_t04_h137_wire_journal_false_receipt` | close/timeoutの各正規観測に未受信header、本文、境界byte、取得数又は保持量のみを捏造（各独立mutation） | 拒否: wire.journal.empty |
| RT-T04-H138 | FR03 | `rt_t04_h138_wire_journal_status_mismatch` | status拒否の正規記録のstatus行を欠落、別statusへ変更又は受信rawを送信prefixと不一致に変更（各独立mutation） | 拒否: wire.journal.status / wire.journal.payload |
| RT-T04-H139 | FR03 | `rt_t04_h139_wire_journal_framing_valid` | 200正常分割・長さなし正常・不完全本文・宣言長上限超早期拒否・長さなし上限超の各正規終端を全体検査で受理 | 受理 |
| RT-T04-H140 | FR03 | `rt_t04_h140_wire_journal_framing_invalid` | 全体の操作・順序は正規、長さなし上限超で境界byte欠落（取得数もLIMITに合わせて不整合数による拒否を避ける）又は別終端理由。旧個別検査を呼ぶ共用経路で拒否（各独立mutation） | 拒否: wire.boundary / wire.reason |

### 3.2 H127の共通必須kindと拒否理由

欠落・複製ごとに既存一意取得条件の明示理由を照合。元の行の所有、時刻・他の順序を壊さない。非正常mode固有kindはH121～126で検査する。

| kind | 期待拒否理由 |
| --- | --- |
| Stop | os.stop |
| StartTerminal / StopTerminal | os.job |
| ParentExited | os.parent |
| ChildExited | os.child |
| Complete | os.proof |
| SocketRemoved / ReservationReleased / Confirmed / Ready / Reported | os.cleanup |

### 3.3 旧対照の継承

旧H01～107の名称・検査意図・個別理由は維持。正規合成 `activity_control` 等をI専用配送記録に対応させる場合は、合成時系列を構成する時点で同時に記録し、既存のreport・イベントから後付け変換しない。既存の正規・異常fixtureで新しい記録が必須となる場合のみ、個別拒否条件を弱めず入力を追補して差分を明示。新規Hは新共用検査器を使用し、製品側と別の簡易検査を作らない。既存H99～107の単体的wire対照は維持し、H128～140で全体journal経由を実証する。

## 4. 手順・準備合格条件

| 工程（案） | 作業 | 確認・終了条件 |
| --- | --- | --- |
| RT-T05-07-A（承認済み） | 本文の設計・試験仕様作成 | 利用者の詳細承認。テストコード、runner要求は当時未変更 |
| RT-T05-07-B（静的照合済み・実行未実施） | I専用観測・共用検査、H108～140、準備gate名集合の追補 | [静的照合](../../verification/runtime/test-first-evidence/t05-07-b/static-review.log)でI74名及び個別試験本体・旧H全107名及び本体、fixture6、U/A共有と固定入力の不変を確認。Cのrunner実行承認待ち |
| RT-T05-07-C | I固定runner別要求で再検証（候補RT-T04-005）、終了後に証跡保全 | I74全BLOCKED、fixture6/6、旧補強101/101、新33/33、計134/134、総214収集、gate7/7、coverage gate旧19＋26期待一致、警告0、旧74個別判定一致、hash照合。実行承認を別途取得 |
| RT-T05-07-D | FR01～03限定再レビュー | 静的反例と各正負対照、十二回の旧証跡及び追加runを照合。統合期待値: 製品796、fixture23、補強209（旧176＋新33）、gate28、coverage gate45。未解決と実観測限界を明記し、製品移行は別途確認 |

現行Iのworkflow・固定runner・Rust、--frozen、依存0、準備gate本体（REINFORCEMENT集合以外）・coverage gateは維持。新規要求ファイル変更はCでのみ行う。Bで想定範囲外の変更や実観測契約の矛盾が生じた場合は停止し確認する。既存A/U入力blobが変わらない場合はA/Uのrunner再実行なし。実製品向けテストは未接続markerのみのBLOCKED、製品PASS/実assertion 0およびcoverage未測定。実結線および単体722件のステートメント・分岐coverage 100%実測は別段階。今回の合成対照で実観測可能性や製品準備完了を認定しない。

## 5. 参照・変更候補

- [FRレビュー](test-residual-reinforcement-review.md)、[承認済みRR設計](test-residual-reinforcement-plan.md)、[先行作成記録](test-implementation.md)
- [I contract](../../verification/runtime/contract-tests-i01-i06/tests/contract.rs)、[I checks](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs)、[I integration](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs)、[I gate](../../verification/runtime/contract-tests-i01-i06/verify-preimplementation.py)
- [U共用観測](../../verification/runtime/contract-tests-u09-u27/tests/contract.rs)、[固定Workflow](../../.github/workflows/runtime-test-integration.yml)、[直前I固定runner証跡](../../verification/runtime/test-first-evidence/t05-06-e-result.md)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05-06-F 統合再レビュー](test-residual-reinforcement-review.md) > RT-T05-07-A FR01～03 限定再補強設計・対照試験仕様
