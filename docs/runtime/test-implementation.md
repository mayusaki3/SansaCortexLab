[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > Runtimeテストコード先行作成

# Runtimeテストコード先行作成

状態: 利用者の進行承認（2026-12-28 JST）。RT-08の番号と合格条件を変更しない。

## 1. 作成順序と境界

[RT-05内部契約](internal-contract.md)、[RT-07詳細設計](backend-design.md)、[RT-08テスト仕様](test-spec.md)が正本。準備試験RT-P01～05 PASS後、テストコードを段階的に作る。最初のRT-T01でU01～U08（識別・設定・上限・実行入口）の具体的なテストを独立したRustテスト専用crateに作成する。次にU09～U27（通信・状態・終了）、A01～A23（adapter/監督）、I01～I06（結合・計測）を整備し、全対象のテストコードのレビュー・確認完了後に製品コードの実装へ移る。V/Sは別承認・実機の段階とする。今回製品コード、Azure、実モデル、Studio AI、mainは対象外。

## 2. テストの責任分界

- [contract-tests](../../verification/runtime/contract-tests/Cargo.toml)は標準ライブラリだけのテスト専用crate。固定Rust 1.101.0、--frozen、独自の依存なしCargo.lock。RT-P02の製品候補依存lockを変更・代替するものではない。
- `tests/support/mod.rs`は刺激・記録・固定フィクスチャ。生のID、役割、入力bytesは無加工で渡す。F1/F2は模擬指紋。専門家指示・共有条件・正常G/EはRT-07/08に従う。fixture生成処理は製品の検証ロジックを持たない。
- `tests/support/target.rs`はテスト側の接続点で、現状は全入口が明示的に `RT_BINDING_UNAVAILABLE` で停止する。製品APIや実装ではない。後続の製品実装時に実インターフェースへ結線し、実際の戻り値、記録用Backend、状態・資源観測に基づきtest observationへ変換する。期待値、テスト番号、期待エラーなどは接続点へ渡さない。接続点で入力の妥当性判定、ID生成、エラー補正、結果の合成、成功を返す模擬Runtimeを作成しない。
- `tests/runtime_u01_u08.rs`に製品の期待値をアサーションとして置く。正規入力、異常入力を独立したRust #[test]として登録する。期待結果とactualを比較するテストであり、テスト専用型は製品のAPI名・内部データ表現を固定しない。実装時は論理契約とテストを維持し、接続点の適合をレビューする。
- テストに必要な入力境界（不正UTF-8を型変換前に渡せる入口）、IDカウンタのテスト専用seed、進行中の停止可能な決定論的同期点、記録用Backendは製品実装のテスト可能性のための要求。一般利用APIからのseedや内部状態書換えを許可しない。模擬Backendは実際の開始/停止操作履歴を捕捉し、終結証拠を明示提供する。テスト側で実結果を算出してはならない。
- 受理可否を示すだけの登録検査と、実行入口での前提検査を区別する。RT-U03では利用可否・能力を独立模擬値として供給する。RT-U06は既存活動を明示的な同期点で保持して競合操作だけの影響を比較し、RT-U07/08は正常終結を返す模擬Backendを用いる。不正GのときB未開始、不正EのときG部分保持、入力不正時は全Backend.beginなしを検査。合計32KiBは個別項目上限と独立に、すでに構成したテキストの合成値で検査する。
- エラー分類が設計で一意に規定された場合はその値を、エラーの分類の粒度が未確定の入口検査はRT-05の限定された適合分類を許容する。拒否の有無・無操作・相関の合格条件を緩めない。製品実装時に分類を確定し、必要な修正は承認済み仕様と照合する。

## 3. RT-T01の番号対応

[case-index.json](../../verification/runtime/contract-tests/case-index.json)がサブ番号と実行テスト名の対応。次の件数はテストコードの件数であり製品テスト合格数ではない。

| 元番号 | サブ番号 | 件数 | 観測対象 |
| --- | --- | ---: | --- |
| RT-U01 | 001～033 | 33 | 3種IDごとの長さ、文字、重複、case、戻り値のID集合 |
| RT-U02 | 001～007 | 7 | 役割、許可集合と割当、未知役割・モデル、開始なし |
| RT-U03 | 001～009 | 9 | 模擬モデル実体の利用可否、能力・指紋、開始なし |
| RT-U04 | 001～011 | 11 | S1～3正常割当、同一／別モデルID、別名同指紋、担当・Route不備 |
| RT-U05 | 001～016 | 16 | 4種IDの開始・連番・最大値/枯渇、実行/活動のスコープ、子ID分離 |
| RT-U06 | 001～005 | 5 | 指示/割当変更、競合活動、BUSY/QUARANTINED、先行所有者不変 |
| RT-U07 | 001～033 | 33 | shared/A/B指示の4095/4096/4097 byte、ASCII・UTF-8、空/空白/不正UTF-8、原文保持 |
| RT-U08 | 001～028 | 28 | G/Eの8191/8192/8193 byte、空/空白/不正UTF-8、部分結果、構成合計32767/32768/32769 byte、原文保持 |
| 合計 | | 142 | |

その他のU09～U27、A/I/V/Sは今回のコード作成対象外。製品カバレッジは未測定。テストコード項目数を製品コードのカバレッジ100%と混同しない。

## 4. RT-T01実装前確認手順

| 番号 | 実行内容と判定 |
| --- | --- |
| RT-T01-01 | RT-P01固定runner image、9実行物hash、libc、Rust 1.101.0 commit/host照合。 |
| RT-T01-02 | 依存なしcrate、固定lock、metadata、入力hash確認。 |
| RT-T01-03 | 空targetで cargo test --frozen --no-run（当該test target）成功。製品コードは含まない。 |
| RT-T01-04 | --list 全142番号＋5 fixture control を完全照合。 |
| RT-T01-05 | fixture control RT-T01-H01～05（境界長、UTF-8、ID、生のシナリオ、構成合計）全成功。実製品向け142件は全件個別に欠落接続点のmarkerで停止。exit 101かつ全個別結果・panicを照合、製品判定BLOCKED、assertion実行0。想定外の失敗・成功・未収集は準備FAIL。 |
| RT-T01-06 | 結果検査gateの陽性1/陰性6（無関係panic、誤成功、欠落、重複marker、exit不一致、総数不一致）を確認。入力hash不変と証跡保存。 |

[検証Workflow](../../.github/workflows/runtime-test-first.yml)はdevelopの固定要求ファイル変更pushのみで起動。contents read、Azure OIDCなし、依存なしcrateの--frozen実行、モデルや外部サービス不要。テストの赤結果を製品FAILやPASSとせずBLOCKEDとして保存する。固定テストの収集/コンパイル/fixture/証跡gateの準備試験のみPASS可能。製品実装後は実テストを通常の成功基準で実行し、RT-08に従い単体の行・region・関数・分岐100%と測定漏れを確認する。

## 5. 実装前確認結果

[RT-T01-001結果](../../verification/runtime/test-first-evidence/t01-result.md) PASS（準備試験のみ）。142件の全番号・名称が収集結果と一致、fixture 5件、gate control 7件PASS。142件は接続点の未実装markerで個別に停止、BLOCKED（製品合格0・coverage未測定）。固定P01環境・Rust 1.101.0、--frozen・依存0・入力hash不変、証跡ZIPと内部13ファイルを照合。警告6件は未接続のため使用されない観測型・操作フィールド等および正常フィクスチャの未使用引数。実結線時に警告を再評価する。次はU09～U27、製品実装はまだ開始しない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・テスト仕様](test-spec.md) > Runtimeテストコード先行作成
