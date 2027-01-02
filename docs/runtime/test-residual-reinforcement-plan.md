[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05 テスト補強計画](test-reinforcement-plan.md) > RT-T05-06 残留検出力補強設計・対照試験仕様

# RT-T05-06 残留検出力補強設計・対照試験仕様

作成日: 2027-01-02 JST  
状態: 利用者の「OK」によりRR01～06の限定補強方針および具体化に着手。2027-01-02 JST、利用者の「OK」により本文の補強条件・対照試験仕様を承認。RT-T05-06-BのA側テストコード・独立対照9件・gate名集合を変更し静的照合を完了。[先行作成 §13](test-implementation.md)参照。RT-T05-06-Cを利用者の「OK」で承認し、[固定runner RT-T03-004の準備PASS・証跡保全](../../verification/runtime/test-first-evidence/t05-06-c-result.md)を完了。RT-T05-06-Dを利用者の「OK」「進めて」で承認し、I側補強コード・独立対照67件・gate名集合を作成、[静的照合](../../verification/runtime/test-first-evidence/t05-06-d/static-review.log)を完了。RT-T05-06-Eを利用者の「OK」で承認し、[固定runner RT-T04-004の準備PASS・証跡保全](../../verification/runtime/test-first-evidence/t05-06-e-result.md)を完了。RT-T05-06-Fを利用者の「OK」で承認し、[統合再レビュー](test-residual-reinforcement-review.md)を完了（構造・証跡PASS、従前の具体的反例の補強確認PASS、FR01～03の再残留により製品実装移行HOLD）。FR01～03限定再補強設計の着手を利用者の「OK」で承認し、[RT-T05-07-A設計・対照試験仕様](test-fr-reinforcement-plan.md)を作成、利用者の「OK」で詳細承認・Bの33件追補と静的照合を完了。Cの固定runner実行確認待ち。  
基準: develop `6d0dad2a3584b025e39c5bf56dee34e1f810e110`、main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。  
正本: [RT-05内部契約](internal-contract.md)、[RT-07バックエンド詳細設計](backend-design.md)、[RT-08テスト仕様](test-spec.md)、[RT-T05-05再レビュー](test-integration-re-review.md)。  
判定: 製品実装移行HOLDを維持。

## 1. 要件と範囲

- RR01～06の残留指摘のみを解消し、既存製品テスト名796件（U360、A362、I74、単体722）と親番号56、承認済み合格条件・原因分類・固定刺激・旧証跡を維持する。新しい製品機能、製品API、倫理基準、モデル、実環境設定を決定しない。
- 変更はA/Iのテスト専用観測型・検査器・独立対照、準備gateの対照名集合に限定する案。Uの共有型を変更しなくて済むよう、Iの追加観測はI側の型に置く。既存製品用case-index、未接続target、依存、固定runner Workflow、coverage gate本体は維持する。必要な変更が見つかれば別途確認する。
- 実際の刺激送信／取得、独立観測、製品の結果・イベント、検査器の期待値を分離する。入力として予定された情報を観測にコピーすること、終結／報告から観測を逆算すること、観測不能を成功として埋めることは禁止する。
- fixtureでの対照は合成観測の検査器の検出力を確認する準備試験。実製品・実OS・実モデルの合格ではない。OS操作の承認、実結線方法の確定、単体100% coverageの実測等は後続。実物がない状態で合格扱いにしない。

## 2. 補強設計・観測契約

### 2.1 共通の独立観測

テスト専用論理型の案（名前・実装詳細はテストコード設計時の決定であり、製品公開APIではない）。

| 論理記録 | 内容と相関 |
| --- | --- |
| 刺激計画 | テストが実行前に固定するケース、対象ref、仮想時刻・期限、予定したraw刺激／条件。製品の期待するoutcomeや検査器の合否は接続点へ渡さない |
| 刺激配達journal | 独立fixture／driverで実際に配達、観測した時刻・順序、所有識別、原データまたは実際の取得不能理由。計画との比較はテスト側のみ |
| 操作journal | 実開始・結果到着・停止要求・後処理・確定を相関IDと単調時刻及び記録順序で区別。時刻が同じでも順序を失わない |
| 製品観測 | 実戻り値、状態、配送・受理・登録・終結・報告など、それぞれ本来の境界で採取。重複・欠落・別活動・別操作を検査 |
| 判定 | 独立の比較・相関・順序検査。同じ型を全経路で使い、正規対照と単独異常対照を製品向けテストから独立して実行 |

