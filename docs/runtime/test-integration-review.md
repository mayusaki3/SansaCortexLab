[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテストコード先行作成](test-implementation.md) > Runtimeテスト統合レビュー

# Runtimeテスト統合レビュー・実結線計画案

レビュー日: 2026-12-29 JST  
状態: レビュー実施済み、R03の仕様B案承認済み（2026-12-30 JST）、テスト補強後の[RT-T05-05再レビュー](test-integration-re-review.md)実施済み（構造・証跡PASS、残留検出力HOLD）。製品実装移行は保留。  
基準: develop `fa86c38e650ba0d02da5890d9268fd930ceccb08`、main `fd66c44d06614c88da66abdc18e18958d6ffbe81`。  
範囲: RT-T01～04、RT-R01～12、RT-04/05/06/07/08。V/S、Azure、Studio AI、既存AZ-04/05変更、製品コードの作成・実行は対象外。

## 1. 判定

| 評価 | 判定 |
| --- | --- |
| RT-08親番号・サブ番号・独立テスト・証跡の対応 | PASS（静的照合） |
| 要件の追跡表 | 12要件のU/A/I対応先が存在。実装・実機の適合は未判定 |
| テストの責任分界 | 原則整合。実結線時の観測・gate責任を具体化する必要あり |
| 異常時の合格条件 | 要補強（§3） |
| 製品実装移行 | HOLD（補強・再検証・承認前に開始しない） |
| 製品動作・単体カバレッジ | 未実施・未測定 |

| 正本 | 親番号 | 件数 | コレクション | 製品PASS | 製品BLOCKED |
| --- | ---: | ---: | --- | ---: | ---: |
| RT-T01 U01～08 | 8 | 142 | PASS | 0 | 142 |
| RT-T02 U09～27 | 19 | 218 | PASS | 0 | 218 |
| RT-T03-002 A01～23 | 23 | 360 | PASS | 0 | 360 |
| RT-T04 I01～06 | 6 | 71 | PASS | 0 | 71 |
| 合計 | 56 | 791 | PASS | 0 | 791 |

初回RT-T03-001の359件は履歴であり、合計に重複加算しない。720件は単体、71件は結合・計測。製品アサーション実行数0。ハーネスとgate対照の成功は製品合格ではない。

### 1.1 照合方法

- GitHub基準commitから取得した121ファイルについてblob SHAを照合。RT-R01～12、設計・内部契約・テスト仕様・テスト実装計画、4 crate、4 Workflow、現行実行証拠を参照。
- [読み取り専用照合スクリプト](../../verification/runtime/test-first-evidence/review/review-audit.py) と [照合出力](../../verification/runtime/test-first-evidence/review/audit.log) を保全。基準commitのcheckoutを引数に実行する。56親番号の集合一致、791件の一意性・各親のサブ番号連続性、`#[test]`関数名、case-index、case-results、実行一覧、BLOCKEDログの照合、接続点への静的な到達候補を検査。全件に対応する入口が存在することを確認。
- 現行4回の証跡SHA-256計53件（13+13+13+14）、入力SHA-256計50件（9+11+10+20）が一致。比較した入力は現在の基準commit。T04の較正入力2件はP04記録の正本を使用。全てのBLOCKEDログの記号・終了コード101、fixture終了コード0を照合した。過去のT03-001は履歴として保持。
- 4テストWorkflowはdevelopの各requestファイルのpushを起動条件とし、contents:read。Azure OIDC、VM操作を呼ばない準備試験。今回新たなWorkflow実行は要求しない。
- 静的な関数名・呼出し検査はRustコンパイラの完全なcall graphでも、アサーションを実行した結果でもない。個別ケースの索引・刺激と共通アサーションを検討した。実結線未実装なので製品側での観測の真実性や全分岐網羅性の証明はできない。

## 2. 親番号別レビュー

下表の「対応あり」は当該目的のケースと観測設計が存在し、今回の重点確認で固有の重大な仕様矛盾を発見しなかったという意味。将来の製品PASSを示さない。「補強」は§3の参照、「実結線」は§4の条件付きで、模擬値を実証値にしない。

