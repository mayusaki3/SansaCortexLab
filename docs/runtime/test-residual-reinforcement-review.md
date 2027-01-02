[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05-06 残留検出力補強設計・対照試験仕様](test-residual-reinforcement-plan.md) > RT-T05-06-F 統合再レビュー

# RT-T05-06-F 統合再レビュー

実施日: 2027-01-02 JST  
承認: 利用者の「OK」により統合再レビューを実施。  
対象正本: [develop 8c5c7ccec993c3bc4051069b80ff344fa0c350c7](https://github.com/mayusaki3/SansaCortexLab/tree/8c5c7ccec993c3bc4051069b80ff344fa0c350c7)、tree `b753e0db62c79d363a31a5eb48f6c1ea49111ad6`。main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。  
判定: **構造・保存証跡PASS、従前の具体的反例に対する補強確認PASS、残留検出力HOLD、製品実装移行HOLD。**

## 1. 対象・実施内容

[RT-05](internal-contract.md)、[RT-07](backend-design.md)、[RT-08](test-spec.md)、[RT-T05-05](test-integration-re-review.md)及び[承認済み補強設計 §2～4](test-residual-reinforcement-plan.md)に対して、現行テストソース、fixture、検査gate、case-index、固定runner入力、実行識別および保存証跡を再照合。ソースと証跡を含む250ファイルを正本のGit blob SHAに照合した。固定runnerは追加起動せず、製品・実OS・モデルは実行しない。テストコード、製品仕様、Workflow、要求ファイル、旧証跡は変更しない。

## 2. 構造・証跡の独立監査結果

| 項目 | 結果 | 判定 |
| --- | --- | --- |
| RT-R01～12に対応する親試験群 | 56群、既存791名＋承認済み5名＝796一意名 | PASS |
| U/A/Iの製品向けテスト名・case-index・最新の収集・個別判定 | U360（142＋218）、A362、I74、計796 | PASS |
| 旧名維持、新独立対照名 | A全411収集名維持＋9、I全114収集名維持＋67 | PASS |
| 最新4 runの基本fixture | 23/23（5＋6＋6＋6） | PASS |
| 最新4 runの補強対照 | 176/176（0＋23＋52＋101）、旧100＋新76 | PASS |
| 最新4 runの準備gate | 28/28 | PASS |
| I側coverage gate対照 | 19＋26＝45/45の期待判定、RT-T04-003から一致 | PASS |
| 過去を含む固定runner実行当時の入力 | 12 run、延べ163入力hash、77一意Git blob、実行当時のrequest commit/treeとの対応 | PASS |
| 保存証跡内部SHA256 | 12 run、延べ160対象hash | PASS |
| 保存済み入力・出力を用いたPython準備gateの独立再実行 | 12 runとも旧出力とbyte一致（Iはcoverage gateも照合） | PASS |
| 製品の実行・assertion・カバレッジ | 796/796 BLOCKED、製品PASS 0、実assertion 0、coverage未測定 | HOLD |

最新4 runの内訳:

| 工程 | 固定runner要求 | 製品 BLOCKED | fixture PASS | 補強 PASS | 全収集 | 警告 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| T05-01 | U01～08 | 142 | 5 | 0 | 147 | 6 |
| T05-02 | U09～27 | 218 | 6 | 23 | 247 | 12 |
| T05-06-C | RT-T03-004 | 362 | 6 | 52 | 420 | 0 |
| T05-06-E | RT-T04-004 | 74 | 6 | 101 | 181 | 0 |
| 合計 | 4 run | 796 | 23 | 176 | 995 | 18 |

Uの既存警告は過去の保存runに残るもので、今回のA/I再検証は各0件。個別判定JSONはC/Eの直前基準とbyte一致。製品件数にgate対照を加算しない。追加76件（正規17・異常59）はテスト名数であり、内部mutation数とは区別する。

証跡: [監査ログ](../../verification/runtime/test-first-evidence/t05-06-f/audit.log)・[再現スクリプト](../../verification/runtime/test-first-evidence/t05-06-f/review-audit.py)・[現行blob一覧](../../verification/runtime/test-first-evidence/t05-06-f/current-blobs.json)・[実行入力対応](../../verification/runtime/test-first-evidence/t05-06-f/run-inputs.json)。実行識別はGitHubのrun、job、artifact情報及び実行時のGit treeから再取得。保存された展開済み証跡、内部hashとGit blobを照合したものであり、本工程でartifact ZIPの再取得はしていない。ZIP照合は各実行結果の記録を参照する。

## 3. 従前のRR01～06具体的反例と補強対照の対応

各行のPASSは従前の具体的反例に対する検査器の補強・保存済み正負対照の結果であり、全入力に対する健全性、製品実装または実結線の合格ではない。

| 指摘 | 追加対照（固定runnerで全PASS） | 検査の確認 |
| --- | --- | --- |
| RR01 | I H41～56: 16/16 | [刺激計画・実配達・proof read](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L203-L269)の件数、原データ、所有、時刻、記録順を照合。200msで早期確定、60099msで予定観測を後付けする反例、障害刺激欠落・差替えを拒否。期限前・一致・後の正規対照を区別 |
| RR02 | A H50～58: 9/9 | [全操作journal](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L237-L273)と[解放trace](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L276-L474)を相関し、停止後の新規HTTP全5種およびCreateUnit、未記録開始を拒否。停止前開始の遅着破棄・正常後処理を受理 |
| RR03 | I H57～76: 20/20 | [route_result](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L287-L367)、[activity_release_result](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L371-L440)がR1全項目・受理、GのA INFER開始→受理→登録→UNLOAD、B未実行、owner・停止・解放・報告を照合。既存I02-024/025の正規対照を受理、従前の追加Bイベント・欠落owner/trace等を拒否 |
| RR04 | I H77～89: 13/13 | [response_result](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L444-L488)が実送信原本・独立候補・R2改変・重複・親解除を相関。R2の全項目照合、reportの一意キー集合比較、実journalの逆転拒否。§4の再残留あり |
| RR05 | I H90～98: 9/9 | [os_lifecycle_result](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L491-L534)が親の独立異常配達→異常終了→停止、子の所有・生存・途中未確定と後処理を相関。従前の通常停止による代用、途中観測の欠落等を拒否。§4の再残留あり |
| RR06 | I H99～107: 9/9 | [wire_write_result / wire_receive_result](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L538-L582)が宣言長早期拒否と長さなし本文の実取得を区別。上限262144＋1 byte境界、独立writeとの一致、保持上限、拒否根拠を照合。従前のheaderのみ・writeのみ・誤原因を拒否。§4の再残留あり |

対照本体: [A H50～58](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs)、[I H41～107](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L1388-L1808)。実行結果: [C](../../verification/runtime/test-first-evidence/t05-06-c-result.md)・[E](../../verification/runtime/test-first-evidence/t05-06-e-result.md)。

## 4. 再残留指摘（静的反例、追加実行未実施）

承認済み設計 §2.1、2.5～2.7の要求に対し、次の3点は観測型または検査の構造上、なお異常を排除できない。Fはレビュー工程であるため、新規Rust対照の作成・実行は行わず、以下を静的反例とする。新たな製品要件ではなく、既に承認済みのテスト検出条件に対する不足である。

### FR01 (RR04) — R2実配送と受理の境界を混同

- 根拠: [U共用RunObserved L241–260](../../verification/runtime/contract-tests-u09-u27/tests/contract.rs#L241-L260)の `delivered_requests` は配送順のRequest配列だが、配送時刻や他journalとの境界相関がない。[I route_result L290–311, L345–348](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L290-L348) は配送配列の順序・件数・内容と受理Eventを照合する。A解放→R2受理→B Loadは検査するが、その前に実配達されたR2を区別できない。
- 反例: 正規G登録後、A解放前にR2を実配送し、受理だけをA解放後まで遅延させた場合。配送順はR1/R2のまま、受理・Call・解放のイベント順も正規と同じになり得る。承認仕様 §2.5 の「Aの完全解放後のR2実配送」をこの型では表現・拒否できない。
- 補強案（未承認）: I専用の実配送記録に時刻＋同一domain上の境界位置／相関を追加、R1受理・A完全解放→R2実配送→R2受理→B開始を照合。各正規および早期配送・観測欠落対照を作る。U共有型変更は回避する案。

### FR02 (RR05) — 正常停止で異常配達が重複すると不在扱い

- 根拠: [os_lifecycle_result L493–512](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L493-L512)の `find` は該当0行と2行以上の双方でNoneを返す。NormalStop/ChildAliveAtCheck分岐は `find(AbnormalDelivered).is_none()` を異常刺激なしの判定に使う。
- 反例: H90の[正規lifecycle_control](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L1340-L1354)に、既存e.parent、scope、invocationのAbnormalDelivered(parent,true)を2行、時刻10msのStopより前（例えば9ms、9ms）に追加。他の行の時刻、証拠、値は変えない。該当行が複数でNoneとなり、該当分岐、時刻制約、他行の一意性・順序を満たすため静的にOkとなる。正規停止と追加異常刺激の矛盾を拒否できない。
- 補強案（未承認）: 固有イベントの存在禁止と一意取得を別の述語に分離し、mode別の許可イベントの過不足・重複を検査。正規対照、単独および重複異常配達対照を追加。

### FR03 (RR06) — 受信journalの別操作が全体照合から漏れる

- 根拠: [wire_case L255–317](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L255-L317)は対象requestごとに `observed.receives` からoperation一致の行のみfilterし、所定の200応答について1行と内容を検査する。全受信行の所属、過不足を確認する処理はない。H99～107は単一のWireReceiveを検査する。
- 反例: 正常I03の実受信・送信・結果等を保ち、どのrequestにも属さないoperationのWireReceiveを1行追加する。全requestごとのfilterから外れ、他のassertionも受信配列の全体件数を参照しないため静的に合格し得る。§2.1の別操作・余分な観測の拒否を満たさない。
- 補強案（未承認）: 操作範囲と実受信journal全体の照合を共通検査にする。status、close、timeout別の正当な部分観測を区別し、未要求操作・重複・欠落を拒否する。予定受信のコピーや未観測をPASSとしない。

## 5. 判定・今後の範囲

- RT-T05-06 A～Eの承認済み追加対照、runner準備PASS、保存証跡を維持する。Fは実施完了だが、FR01～03により製品実装移行はHOLD。追加対照の既存PASSを取消すものではない。
- FR01～03に限定した観測契約・対照試験設計案の確認を次工程とする。承認後にIテストコード/gateの補強、別工程の固定runner、限定再レビューを行う。工程番号・追加H番号および具体的改修は利用者の確認後に確定し、無断で製品実装へ移らない。
- 実結線には、実Runtime/Router/Backendから独立境界の観測が取得可能であること、実OSのdriver/権限/刺激/期限の承認、HTTP受信側の独立取得境界、全単体722件の100%カバレッジ実測が必要。現在のcoverage gate対照は判定器の合成試験であり、製品coverageではない。観測不能を成功扱いしない。
- 本レビューでは全可能な観測・mutationの形式証明は実施していない。対象ソースと保存対照に基づく静的レビューである。新規Actions、製品、実OS、モデル、Azure、Studio AI、mainへの変更はない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05-06 残留検出力補強設計・対照試験仕様](test-residual-reinforcement-plan.md) > RT-T05-06-F 統合再レビュー
