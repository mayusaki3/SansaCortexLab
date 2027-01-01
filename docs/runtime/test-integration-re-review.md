[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテスト統合レビュー](test-integration-review.md) > RT-T05-05 統合再レビュー

# RT-T05-05 Runtimeテスト統合再レビュー

実施日: 2027-01-02 JST  
承認: 利用者の「OK」によりRT-T05-05の静的統合再レビューを実施。  
基準: develop `f422f34413ad99ec97a5e4596060398adc373785`、main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。  
判定: **構造・証跡照合PASS、テスト検出力の再レビューHOLD、製品実装移行HOLD。**  
範囲: RT-T05-01～04最終版と旧証跡、R01～R07の補強結果。製品・実OS・Azure・モデル・Studio AI・mainには変更を加えない。新たなRust実行・Actions起動は行わない。

## 1. 静的照合・既存準備試験の結果

| 最終版 | 親番号 | 製品向けテスト数 | BLOCKED | 既存fixture | 補強対照 | 未接続gate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [T05-01](../../verification/runtime/test-first-evidence/t05-01-result.md) U01～08 | 8 | 142 | 142 | 5/5 | — | 7/7 |
| [T05-02](../../verification/runtime/test-first-evidence/t05-02-result.md) U09～27 | 19 | 218 | 218 | 6/6 | 23/23 | 7/7 |
| [T05-03](../../verification/runtime/test-first-evidence/t05-03-result.md) A01～23 | 23 | 362 | 362 | 6/6 | 43/43 | 7/7 |
| [T05-04](../../verification/runtime/test-first-evidence/t05-04-result.md) I01～06 | 6 | 74 | 74 | 6/6 | 34/34 | 7/7 |
| 合計 | 56 | 796 | 796 | 23/23 | 100/100 | 28/28 |

単体722、結合74。旧791名の保持、A06-014/015、I02-024～026の5件の追加、親番号内の連続性・一意性、case-index・Rustテスト名/入口の静的対応・収集一覧・個別判定・実行ログの対応、RT-R01～12の追跡先存在を確認。追跡先存在は実装適合や全条件の検出力を意味しない。A/Iの警告0、U01～08の既存6件、U09～27の既存12件は未接続時の保留事項。最終Iのcoverage gate対照は旧19/19＋補強26/26（期待する拒否・不足判定を含む）。

- 基準commitの関連211ファイルをGit blob SHAで照合。
- 旧版を含む10回のActionsについて実行ID、commit、attempt、branch、successをGitHub上で確認。実行当時のcommitから採取した132入力のSHA-256、保存展開証跡133 hashを照合。最終4回のみでは実入力51、内部証跡53 hash一致。
- 10回分の実行当時のPython準備gateを隔離コピーで再実行（coverage gate対照も該当3回分）。保存された出力とバイト一致。Artifact ZIP自体の再ダウンロードは実施せず、旧結果で記録されたZIP検証、保全された展開証跡、実run metadataを区別した。
- 新規のRustアサーション実行は0。環境にRust compilerがなく、対照追加・実行は本段階の承認範囲外。製品向けアサーション実行数・製品PASSは0、全796 BLOCKED。製品100% coverageは未測定。

独立照合成果物: [監査スクリプト](../../verification/runtime/test-first-evidence/t05-05/review-audit.py)、[ログ](../../verification/runtime/test-first-evidence/t05-05/audit.log)、[基準blob一覧](../../verification/runtime/test-first-evidence/t05-05/current-blobs.json)、[歴史run・入力blob対応](../../verification/runtime/test-first-evidence/t05-05/run-inputs.json)。再現時は基準commitのファイルをCURRENT_ROOT、各入力blobをそのSHA名でBLOB_CACHEへ取得し、監査ファイルとJSON2点を同じディレクトリに配置して `python3 review-audit.py CURRENT_ROOT BLOB_CACHE` を実行する。監査は合成準備gateの再実行と静的照合であり、製品呼出しではない。

## 2. 旧指摘R01～R07の再レビュー

R番号はRT-REV-R番号であり、要件RT-R番号とは別。

| 指摘 | 改善の確認 | 再判定 |
| --- | --- | --- |
| R01 解放証拠・順序 | Aの証拠時刻・owner・後処理順序、Iの期限・解放観測・原因保持を追補 | HOLD: RR01/02/03 |
| R02 G・要求/応答相関 | U/IのG完全一致・登録snapshot、重複応答対照 | HOLD: RR03/04 |
| R03 A UNLOAD異常のB案 | U19のG保持とB未配送、I02の追加3件 | HOLD: RR03 |
| R04 起動環境 | Aの完全許可集合・値の独立比較、個別負対照 | 準備確認済み。実環境集合・有効環境の観測は保留 |
| R05 原因分類 | Aの分類・原因保持・禁止副作用の個別対照、Iの原因比較 | 準備確認済み。実製品分類は未実施 |
| R06 独立観測 | Iの時計、Unix fixture、PID/起動時刻/InvocationID等、外側期限を追補 | HOLD: RR01/05/06。実OS別途 |
| R07 coverage | 外部承認SHA、driver、全checkout inventory、完全単体名集合、raw証跡、計測・未計測判断のgate | 合成gate準備確認済み。実製品inventory・driver・tool hash・実測は保留 |

## 3. 残留指摘（静的反例。未実行）

以下は既存条件を緩和せず、観測の欠落や矛盾をアサーションが受理し得ることをソース上で示したもの。製品不具合という判定ではない。RR番号は今回のレビュー追跡番号であり、製品テストの番号追加ではない。参照は上記基準commitの行番号。

