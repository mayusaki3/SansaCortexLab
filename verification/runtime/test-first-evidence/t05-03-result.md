[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-03 補強再検証結果

# RT-T05-03 補強再検証結果（A01～A23）

日付: 2027-01-02 JST  
判定: **準備PASS**。製品向け362件は全BLOCKED、製品合格0、実assertion 0、製品カバレッジ未測定。

## 1. 識別・変更内容

- 利用者の「OK」により[補強計画](../../../docs/runtime/test-reinforcement-plan.md)のRT-T05-03を実施。要求RT-T03-003、補強・要求commit [6c018cb6fd8761ba339f897ef2d230d4ba120fc4](https://github.com/mayusaki3/SansaCortexLab/commit/6c018cb6fd8761ba339f897ef2d230d4ba120fc4)。
- [run 53168830524](https://github.com/mayusaki3/SansaCortexLab/actions/runs/53168830524)、job 164646004995、attempt 1、completed/success。artifact作成 2027-01-01T16:51:58Z（JST 2027-01-02 01:51）。
- R01: A18～21/A23の時刻付き実観測journal、活動・操作・unit・scope・InvocationID・socket相関、停止要求/再停止、raw proof、socket/reservation後処理要求と実完了、証拠受理・枠遷移・報告・後続LOADの因果順、一意の猶予末端未満、失敗時UNKNOWN/隔離・元原因の保持を検査。A21の境界・遅着等に独立原因刺激を追加。
- R04: 合成の信頼済み許可集合LANG=C.UTF-8、LC_ALL=C.UTF-8を起動環境と完全一致検査（順序非依存、重複なし）。外部と信頼済み設定を分離。A06-014一般名未許可キー、A06-015許可キー上書きの独立2件を追加。A06-013の起動許可分岐でも既存の固定argv・権限・資源制限を検査。製品の実環境allowlist・実効環境は未確定。
- R05: A01/02/04の各入力を承認済み単一原因または限定集合に照合、禁止副作用・成功条件維持。A03のhash、A15/16の既定条件を変更しない。
- 旧T03-002との比較: 10入力中6変更（contract.rs、fixtures.rs、backend_a01_a23.rs、case-index.json、t03-request.json、verify-preimplementation.py）・4不変（.gitignore、Cargo.lock、Cargo.toml、未接続target）。Workflow、U/Iコード、既存AZ、main、Studio AI、製品コード不変。

## 2. 実測結果

| 検証 | 判定 | 観測 |
| --- | --- | --- |
| RT-T03-01 | PASS | Ubuntu24.04/x64、固定runner image 20261129.29.1、固定9実行物hash、glibc2.39、Rust1.101.0 commit/host一致 |
| RT-T03-02 | PASS | --frozen、依存0、1 package/1 test target、入力10hash一致 |
| RT-T03-03 | PASS | 空targetで--no-runコンパイル、警告0 |
| RT-T03-04 | PASS | 411件（製品362、旧fixture6、補強対照43）、全番号・名称一致 |
| RT-T03-05 | PASS（準備のみ） | fixture6/6、補強対照43/43、製品362/362 BLOCKED（exit101） |
| RT-T03-06 | PASS | gate7/7（陽性1・陰性6）、証跡保全、独立再検査一致 |

| 検査対照 | RT-T03 H番号 | 結果 |
| --- | --- | --- |
| RT-T05-C01-01～11 | H08～10/H12～18/H48 | 誤った報告時刻、因果・相関・原因・操作journalを拒否11/11 |
| RT-T05-C02-01～11 | H19～28/H49 | 後処理、部分／誤証拠、遅着、raw scope/events不備を拒否11/11 |
| RT-T05-C03-01～02 | H29～30 | 猶予等値／超過のCONFIRMED拒否2/2 |
| RT-T05-C07-01～06 | H33～38 | 未許可、上書き、重複、欠落、認証情報、proxyを拒否6/6 |
| RT-T05-C08-01～06 | H40～45 | 誤分類、禁止副作用、誤成功を拒否6/6 |
| RT-T05-C16-02～08（部分対照） | H07/H11/H31～32/H39/H46～47 | 正規因果、同時刻順、等値UNKNOWN、再停止、許可集合、分類等を受理7/7 |
| 合計 | H07～49 | 43/43（異常36、正規等7） |

各対照の独立刺激と実際のテスト関数は[先行作成 §8](../../../docs/runtime/test-implementation.md)の番号対応と[対照結果](t05-03/harness.log)を参照。製品側で将来使用する同一検査関数に合成観測を渡して対応する拒否／受理を検証した。実Runtime・OS・推論・依存するLLMの実動作ではない。C16のinventory等は未実施。

## 3. 証跡照合

- Artifact ID 18413925505、runtime-t03-evidence、24,273 byte、ZIP SHA-256 `c91f08355b4255a562ec320001d9955dde2796457da49f0ad62a3813c8660cef`。独立ダウンロードZIPと公式digest・サイズ・run commit一致、内部13ファイルSHA-256・入力10ファイルSHA-256・GitHub入力blob SHA照合。複製に対してgateを独立再実行し全ファイル一致。
- 旧T03-002の360製品名・全個別判定は完全一致。追加はRT-A06-014と015のみ、両方BLOCKED。他の親番号件数不変、A06のみ13→15。現在の製品向けケースはU360＋A362＋I71=793件、うち単体722件。I追補予定まで含め796件予定。
- 旧T03-001/002とは別に[t05-03/](t05-03/)へ全14証跡ファイル（SHA256SUMS含む）保全。[集計](t05-03/summary.json)、[個別判定](t05-03/case-results.json)、[fixture・対照](t05-03/harness.log)、[収集](t05-03/list.log)、[compile](t05-03/compile.log)、[入力hash](t05-03/inputs.sha256)、[証跡hash](t05-03/SHA256SUMS)、[run identity](t05-03/run-identity.txt)。

## 4. 制限と次工程

RT-T05-04（I01～06、74件予定、I02追補・独立時刻とOS証拠・実結線条件・coverage gate厳格化）の進行確認待ち。Iの実結線、製品単体coverage100%実測、実OSの実効設定／許可集合、モデル本体、Azure VM操作は未実施、別工程・承認。既存791件の歴史証拠と判定を保持。製品実装へは全テストの再レビュー承認後に移る。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > [RT-T05 テスト補強計画](../../../docs/runtime/test-reinforcement-plan.md) > RT-T05-03 補強再検証結果
