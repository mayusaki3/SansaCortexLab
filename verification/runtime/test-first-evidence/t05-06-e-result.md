[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05-06 残留補強設計](../../../docs/runtime/test-residual-reinforcement-plan.md) > RT-T05-06-E I側再検証結果

# RT-T05-06-E RR01/03/04/05/06 I側固定runner再検証結果

日付: 2027-01-02 JST  
判定: **準備PASS**。製品向け74件は全BLOCKED、製品合格0、実assertion 0、製品coverage未測定。製品実装移行HOLD継続。

## 1. 実行識別・範囲

- 利用者の「OK」によりRT-T05-06-Eのみ承認。基準I側補強commit [8e6dbec2368b07a5413179ca22c27eca9c4f1f6a](https://github.com/mayusaki3/SansaCortexLab/commit/8e6dbec2368b07a5413179ca22c27eca9c4f1f6a) に対し、要求ファイルのみ更新したRT-T04-004のcommit [6ba691116839c8e54c358f49d27358c8497c7819](https://github.com/mayusaki3/SansaCortexLab/commit/6ba691116839c8e54c358f49d27358c8497c7819) で実行。
- [run 53265226415](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53265226415)、job 164953046282、attempt 1、develop、completed/success。開始 2027-01-02T07:18:03Z、更新 07:18:23Z、artifact作成 07:18:20Z（JST 16:18）。固定workflow `.github/workflows/runtime-test-integration.yml`。
- D工程の補強をそのまま検証。テストコード、gate、Workflow、case-index、U/A、製品、Azure、Studio AI、mainを変更しない。実OS、実モデル、実systemd、製品buildを実行しない。

## 2. 固定runner結果

| 検証 | 判定 | 観測 |
| --- | --- | --- |
| RT-T04-01 | PASS | Ubuntu 24.04/x64、固定image 20261129.29.1、固定9実行物hash、Rust 1.101.0 (4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25) |
| RT-T04-02 | PASS | --frozen、依存0、1 package/1 test target、21入力hash一致 |
| RT-T04-03 | PASS | 空targetからコンパイル、警告0 |
| RT-T04-04 | PASS | 181件（製品74、fixture6、補強101）の完全名集合 |
| RT-T04-05 | PASS（準備のみ） | fixture6/6、補強101/101、製品74/74 BLOCKED、harness exit0、blocked exit101 |
| RT-T04-06 | PASS | gate7/7、証跡保全・独立再検査一致 |
| RT-T04-07 | PASS（準備対照のみ） | 旧coverage19/19、補強coverage26/26の期待判定一致、実coverage未測定 |

| 対照範囲 | 補強対象 | 結果 |
| --- | --- | ---: |
| H01～06 | 既存fixture（実socket write記録照合含む） | 6/6 PASS |
| H07～40 | 既存補強対照 | 34/34 PASS |
| H41～56 | RR01 固定障害刺激・証拠・解放順序 | 16/16 PASS |
| H57～76 | RR03 A異常終了・G/B・解放相関 | 20/20 PASS |
| H77～89 | RR04 要求配送・応答原本・report順序 | 13/13 PASS |
| H90～98 | RR05 OS lifecycle・親異常停止・子途中生存 | 9/9 PASS |
| H99～107 | RR06 HTTP本文上限・実送信／受信相関 | 9/9 PASS |
| 合計 | fixture6＋旧補強34＋追加67（正規15・異常52） | 107/107 PASS |

旧coverage対照は3 PASS、1意図的FAIL、15 INVALID。補強coverage対照は1合成正規PASS、25 INVALID。全45件期待判定一致。

## 3. 証跡・独立再検査

- Artifact ID 18451669962、runtime-t04-evidence、12,029 byte、ZIP SHA-256 `b9b4c8e5fb5b79e64969bd0632e23ad03ca500f8f7cc81e819b240a077112701`。公式digest・サイズ・run identity一致。内部14ファイルの完全集合とSHA-256一致、入力21ファイルの完全名・Git blob・SHA-256一致。
- [旧RT-T04-003](t05-04-result.md) から入力15不変、6変更（checks.rs、contract.rs、integration_i01_i06.rs、unix_fixture.rs、verify-preimplementation.py、t04-request.json）。旧114名全保持、追加H41～107のみ。旧製品74件の個別判定JSON・coverage対照JSONはbyte一致。
- 取得証跡の複製と実行commitのverify-preimplementation.pyおよびverify-unit-coverage.pyで独立再検査。元証跡と全15ファイルbyte一致。旧証跡を変更せず[t05-06-e/](t05-06-e/)に全15ファイルを別保全。
- [summary](t05-06-e/summary.json)、[個別判定](t05-06-e/case-results.json)、[対照実行](t05-06-e/harness.log)、[収集](t05-06-e/list.log)、[compile](t05-06-e/compile.log)、[coverage対照](t05-06-e/coverage-controls.json)、[入力hash](t05-06-e/inputs.sha256)、[証跡hash](t05-06-e/SHA256SUMS)、[run identity](t05-06-e/run-identity.txt)。

## 4. 制限・次工程

このPASSは未接続テストコードのコンパイル・収集、合成対照による検査機構、証跡gateの準備確認に限る。実Runtime・実OSで独立観測を採取していない。全製品向け796件（単体722、結合74）の製品合格・実assertion・実測coverageを確認したものではない。RT-T05-06-Fの統合再レビューは利用者承認待ち。Fの完了および別途承認前に製品実装を開始しない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05-06 残留補強設計](../../../docs/runtime/test-residual-reinforcement-plan.md) > RT-T05-06-E I側再検証結果
