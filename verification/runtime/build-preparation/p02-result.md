[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P02 依存関係検証結果

# RT-P02 依存関係検証結果

状態: PASS（2026-12-27 JST、RT-P02-002。開発用依存候補の取得・照合の合格。コンパイル適合・正式配布は未確認）

## 1. 範囲と実行履歴

- [実施手順](p02-procedure.md)、[専用Workflow](../../../.github/workflows/runtime-dependency-preparation.yml)、[固定要求](p02-request.json)。RT-08承認と利用者OKにより実行。Ubuntu 24.04 GitHub-hosted runnerを使用し、実プロジェクトやモデルをビルドしない。Azure認証・Secrets・VM操作なし。checkoutは固定commit、contents: readのみ、資格情報保持なし。
- 初回 RT-P02-001: commit `67fdd1216cead64533ba1026f07895c4544768c7`、[run 52075096006](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52075096006)、job 161018564881、artifact 17961758526（117245 byte、SHA-256 `392ce1b61e2be01dc7792162572aa63b1b9e918fc68ae8c29e8aeb1fc724cfd6`）。runはsuccess、96依存解決・監査証跡の取得に成功。しかしP01のg++実行ファイルのSHA-256を62桁に転記しsha256sumが書式不正警告を出し、当該1行を照合していなかった。ログレビューで発見し、RT-P02-01および総合判定をFAILとする。初回Git保存時点は[候補と証跡](https://github.com/mayusaki3/SansaCortexLab/tree/c1ce1aceb606942e19ff83553d10b32e0dbc2ef5/verification/runtime/build-preparation)として保持。初回successのみで合格判定しない。
- 修正 commit `fcdf7eff26ede04a44f63f90a273c454c7c51da0`: [P01実測](p01-result.md)のg++ SHA-256を正確に転記し、全9行を `sha256sum --strict -c` で検査。書式不正も失敗。Cargo.lock候補を再解決せず、初回の固定SHA-256と照合して再取得する。一時環境の同じイメージ・版・CPU条件を照合。actionlint 1.7.7、bash -n、Python構文・manifest／補助関数のローカル基本チェックPASS。
- 再検証 RT-P02-002: commit `05c9dd87a1f457b21919e2bc654a7922bf841cc7`、[run 52075436347](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52075436347)、job 161019631056、attempt=1、2026-12-27T07:31:12Z～07:31:24Zのログ、run/job/全step success。P01と同じimage 20261129.29.1、9実行ファイルのハッシュ行すべてOK、固定stable rustc commit 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25。書式不正警告なし。

## 2. 依存解決・固定

[依存確認用Cargo.toml](dependency-probe/Cargo.toml)と[Cargo.lock](dependency-probe/Cargo.lock)を次のP03でそのまま用いる。Cargo.lock v4、23,185 byte、SHA-256:

`ec9c8baa8073f70343dbe1c16e97293f71a595c656cfbcab4b5d7f4fa18e556c`

| 直接依存 | 選択版 | 配布manifestのrust-version | Linux実効feature |
| --- | --- | --- | --- |
| reqwest | 0.13.5 | 1.85.0 | blockingのみ |
| serde | 1.0.230 | 1.71 | default, derive, serde_derive, std |
| serde_json | 1.0.157 | 1.71 | default, std |
| sha2 | 0.11.3 | 1.88 | alloc, default, oid |

- 96 registry package（直接4＋推移92、root確認用crateは別）。全platform graphはroot込み97。Linux x86_64の対象graphで外部83（残り13は他target等）。全96で crates.io index cksum・lock checksum・取得済み.crate SHA-256が三者一致、yanked 0。
- Linuxのreqwestは指定どおりblockingのみ。TLS・HTTP2・system-proxy等の有効featureなし。プロキシ・リダイレクト・再試行禁止の実際のClientBuilder APIおよびUDS接続はP03、HTTP監督の動作は後続A/I試験で検証する。
- Linux有効依存の宣言MSRV最高1.88。未宣言9件（httparse、ipnet、smallvec、stable_deref_trait、sync_wrapper、tower-layer、tower-service、try-lock、want）は実コンパイルで確認する。依存解決・取得だけでコンパイル合格としない。

## 3. ライセンス確認

実取得crateの正規化Cargo.tomlの宣言を列挙した。全96でライセンス文書候補が同梱されていることを確認し、ファイル名・実ファイルSHA-256を[依存manifest](p02-evidence/dependency-manifest.json)に記録した。宣言と対象範囲を照合した結果、初期の非配布検証を止める未解決の宣言欠落はない。個々の全文・追加表示条件の完全な照合、第三者通知セットの作成、実配布の適合確認は後続とする。

| 宣言式 | 全lock | Linux実効 |
| --- | ---: | ---: |
| MIT OR Apache-2.0 | 50 | 38 |
| Apache-2.0 OR MIT | 6 | 6 |
| MIT | 18 | 18 |
| Unicode-3.0 | 18 | 18 |
| Apache-2.0 | 1 | 1 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 | 1 |
| Unlicense OR MIT | 1 | 1 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1 | 0 |
| 合計 | 96 | 83 |

特記事項: Unicode-3.0はICU・関連依存、unicode-ident 1.0.27は複合条件、memchr 2.8.4は選択式、wasi 0.11.1+wasi-snapshot-preview1のLLVM例外を含む選択式は今回Linux graph非対象。MIT・Apache-2.0・Unicode-3.0等は配布時のライセンス・著作権・通知保持条件を実際のsource/license/NOTICEと照合する。特にunicode-identのANDをOR扱いしない。正式配布対象が決まった段階で、ライセンス選択・表示・同梱条件を別に記録し、SansaCortexLab自体のライセンスをここで決めない。llama.cpp・モデル・OS／ツールチェーンのライセンスは本crate監査の対象外。

参照: [MIT](https://spdx.org/licenses/MIT.html)、[Apache-2.0 §4](https://www.apache.org/licenses/LICENSE-2.0.html)、[Unicode-3.0](https://spdx.org/licenses/Unicode-3.0.html)、[LLVM exception](https://spdx.org/licenses/LLVM-exception.html)。

## 4. 既知の脆弱性

- OSV querybatch、crates.io ecosystemに対して全96固定名前・版を照会。別の既知陽性control（lz4-sys 1.9.3）も照会し、RUSTSEC-2022-0051およびGHSA-9q5j-jm53-v7vrの返答を確認。controlは依存ではない。
- 再照会実施時刻: 2026-12-27T07:31:22.952942Z。97照会・97応答（control込み）、全96実依存に非withdrawn該当0、paginationなし。照会先はRustSecがデータを連携するOSV。既知問題ゼロは未報告の問題・将来の安全性を保証しない。製品ビルド時・配布前に再監査する。外部OS/ツール/llama.cpp/モデルの監査とは区別する。
- [OSV証跡](p02-evidence/osv-evidence.json)、[RustSec](https://rustsec.org/)、[OSV querybatch](https://google.github.io/osv.dev/post-v1-querybatch/)、[Cargo registry index](https://doc.rust-lang.org/cargo/reference/registry-index.html)。

## 5. 再検証証跡と判定

Artifact [17961763941](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52075436347/artifacts/17961763941)、117244 byte、SHA-256 `6faf150c859d6ce14e8ba2897088a3c98cdcf7a6af1c71290337c711da15ecf2`。取得したZIPの実hashをAPIと照合、11ファイルの構成、内側10件のSHA256SUMS、run/commit/attempt/image、lock・96 manifest行・OSV全照会の相関をローカルで独立確認。初回と再確認のCargo.lock、Cargo.toml、依存manifest、summary、全／Linux treeはバイト単位一致。生のCargo metadata 2ファイルもSHA-256同一。Artifactは30日保持（予定期限2027-01-26 UTC）。Gitには固定Cargo.lock、[manifest](p02-evidence/dependency-manifest.json)、[summary](p02-evidence/summary.json)、[Linux tree](p02-evidence/tree-linux.txt)、[all-target tree](p02-evidence/tree-all.txt)、[OSV証跡](p02-evidence/osv-evidence.json)、[run identity](p02-evidence/run-identity.txt)、[Artifact内original SHA256SUMS](p02-evidence/SHA256SUMS)を保存。生metadataはArtifactのみ、crate実体はGitに保存しない。

| 番号 | 初回 | 再検証 |
| --- | --- | --- |
| RT-P02-01 | FAIL（g++ハッシュ書式不備） | PASS（9/9） |
| RT-P02-02 | 証跡取得 | PASS（固定lock再取得） |
| RT-P02-03 | 証跡取得 | PASS（全96照合） |
| RT-P02-04 | 証跡取得 | PASS（宣言と同梱文書候補を確認、正式配布は別工程） |
| RT-P02-05 | 証跡取得 | PASS（96照会・該当0） |
| RT-P02-06 | 証跡取得 | PASS（ZIP/全hash/相関） |
| RT-P02 | FAIL | PASS |

注意: checkout/upload-artifactの固定版がNode20指定でNode24強制実行の警告、upload-artifactのpunycode/url.parse非推奨警告を確認。実行は成功したがAction更新検討は別途必要。既存Azure Workflowは変更しない。P03 API確認・locked/frozenビルド、P04 カバレッジ較正、P05 llama-server実ビルド、Azure実機適合、製品実装は未実施。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P02 依存関係検証結果