時刻の名前だけで因果を推定しない。同一の計測ドメインで時刻＋順序（または等価な一意の順序付き記録）を持つ。別の観測ソースは、実際の関係を示す参照／境界記録で結合する。取得不能を空の合格値としない。既存の期限値・原因分類・所有範囲を変えない。

### 2.2 RR01 — I05の障害刺激と解放証拠の厳密な相関

対象: I05-001～012、I側 `check_release`、`disruption`。I01/I02正常／異常の共通解放検査にも影響する。

1. I05用の固定刺激計画と実配達journalを独立して照合する。解放の完全証拠については、(a) 指定時刻・指定のraw証拠、(b) 完全証拠を与えない、(c) 正常経路など固定時刻を指定せず実観測する、を区別する。現在のOption時刻だけでは(a)/(b)/(c)を表せない。I05で予定したraw更新の過不足、payload、時刻、所有を比較する。同一の実証拠を繰り返しpoll／読取りする観測は別の新規刺激と混同しない。未予定の独立完全証拠・別所有・不整合は失敗。
2. 欠落刺激も「取得を試みたが所有確認不能／観測不能」という実際の根拠を記録する。単なるイベント種別の自己申告や空journalは不可。
3. 解放受理時点で相関する最新の完全証拠、必要な停止／再停止、ソケット・予約後処理完了を要求する。遅着起動で前の証拠・後処理・停止を無効化し、再停止後の根拠を要求。独立記録の因果順と報告を対応させる。
4. 真の完全証拠・後処理・READY・CONFIRMED報告は既存の猶予末端未満。証拠が60099ms（期限60100ms）なら時刻が同じでも記録順が証拠→後処理→受理→READY→報告であること。60100/60101msではUNKNOWN／QUARANTINED。末端後に届くraw刺激の外部観測は許容するが、報告済み状態の変更／後続開始を認めない。I05では正常な回復手続きの試験はしない。初期原因を保持する。

| 既存ケース | 独立刺激・証拠の最低条件 |
| --- | --- |
| I05-001/002/010～012 | 同じ所有の遅着起動150msの実配達、再停止、設定どおりの完全証拠時刻または不在。遅着による失効 |
| I05-003 | 監督中断が実際に注入／観測され、解放確認不能の根拠がある |
| I05-004/005 | 通信中断の実配達・対象通信の相関、004は完全証拠200ms、005は完全証拠を与えない |
| I05-006 | 所有照合が失敗／取得不能である独立観測 |
| I05-007 | cgroup.events取得不能という実際の結果 |
| I05-008 | 子プロセス終結を確認できない実際の結果（生存または計測不能を区別） |
| I05-009 | 停止受付の実観測、終了確認に足る証拠を与えない |

所有が不明なケースでは、停止対象が要求側で識別されていることと、実所有が証明されたことを分ける。他所有への操作を許可しない。

### 2.3 RR02 — Aの停止後新規操作の禁止

対象: A18～21/A23、`verify_cleanup_evidence`、`verify_release_trace`、`cleanup_case`、先行解放を検査するsession共通検査。

- cleanup中の呼出し一覧から一部だけを抽出して比較する方式を改め、実開始の全操作を同等の順序・所有・相関でjournalと照合する。観測から有効な呼出しを落とすこと、journalにない呼出しを許容することは禁止。停止前から存在する操作の結果到着は開始とは別のイベントとする。
- 停止後は新規LOADと全HTTP開始（Health/Props/ApplyTemplate/Tokenize/Completion）、再試行を禁止。後処理で必要な確認・同じ所有の停止／再停止・資源後処理だけを許容し、他所有への操作を拒否する。開始済みHTTPの遅着は破棄・終結確認の対象であり、新規推論として扱わない。新規ReadFile等のLOAD開始関連操作も、後処理の根拠がない場合は認めない。
- A18の承認済み正常次LOADは先行完全証拠・後処理・READY・解放報告の後、同一活動の正規次所有へ移る境界でのみ許可する。異常cleanupからの次開始を正当化しない。既存時刻・原因・副作用の全検査は維持。

### 2.4 RR03 — I02のA異常終了とG/B・解放の相関

