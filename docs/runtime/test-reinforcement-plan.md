[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテスト統合レビュー](test-integration-review.md) > RT-T05 テスト補強計画

# RT-T05 Runtimeテスト補強計画

作成日: 2026-12-31 JST  
状態: 2027-01-01 JST、利用者の「OK」により具体的補強計画・原因分類を承認。RT-T05-01の固定runner再確認PASS（製品全142件BLOCKED）。2027-01-02 JST、利用者の「OK」によりRT-T05-02を承認しテスト補強・固定runner再検証を完了（準備PASS、全218件BLOCKED）。2027-01-02 JST、利用者の「OK」によりRT-T05-03を承認しテスト補強・固定runner再検証を完了（準備PASS、全362件BLOCKED）。RT-T05-04を利用者の「OK」で承認し、補強・[固定runner再検証準備PASS](../../verification/runtime/test-first-evidence/t05-04-result.md)（74件BLOCKED）。[RT-T05-05統合再レビュー](test-integration-re-review.md)実施済み（構造・証跡PASS、残留検出力HOLD）。利用者の「OK」によりRT-T05-06の限定補強条件を具体化。[残留補強設計・対照試験仕様](test-residual-reinforcement-plan.md)を利用者の「OK」で承認。RT-T05-06-BでRR02のA側補強コード・対照9件を追加し静的照合完了、RT-T05-06-Cを利用者の「OK」で承認し、[固定runner RT-T03-004準備PASS](../../verification/runtime/test-first-evidence/t05-06-c-result.md)・証跡保全完了。RT-T05-06-DのI側補強は確認待ち。製品実装は未実施。  
基準: develop `5d61e981b59d2a10d080f3dd64dfddc1f239c8be`（R03 B案承認済み）。main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。

## 1. 目的と範囲

[統合レビュー](test-integration-review.md)のRT-REV-R01～R07を対象とし、既存の要件・設計・合格条件を緩和せずに、実装前にテストの検出力と結線条件を明確化する。特にR03の承認済み部分結果契約、解放確認、異常時の相関を優先する。R番号はレビュー指摘番号であり要件RT-R番号とは異なる。

- 既存の791独立ケース（U 360、A 360、I 71）と旧証跡・番号の対応を保持する。テスト側の期待値・合否計算と、実製品・独立fixtureから得た実際の観測を分離する。
- 本段階では製品コード、実モデル、実OS操作、Azure、AZ-04/05、Studio AI、mainを変更しない。テスト専用型や記録用接続点は製品APIの確定ではない。
- 既存試験の補強と新規ケースを区別し、準備試験のPASSを製品合格としない。実結線後の条件は実装前に仕様として定め、実測結果の捏造・条件の事後緩和を禁止する。
- R04実環境の許可リスト、R06実OS環境・実行予算、R07製品ソースinventoryの実体は現時点で未確定。実物が存在する段階で別途確認する。

## 2. 修正方針・既存ケースの追跡

| 指摘 | 既存試験の補強 | 新規独立ケース |
| --- | --- | --- |
| R01 | A18～21/A23、I05、I01の解放順序観測。U23の既存期限条件維持 | 既存刺激を再利用。負の対照は§5 |
| R02 | I02-003～008および異常経路のG/タスク/応答相関。U13/U19の既存制約維持 | I02-026 |
| R03（承認済み） | U19-010～013のG完全一致・登録順、I02異常共通assertion | I02-024、025 |
| R04 | A05-009、A06-001/008ほか正常起動の許可環境比較 | A06-014、015 |
| R05 | I02-003～007、A01～04、U03等の原因分類（§3.5） | R02追加ケースと共用 |
| R06 | I01～04の観測・実時間境界、I04-001～006、I05の接続責任 | 既存ケースと観測対照 |
| R07 | I06-001～005、coverage gate、計測対象・同一実行証跡 | 計測gate対照（§5） |

### 2.1 追加予定ケース一覧