### RR01 — I05の解放刺激の一致・先行条件 (R01/R06)

[checks.rs L74–125](../../verification/runtime/contract-tests-i01-i06/tests/checks.rs#L74-L125) では完全証拠なら時刻を問わずfactsを更新、末尾で予定証拠時刻がリストに含まれることだけを要求する。 [I05-010](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L796-L800) の予定完全証拠は60099 ms。猶予期限60100 ms。例えば全行同一ownerで、以下の時系列を与えると、静的には現在の検査条件を満たし得る。

| ms | 観測 |
| ---: | --- |
| 100 | CleanupStarted(deadline=60100), StopRequested |
| 150 | LateStart, StopRequested |
| 200 | Proof(complete), SocketRemoved, ReservationReleased, ProofAccepted, Ready, Reported(Confirmed, BackendFailure) |
| 60099 | Proof(complete) |

他の集計をこの時系列に合わせた場合、予定刺激前の解放確定を排除できない。予定された証拠刺激との厳密な比較、未許可の追加完全証拠の拒否、証拠後の確定・報告を個別検査する必要がある。さらに [disruption](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L350-L366) はイベント種別を入力しても種別固有の障害観測を要求しない。I05-003/005/006/007/008/009は同じ未確定型のtraceで合格し得る。各種の独立障害刺激・欠落証拠と解放結果を紐付ける。

### RR02 — Aの停止後の新規推論/LOADの検出 (R01)

[verify_cleanup_evidence](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L359-L371) はcleanup操作のみを抽出して照合し、[cleanup_case](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L421-L451) はCreateUnit等を禁止するが、例えばcompletionのHTTP呼出しを追加してもこの検査で排除できない。RT-07の停止要求後の後続ロード・推論禁止に対し、新規開始の呼出しを漏れなく観測・拒否し、開始済み通信の結果到着と区別する。

### RR03 — I02のA失敗・解放・B未配送の統合相関 (R01/R02/R03)

[failure](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L147-L208) はG snapshot/登録、呼出しと入力のPerson、Bスキップ、Bの受理イベント未存在等を照合するが、別journalのEvent::Call(B)やInferAccepted(B)、別IDの追加受理、Gなしの場合のA受理を一般には照合しない。Gありでは登録が受理より後、UNLOADより前だがINFER呼出しと受理の順序が不足する。既により厳密な[U側検査](../../verification/runtime/contract-tests-u09-u27/tests/runtime_u09_u27.rs#L112-L175)との差を解消する。さらにI02-024/025のCONFIRMED/UNKNOWNは最終slot/停止要求存在等のみで、空のrelease_owners/release_traceを排除できない。実解放証拠と同一活動のG/B契約を組み合わせて検査する。配送済み唯一のルート要求の全項目と受理journalも相関する。

### RR04 — I02の応答改変前の根拠とI01のreport順序 (R02)

同じ[failure L156–168](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L156-L168)で改変前artifact IDを観測側自身から期待として取得し、配送数2を確認するが、原本応答と実際のR2配送の相関（対象G、送受信者、要求ID、その他の受理なし）が不足する。割当前ならNoneもあり得るため一律Someを強制せず、承認済みの割当/改変境界に従い原本を独立した記録と比較する。また[normal L42–45](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L42-L45)のreport配列との順序付き一致は、仕様にない配列順序を強制し得る。順序を要求するのは実イベントjournalとし、契約に順序指定のないreportはID相関・全項目一致・重複なしで確認する。実装上の契約を新たに決める場合は先に確認する。

### RR05 — I04のOS異常条件固有の独立観測 (R06)

[os_case L298–348](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L298-L348)のParentAbnormalは正常停止と同様の証拠でも条件を満たし得る。実際の異常終了を識別する独立証拠・時間関係を要求する。ChildAliveAtCheckの途中値は同一所有PID/起動時刻・時刻に結び付いておらず、interim_release=Noneを許容する。計測時の子の生存、途中の未確定状態、後続完全解放・報告の順序を相関する。実OS運用は実結線段階に別途承認を得る。

### RR06 — I03の実送信刺激と上限超過 (R06)

[wire_case L244–294](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L244-L294)の異常応答分岐は先頭statusとContent-Length指定時のheaderを主に検査し、[I03-019](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L700-L704)はContent-Lengthなし・分割body LIMIT+1なのにbodyが境界を実際に超えたことを要求しない。早期エラーでも合格し得る。宣言長だけで正当に拒否できるケースと実body境界を試すケースを区別し、後者では実際の独立送信・取得境界と該当する拒否の根拠を確認する。正当な早期切断に全量送信を要求しない。

## 4. 次工程案（未承認）

RT-T05-06としてRR01～06の残留検出力のみを対象に補強する案。既存796名・要件・番号・合格条件・旧証跡を維持する。先に具体的な観測契約、正規対照と各単独異常対照、実行・判定方法を確定する。既存A/Iテスト専用コードの差分が中心。Uへの影響は共有型変更時に確認する。元の合成対照100件、coverage gate45件、未接続gate等を保持し、追加の独立対照で確実に拒否することを確認した後、固定runner再収集、新旧差分照合、統合再レビューを行う。製品実装、実OS操作、モデル実行、Azureは別段階。実API結線・OS適合・製品inventory/coverageの計測は未承認・未実施。

実施の確認を得るまでは上記は提案のみ。現行仕様変更・テストコード修正・新規Actions要求は行わない。HOLD解除には残留指摘の解決と再検証、利用者の確認が必要。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテスト統合レビュー](test-integration-review.md) > RT-T05-05 統合再レビュー
