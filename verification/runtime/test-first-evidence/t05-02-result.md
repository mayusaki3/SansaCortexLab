[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-02 補強再検証結果

# RT-T05-02 補強再検証結果（U09～U27）

日付: 2027-01-02 JST  
判定: **準備PASS**。製品218件は全BLOCKED、製品PASS 0、実assertion 0、カバレッジ未測定。

## 1. 識別と変更

- 利用者の「OK」により[補強計画](../../../docs/runtime/test-reinforcement-plan.md)のRT-T05-02のみ実施。要求識別RT-T02-002、補強・要求commit [56d8e68720bd263c9b329ffe3e932e39959e9d70](https://github.com/mayusaki3/SansaCortexLab/commit/56d8e68720bd263c9b329ffe3e932e39959e9d70)。
- [run 53166806318](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53166806318)、job 164639598010、attempt 1、completed/success。artifact作成 2027-01-01T16:35:07Z（JST 2027-01-02 01:35）。
- U19-010～013の各UNLOAD異常の既存番号・刺激種別を維持し、個別の生成本文canaryを付ける。U19共通検査でGの登録時snapshotと最終結果を独立期待値に完全照合し、INFER実呼出し→正常受理→G登録→UNLOAD beginの順序、更新・削除・再登録禁止、B実配送／受理／実行なし、予定B SKIPPED／NOT_EXECUTED、Eなしを確認する。AのINFER以前の異常および未受理出力ではGなし、B失敗・正常経路は正規Gを保持。旧原因・解放・隔離・停止条件は維持。
- テスト観測型の追加とfixture検査関数の仕様は[先行作成 §6](../../../docs/runtime/test-implementation.md)を参照。Iから参照する既存型・eventは静的互換を確認。Iのコンパイル・実収集はRT-T05-04に保留。実製品のbinding・targetは未変更。観測は実結線時に実spyから取得する（reportや期待値から合成不可）。
- 旧T02との比較で、入力11件中7件不変、変更4件は要求JSON・contract.rs・runtime_u09_u27.rs・verify-preimplementation.py。case-index・Cargo.lock・固定Workflow・未接続target・T01共通型は不変。

## 2. 実測結果

| 検証 | 判定 | 観測 |
| --- | --- | --- |
| RT-T02-01 | PASS | 固定runner image 20261129.29.1／Ubuntu24.04/x64、固定9実行物hash、glibc2.39、Rust1.101.0 commit/host一致 |
| RT-T02-02 | PASS | 依存0・1 package/1 test target、入力11hash一致 |
| RT-T02-03 | PASS | 空targetで --frozen --no-run 成功、警告12件（旧同数） |
| RT-T02-04 | PASS | 247件（製品218、旧fixture6、補強対照23）。全名称・番号一致 |
| RT-T02-05 | PASS（準備のみ） | fixture6/6、補強対照23/23、製品218/218 BLOCKED（exit 101） |
| RT-T02-06 | PASS | gate対照7/7（陽性1・陰性6）、入力hash不変・独立再検査一致 |

| 検査対照 | H番号 | 結果 |
| --- | --- | --- |
| RT-T05-C16-01（観測のみ） | H07 | 正規観測受理 1/1 |
| RT-T05-C04-01～08 | H08～15 | 実行・活動・artifact ID・要求・主体・kind・本文・targetの個別不一致を拒否 8/8 |
| RT-T05-C06-01～04 | H16～19 | 消失・最終本文差替え・重複登録・B実配送を拒否 4/4 |
| RT-T05-C06-05～09 | H20～24 | UNLOAD後登録・受理欠落・受理前登録・snapshot欠落・受理operation誤相関を拒否 5/5 |
| RT-T05-C06-10～14 | H25～29 | 更新・削除・B受理・B未SKIPPED・重複登録eventを拒否 5/5 |
| 合計 | H07～29 | 23/23（正規1、異常22） |

対照は製品用と同じ検査関数に合成の観測を渡し、期待された受理/個別拒否結果を検査した準備試験。製品Runtime、実成果物、実際のBackend動作、製品カバレッジの合格を表さない。C16のinventory等は後段。

## 3. 証跡と独立照合

- Artifact ID 18411624272、runtime-t02-evidence、21,907 byte、ZIP SHA-256 `b51bb85aff84e66856adfbe14cc6ad06d70b2c7199738cb9d49a5add15a851ca`。公式digest・サイズ・runのcommitと一致。内部13ファイルと入力11ファイルSHA-256一致、GitHub入力blob照合済み。証跡を複製してgateを再実行し全出力一致。
- 旧T02の218製品名・個別判定・各親番号の件数を照合し完全一致。個別判定JSONはバイト一致。集計は新規補強対照数の項目以外一致。旧実行証跡は変更しない。
- [t05-02/](t05-02/)に14ファイル（SHA256SUMS含む）を保全。[集計](t05-02/summary.json)、[個別判定](t05-02/case-results.json)、[fixture・補強対照](t05-02/harness.log)、[収集](t05-02/list.log)、[入力hash](t05-02/inputs.sha256)、[証跡hash](t05-02/SHA256SUMS)、[run identity](t05-02/run-identity.txt)。
- 既存のコンパイラ警告12件（未接続型・刺激・観測等）は実結線時に再確認。現段階では実製品を対象にした実アサーションと単体coverage100%は未測定。

## 4. 次工程

RT-T05-03（A01～23、362件予定、R01/R04/R05、独立対照）の確認待ち。RT-T05-04～05、I共有型の実コンパイル、R03 I02追加、製品実装、実モデル／実OS、Azure、Studio AI、mainは対象外。製品向けケースは引き続き791件（U360、A360、I71）；796件への追加・検証は後段。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-02 補強再検証結果