対象: I02-009/010/018/022/024/025（A異常）、I02-011～014/016～017/019～023等の既存異常分岐に使う共通検査。既存U19の承認済み登録境界・検査をI側でも成立させる。

- R1の実配送は入力scenarioと固定Routeを基礎に、実行・活動・要求参照、Root送信元、creator宛先、Generate、親・対象なし、正の期限・当該活動期限内を比較する。固定fixtureに対する既存ID制約を維持し、予算・受理イベント列・配送一覧・reportのtaskを独立照合する。実際の期限がより短い正当な場合を排除しない。予定SKIPPEDは配送ではない。
- Aが異常終了する場合、Bの実配送／受理／実呼出し／入力／INFER正常受理／応答受理、別IDの追加受理を禁止。S2/S3はBの唯一の予定taskがSKIPPED／NOT_EXECUTED、予算1、Eなし。S1にはBの予定taskも存在しない。
- Gがある経路では実A INFER開始→実INFER正常受理→G登録→実A UNLOAD開始の境界を各一度・同じ相関で検査する。B正常／既存B異常経路でのGの登録も維持。GなしのA異常ではA INFER正常受理・G登録なし。本文canary・生成者・creator_request・同一artifact参照、登録不変性は元検査のとおり。reportを期待値にしない。
- I02-024/025は開始済みAのrelease_owners及びrelease_trace必須。所有割当時の実識別・操作参照と開始／停止記録を結び付ける。I02の既存開始済み経路にも共通化し、LOAD失敗等で所有割当／実開始の確認不能があり得る場合は、未開始が確認できた場合と開始可能性を否定できない場合を区別する。確認不能を未開始に置換しない。B開始後の異常では先行Aの完全解放・B開始の順とB自身の終了を分ける。入口拒否I02-001/002に存在しない所有や解放を要求しない。
- I02-024はB未実行・同一G部分保持のまま完全証拠→後処理→解放確定→READY→FAILED/CONFIRMED、025は同一G部分保持のまま証拠不足→UNKNOWN/UNKNOWN・QUARANTINED・原原因維持、次活動REJECTED/NOT_STARTEDかつ実Backend.beginなし。独立の結果ならびに状態／停止／期限／報告journalを相互照合する。
- 停止・解放の期限は実際の起点から事前固定した猶予値（I02 fixtureの100ms等）と照合する。一度の失敗で猶予を延長しない。正常なモデル交代における解放と活動終了時の猶予割当を混同しない。

### 2.5 RR04 — 応答改変前の原本と要求相関、report順序

対象: I02-003～008/026、I01-001～006、I02で正常経路を共用する008/015。

- BへのR2実配送はR1の正常受理、Aの完全解放後、正規GのIDを対象に、R2参照・親R1・A送信元・B宛先・Evaluate・有効期限を独立検査。受理イベントはR1/R2のみ、B INFER実開始・入力・operation/modelと対応させる。追加の配送／受理／推論なし。
- 改変前のEnvelopeは実送信境界の独立原本であり、当該Bの処理／要求／operation／model／expert／本文と照合する。artifact IDは存在する場合は独立の候補／割当記録（同じ活動・Bの要求に属す、Gとの衝突なし）から取得する。未割当境界では独立観測で「未割当」を確認しNoneを認める。割当済み候補を未割当とする、原本から期待IDをコピーする、未登録の候補を登録済みEと扱うことは禁止。候補の割当時点や有無について新しい製品契約を決めない。実結線時、実際の改変境界と観測可能性の確認を要する。
- 原本と受信側観測を一対一で対応させ、指定された単一フィールドだけの変異を比較。重複刺激は同一原本の実2配送、第1受理・第2拒否、予算不変・親待機解除一度。非重複改変は受理しない、E未登録、Gは不変、承認済み原因分類維持。
- reportの順序を契約していない配列（tasks/artifacts/inference等）は、ID/operation等の一意キー・全項目一致・過不足なしで比較する。実配送、実呼出し、実INFER受理、実登録、親解除のjournalは時系列のまま比較する。正常I01のreport.inference[i]などreport位置由来の相関を廃し、別の活動やモデル等の混入を検査する。実journalの並べ替えは許さない。

### 2.6 RR05 — I04の異常停止・子生存途中確認

対象: I04-001～003（004～006の意図的拒否と環境不足NOT_RUNの区別を維持）、`check_os`、`os_case`。本段階は合成観測のみ、実OS操作なし。

