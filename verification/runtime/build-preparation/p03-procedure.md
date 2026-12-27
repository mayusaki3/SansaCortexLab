[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P03 依存API動作検証

# RT-P03 依存API動作検証

2026-12-27 JST: 利用者の「OK」により実施承認。RT-08 §3とRT-07 §4.3の準備試験。製品コード、Runtime本テスト、Azure、モデル、llama.cppは対象外。

## 手順・合格基準

| 番号 | 試験 | 合格条件 |
| --- | --- | --- |
| RT-P03-01 | P01環境再照合 | P02と同じ厳格な9ハッシュ、runner image、OS/CPU、Rust 1.101.0。 |
| RT-P03-02 | 既存Cargo.tomlとCargo.lockの同一性、取得 | P02のlock SHA-256一致、manifest一致、fetch --locked成功。 |
| RT-P03-03 | stableの新規targetでcargo test --locked | 下記全17ケースPASS、lockとmanifest不変。 |
| RT-P03-04 | 同じ取得済み依存、別の空targetでcargo test --frozen | 全17ケースPASS、実コンパイル、lockとmanifest不変。 |
| RT-P03-05 | 結果照合 | 両ログで番号の完全一致、成功件数一致、実行ID・入力ハッシュ・証跡照合。 |

### APIケース（確認用crateのテストのみ）

| 番号 | 操作・入力 | 合格条件 |
| --- | --- | --- |
| RT-P03-API-01 | 型付きJSON serialize/deserialize、UTF-8日本語、未知追加フィールド | 値が一致、追加フィールドは無視 |
| RT-P03-API-02 | 必須キー欠落 | 拒否 |
| RT-P03-API-03 | 必須キー重複 | 拒否 |
| RT-P03-API-04 | 型違い、null | 拒否 |
| RT-P03-API-05 | 壊れたJSON、配列、後続オブジェクト | 拒否 |
| RT-P03-API-06 | 不正UTF-8 | 拒否 |
| RT-P03-API-07 | 256 KiB丁度のJSON、1 byte超過 | 前者許可、後者拒否 |
| RT-P03-API-08 | SHA-256既知ベクトル（空、abc、分割読取り） | 既知期待値と一致 |
| RT-P03-API-09 | 実UNIXソケットGET /health、HTTP/1.1 | 一致、正常応答 |
| RT-P03-API-10 | 実UNIXソケットPOST /completion JSON | HTTP/1.1、URI、本文一致 |
| RT-P03-API-11 | 302とLocation | 302を返し、追従接続なし |
| RT-P03-API-12 | 503 | 503を返し、再要求接続なし |
| RT-P03-API-13 | 応答前切断 | エラー、再要求接続なし |
| RT-P03-API-14 | 応答待ちタイムアウト | timeoutエラー |
| RT-P03-API-15 | Content-Length 256 KiB、1 byte超過 | 上限丁度許可、超過拒否 |
| RT-P03-API-16 | chunked応答の上限超過 | 制限付きReadで拒否 |
| RT-P03-API-17 | 本文途中切断 | 読取エラー、正常処理不可 |

模擬サーバはプロセス固有のprivateな一時UNIXソケットと有限期限のみ使用。reqwest blockingの固定設定（no_proxy、redirect none、retry never、http1_only、unix_socket、timeout）で実ソケット通信する。HTTPの再試行なしは設定の実コンパイルと代表的な異常で確認し、全ネットワーク障害の網羅保証とはしない。型付きJSONは単一オブジェクトの明示確認、必要キーの重複・欠落・型違いを検査し追加情報は許容する。SHAは分割更新を確認し、モデルファイルのアクセス権・TOCTOU等は別試験。本文の上限はバイト数、read.take(limit+1)で上限以上の全本文を読み込まない。短いtimeoutは模擬試験専用。実機契約の確認ではない。準備用テストフィクスチャは製品のカバレッジ母数に含めず、P04で計測較正する。

## 証跡・実行制御

P02確定lockを変えず、独立GitHub-hosted runner上で取得後に2個の別targetを使用。--frozenはCargoのlocked＋offlineでありOS全体の通信遮断とは区別する。固定request pushだけをトリガーとする専用workflow、contents read、Azure認証なし。ログ・入力ハッシュ・実行IDをartifactに保存し、結果をGitに記録。失敗・未実施を明示し別の版に自動置換しない。

## 参照

- [RT-07](../../../docs/runtime/backend-design.md)、[RT-08テスト仕様](../../../docs/runtime/test-spec.md)、[P02結果](p02-result.md)
- [reqwest blocking ClientBuilder](https://docs.rs/reqwest/latest/reqwest/blocking/struct.ClientBuilder.html)、[reqwest 0.13.5 retry::never](https://docs.rs/reqwest/0.13.5/reqwest/retry/fn.never.html)
- [Serdeフィールド属性](https://serde.rs/field-attrs.html)、[Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)、[Cargo fetch](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html)

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P03 依存API動作検証
