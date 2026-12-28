[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [Runtimeテストコード先行作成](../../../docs/runtime/test-implementation.md) > RT-T02-001 結果

# RT-T02-001 実装前確認結果

判定: **PASS（テスト準備のみ）**。製品結果: **BLOCKED 218件、PASS 0件、アサーション実行0、カバレッジ未測定**。

- コードcommit: `12269b8126571b2473a8e0a4cd229e915a11f456`
- 実行要求commit: `1d57c014d2859e2cc849898ec7c1c14e48c392d1`（develop）、[Workflow run 52332595129](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52332595129)、attempt 1、job 161855224946、completed/success。
- 2026-12-28T16:04:31Z～16:04:47Z（2026-12-29 01:04 JST）。
- 固定入力: [case-index.json](../contract-tests-u09-u27/case-index.json)、[入力SHA-256](t02/inputs.sha256)（11件）。Ubuntu 24.04、image 20261129.29.1、x86_64、9実行物hash、glibc 2.39、Rust 1.101.0、固定commit/host、依存0、--frozen。既存RT-T01のfixture sourceを含む。

| 番号 | 判定 | 観測 |
| --- | --- | --- |
| RT-T02-01 | PASS | 固定P01環境とRustの照合 |
| RT-T02-02 | PASS | 依存0、単一テストtarget、入力11hash |
| RT-T02-03 | PASS | no-runコンパイル成功、警告12件 |
| RT-T02-04 | PASS | 218製品テスト＋6 fixture、全名称一致 |
| RT-T02-05 | PASS（準備のみ） | fixture 6/6 PASS、218/218個別に接続点未実装でBLOCKED、exit 101 |
| RT-T02-06 | PASS | gate control 7/7、入力hash不変、証跡保存 |

[収集ログ](t02/list.log)、[fixtureログ](t02/harness.log)、[BLOCKEDログ](t02/blocked.log)、[個別結果](t02/case-results.json)、[集計](t02/summary.json)、[コンパイルログ](t02/compile.log)。artifact 18066265983、21501 byte、ZIP SHA-256 `4e8da76973eb4cd0e5760aefd2e892c73bee245987d4f6d325e1b233abfcea0a`、ダウンロード実体一致、[内部13ファイルSHA-256](t02/SHA256SUMS)すべて一致。入力11hashをローカルの同一ソースと照合し、gateを再実行した結果も一致。artifactは30日保持、全14証跡テキストファイルをGit保全。

## 制限と次工程

警告12件は接続点未実装に伴う観測型・刺激フィールド等のdead code。実結線時に再評価する。コンパイル・収集は製品論理の正しさを保証しない。テスト側の仮想時計・模擬Backend刺激は実機性能を測定しない。RT-T01 142件＋RT-T02 218件でU01～U27の27番号・計360テストを登録したが、すべて製品BLOCKED。A01～A23、I01～I06のコード作成・レビュー・実装前確認を残す。V/S別承認。main、Azure、実モデル、Studio AI、既存AZ手順、RT-T01のコード／証跡は変更なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [Runtimeテストコード先行作成](../../../docs/runtime/test-implementation.md) > RT-T02-001 結果