| mode | 追加の独立記録 |
| --- | --- |
| NormalStop | 正常停止経路の実操作、親子・開始停止ジョブの終結、後処理の相関 |
| ParentAbnormal | 独立driverが注入・確認した親固有の異常停止刺激、対象のPID・起動時刻・cgroup・InvocationIDと実終了理由／状態。通常停止や単なるexitedフラグで代用不可。子を含む当該所有範囲の解放終結 |
| ChildAliveAtCheck | 完全解放前の独立時点で、同一所有子の生存とその時点の未確定観測（解放CONFIRMED／READYになっておらず報告未確定等の実際の状態）。観測欠落とは区別する。その後の同一子終結→完全証拠→後処理→解放確定を相関 |

- 親・子の識別はPIDだけでなく開始時刻／所有scope／InvocationID等を用いる。異常刺激・実終了・停止・確認・後処理の順序、外側期限を独立計測する。通常停止前に発生した異常を通常停止後の用途ラベルで作り直さない。外部canary不変、無関係scopeへの操作なしは維持。
- 現在の `fixture_process.py` は通常の有限待機親子のみ。実OSで異常刺激をどう行うか、実際の終了理由の取得方法、driverと期限、fixture SHA、権限を別途実結線前に承認する。実OSの合格を合成対照から推定しない。必要環境・独立証拠を確保できないケースはNOT_RUN／HOLD。任意のOS操作や外部プロセス指定を許可する提案ではない。

### 2.7 RR06 — I03のHTTP本文上限と実到達証拠

対象: I03-009～011/016～019、`wire_case`、`unix_fixture`。LIMIT=262144 byte（RT-07 §4.3）。実Unixソケットfixtureでの送信記録とクライアント側の境界記録を分離する。

| ケース | 必須観測 |
| --- | --- |
| I03-016/017（262143/262144、正常） | 実header、展開後の本文全体・正常終端、内容一致、保持上限以下、結果相関 |
| I03-018（宣言長が262145） | クライアントが正しい実headerを受信、declared lengthを根拠に上限拒否する場合は本文全量の送信・受信を要求しない。実bodyを読み境界超過で拒否した場合も独立観測で立証。 |
| I03-019（長さなし・分割262145） | 実headerにContent-Lengthなし、予定の分割payloadの送信記録、受信側で展開済み本文の上限到達後に少なくとも1 byteの追加存在を取得／観測した根拠。単なる送信側write成功や早期切断では不足。上限超過に起因する拒否、結果なし、保持量上限以下。 |
| I03-009～011等 | 正常分割・長さなしの正常終端と不完全本文の相違を維持。header/body証拠がないのに正しい異常刺激が届いたとしない |

- 独立fixtureの送信記録には実writeのaccepted byte数・時刻・payload prefixを使用する。それだけではクライアントの受信を証明しない。テスト専用受信／本文読み出し境界の独立spy等により、実header、取得した展開済み本文byte数・境界byte・拒否根拠を相関する。保持量と累積取得量は別。上限+1の観測のために上限超過の保持や全body読込を要求しない。適切な上限検査でクライアントが切断した場合にfixtureの残りwrite失敗だけでFAILとしない。
- 上限超過とタイムアウト／切断／不正応答等を検査側で識別する根拠を記録する。固定の外部Error分類は変更しない。選定済みHTTP実装で必要な読取境界の独立観測が可能かは結線前に確認し、不可能なら別の証拠方式を承認するまでHOLD。予定データを読み取ったことにしてはならない。

## 3. 追加独立対照試験一覧（提案）

既存H番号の末尾はA: H49、I: H40。次の名前・番号を追加案とする。製品case-index 796件には含めない。正規受理17件・異常拒否59件、合計76独立テスト名。複数の独立mutationを明記した行は、そのテスト内で元の正規観測を毎回作り、1項目ずつ変え、個別の拒否条件を検査・識別して記録する。テスト名数と内部mutation数を混同しない。

各負対照では対応する正規fixtureを同じ検査器で受理できることを先に確認し、その後異常fixtureが当該条件の理由で拒否されることを要求する。単なる任意のpanic、未接続marker、タイムアウト、fixture生成の異常を期待拒否として扱わない。新規検査は区別可能な検査結果（テスト内の理由識別、又は専用の明示assertion）を用いる。既存H試験の名前を変更せず、新検査へ通すために正規観測の不足を補う場合は変更理由・前後の意味の一致を記録する。