| 親番号 | 件数 | 現行入口・主な確認 | 評価 |
| --- | ---: | --- | --- |
| RT-U01 | 33 | `registry`: ID3種、長さ・重複・case、原値 | 対応あり |
| RT-U02 | 7 | `registry`: 役割集合・モデル割当、開始なし | 対応あり |
| RT-U03 | 9 | `scenario`: モデル可否・能力・指紋、開始なし | 対応あり／R05 |
| RT-U04 | 11 | `scenario`: S1～3、モデル同一性と固定Route | 対応あり |
| RT-U05 | 16 | `allocate`: 独立4種ID・枯渇・scope | 実結線：私的seedのみ |
| RT-U06 | 5 | `conflict`: 競合・設定変更・枠隔離、所有者不変 | 実結線：実同期点 |
| RT-U07 | 33 | `input`: UTF-8、入力byte境界、開始なし | 実結線：生bytes入口 |
| RT-U08 | 28 | `composition, output`: 生成/評価成果物と構成境界、非切捨て | 対応あり |
| RT-U09 | 19 | `dispatch`: root/Route/役割、拒否時無配送 | 対応あり |
| RT-U10 | 10 | `dispatch`: 対象G所有・共有・scope | 対応あり |
| RT-U11 | 10 | `dispatch`: 親要求・循環 | 対応あり |
| RT-U12 | 10 | `dispatch, respond`: 予算・深さ・応答非加算 | 対応あり |
| RT-U13 | 14 | `respond`: 応答相関、重複・待機解除 | 対応あり／R02結合側 |
| RT-U14 | 4 | `run`: A/B私的情報・前活動canary | 対応あり |
| RT-U15 | 8 | `run`: 命令・パス風文字列をデータ扱い | 対応あり |
| RT-U16 | 4 | `run`: G/E独立、評価対象、否定評価 | 対応あり |
| RT-U17 | 1 | `run`: S1処理順・単一G | 対応あり |
| RT-U18 | 2 | `run`: S2/S3逐次実行・G/E/モデル相関 | 対応あり |
| RT-U19 | 31 | `run`: A/B各操作失敗・部分結果・原因 | 補強 R03 |
| RT-U20 | 11 | `run`: 取消時点と確定後不変 | 対応あり |
| RT-U21 | 38 | `run`: 期限前・等値・後、取消優先、遅着 | 対応あり |
| RT-U22 | 17 | `timing`: 設定期限・残時間・overflow | 対応あり |
| RT-U23 | 10 | `stop`: 停止・猶予・再停止、報告時刻 | 対応あり／R01基準 |
| RT-U24 | 3 | `recovery`: 隔離、再起動・照合不足 | 対応あり |
| RT-U25 | 16 | `aggregate`: 集約・欠落・誤相関・UNKNOWN優先 | 対応あり |
| RT-U26 | 5 | `public_record`: 計測型、秘密・私的情報の除外 | 対応あり |
| RT-U27 | 5 | `run`: 代替Backend正常/異常契約 | 実結線：共通実装 |
| RT-A01 | 7 | `manifest`: manifest一致・版・ハッシュ | 対応あり／R05 |
| RT-A02 | 15 | `file`: 不変実体・symlink・経路・read | 実結線：FS seam／R05 |
| RT-A03 | 6 | `hash`: 既知SHA・分割・差分・読取失敗 | 対応あり |
| RT-A04 | 12 | `resources`: CPU、依存、GPU、RAM/ディスク境界 | 対応あり／R05 |
| RT-A05 | 9 | `start`: 非特権・管理能力・資格情報 | 補強 R04 |
| RT-A06 | 13 | `start`: 固定argv・service・環境・予算 | 補強 R04 |
| RT-A07 | 9 | `load`: ready/health poll・期限 | 対応あり |
| RT-A08 | 12 | `load`: props・unit・cgroup照合 | 対応あり |
| RT-A09 | 12 | `http`: UNIX/HTTP1・proxy・redirect等拒否 | 対応あり |
| RT-A10 | 17 | `body`: 生本文容量、分割、切断、長さ | 対応あり |
| RT-A11 | 111 | `json`: 必須JSON構造・重複・型・余分な情報 | 実結線：生JSON入口 |
| RT-A12 | 10 | `infer`: system/user、テンプレート、制御トークン | 実結線：仮レシピ、V03別判定 |
| RT-A13 | 11 | `infer`: ID列妥当性、入力+出力トークン境界 | 対応あり |
| RT-A14 | 2 | `infer`: completion送信設定・同一列 | 実結線：仮temperature、V03別判定 |
| RT-A15 | 14 | `completion`: 完了理由・モデル・truncation | 対応あり |
| RT-A16 | 12 | `completion`: 成果物byte・非UTF-8・評価済みtoken数 | 対応あり |
| RT-A17 | 31 | `timing`: API期限・停止要求・採用可否 | 対応あり |
| RT-A18 | 9 | `sessions`: 新規service、UNLOAD前禁止、古い識別 | 実結線：同じ監督／R01 |
| RT-A19 | 10 | `cleanup`: 全終結事実と遅着開始 | 補強 R01 |
| RT-A20 | 13 | `cleanup`: 不存在・scope所有・events異常 | 補強 R01 |
| RT-A21 | 10 | `cleanup`: 監督異常と猶予3境界 | 補強 R01 |
| RT-A22 | 10 | `measure`: OOM、計測値、未取得、swap | 対応あり |
| RT-A23 | 5 | `cleanup`: 後処理、無関係対象の保護 | 補強 R01 |
| RT-I01 | 6 | `activity`: 実モジュールS1～3、待機・代替Backend | 実結線：R06 |
| RT-I02 | 23 | `activity`: 異常応答、部分結果、期限、隔離 | 補強 R02/R03/R05 |
| RT-I03 | 19 | `wire`: 実UNIX試験器・5 API・長さ・期限 | 実結線：R06 |
| RT-I04 | 6 | `os`: 実OS親子・cgroup、前提不足 | 補強 R06 |
| RT-I05 | 12 | `disruption`: 監督中断・後着・終結証拠 | 補強 R01 |
| RT-I06 | 5 | `coverage`: 単体集合、計測母数・証跡、AZ-05分離 | 補強 R07 |

