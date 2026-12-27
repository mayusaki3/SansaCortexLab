[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P03 依存API動作検証結果

# RT-P03 依存API動作検証結果

判定: PASS（2026-12-27 JST、初回実行）

## 1. 実行識別

- 検証手順: [RT-P03](p03-procedure.md)
- Request RT-P03-001、commit dc7fde8bb75ab04eab5845c269ac56ce54bca404、[run 52079857524](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52079857524)、job 161033788546、attempt 1、completed/success。
- Ubuntu 24.04/x64、image 20261129.29.1、glibc 2.39。P01固定9実行ファイルSHA-256とCPU前提、Rust 1.101.0 commit 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25、host x86_64-unknown-linux-gnu一致。
- actionlint 1.7.7、全6 shellステップbash -n PASS。製品コード・Azure操作なし。

## 2. 準備試験結果

| 番号 | 結果 | 証拠 |
| --- | --- | --- |
| RT-P03-01 | PASS | 9/9固定hash OK、環境・stable識別一致 |
| RT-P03-02 | PASS | fetch --locked、P02 Linux feature treeのcrate root path以外一致、入力hash一致 |
| RT-P03-03 | PASS | 新規target、cargo test --locked --lib -- --test-threads=1、17 passed/0 failed/0 ignored、2.33s（テスト時間） |
| RT-P03-04 | PASS | 別の空target、cargo test --frozen --lib -- --test-threads=1、17 passed/0 failed/0 ignored、2.33s（テスト時間） |
| RT-P03-05 | PASS | 全17番号の両ログでの完全一致、各実コンパイル、artifact/各ファイルhash/実行ID一致 |

両ビルドのログで84 distinct compile package（83 Linux依存crate＋確認用crate）を確認し、P02 Linux metadataの全84 packageと名前・版の集合が完全一致（欠落・余分0）。P02でMSRV未宣言だった9 active crateを含め、固定stableで対応する実際のfeature構成がビルド可能と確認。最低版そのものを実測したわけではない。Cargo.toml、Cargo.lock、probe.rsのハッシュは取得後・locked後・frozen後すべて一致。

## 3. APIケース

[番号付き手順](p03-procedure.md#apiケース確認用crateのテストのみ)と[番号集計](p03-evidence/test-summary.json)を照合。各ケースを2回ずつ実行した（34件の成功、17個の固有ケース）。

| ケース | locked | frozen |
| --- | --- | --- |
| API-01 型付きJSON roundtrip・追加キー | PASS | PASS |
| API-02 必須キー欠落 | PASS | PASS |
| API-03 必須キー重複 | PASS | PASS |
| API-04 型違い・null | PASS | PASS |
| API-05 構文、非object、後続object | PASS | PASS |
| API-06 不正UTF-8 | PASS | PASS |
| API-07 JSON byte上限 | PASS | PASS |
| API-08 SHA-256既知値、分割読取り | PASS | PASS |
| API-09 UNIX socket GET/HTTP1.1 | PASS | PASS |
| API-10 UNIX socket POST/HTTP1.1 | PASS | PASS |
| API-11 リダイレクト禁止 | PASS | PASS |
| API-12 503再要求なし | PASS | PASS |
| API-13 応答前切断、再要求なし | PASS | PASS |
| API-14 期限 | PASS | PASS |
| API-15 Content-Length上限 | PASS | PASS |
| API-16 chunked上限 | PASS | PASS |
| API-17 本文途中切断 | PASS | PASS |

reqwest default-features=false、blockingのみで必要APIを実際にコンパイル・動作確認できた。no_proxy/redirect none/retry never/http1_only/unix_socket/timeoutを設定し、代表的異常、固定GET/POST、256 KiB＋1 byteまでの読取り制限を検証。未検証の製品HTTP全endpoint、実モデル、全障害・proxy構成、ファイル権限・監督契約、計測率100%を含む製品テストをPASSにしない。--frozenはCargoのoffline条件でありOS全体の通信禁止の証明ではない。

## 4. 証跡

- [確認用crate](dependency-probe/probe.rs)、[Cargo.toml](dependency-probe/Cargo.toml)、[Cargo.lock](dependency-probe/Cargo.lock)（両宣言・lockはP02から変更なし）。
- [入力hash](p03-evidence/inputs.sha256)、[run ID](p03-evidence/run-identity.txt)、[fetch](p03-evidence/fetch.log)、[locked](p03-evidence/locked.log)、[frozen](p03-evidence/frozen.log)、[tree](p03-evidence/tree-linux.txt)、[summary](p03-evidence/test-summary.json)、[SHA256SUMS](p03-evidence/SHA256SUMS)。
- Artifact id 17964530056、8244 byte、ZIP SHA-256 230315efba4d21ad93649eaf6cf78300bd40b63d56f5b5119e9fba277e5507f4。ダウンロード実物とGitHub digest照合PASS、内側7ファイルのSHA-256厳格照合PASS。Gitにはテキスト全8ファイルを保存しarchive/binary本体は登録しない。
- Cargo.lock SHA-256 ec9c8baa8073f70343dbe1c16e97293f71a595c656cfbcab4b5d7f4fa18e556c。
- Cargo.toml SHA-256 e648cd032b066b05af3438ed123e6e479656eaa413c6caaa50dfafa25bdc5bb6。
- probe.rs SHA-256 e1187bcf45598675a94ecfb2b0f6e995818804567995e5e4f199a4b70def64d1。

両Rustビルドログにcompiler warningなし。P02と同じ固定checkout/upload-artifactについてNode20指定→Node24強制、およびpunycode/url.parse非推奨警告を確認した。今回成功したが将来のactions更新時に別途検証する。

## 5. 次工程

RT-P04 coverage較正（片側未実行の失敗・両側実行の成功、計測母数を実証）への移行承認待ち。P05、Runtimeテストコード、製品コード、Azure VM操作・モデル取得/実行、main・Studio AIへの変更なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P03 依存API動作検証結果