### 3.1 A: RR02（9件）

| 番号 | Rustテスト名 | 刺激 | 期待判定 |
| --- | --- | --- | --- |
| RT-T03-H50 | `rt_t03_h50_cleanup_valid` | 通常の所有範囲の停止・後処理、完全証拠／報告 | 受理 |
| RT-T03-H51 | `rt_t03_h51_inflight_arrival` | 停止前に開始した通信の遅着・破棄のみ（新規送信なし） | 受理 |
| RT-T03-H52 | `rt_t03_h52_poststop_health` | 停止後、新規 GET /health | 拒否 |
| RT-T03-H53 | `rt_t03_h53_poststop_props` | 停止後、新規 GET /props | 拒否 |
| RT-T03-H54 | `rt_t03_h54_poststop_template` | 停止後、新規 POST /apply-template | 拒否 |
| RT-T03-H55 | `rt_t03_h55_poststop_tokenize` | 停止後、新規 POST /tokenize | 拒否 |
| RT-T03-H56 | `rt_t03_h56_poststop_completion` | 停止後、新規 POST /completion | 拒否 |
| RT-T03-H57 | `rt_t03_h57_poststop_create` | 停止後、新規 CreateUnit（正常次活動の開始ではない） | 拒否 |
| RT-T03-H58 | `rt_t03_h58_unjournaled_begin` | 呼出し一覧にある新規開始が全操作記録にない（逆方向も対応を検査） | 拒否 |

### 3.2 I: RR01/03/04/05/06（67件）