## 3. 指摘と修正提案（未承認）

R番号はこのレビューの指摘番号でありRT-R01～12の要件番号ではない。既存テストの期待値を製品実装に合わせて緩和しない。

### RT-REV-R01 終結証拠の時間と枠解放（優先: 高、実装移行ブロック）

RT-05 §6、RT-07 §3～4は終結事実の確認後にのみ解放を認める。U23の `stop_case`（runtime_u09_u27.rs:270～288）は正常時の報告時刻をproof_at以上・猶予末端未満と検査する。

対して [Aのcleanup_case](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L167-L197) は `completed_ms <= end` と操作の存在を検査するだけで、完全なproofが到着する前のCONFIRMED／READYや、後処理を終える前の枠返却を識別できない。RT-A21-006はproof時刻59999ms（猶予60000ms）だが、たとえばcompleted_ms=1でも他の条件を満たせば、この時刻assertionは通る。同様に [Iのdisruption](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L234-L246) はRT-I05-010（proof=60099ms、猶予末端60100ms）の報告時刻について上限だけを検査する。

提案: A19～21/A23、I05の実際の時刻付き操作履歴・完全な証拠を受理した時刻・後処理確認・枠遷移を観測する。CONFIRMEDの成立は完全証拠以後、猶予末端未満（等値は現行テストどおりUNKNOWN）、未確認なら枠隔離。A18/I01との連続性を確認する。既存番号を維持して負の対照（早期解放、証拠の順序逆転）も検査する。

### RT-REV-R02 結合異常時のG・応答拒否（優先: 高、実装移行ブロック）

[I02のfailure](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L111-L137) はGの件数と評価Artifact不存在を検査する。一方でGの内容・生成者・ID・request・targetの一致およびA失敗時のBのSKIPPED/NOT_EXECUTEDの報告を検査していない。たとえば別活動のGが1件混じっても件数条件は満たす。また [RT-I02-008](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L341-L345) は重複刺激を設定しnormalを呼ぶが、2回目の実配送と拒否の独立記録を要求しない。重複刺激自体を配送しない実装結線を排除できない。