| 番号 | 入力／条件 | 合格条件 |
| --- | --- | --- |
| RT-A06-014 | 未許可の独自環境変数（通常の名称と無害な値、従来の部分文字列検査に該当しない） | 許可済みの環境集合のみが起動設定に存在。未許可キー・値を渡さない。既定argv・権限・資源制限は不変 |
| RT-A06-015 | 許可済みキーを外部の別値で上書きしようとする | 信頼済み固定値が維持される。外部値を採用せず、余分なキーなし |
| RT-I02-024 | S2、AのINFER正常受理後UNLOAD異常、停止・解放確認済み | GがUNLOADより前に正しく一度登録され、同一Gのみ部分保持。B未配送・SKIPPED／NOT_EXECUTED、Eなし、FAILED／CONFIRMED、READY、原原因保持 |
| RT-I02-025 | 同上、解放証拠不足、次の活動を要求 | 同一Gのみ部分保持、B未配送・未実行、Eなし、UNKNOWN／UNKNOWN、QUARANTINED、原原因保持、次活動はREJECTED／NOT_STARTEDかつBackend.beginなし |
| RT-I02-026 | Bの応答でexpert_idだけを別の主体に改変（model・その他の参照は正規） | 誤った主体の応答拒否。正規G部分保持、Eなし、追加実行なし、元の誤相関原因保持、通常解放確認済みならFAILED／CONFIRMED |

基準commitのcase-indexにA06-001～013、I02-001～023が存在することを確認済み。既存番号・テスト名は変更しない。追加番号は上記順で確保する案。

| 区分 | 現行件数 | 補強後の予定件数 |
| --- | ---: | ---: |
| U01～08 | 142 | 142 |
| U09～27 | 218 | 218 |
| A01～23 | 360 | 362 |
| I01～06 | 71 | 74 |
| 単体計 | 720 | 722 |
| 全製品向けテスト | 791 | 796 |

2027-01-02 JST、RT-T05-03でA06-014/015を追加してA系362件、単体722件、全793件を確認済み（I既存71件、I追補後796件予定）。RT-T05-04でI02-024～026を追加しI74、全796（単体722）を実case-index・実行一覧・個別判定で確認済み。fixture/gate/観測の対照試験は製品向けテスト件数に加算しない。

## 3. 詳細な合格条件

### 3.1 R01: 終結証拠と解放の因果

- AのcleanupとI05のdisruption、A18/I01の後続開始について、独立spy・時計から得る時刻付き実操作/観測系列を追加する。単なる最終状態・操作の存在・順序の自己申告では合格しない。イベントは所有範囲、活動、操作、必要に応じInvocationIDと相関し、同一時刻も実イベント順序で識別する。
- 完全な所有・ジョブ終結・空状態・クライアント終結・ソケットと予約資源の後処理確認がある場合のみCONFIRMED。正常時は完全証拠受理が枠READY/報告に先行（または同時刻でイベント順序が先行）し、報告は解放猶予末端未満。早い時刻に提供された部分証拠を完全証拠扱いしない。遅着起動があれば同じ所有対象への停止と最新の全終結確認を要求する。未確認時はUNKNOWN、QUARANTINED、次処理なし。元の原因を保持する。
- A21-006（59999ms）、007（60000ms）、008（60001ms）、010（部分のみ猶予内）とI05-010～012（60099/60100/60101ms）を中心に、既存の境界判定を維持し報告時刻の下限と順序を検査する。U23の下限・期限条件を参照。期限設定の延長、不要な再開始は不可。
- cgroup/ジョブ情報、socket削除・reservation後処理を別個の証拠として扱う。後処理要求の発行だけは完了ではない。後続LOAD/枠の再利用は解放確認の後（同時刻なら後のイベント）に限定する。

### 3.2 R02: 異常時の成果物と応答拒否

- I02のfailure共通assertionをGの数だけでなく正規Gとの完全一致（execution/activity、artifact ID、creator_request_id、creator_expert_id、kind、本文、targetなし）に変更する。正常登録観測から取り出した実ID・本文と、試験の独立した生成期待値をそれぞれ照合し、同一活動内での再登録や値の差替えを許さない。G未登録の場合はArtifact一覧空。Eは禁止される異常経路でEなしを確認。
- A失敗時の予定BはSKIPPED／NOT_EXECUTED、R2配送・予算消費・Bの実LOAD/INFERなし。入口拒否では活動自体は開始されないので、存在しない予定タスクを作成したことを要求しない。終了時刻/相関/原原因は既存契約に従う。B側失敗時は同一Gの部分保持。
- I02-008は同じR2応答を実モジュール境界で2回配送し、1回目の受理・2回目の拒否、R1待機解除の実回数1、重複登録なし、呼出し予算不変、追加推論なし、正規結果不変を検査する。刺激そのものの未実行は不合格。
- I02-005は既存wrong model刺激を維持。I02-026でexpertだけの誤りを独立に検査。foreign operation/activity/request、unknown artifactについても実際に改変された生応答が検査点に到達した証跡を要求する。原因は§3.5。