| 番号 | 指摘 | Rustテスト名 | 刺激 | 期待判定 |
| --- | --- | --- | --- | --- |
| RT-T04-H41 | RR01 | `rt_t04_h41_scheduled_before` | 予定完全証拠60099、期限60100、証拠→後処理→確定→報告 | 受理 |
| RT-T04-H42 | RR01 | `rt_t04_h42_scheduled_equal` | 予定完全証拠60100、UNKNOWN、READYなし | 受理 |
| RT-T04-H43 | RR01 | `rt_t04_h43_scheduled_after` | 予定完全証拠60101、期限内UNKNOWN報告、後着は外部観測のみ | 受理 |
| RT-T04-H44 | RR01 | `rt_t04_h44_no_complete` | 完全証拠なしの正規UNKNOWN・隔離、予定の欠落刺激あり | 受理 |
| RT-T04-H45 | RR01 | `rt_t04_h45_early_extra_proof` | 60099予定に加え200で完全証拠・CONFIRMEDを早期報告 | 拒否 |
| RT-T04-H46 | RR01 | `rt_t04_h46_scheduled_proof_missing` | 予定された完全証拠を削除 | 拒否 |
| RT-T04-H47 | RR01 | `rt_t04_h47_unexpected_complete` | 完全証拠なしの刺激に未予定の完全証拠を追加（報告後でも） | 拒否 |
| RT-T04-H48 | RR01 | `rt_t04_h48_no_supervision_fault` | 監督中断の実観測だけ欠落 | 拒否 |
| RT-T04-H49 | RR01 | `rt_t04_h49_wrong_communication_fault` | 通信中断を別種の中断に差し替え | 拒否 |
| RT-T04-H50 | RR01 | `rt_t04_h50_owner_not_missing` | 所有確認不能予定だが観測は所有確認成功 | 拒否 |
| RT-T04-H51 | RR01 | `rt_t04_h51_events_not_missing` | cgroup.events欠落予定だが有効原データあり | 拒否 |
| RT-T04-H52 | RR01 | `rt_t04_h52_child_not_missing` | 子終結未確認予定だが独立観測で終結確認済み | 拒否 |
| RT-T04-H53 | RR01 | `rt_t04_h53_ack_not_observed` | 停止受付のみの予定に対し受付観測がない | 拒否 |
| RT-T04-H54 | RR01 | `rt_t04_h54_proof_payload_mismatch` | 予定時刻一致、証拠の内容または採取元相関のみ不一致 | 拒否 |
| RT-T04-H55 | RR01 | `rt_t04_h55_accept_before_stimulus` | 予定完全証拠の配達より前に受理 | 拒否 |
| RT-T04-H56 | RR01 | `rt_t04_h56_late_changes_report` | 期限後の証拠で確定済みUNKNOWNをREADY／CONFIRMEDに変更 | 拒否 |
| RT-T04-H57 | RR03 | `rt_t04_h57_a_failure_confirmed` | I02-024の正規G・B未実行・完全解放の独立観測 | 受理 |
| RT-T04-H58 | RR03 | `rt_t04_h58_a_failure_unknown` | I02-025の正規G・B未実行・証拠不足・次活動拒否 | 受理 |
| RT-T04-H59 | RR03 | `rt_t04_h59_root_sender` | 配送R1の送信元のみ改変 | 拒否 |
| RT-T04-H60 | RR03 | `rt_t04_h60_root_recipient` | 配送R1の宛先のみ改変 | 拒否 |
| RT-T04-H61 | RR03 | `rt_t04_h61_root_kind` | 配送R1の種別のみ改変 | 拒否 |
| RT-T04-H62 | RR03 | `rt_t04_h62_root_target` | 配送R1の対象成果物のみ改変 | 拒否 |
| RT-T04-H63 | RR03 | `rt_t04_h63_root_parent` | 配送R1の親要求のみ改変 | 拒否 |
| RT-T04-H64 | RR03 | `rt_t04_h64_root_deadline` | 配送R1の期限を0又は上限外（0と上限外は各独立mutation） | 拒否 |
| RT-T04-H65 | RR03 | `rt_t04_h65_root_ref` | 配送R1の実行／活動／番号を不一致にする（各独立mutation） | 拒否 |
| RT-T04-H66 | RR03 | `rt_t04_h66_extra_acceptance` | R1以外の受理イベントのみ追加 | 拒否 |
| RT-T04-H67 | RR03 | `rt_t04_h67_b_call_event` | 呼出し一覧・入力はAのみ、BのCallイベントのみ追加 | 拒否 |
| RT-T04-H68 | RR03 | `rt_t04_h68_b_infer_event` | BのInferAcceptedイベントのみ追加 | 拒否 |
| RT-T04-H69 | RR03 | `rt_t04_h69_unaccepted_g` | Gなし異常経路でAのInferAcceptedのみ追加 | 拒否 |
| RT-T04-H70 | RR03 | `rt_t04_h70_infer_order` | AのINFER実開始と正常受理の順序逆転 | 拒否 |
| RT-T04-H71 | RR03 | `rt_t04_h71_release_owner_missing` | 実行開始済みI02-024/025の所有割当記録なし（各独立fixture） | 拒否 |
| RT-T04-H72 | RR03 | `rt_t04_h72_release_trace_missing` | 実行開始済みI02-024/025の解放journalなし（各独立fixture） | 拒否 |
| RT-T04-H73 | RR03 | `rt_t04_h73_release_evidence_mismatch` | 成立しない完全証拠をCONFIRMEDにする | 拒否 |
| RT-T04-H74 | RR03 | `rt_t04_h74_unknown_next_begin` | UNKNOWN後、次活動のBackend.beginが実行された | 拒否 |
| RT-T04-H75 | RR03 | `rt_t04_h75_report_trace_mismatch` | 独立解放報告と活動報告の相関・原因不一致 | 拒否 |
| RT-T04-H76 | RR03 | `rt_t04_h76_stop_trace_mismatch` | 停止対象／実操作IDの相関不一致 | 拒否 |
| RT-T04-H77 | RR04 | `rt_t04_h77_edit_before_allocation` | 未割当境界で元artifactなし、正規R2、単一フィールドのみ改変・拒否 | 受理 |
| RT-T04-H78 | RR04 | `rt_t04_h78_edit_allocated_candidate` | 確保済み候補境界で独立記録されたartifact候補と一致、単一改変・拒否、E未登録 | 受理 |
| RT-T04-H79 | RR04 | `rt_t04_h79_report_permuted` | 正常のreport tasks/artifacts/inference配列だけを並べ替え、実journal不変 | 受理 |
| RT-T04-H80 | RR04 | `rt_t04_h80_r2_sender` | 実配送R2の送信元のみ改変 | 拒否 |
| RT-T04-H81 | RR04 | `rt_t04_h81_r2_recipient` | 実配送R2の宛先のみ改変 | 拒否 |
| RT-T04-H82 | RR04 | `rt_t04_h82_r2_target` | 実配送R2の対象Gのみ改変 | 拒否 |
| RT-T04-H83 | RR04 | `rt_t04_h83_r2_parent` | 実配送R2の親要求のみ改変 | 拒否 |
| RT-T04-H84 | RR04 | `rt_t04_h84_r2_id` | 実配送R2の要求参照のみ改変 | 拒否 |
| RT-T04-H85 | RR04 | `rt_t04_h85_r2_extra_accept` | 応答改変経路に別の要求受理のみ追加 | 拒否 |
| RT-T04-H86 | RR04 | `rt_t04_h86_unexpected_candidate` | 未割当境界に根拠のない候補IDを追加 | 拒否 |
| RT-T04-H87 | RR04 | `rt_t04_h87_candidate_mismatch` | 独立確保記録と原本artifact IDが異なる（受信後との比較だけは通る） | 拒否 |
| RT-T04-H88 | RR04 | `rt_t04_h88_report_duplicate` | report内に同一IDの重複項目（件数を維持して別項目欠落） | 拒否 |
| RT-T04-H89 | RR04 | `rt_t04_h89_journal_reordered` | reportだけでなく実登録／配送／INFER順が逆転 | 拒否 |
| RT-T04-H90 | RR05 | `rt_t04_h90_normal_os_observation` | 正常停止・独立所有scopeと親子の実終結証拠の合成記録 | 受理 |
| RT-T04-H91 | RR05 | `rt_t04_h91_abnormal_os_observation` | 親の異常刺激、実終了理由、同じ子・後処理の正規合成記録 | 受理 |
| RT-T04-H92 | RR05 | `rt_t04_h92_child_interim_valid` | 子生存時の独立未確定観測→子終結→完全解放の合成記録 | 受理 |
| RT-T04-H93 | RR05 | `rt_t04_h93_normal_as_abnormal` | 正常停止時の終了理由を異常停止ケースに使用 | 拒否 |
| RT-T04-H94 | RR05 | `rt_t04_h94_interim_child_identity` | 途中観測の子のPID開始時刻またはInvocationIDのみ差替え（独立mutation） | 拒否 |
| RT-T04-H95 | RR05 | `rt_t04_h95_interim_missing` | 子生存時の未確定状態の観測が欠落 | 拒否 |
| RT-T04-H96 | RR05 | `rt_t04_h96_interim_child_dead` | 途中観測時の子が生存していない | 拒否 |
| RT-T04-H97 | RR05 | `rt_t04_h97_interim_after_release` | 途中観測を完全解放確定の後に置く | 拒否 |
| RT-T04-H98 | RR05 | `rt_t04_h98_abnormal_not_delivered` | 異常刺激が実行されていない、又は通常停止の後に作った記録 | 拒否 |
| RT-T04-H99 | RR06 | `rt_t04_h99_declared_oversize_early` | 実受信した宣言長262145を根拠に本文受信前に拒否 | 受理 |
| RT-T04-H100 | RR06 | `rt_t04_h100_stream_oversize_valid` | 長さなし分割本文、262144まで保持＋1 byte境界を実取得して拒否 | 受理 |
| RT-T04-H101 | RR06 | `rt_t04_h101_stream_exact_limit` | 長さなしの262144 byte全体・正常終端・正常受理の合成観測 | 受理 |
| RT-T04-H102 | RR06 | `rt_t04_h102_stream_header_only` | 長さなし分割超過ケースでheaderのみ観測、本文未取得 | 拒否 |
| RT-T04-H103 | RR06 | `rt_t04_h103_stream_write_only` | 送信側262145 bytesだが受信側が上限以下しか観測していない | 拒否 |
| RT-T04-H104 | RR06 | `rt_t04_h104_stream_wrong_reason` | 上限超過でなくタイムアウト／別の理由による拒否 | 拒否 |
| RT-T04-H105 | RR06 | `rt_t04_h105_stream_retention_over` | 上限検出したが保持量262144超 | 拒否 |
| RT-T04-H106 | RR06 | `rt_t04_h106_stream_declared_added` | 長さなし指定に対し実受信headerにContent-Lengthあり | 拒否 |
| RT-T04-H107 | RR06 | `rt_t04_h107_stream_payload_mismatch` | 実取得した境界部分が独立した送信fixtureのprefixと不一致 | 拒否 |

