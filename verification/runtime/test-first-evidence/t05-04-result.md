[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [最小AI実行環境・テスト仕様](../../../docs/runtime/test-spec.md) > [Runtimeテストコード先行作成](../../../docs/runtime/test-implementation.md) > RT-T05-04 I01～06補強結果

# RT-T05-04 I01～06補強・固定runner再検証結果

2027-01-02 JST、利用者の「OK」による[RT-T05補強計画](../../../docs/runtime/test-reinforcement-plan.md)のRT-T05-04を実施。判定: **準備PASS**。製品の結合試験・実OS・実モデル・実測coverageは未実施であり、製品合格ではない。

## 1. 実行識別・証跡

| 項目 | 初回 | 最終再検証 |
| --- | --- | --- |
| 要求 | RT-T04-002 | RT-T04-003 |
| commit | `c6752dc06410632371420c697bbe1f2cff2b8334` | `116098e1b918fedf850c39d7ef504a07b264c7c2` |
| run | [53171055421](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53171055421) | [53171492308](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53171492308) |
| job / attempt | 164653055272 / 1 | 164654448284 / 1 |
| 結果 | completed/success、全ステップ成功 | completed/success、全ステップ成功 |
| artifact ID / bytes | 18413338290 / 10830 | 18414451708 / 10864 |
| ZIP SHA-256 | `39a7a5c27e7c0f2407e2c8a0da9e678d4ceeab40edb9b6dba628fe28845e9917` | `be58ba4e94318c8d159f9814405656645ea2458d553eeb7743b5dd1e50ad82d6` |
| 取得・保全 | [t05-04-first](t05-04-first/)（15ファイル） | [t05-04](t05-04/)（15ファイル） |

共通環境: 固定P01 Ubuntu 24.04、x86_64、runner image 20261129.29.1、Rust 1.101.0（4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25）。既存Workflow・固定環境の判定は変更なし。依存0、--frozenでコンパイル成功、警告0。初回準備PASS後の追加確認で単体名完全一致、非Rustを含む全checkoutファイルinventory、tool hash、異常時の実socket書込み記録を強化し最終再検証した。初回の記録を上書きしない。

取得した両ZIPのbyte数・SHA-256をGitHub掲載値と照合し、内部各14ファイルのSHA-256一致を確認。各実行commitから21入力を取得しGit blob SHAと独立SHA-256を照合、全件一致（旧T04-001の20入力から10変更・10不変・checks.rs追加1、除去なし。初回から最終は3入力変更のみ）。取得後の両Python検査器の再実行結果は各回の元記録と一致。最終実行名と判定は初回と完全一致、旧71件の名前・個別BLOCKED判定も一致。

## 2. 判定

| 検証項目 | 初回 | 最終 |
| --- | ---: | ---: |
| I01～06製品向け番号 | 74/74収集 | 74/74収集 |
| 旧fixture H01～06 | 6/6 PASS | 6/6 PASS |
| 補強対照 H07～40 | 34/34 PASS | 34/34 PASS |
| 未接続判定gate | 7/7 | 7/7 |
| 旧coverage対照 C01～19 | 19/19期待一致 | 19/19期待一致 |
| 補強coverage対照 | 23/23期待一致 | 26/26期待一致 |
| 製品向けBLOCKED | 74 | 74 |
| 製品PASS / assertion実行 | 0 / 0 | 0 / 0 |
| コンパイル警告 | 0 | 0 |
| 製品coverage | 未測定 | 未測定 |

旧coverage対照は3 PASS、1意図的FAIL（P04部分較正）、15 INVALID、すべて期待通り。最終補強coverage対照は1合成正規PASS、25 INVALID、すべて期待通り。全製品ケースは固有のRT_BINDING_UNAVAILABLE markerで個別停止し、assertion実行0。対照成功やgate出口コードを製品合格と混同しない。

## 3. 新規独立ケースと現行件数

| 番号 | 刺激 | 実行判定 |
| --- | --- | --- |
| RT-I02-024 | A INFER受理後UNLOAD異常・解放確認、同一G保持・B未配送 | BLOCKED |
| RT-I02-025 | 同上で解放未確認・次要求拒否・隔離 | BLOCKED |
| RT-I02-026 | B応答のexpertのみ誤相関、同一G保持・Eなし | BLOCKED |

| 区分 | 件数 |
| --- | ---: |
| U01～08 | 142 |
| U09～27 | 218 |
| A01～23 | 362 |
| I01 | 6 |
| I02 | 26 |
| I03 | 19 |
| I04 | 6 |
| I05 | 12 |
| I06 | 5 |
| 単体計 | 722 |
| 結合/計測計 | 74 |
| 全製品向け独立ケース計（56親番号） | 796 |

[case-index](../contract-tests-i01-i06/case-index.json)、[番号別結果](t05-04/case-results.json)、[summary](t05-04/summary.json)、[ハーネスログ](t05-04/harness.log)、[coverage対照](t05-04/coverage-controls.json)、[実入力](t05-04/inputs.sha256)、[内部hash](t05-04/SHA256SUMS)。

## 4. 保留事項・次工程

R01/R02/R03/R05/R06/R07のテスト型、独立検査・合成対照、I06検査器を補強した。承認済み要件、元番号、物理解放の否定条件を維持する。実OS用固定scope・外側期限・許可環境、製品実体、外部実行watchdog/driver、承認済み実inventory、実測tool hash、実計測、実結線は未決定または未実行。合成対照はそれらの実現性の合格証拠ではない。製品コード、Studio AI、main、Azure、実モデル、実systemd、AZ-05を変更・実行していない。

次は利用者承認後にRT-T05-05（全796名の統合再レビュー・静的照合、共有観測と実結線条件、全指摘と対応、旧証跡と追補の整合確認）。このレビュー完了・承認前に製品実装を開始しない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [最小AI実行環境・テスト仕様](../../../docs/runtime/test-spec.md) > [Runtimeテストコード先行作成](../../../docs/runtime/test-implementation.md) > RT-T05-04 I01～06補強結果
