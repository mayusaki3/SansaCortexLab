[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-01 基準再検証結果

# RT-T05-01 基準再検証結果（U01～U08）

日付: 2027-01-01 JST  
状態: 準備PASS。製品の実装・実アサーションはなく、製品142件は全BLOCKED。

## 1. 識別

- 承認済み[補強計画](../../../docs/runtime/test-reinforcement-plan.md)の第1段階のみを実施。再実行に既存RT-T01 Workflowと同じテストを利用した。要求識別RT-T01-002、要求commit [7a935e919e8f091e785b00427a1c43ac5cac52ad](https://github.com/mayusaki3/SansaCortexLab/commit/7a935e919e8f091e785b00427a1c43ac5cac52ad)。
- [run 53140960423](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53140960423)、job 164558373605、attempt 1。completed/success。artifact作成時刻 2027-01-01T12:51:14Z。
- 実行対象の確認: 旧T01と比較し、要求JSON以外の8入力はSHA-256一致。Workflow、case-index、テストソース、gateおよび条件は変更していない。

## 2. 実測結果

| 検証 | 結果 | 観測 |
| --- | --- | --- |
| RT-T01-01 | PASS | 固定runner image 20261129.29.1、Ubuntu24.04/x64、固定9実行物hash、glibc2.39、Rust1.101.0 commit/host一致 |
| RT-T01-02 | PASS | 依存0・1 package/1 test target、入力9hash一致 |
| RT-T01-03 | PASS | 空targetで --frozen --no-run 成功 |
| RT-T01-04 | PASS | 147件収集（製品142、fixture5）、旧一覧とバイト一致 |
| RT-T01-05 | PASS | fixture5/5、全製品142 BLOCKED（exit 101）、実アサーション0 |
| RT-T01-06 | PASS | gate対照7/7（陽性1・陰性6）、証跡保全・独立再検査一致 |

| 親番号 | 件数 | 製品PASS | BLOCKED |
| --- | ---: | ---: | ---: |
| RT-U01 | 33 | 0 | 33 |
| RT-U02 | 7 | 0 | 7 |
| RT-U03 | 9 | 0 | 9 |
| RT-U04 | 11 | 0 | 11 |
| RT-U05 | 16 | 0 | 16 |
| RT-U06 | 5 | 0 | 5 |
| RT-U07 | 33 | 0 | 33 |
| RT-U08 | 28 | 0 | 28 |
| 合計 | 142 | 0 | 142 |

全ケースの判定ファイル・集計ファイル・収集一覧は[旧T01](t01-result.md)とバイト一致。未接続を示す明示的markerにより停止しており、製品機能の成功・失敗を示さない。製品のカバレッジは未測定。コンパイラ警告は旧同様6件（未使用引数1、未結線観測等5）。実結線時に再確認する。

## 3. 証跡と独立照合

- Artifact ID 18401259972、runtime-t01-evidence、14,152 byte、ZIP SHA-256 `25ccc03a0b2a71cbb1c87a7f1031365a3b760aadb77947fddcfddf4b6d941074`。独立取得して公式digest・サイズ・runのcommit一致、内部13ファイルSHA-256と入力9ファイルSHA-256一致。GitHub上の入力blob SHAも照合。
- 証跡複製に対しrunと同じgateを独立再実行し、全出力ファイル不変を確認。旧入力hashと比較し、変更は要求ファイルのみ。旧収集・各判定・集計との一致を確認。
- 旧T01を置換せず、全14ファイル（SHA256SUMS含む）を[t05-01/](t05-01/)に保全。[集計](t05-01/summary.json)、[各番号](t05-01/case-results.json)、[収集](t05-01/list.log)、[入力hash](t05-01/inputs.sha256)、[証跡hash](t05-01/SHA256SUMS)、[run identity](t05-01/run-identity.txt)。

## 4. 次工程

RT-T05-02（U09～27の218件、特にU19-010～013のG完全一致・登録順序、共有観測型）への進行確認待ち。RT-T05-03～05、補強対照、製品コード、実製品テスト・実coverage、実モデル、実OS操作、Azure、AZ-04/05、Studio AI、mainは対象外。全791件の既存証跡を維持し、796件予定への増加は後続の追加ケース作成・検証後に確定する。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-01 基準再検証結果