既存対照と新規名は独立。正規対照には境界の違いがある合成観測を含むが、製品に新規の経路・候補割当形式・OS動作を両方実装する要求ではない。実製品は既存ケースの正当な実経路を証拠付きで検査する。

## 4. 進行手順・準備試験の終了条件

| 段階 | 作業 | 終了条件／確認 |
| --- | --- | --- |
| RT-T05-06-A（承認済み） | 基準正本照合、RR01～06観測契約と番号付き対照試験仕様案 | 本文を確認・承認。テストコード未変更 |
| RT-T05-06-B（静的照合完了・実行未実施） | RR02 A側のテストコード・独立H50～58・検査gate改修 | 既存362名・既存H01～49不変、各条件の静的差分確認。実行の前に確認 |
| [RT-T05-06-C（準備PASS）](../../verification/runtime/test-first-evidence/t05-06-c-result.md) | A側固定runner再収集（要求RT-T03-004）、証跡保存 | A362全BLOCKED、fixture6/6、補強52/52（旧43＋新9）、gate7/7、警告0、実入力・証跡hash一致。D進行確認待ち |
| RT-T05-06-D | I側RR01/03/04/05/06のテストコード・独立H41～107・検査gate改修 | 既存I74名・H01～40・U/Aと共通観測互換性確認。実行前確認 |
| RT-T05-06-E | I側固定runner再収集（候補要求RT-T04-004）、証跡保存 | I74全BLOCKED、fixture6、補強101（旧34＋新67）、gate7、coverage gate旧19＋26対照一致、既存警告条件維持、入力・証跡hash一致。確認 |
| RT-T05-06-F | 統合再レビュー | 全796名、旧fixture23、補強176（旧100＋新76）、gate28、coverage対照45、実行当時のSHA・証跡一致、RR01～06の静的反例の拒否と正規受理を照合。未解決・観測限界を列挙。実装移行は別途確認 |

