[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P02 実施手順

# RT-P02 依存関係実施手順

RT-08承認済み、2026-12-27 JST。利用者のOKでRT-P02を実行。製品ロジック、Azure操作、モデル取得、P03のビルドは行わない。

| 番号 | 操作・期待結果 |
| --- | --- |
| RT-P02-01 | P01と同じイメージ・Ubuntu 24.04/x86_64・ビルドツールの実物・固定stable Rust commitを照合。不一致で停止。 |
| RT-P02-02 | 空の独立crate、直接4依存完全一致、reqwest default-features=false/blocking。隔離Cargo homeで公式crates.ioからlockを生成・fetch --locked、metadata/treeを取得。解決済みgraphとLinux x64 graphを保存。 |
| RT-P02-03 | lockの全registry packageについて取得済み.crateのSHA-256とlockのchecksum、配布indexのcksumを照合。yankなし。不明・不一致で停止。Linux graphを別に識別し、MSRVが固定stableより上である有効依存なし、reqwest有効featureが設計に適合。 |
| RT-P02-04 | 全crateの配布Cargo.tomlのlicense/ license-file、同梱LICENSE/NOTICE/COPYING等の候補とSHA-256、版、MSRVを整理。宣言欠落や条件不明はレビュー保留。ライセンス表記はメタデータ・同梱文書の確認で、SansaCortexLab自体のライセンス決定や再配布許諾の法的保証ではない。 |
| RT-P02-05 | RustSecが提供するOSV経由の既知問題を全lock packageの正確な名前・版で照会。既知の別crateの陽性controlを使用し、全応答件数・pagination・詳細を確認。未解決の指摘または照会未完は保留。OSV結果は実施日時の既知情報に限る。 |
| RT-P02-06 | run/commit/attempt、Cargo.lock・依存manifest・監査・各graphの成果物を照合し、承認済み直接依存の変更なしを確認。人工的に省略した結果はPASSにしない。 |

標準GitHub-hosted runner上、developの固定p02-request.json変更だけで起動する新規workflow。contents: readのみ、checkoutの資格情報保持なし、Azure OIDC/秘密/VM/他workflowと独立。依存取得・監査処理はrunner内で閉じる。Cargo.lock候補と機械可読証跡はArtifactで回収し、合格・レビュー後に固定候補としてGit登録する。P03でそのlockと同じmanifestを使用して実コンパイル検証する。

出典: [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)、[registry index](https://doc.rust-lang.org/cargo/reference/registry-index.html)、[RustSec](https://rustsec.org/)、[OSV querybatch](https://google.github.io/osv.dev/post-v1-querybatch/)。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P02 実施手順
