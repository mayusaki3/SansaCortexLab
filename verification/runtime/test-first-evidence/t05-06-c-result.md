[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05-06 残留補強設計](../../../docs/runtime/test-residual-reinforcement-plan.md) > RT-T05-06-C A側再検証結果

# RT-T05-06-C RR02 A側固定runner再検証結果

日付: 2027-01-02 JST  
判定: **準備PASS**。製品向け362件は全BLOCKED、製品合格0、実assertion 0、製品カバレッジ未測定。製品実装移行HOLD継続。

## 1. 識別・実施範囲

- 利用者の「OK」によりRT-T05-06-Cのみ承認。基準A側補強commit [a910b0770360ed4dc618a739d71b51e9756a6591](https://github.com/mayusaki3/SansaCortexLab/commit/a910b0770360ed4dc618a739d71b51e9756a6591) に対し、要求ファイルだけを更新したRT-T03-004のcommit [c58747ace664434a993eda824dc9c27e3f85e6b6](https://github.com/mayusaki3/SansaCortexLab/commit/c58747ace664434a993eda824dc9c27e3f85e6b6) で実行。
- [run 53245038451](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53245038451)、job 164888958000、attempt 1、develop、completed/success。開始 2027-01-02T03:57:09Z、更新 03:57:28Z、artifact作成 03:57:25Z（JST 12:57）。固定workflow `.github/workflows/runtime-test-backend.yml`。
- [Bの先行作成・静的照合](../../../docs/runtime/test-implementation.md) の変更をそのまま検証。停止後の新規開始の拒否、停止前通信の遅着破棄、正規な後処理、全操作開始journalとの一致を合成対照により確認。テストコード、gate、Workflow、U/I、製品、Azure、Studio AI、mainはこの工程で変更しない。

## 2. 固定runnerの結果

| 検証 | 判定 | 観測 |
| --- | --- | --- |
| RT-T03-01 | PASS | Ubuntu 24.04/x64、固定runner image 20261129.29.1、固定9実行物hash条件、Rust 1.101.0 |
| RT-T03-02 | PASS | --frozen、依存0、1 package/1 test target、入力10hash一致 |
| RT-T03-03 | PASS | 空targetで--no-runコンパイル、警告0 |
| RT-T03-04 | PASS | 420件（製品362、旧fixture6、補強対照52）の完全名集合 |
| RT-T03-05 | PASS（準備のみ） | fixture6/6、補強52/52、製品362/362 BLOCKED（exit101）、製品PASS/実assertion 0 |
| RT-T03-06 | PASS | gate7/7（陽性1・陰性6）、証跡保全、独立再検査一致 |

| 対照番号 | 刺激・期待判定 | 結果 |
| --- | --- | --- |
| RT-T03-H01～06 | 既存fixture | 6/6 PASS |
| RT-T03-H07～49 | 旧補強対照43件（Bで必要な合成記録を更新） | 43/43 PASS |
| RT-T03-H50 | 正規cleanup、完全証拠・報告を受理 | PASS |
| RT-T03-H51 | 停止前HTTPの遅着破棄、完全証拠前とUNKNOWN報告後を受理 | PASS |
| RT-T03-H52 | 停止後のGET /health開始を拒否 | PASS |
| RT-T03-H53 | 停止後のGET /props開始を拒否 | PASS |
| RT-T03-H54 | 停止後のPOST /apply-template開始を拒否 | PASS |
| RT-T03-H55 | 停止後のPOST /tokenize開始を拒否 | PASS |
| RT-T03-H56 | 停止後のPOST /completion開始を拒否 | PASS |
| RT-T03-H57 | 停止後の新規CreateUnitを拒否 | PASS |
| RT-T03-H58 | 全操作記録と呼出し一覧の不整合（欠落等）を拒否 | PASS |
| 合計 | fixture6＋旧補強43＋追加補強9（正規2・異常7） | 58/58 PASS |

## 3. 証跡照合

- Artifact ID 18443029302、runtime-t03-evidence、24,445 byte、ZIP SHA-256 `6e3486273211276290062a5ecf2921c9ea0ed4ad6ad3a632e47337ae62c9af61`。取得ZIPの公式digest・サイズ・run identity一致。内部13ファイルの完全集合・hash、入力10ファイルの完全集合・hash、実行commitのGit blobを照合。
- [旧RT-T03-003](t05-03-result.md) に対して入力6不変・4変更（contract.rs、backend_a01_a23.rs、verify-preimplementation.py、t03-request.json）。旧収集411名をすべて保持、追加はH50～58のみ。製品362件の個別判定JSONはbyte一致（全BLOCKED、PRODUCT_BINDING_UNAVAILABLE）。
- 取得証跡の複製と実行commitの検査gateを用い独立再実行し、RT-T03-04/05/06 PASS、全14ファイルbyte一致。依存0・警告0、harness exit0、blocked exit101。現行製品向けケースU360＋A362＋I74=796件、単体722件は変更なし。
- 旧証跡を維持し、[t05-06-c/](t05-06-c/)に取得した全14テキストファイルを別保全。[summary](t05-06-c/summary.json)、[個別判定](t05-06-c/case-results.json)、[対照実行](t05-06-c/harness.log)、[収集](t05-06-c/list.log)、[compile](t05-06-c/compile.log)、[入力hash](t05-06-c/inputs.sha256)、[証跡hash](t05-06-c/SHA256SUMS)、[run identity](t05-06-c/run-identity.txt)。

## 4. 制限と次工程

今回のPASSは、未接続テストコードの収集・合成対照による検査器・証跡gateの準備確認に限る。実Runtime・実OSで独立開始およびHTTP終結記録を採取していない。製品単体カバレッジ100%は未測定であり、実結線後の検証が必要。I側RR01/03/04/05/06の補強・対照67件を作成するRT-T05-06-Dは進行確認待ち。D/E/Fの各確認・統合再レビュー承認前に製品実装を開始しない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05-06 残留補強設計](../../../docs/runtime/test-residual-reinforcement-plan.md) > RT-T05-06-C A側再検証結果
