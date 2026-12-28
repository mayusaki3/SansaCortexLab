[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正

# RT-P04 カバレッジ計測較正

2026-12-28 JST: 利用者の「OK」により実施承認。RT-08準備試験。製品コード、Runtime本テスト、Azure、モデル、llama.cppは対象外。

## 1. 固定入力・検証番号

| 番号 | 試験 | 合格条件 |
| --- | --- | --- |
| RT-P04-01 | P01環境・stable/nightly再照合 | 既存9実行物SHA-256、OS/image/CPU、Rust stable 1.101.0、nightly-2026-12-07 commit、LLVM 23.1.7。 |
| RT-P04-02 | cargo-llvm-cov 0.9.1取得・実行 | 上流固定releaseのx86_64-linux assetを公式APIのSHA-256とサイズで照合後に取り出し、版と実helpを確認。 |
| RT-P04-03 | stable・通常テスト | 同一fixture、同一feature（追加なし）、片側1・両側2テストで各番号成功、依存なし固定lock。 |
| RT-P04-04 | nightly・片側分岐 | 独立作業域。テスト自体1 PASS、実カバレッジで2分岐方向中1未実行。測定gateは不合格（終了1）。 |
| RT-P04-05 | nightly・両側分岐 | 別独立作業域。2テストPASS、行・region・関数・分岐の正の母数で未実行0、測定gateは合格（終了0）。 |
| RT-P04-06 | 合否gateの異常入力 | 分岐母数0、分岐情報欠落、計測ファイル欠落、total不一致を異常（終了2）と判定。 |
| RT-P04-07 | 証跡照合 | stable/nightlyのテスト名、feature/入力同一性、分岐数・位置・方向計数、各形式報告、実行ID/hashが一致。 |

## 2. 較正用fixture

固定依存なしRust library crateに条件分岐1個の関数（true→11、false→22）を置く。対象ソースは src/lib.rs のみ、独立した src/calibration_tests.rs はテストのみで計測母数から明示除外する。番号 RT-P04-CASE-01（true）、RT-P04-CASE-02（false）。片側はCASE-01だけ、両側は両番号を実行。同一manifest・lock・ソース、同一テスト引数でstable通常試験とnightly計測を照合する。coverage/coverage_nightlyのcfgは無効化し、テスト対象を条件付きで変更しない。Rust stableの製品ビルドとnightlyの計測を分離する。

片側/両側は空の別ディレクトリにfixtureを複製し、各自のtarget/profileで計測し、前の計測値を混ぜない。cargo llvm-cov --branch のLLVM JSONフルexportを使用する。reportでテキストとHTMLも生成する。想定ファイル・manifest・tool版・正の母数・file/total一致・2方向の分岐要素とその位置、各実行数を照合する。丸め率だけでなく整数の未実行数から4指標すべて100%を判定する。空母数やスキーマ不備は不合格と区別して計測異常。実測で想定と異なる場合は理由確認、合格基準を緩めず再検証または設計レビューとする。

## 3. 証跡および実行境界

専用workflowの固定request pushのみ、develop、contents read、Azure認証なし。上流の公式配布情報、取得物のSHA-256、実行物hash、固定toolchainの識別、実際のhelp、コマンド・テスト出力、ファイル別JSON・HTML・テキスト、集計とgateの自己検査をartifactに保存。Gitには必要なテキスト証跡と結果を登録する。外部tool・binaryは登録しない。較正fixtureの結果は製品Coverageの合格を意味せず、実際のRuntimeの未計測箇所・short-circuit等の各判断分岐については本試験で別途照合する。

## 4. 情報源

- [RT-08 ビルド準備](../../../docs/runtime/build-preparation.md)、[テスト仕様](../../../docs/runtime/test-spec.md)、[P01](p01-result.md)、[P03](p03-result.md)
- [cargo-llvm-cov 0.9.1](https://docs.rs/crate/cargo-llvm-cov/0.9.1)、[上流release](https://github.com/taiki-e/cargo-llvm-cov/releases/tag/v0.9.1)
- [Rust coverage-options](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/coverage-options.html)、[LLVM coverage export](https://llvm.org/docs/CommandGuide/llvm-cov.html#llvm-cov-export)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正