A/I別に固定runner・固定Rust・--frozenを保つ。現行Workflowはそれぞれt03-request.json/t04-request.jsonの変更時に起動し、H prefixで対照を収集するので新しいH番号で再利用可能。準備gateが保持するREINFORCEMENT完全名集合だけを承認番号に合わせる。旧証跡のファイルは変更しない。Workflow・runner・依存・製品case-indexとU側のソースを変える必要が出た場合は実行せずに確認する。共有型に影響がなければUの固定runner再実行は不要とし、直近入力blobの不変性を照合する。変更があれば再実行範囲を別途確認する。別原因のpanic、欠落・無視・重複・偽PASSは準備FAIL。各製品テストは未接続markerのみでBLOCKED、製品アサーション実行0、製品coverage未測定のまま。

製品実装の開始には残留指摘の解消・再レビューと利用者承認が必要。実I04 driverの確認やHTTP読取境界の実結線、製品inventory／coverageの実測は本準備工程に含めない。

## 5. 正本・変更候補

- [A contract](../../verification/runtime/contract-tests-a01-a23/tests/contract.rs)、[A検査](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs)、[A gate](../../verification/runtime/contract-tests-a01-a23/verify-preimplementation.py)
- [I contract](../../verification/runtime/contract-tests-i01-i06/tests/contract.rs)、[I checks](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs)、[I tests](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs)、[Unix fixture](../../verification/runtime/contract-tests-i01-i06/tests/unix_fixture.rs)、[固定無害process](../../verification/runtime/contract-tests-i01-i06/fixture_process.py)、[I gate](../../verification/runtime/contract-tests-i01-i06/verify-preimplementation.py)
- [U09～27](../../verification/runtime/contract-tests-u09-u27/tests/runtime_u09_u27.rs)、[U観測契約](../../verification/runtime/contract-tests-u09-u27/tests/contract.rs)
- [基準commit](https://github.com/mayusaki3/SansaCortexLab/tree/6d0dad2a3584b025e39c5bf56dee34e1f810e110)、[テスト仕様](test-spec.md)、[先行作成](test-implementation.md)、[統合再レビュー](test-integration-re-review.md)、[従来補強計画](test-reinforcement-plan.md)
- [A workflow](../../.github/workflows/runtime-test-backend.yml)、[I workflow](../../.github/workflows/runtime-test-integration.yml)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [RT-T05 テスト補強計画](test-reinforcement-plan.md) > RT-T05-06 残留検出力補強設計・対照試験仕様