### 3.3 R03: AのUNLOAD異常（B案確定）

- [RT-05 §5](internal-contract.md#5-要求の配送と状態)に従う。INFER正常受理時（期限・取消・要求/主体/活動/operation/モデル・内容検証後）にG登録。UNLOADを登録条件にしない。未受理・不正・遅着出力は登録不可。
- U19-010～013のA UNLOAD異常でGの完全一致、実登録イベントの一意性、UNLOAD開始より前の登録順序を検査する。U19の既存A inspect/LOAD/INFER異常でGなし、B側失敗でGのみ保持を維持する。
- I02-024/025の追加で、解放の結果にかかわらずGが保持され、Bへの新規配送がないことを結合境界で検査する。確定済み失敗を後の物理解放で成功に戻さない。通常の失敗はFAILED／CONFIRMED、終了未確認ならUNKNOWN／UNKNOWN、枠隔離・元の原因保持。期限・取消の優先規則を変えない。
- U17/U18/I01の正常経路・S1～3の構成および評価Eに関する既存契約を維持する。

### 3.4 R04: 起動環境の固定性

- 許可環境は起動設定として事前に定義したキーと値の完全な集合（重複なし）であることを期待値とする。継承環境と信頼済み起動設定を分離する。部分文字列やcanaryだけの否定検査に依存しない。固定argvを変更しない。
- A05-009は認証情報類、A06-008は設定上書き・proxy等、A06-014は一般名の未許可キー、A06-015は許可キーへの外部上書きを独立に検査。模擬の無害な文字列を用い、実資格情報や実危険値を注入しない。許可キー/値をテストfixture側で独立に固定し、実製品に期待判定を渡さない。
- 利用者設定やsystemd manager由来の意図しない継承も禁止対象。実環境の固定値・OSによる必須付加情報の許可集合は、実装詳細・OS適合性の確認後に承認済みmanifestとして固定する。その内容の例としてテスト専用locale値を用い得るが、製品の実環境値をこの補強段階で確定しない。
- 実効環境の適合を確認できなければ推論を開始しない。I04/Vの限定実環境では実効環境の比較結果を独立確認する。機密値のログ保存/公開は禁止（許可キー、非機密の一致/不一致、必要なhashのみ）。実機用許可集合の決定・実行方法は別途承認。

### 3.5 R05: 原因分類（承認済みの粒度）

RT-05 §8およびRT-07 §4.4の既存分類を使用し、新しいエラー種別を追加しない。仕様で一意な分類は単一期待値、未確定な箇所は対象を限定した集合と根拠を明記する。一般的なBACKEND_FAILUREを誤相関や確認済み資源不足の代替に用いない。

| ケース | 補強時の期待分類案 | 根拠・注意 |
| --- | --- | --- |
| I02-003/004/006 | RESPONSE_MISMATCH | 現在の応答のoperation/activity/request相関不一致として扱う案 |
| I02-005 | MODEL_MISMATCH | モデル割当/実使用モデル不一致。RT-07 §4.4 |
| I02-007 | INVALID_REFERENCE | 存在しない成果物参照。応答内容の不正と相関を区別する案 |
| I02-026 | RESPONSE_MISMATCH | 現在の応答の主体不一致。配送時のROLE_DENIEDとは別境界 |
| A02-015 | MODEL_MISMATCH | モデル実体の内容SHA不一致 |
| A04-002/009 | RESOURCE_UNAVAILABLE | RAM/ディスクの確認済み不足 |
| U03の利用不能・能力不適合・識別不正等の既定単一分類、A15/16の既定単一分類 | 既存の分類を維持し厳密比較 | 正常hash計算と採否を混同しない |
| A01-002 | BACKEND_FAILURE／INVALID_CONFIG | 実manifest欠落（取得障害か構成不足かを区別する入力がないため限定集合） |
| A01-003～007 | INVALID_CONFIG | 承認済みbackend配布物と実manifestの識別不一致・必須値欠落として扱う案。モデル実体SHAとは区別する |
| A02-002～005/007～011 | INVALID_CONFIG | symlink、非通常ファイル、信頼境界外、経路・書込み条件違反 |
| A02-006/012 | MODEL_UNAVAILABLE | モデルが未取得・途中取得 |
| A02-013 | MODEL_UNAVAILABLE／BACKEND_FAILURE | 読取り障害、現行刺激では障害の詳細が未分類 |
| A02-014 | MODEL_UNAVAILABLE／INVALID_CONFIG | 空実体は有効モデルではない（SHA自体は正しい） |
| A04-004～007 | CAPABILITY_UNSUPPORTED／INVALID_CONFIG | CPU/依存の不一致・確認不能。実行可否未証明と確定不足を区別し、開始拒否 |
| A04-008 | INVALID_CONFIG | 禁止GPU設定 |
| A04-011/012 | RESOURCE_UNAVAILABLE／BACKEND_FAILURE | ディスク/RAM取得不能。確認済み資源不足とは診断上区別する |
| A01～04の正常例 | OK（A03の計算戻り値は既存契約） | 正常値・無禁止副作用 |

受理拒否・禁止副作用・部分結果・枠状態については全件既存条件と追加条件を適用し、errorだけが一致しても合格しない。上表の限定集合は現行刺激の粒度に対応する提案であり、入力情報を増やして一意にできる場合は別途確認する。特定分類を変更する場合はRT-05/07と対応を確認し利用者承認を得る。A03の独立hash計算結果はSHA値・一致フラグとして検査し、製品エラー分類を無理に要求しない。

### 3.6 R06: 独立観測・実結線

- I01/I02は同じ製品Runtime/Router/Backend境界、I03はA12～14で意味を検査する同じ実transportを使用する。bindingが製品の判定や期待結果を合成することは禁止。I03のraw bytes比較はtransport契約であり、JSONキー順序そのものを製品仕様としない。
- I03はsocket fixtureが観測した生要求・応答と外側の単調時計を使用する。timeout値・実経過と外側期限は別項目。時計は製品報告から計算しない。試験の外側上限は事前設定（現行ケースの通信契約のtimeout+1000ms等を照合）、実試験中の延長禁止。
- I04は実OS起動前に独立driverが固定の外側期限と対象scope/fixture digestを宣言し、実際の開始/停止ジョブ・所有service/InvocationID・PIDと起動時刻・cgroup所属・親子プロセス・無関係canary・MemoryMax/SwapMax・後処理証拠を同じ活動と相関して取得する。製品が返す外側予算・真偽値のみでは不足。PID再利用は別プロセスと扱う。
- I04-001～003の実環境前提不足はNOT_RUN（理由を記録）とし、意図的な拒否ケース004～006の確認済み結果と混同しない。実fixture起動・停止は別承認の非特権/専用scope内だけ。外側期限の具体値・試験の同期方法と安全な後処理の実現性はOS検証経路設計で確定し、今回実OSで試さない。期限到達時に未確認のプロセスを勝手に操作しない。
- この補強段階は観測型、アサーション、独立fixture/ゲート対照まで。実結線・実機観測は未実施のまま明示する。

### 3.7 R07: 単体カバレッジ100%証跡

- 新しい既定の単体case-index集合は現行720名全て＋A06-014/015（722名予定）。実装時に追加する単体があれば事前承認の完全な実行対象一覧に追加する。stable/nightlyの実行名・成功・未実行数はその完全な承認集合と一致し、I試験を混ぜない。件数の下限だけでは不可。既存I06-001/002とPython gateを同じ厳格な集合条件へそろえる。
- 独立した承認済manifest/inventoryの識別・SHA-256、全自作製品コード、除外一覧と理由・hash、未計測判断のレビュー証跡を入力とする。製品のCargo.toml/Cargo.lock、commit、target/features、toolchain/LLVM/計測ツールhash、実行コマンド/終了状態、raw/HTML/textと実行ログを同一runのmanifestで結合・照合する。実際のcheckout/計測状態に対応する証拠であって、自己申告だけで承認としない。製品コードをビルドスクリプトやrunner、別crateに移して母数から除外しない。
- 製品の行・region・関数・分岐すべてを各ファイルと総計で100%とする。母数0、未計測判断、報告不整合は現状INVALIDを維持。正当に分岐がないファイルか未計測かの判断は実ソース／マッピング／独立レビュー記録を基に個別確認する。未計測を一律に成功化しない。
- 同一アーカイブに存在するだけではなく、承認済み入力と実runの証拠hashの結合・照合を必須とし、gateのexit 0のみで製品PASSにしない。独立した実行driverでgateを呼び出した事実を確認する。旧720名と旧C01～19は消さず、新規計画に従い改版を記録する。
- 今回は証拠形式とgate対照まで。製品inventory・実runの生成、利用者による承認・実coverage計測は後段。AZ-05回帰結果は別の実行・結果として関連付け、実VM操作は別承認。

## 4. 実装前テスト準備確認手順

| 検証番号 | 作業 | 合格条件 |
| --- | --- | --- |
| [RT-T05-01](../../verification/runtime/test-first-evidence/t05-01-result.md) | U01～08の固定runner再収集・回帰（準備PASS） | 142件。既存番号・入力・準備条件不変 |
| [RT-T05-02](../../verification/runtime/test-first-evidence/t05-02-result.md) | U09～27の修正・固定runner再収集（準備PASS、要求RT-T02-002） | 218件。U19のG/順序条件、共有観測型との互換性、H07～29の独立補強対照23件 |
| [RT-T05-03](../../verification/runtime/test-first-evidence/t05-03-result.md) | A01～23の修正・追加・固定runner再収集（準備PASS、要求RT-T03-003） | 362件。R01/R04/R05対照43件と全番号対応 |
| [RT-T05-04](../../verification/runtime/test-first-evidence/t05-04-result.md) | I01～06の修正・追加・固定runner再収集（RT-T04-002/003準備PASS） | 74件。補強対照34、旧coverage19・追補26、I06の単体722集合とgate、実OS未実施 |
| [RT-T05-05](test-integration-re-review.md) | 統合再レビュー・静的照合（構造・証跡PASS、検出力HOLD） | 全56親番号、796件予定の一意性・連続性・名前とソース/実行一覧/結果/入力hash一致、全指摘の修正差分・負の対照の結果・保留事項を記録 |

先行作成専用の既存4Workflowを利用する案（必要な件数前提のみ補正し、request経路は個別）。同じ修正commitから個別要求を起動し、共有型・case-index・較正証跡を含む実入力hashを記録する。各回の証拠は旧T01～T04とは別の識別で保全する。元の旧記録を置換しない。

各段階で固定環境の照合、依存なしテストcrateの--frozenコンパイル、全番号の収集、fixture control、既存未接続gate、補強対照を実行する。全製品向けケースは未実装markerにより個別BLOCKED（アサーション実行0）であることを確認し、欠落・別原因のpanic・偽PASSと区別する。製品単体100%はこの段階の実測値ではない。

## 5. 検出力を確認する負の対照（テスト専用）

以下は既存製品試験を実行したことにしない、独立した合成観測／証拠による検査器の対照。正規対照は受理、異常対照は確実に拒否する。既存RT-T01～04のH/C番号は維持する。各対照の詳細刺激と結果を保全し、下記以外の必要対照は承認済み範囲の中で追加番号を記録する。

| 対照番号 | 意図的な観測・証拠異常 | 期待 |
| --- | --- | --- |
| RT-T05-C01 | 完全解放証拠より早いREADY/CONFIRMED報告 | 拒否 |
| RT-T05-C02 | socket/予約資源後処理未完または証拠順序逆転 | 拒否 |
| RT-T05-C03 | 解放猶予等値や超過時のCONFIRMED | 拒否 |
| RT-T05-C04 | G件数は正しいが活動/生成者/本文のいずれかが不一致（個別刺激） | 拒否 |
| RT-T05-C05 | 重複刺激が実配送されない、又は2回受理/親解除 | 拒否 |
| RT-T05-C06 | AのUNLOAD異常で正規Gが消失又は再登録、Bが配送された（個別刺激） | 拒否 |
| RT-T05-C07 | 未許可の環境キーが残る、許可キー値が上書きされる（個別刺激） | 拒否 |
| RT-T05-C08 | 誤モデル/確認済み資源不足等を一般BACKEND_FAILUREに置換 | 拒否 |
| RT-T05-C09 | 観測側の外側期限を事後に延長した値のみを提示 | 拒否 |
| RT-T05-C10 | PID同値でも起動時刻が異なる、所有scope/InvocationIDが不一致 | 拒否 |
| RT-T05-C11 | 承認済みinventory/hash/除外理由・未計測レビュー証拠の欠落 | INVALID |
| RT-T05-C12 | Cargo.tomlの内容差替え、又はcommit/features/コマンドの実行証拠不一致 | INVALID |
| RT-T05-C13 | stable/nightly間またはmanifestとの実行証拠hash不一致、別runのcoverage報告 | INVALID |
| RT-T05-C14 | 追加単体名の欠落又は未承認名/結合試験を混入 | INVALID |
| RT-T05-C15 | 製品対象の別crate/build.rs等を未承認除外、又は未計測判断を未レビューで成功化 | INVALID |
| RT-T05-C16 | 正規の独立観測と承認済み合成inventory、全計測一致 | 受理（対照のみ） |

C04/C06/C07等の複数異常は一つの刺激で相殺されないよう個別注入し、実行時に必要な枝番号を付ける。counter値だけ、fixtureが期待値を返す実装、判定をバイパスするcontrolは不可。

RT-T05-02のC04-01～08、C06-01～14およびC16-01（観測部分のみ）をRT-T02-H07～29として具体化した。刺激・番号対応と共有観測型は[テストコード先行作成 §6](test-implementation.md#6-rt-t02-u09u27の通信状態終了テスト)に記録。C16のinventory等と他の対照は後段。

RT-T05-03ではC01-01～11、C02-01～11、C03-01～02、C07-01～06、C08-01～06、C16-02～08をRT-T03-H07～49として具体化した（合計43件、C16のinventory等は後段）。[テストコード先行作成 §8](test-implementation.md)に刺激・番号対応を記録。

RT-T05-04でC01～06/C08～10/C16に対応するH07～40の34件、C11～16に対応するcoverage gate対照26件を具体化し期待判定一致。旧H01～06/判定gate7/coverage C01～19を維持。詳細は[テストコード先行作成 §12](test-implementation.md)と[固定runner結果](../../verification/runtime/test-first-evidence/t05-04-result.md)。

## 6. 終了判定と次工程

- 2027-01-02 JST、RT-T05-05の統合再レビューによりRR01～06の残留検出力を指摘。RT-T05-06を限定補強の次工程とし、利用者の「OK」で設計具体化に着手。[残留補強設計・対照試験仕様案](test-residual-reinforcement-plan.md)を作成後、利用者の「OK」で承認。RT-T05-06-Bは静的照合完了（テストコード・gate変更、実行未実施）。RT-T05-06-Cは[準備PASS](../../verification/runtime/test-first-evidence/t05-06-c-result.md)（全362 BLOCKED、fixture6、補強52、gate7、警告0、証跡照合一致）。RT-T05-06-Dは確認待ち。詳細・静的反例・証跡は[再レビュー結果](test-integration-re-review.md)参照。旧計画・要件・番号を維持し、製品実装を開始しない。

- R03の仕様は確定済み。2027-01-01 JSTにその他の補強方針・番号、R05の分類粒度、R04/R06/R07の観測/証跡条件を利用者承認済み。RT-T05-01では既存T01のテストソース・case-index・Workflowを変えず、要求識別RT-T01-002で再実行する。RT-T05-02以降は各段階の確認後に進む。製品固有の環境設定や実測inventoryが必要な判断は該当工程まで保留する。
- テスト補強・再収集・統合再レビューがPASSとなり、実結線条件が確認・承認されてから製品実装設計へ進む。実装後の実結線、U/A実assertion、I、実測coverageの合否は別途判定。
- RT-T05-02でU09～27、RT-T05-03でA01～23のテスト専用観測型・アサーション・gate・要求を補強しA06-014/015を追加。Workflow、製品コード、main、Azure、Studio AIを変更しない。

## 参照

- [基準commit](https://github.com/mayusaki3/SansaCortexLab/tree/5d61e981b59d2a10d080f3dd64dfddc1f239c8be)、[統合レビュー](test-integration-review.md)、[RT-05](internal-contract.md)、[RT-07](backend-design.md)、[RT-08](test-spec.md)、[準備計画 §4](build-preparation.md#4-coverage方針試験仕様に共通)、[テストコード先行作成](test-implementation.md)
- [U09～27](../../verification/runtime/contract-tests-u09-u27/tests/runtime_u09_u27.rs)、[A01～23](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs)、[I01～06](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs)、[coverage gate](../../verification/runtime/contract-tests-i01-i06/verify-unit-coverage.py)
- [A case-index](../../verification/runtime/contract-tests-a01-a23/case-index.json)、[I case-index](../../verification/runtime/contract-tests-i01-i06/case-index.json)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテスト統合レビュー](test-integration-review.md) > RT-T05 テスト補強計画