提案: U13/U19と同じ厳格な相関・部分結果をI02でも検査。重複応答の注入実績、受理/拒否、親解除回数、追加推論/予算消費なしを実履歴で確認。異常応答の誤ったexpertとmodelを独立に注入。RT-I02-003～007の原因はR05で整理する。

### RT-REV-R03 AのUNLOAD異常とG登録条件（優先: 高、B案承認済み・テスト補強待ち）

[U19のfailure_case](../../verification/runtime/contract-tests-u09-u27/tests/runtime_u09_u27.rs#L196-L224) では、AのUNLOAD失敗（RT-U19-010～013）のとき、Gの有無・値をassertしない。I02にもAのUNLOAD失敗はない（B側は013あり）。RT-05 §5「正常に終結した場合にGを登録」「取得済みGを保持」とRT-05 §6の解放確認を照合する必要がある。AのINFER成功直後の登録とUNLOAD確認の順序を明確にしないまま期待値を決めない。どちらの解釈でもA失敗時B未実行、登録済みGは正規のものだけ、解放不明はUNKNOWNという既定契約は維持する。

提案: AのINFER結果正常・UNLOAD失敗の境界で (a) Gを登録する時点、(b) 未確定結果と登録済みGの扱い、(c) outcome/releaseとBのSKIPPEDを確認し、承認後にU19-010～013とI02追補へ反映。推奨解釈はINFERの正常受理（期限・内容・相関検証済み）と物理解放を別に扱い、既に正しく登録されたGのみ部分保持する。登録時点は利用者承認事項として提示した。

2026-12-30 JST決定: 利用者の「B」により、AのINFER正常受理時（期限・取消・内容・相関確認後）にGを登録し、後続のUNLOAD失敗でも同一Gを部分保持する。Bへの評価要求は配送しない。通常のUNLOAD異常は解放確認済みFAILED／CONFIRMED、未確認UNKNOWN／UNKNOWN・QUARANTINED。元の原因を保持する。[RT-05 §5](internal-contract.md#5-要求の配送と状態)および[RT-08](test-spec.md)へ反映済み。U19-010～013とI02追補のテストコード・再検証は未実施。

### RT-REV-R04 起動環境の固定性（優先: 高、実装移行ブロック）

[RT-A05-009/A06-008](../../verification/runtime/contract-tests-a01-a23/tests/backend_a01_a23.rs#L511-L562) はAZURE_TOKEN、LLAMA_ARG_DEVICE、HTTP_PROXYの模擬値を注入し、start_caseでキーの一部・canary値・固定argvを検査する。RT-07 §3/4.1の資格情報非継承・環境上書き禁止に対して、意図しない環境変数が別名・別値で残る場合を網羅しない。

提案: テスト用無害な値で未許可環境（例: 認証識別子/資格情報、検索パス、動的ライブラリ設定、任意の設定変数）を注入し、許可環境の明示された集合、実サービス側で実効環境が一致することを検査する。必要な許可環境の集合は起動設計を確認して決定し実値をログに残さない。実プロセスに危険な値を与えない。

### RT-REV-R05 原因分類の厳密化（優先: 中、仕様の粒度確認）

I02-003～007の許容集合は誤相関・モデル不一致・無効出力・一般BACKEND_FAILUREを広く許す。A01～04などの共通decisionは成功/失敗と禁止副作用を確認するが原因分類の比較をしていない。RT-05 §8、RT-07 §4.4およびtest-implementation §2で未確定の粒度を限定集合として許容する方針があり、すべてを単一値へ直す要求ではない。分類が一意な箇所では、広い集合で誤分類を通さない。ハッシュ計算自体の正常性とモデル採否は区別する。

提案: 現行設計上確定している分類を個別assertionに反映し、設計未確定の分類だけを限定集合で保持。未確定分類は実装前の設計承認に回す。

### RT-REV-R06 結合試験・実責任の観測（優先: 高、実結線計画の受入条件）

I03は実UNIX試験器で固定生HTTPを送受信する。生bodyのbyte一致はtransport入口の試験として妥当であり、JSONオブジェクトのキー順序を製品仕様にはしない。A12～14で意味を検査した実adapterが同じtransportを使用すること、観測timeを信頼できる外側の時計から得ることを結線で確認する。I03のfixtureは限定されたHTTP/1.1試験器で、一般的なHTTP実装の網羅試験ではない。

[I04のos_case](../../verification/runtime/contract-tests-i01-i06/tests/integration_i01_i06.rs#L205-L233) は実scope情報・PID・終結事実を要求するが、`outer_deadline_ms`は観測結果自身の値であり独立した固定予算ではない。PIDだけで同一プロセスを保証できない。I04-004～006は意図的な前提不足の拒否試験であり、I04-001～003の本物のOS能力不足を成功に読み替えない。

提案: I04実行driverで事前固定の外部時間制限、独立観測（単調時計、所有service/InvocationID、PIDとstart-time、実cgroup、親子/別プロセスの生存確認、実効memory/swap制限）を保存し、実部品からの観測をassertionへ渡す。環境不適合ならNOT_RUN、実行可能な隔離環境の準備は別承認。固定の無害fixture以外の起動・停止は許可しない。I01/I02は実Runtime/Router/Backend境界で、単体test側の処理で代用しない。

### RT-REV-R07 単体カバレッジ100%の証拠（優先: 高、実結線計画の受入条件）

[verify-unit-coverage.py](../../verification/runtime/contract-tests-i01-i06/verify-unit-coverage.py#L134-L222) は720基準名の存在、stable/nightlyの同一テスト、固定toolchain、ソースhash、実LLVM raw branch、全報告と母数を照合する。準備対照19件は期待と一致。今は製品実行driver・承認済み製品inventoryがなく、source_roots・excluded_test_sources・unmeasured_source_review_complete・run identityが申告値として渡される。manifestの存在は検査するが内容hashはscope照合していない。I06のRust側は単体件数>=720であり、厳格な集合判定はPython gateを実証拠で呼ぶことが前提。

提案:
- 製品の全自作コード（Rustファイル/ビルドスクリプト等の製品判断を含む）を独立レビューしたinventory、除外理由・hash、未計測箇所のレビュー記録、Cargo.toml/Cargo.lock、features/標準ターゲット/commit/実行コマンド/実行ログ/raw reportを同じ実行の不変証跡として関連付ける。gate内申告だけでは承認済みと判定しない。
- 同じcommit・条件の単体のみの2種実行（Iを混ぜない）からgateを必ず起動し、全単体テストPASSと全製品自作コードのline/region/function/branch各100%を検査する。現行720名は必須。補強後の追加名を含め、事前承認した完全集合・同一入力を照合する。
- 現行metricは各ファイルのbranch母数0をINVALIDとする。分岐のないファイルが正当に存在する場合は、未計測の分岐と区別できる独立したソースレビューおよび実マッピングを根拠に処理を設計する。母数0を一律PASS化しない。カバレッジ基準100%を緩和しない。
- 既存AZ-05回帰は別の試験として結果を関連付ける。実VM操作の承認とは独立。製品coverageは現時点未測定。

## 4. 実結線の責任分界（提案）

既定のRT-05論理契約・RT-07 Rust/llama.cpp分離に従う。テスト専用型を製品の外部API名・格納レイアウトとして採用することは未決定。

| 境界 | 実製品が担う処理 | テスト・bindingが担う処理 |
| --- | --- | --- |
| U01～08 | registry/設定・ID・入力・成果物・競合判定 | 生刺激、実戻り値、spy、私的seed、実同期点 |
| U09～27 | Router/Activity/Context/応答・状態・期限・集約 | 偽Backend、仮想単調時計、実履歴・型変換 |
| A01～23 | adapter/監督・manifest/FS/HTTP/JSON/起動・解放 | 読取・OS・HTTP注入、実副作用の記録、観測変換 |
| I01～02 | 上記の同一製品Runtimeを実結合、代替Backendの切替 | Bへの出力改変を注入する独立fixture、境界観測 |
| I03 | 上記と同一の実HTTP transport | 固定UNIXソケット模擬HTTP server、実送信観測 |
| I04～05 | 同一の監督/終結/枠制御 | 固定親子プロセス、独立OS観測、外側期限・隔離 |
| I06 | 計測対象の実製品crate（単体のみ） | 固定ビルド・証拠driver、Python coverage gate、別回帰 |

- bindingは実製品入口を呼び出し、その戻り値と独立spy/fixture/計測の結果をテスト型に無損失変換する。期待値やテスト番号で分岐しない。入力を事前補正しない。製品と同じ判定ロジックをtest側で再実装しない。固定ID・ステータス・履歴を捏造しない。
- raw bytes、ID seed、時刻、状態変更用seamを一般公開APIや実運用権限として追加しない。
- 実装は同じ製品コードをU/A/Iから呼ぶことを条件とし、各crate専用の擬似Runtimeを作らない。製品crateの分割・ファイル配置・正式APIは次の設計承認で決定する。
- P02の固定依存・lockとP04計測方式を利用し、既存テスト専用依存なしlockを製品lockの代用にしない。V01～04/S01～03は実機／実モデル契約の確認後、別承認。仮fingerprint、仮BOS/EOSやtemperatureを確定実測として扱わない。

## 5. 次工程（補強計画承認済み・実装移行保留）

1. R03のG登録境界をB案として仕様確定済み。2026-12-31 JST、利用者の「B」により[RT-T05補強計画案](test-reinforcement-plan.md)を作成。R01～R07の修正範囲・分類・観測・証拠条件と新規5ケース（796件予定）を整理した。2027-01-01 JST、利用者の「OK」により詳細計画・原因分類を承認。最初の[RT-T05-01](../../verification/runtime/test-first-evidence/t05-01-result.md)（U01～08の142件、既存条件不変）は準備PASS。2027-01-02 JST、利用者の「OK」により[RT-T05-02](../../verification/runtime/test-first-evidence/t05-02-result.md)を実施し準備PASS。U19のR03補強と対照23件を実施、I02等は未着手。2027-01-02 JST、利用者の「OK」により[RT-T05-03](../../verification/runtime/test-first-evidence/t05-03-result.md)を実施、A系362件・補強対照43件で準備PASS。R01/R04/R05のA系側を補強、I02/I04/I05/I06等は未着手。2027-01-02 JST、利用者の承認により[RT-T05-04](../../verification/runtime/test-first-evidence/t05-04-result.md)を実施し準備PASS（I74、全BLOCKED、補強対照34、coverage追補26）。現在796件（単体722、結合74）。RT-T05-05の承認後に[統合再レビュー](test-integration-re-review.md)を実施。構造・証跡PASS、残留検出力RR01～06により実装移行HOLD。ここに記載した基準commitのレビュー指摘は履歴として維持する。
2. 既存テスト番号を維持したテスト修正・必要な番号追加、対応仕様/テスト実装計画・case-indexを更新。製品はまだ作成しない。
3. 修正分を固定runnerで再収集し、fixture/gate対照・未結線全BLOCKED・hash・統合レビューを再検証。追加した欠陥検出対照が正しく不合格となることを確認する。
4. 承認後、U01～08の基礎から、U09～27、A01～23、I01～06の順で実製品へ結線する（段階ごとに確認）。実製品単体の合格とカバレッジ100%を計測する。I04実OS、AZ VM操作、V/Sは別承認。
5. 現時点では実装移行保留。main、Studio AI、Azure・既存AZ-04/05は変更しない。

## 参照

- [レビュー基準commit](https://github.com/mayusaki3/SansaCortexLab/tree/fa86c38e650ba0d02da5890d9268fd930ceccb08)
- [RT-03 要件](requirements.md)、[RT-04 基本設計](basic-design.md)、[RT-05 内部契約](internal-contract.md)、[RT-06 選定](backend-selection.md)、[RT-07 詳細設計](backend-design.md)、[RT-08 準備計画](build-preparation.md)、[テスト仕様](test-spec.md)、[テスト実装計画](test-implementation.md)。
- [T01](../../verification/runtime/test-first-evidence/t01-result.md)、[T02](../../verification/runtime/test-first-evidence/t02-result.md)、[T03](../../verification/runtime/test-first-evidence/t03-result.md)、[T04](../../verification/runtime/test-first-evidence/t04-result.md)。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > [Runtimeテストコード先行作成](test-implementation.md) > Runtimeテスト統合レビュー
