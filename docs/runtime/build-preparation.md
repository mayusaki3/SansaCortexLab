[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [バックエンド詳細設計](backend-design.md) > ビルド・依存関係準備

# 最小AI実行環境・ビルド・依存関係準備

状態: RT-08 準備計画承認済み（利用者の「進めて」により承認、2026-12-27 JST）

## 1. 目的と境界

RT-03～RT-07承認済み文書に従い、テストコード作成前にビルドと依存の再現性、OS適合、カバレッジ計測方法を確認する。準備計画と候補版の選定を承認済み。実行結果は§6～§10を参照。独立runnerでRT-P01～P05 PASS、固定依存・API実ビルド・カバレッジ較正・上流llama.cppビルド確認済み。製品コードの実装・ビルドとAzure実機確認は未実施。

開発環境の役割を分ける。

| 環境 | 許可する作業 |
| --- | --- |
| 開発・試験（Linux x86_64） | 共通契約・模擬バックエンドのテスト、依存解決、Rustビルド、計測ツール較正。 |
| Ubuntu 24.04 x86_64の独立ビルド環境 | 固定版のRust/llama-serverビルド、互換性確認、成果物登録。候補は独立したGitHub-hosted runner（ubuntu-24.04）または同等の固定環境。runnerラベルだけでは再現性を保証しない。使用する方式・実際のイメージ識別とパッケージ版を記録する。 |
| Azure既存CPU VM | 後続の承認済み固定検証経路による事前確認・導入・実モデル推論と解放のみ。本工程では起動しない。 |

現作業環境の読み取り専用確認: Debian 13、x86_64、gcc/g++あり、PATH上のrustc/cargo/rustup/cmake/clang/llvm-cov/cargo-llvm-covなし。Ubuntu 24.04の互換性試験・固定ビルド・カバレッジ試験が完了したわけではない。依存取得可能なビルド環境を準備し、検証結果が得られない場合は次工程に進まない。既存AZ-05のWorkflow・要求・解放記録、Azure認証・権限、main、Studio AIは変更しない。

## 2. 直接依存・ツール候補

2026-12-27 JSTに公式Rustリリース、配布crate文書・上流ツールの公開資料から選んだ候補。以下の版を準備試行の入力とするが、実際の取得、MSRV、依存解決、ハッシュ、監査、必要APIの試験で不一致なら変更案を承認に付す。自動で他の版へ置換しない。

| 対象 | 候補版／設定 | 確認事項 |
| --- | --- | --- |
| rustc / cargo | Rust 1.101.0 stable、x86_64-unknown-linux-gnu | 正式発表確認済み。rustc -vV、cargo -V、配布物の取得と照合、実コンパイルは未実施。 |
| serde | 1.0.230、derive | 公開版・derive依存あり。実際の必須項目・重複キーの拒否はテストする。 |
| serde_json | 1.0.157 | 公開版確認。型付き厳密解析とUTF-8/サイズの事前検査。 |
| sha2 | 0.11.3 | 公式配布manifestのrust-version=1.88。SHA-256、必要feature・実装選択を確認。 |
| reqwest | 0.13.5、default-features=false、blocking | 公式配布manifestのrust-version=1.85.0。HTTP本文を直接serde_jsonで変換するためjson featureは初期不要。UNIXソケット、HTTP/1、no_proxy、redirect none、retry never、期限、制限付きReadがこのfeature構成で動くことを確認。 |
| llama.cpp | RT-06の固定commit（v1.2.0） | CMake、C/C++、実際のCPUフラグ設定、共有ライブラリ、必要ライセンスは別に固定。 |
| 計測 | cargo-llvm-cov 0.9.1候補、nightly-2026-12-07候補＋同じツールチェーンのLLVM tools | nightlyは公開docs.rsの当日版ビルド記録を参照した候補。指定日の対象コンポーネント取得可能性、実際の分岐計測・JSON集計動作は未確認。製品ビルドはstableで維持。 |

依存は原則として上記4 crateとRust標準。テスト用模擬時計/通信/監督は標準機能による小さな置換で開始する。その他の直接依存は必要性・ライセンスを示し承認を得る。依存候補の公開ライセンスと全推移依存の実配布条件を区別し、SansaCortexLab自体のライセンスは本書で決定しない。

## 3. 準備手順（承認後）

1. 独立したビルド環境を選び、OS・カーネル・アーキテクチャ、runner/イメージ識別、gcc/g++・CMake・ビルドツール・libc・ヘッダー等の版、CPU条件、ネットワーク取得可否を記録。VMは使わない。
2. 上流公式の固定版・ハッシュ・署名または提供される照合情報を取得、確認。依存宣言は直接版を完全一致で指定し、Cargo.lockを生成。Cargo metadata/tree（features含む）で推移依存、ターゲット、ビルドスクリプト、ライセンス、チェックサムを調査する。既知の脆弱性・yank・再配布条件を検査し、未解決の重大な不一致は停止理由とする。
3. 依存だけの独立した最小確認用crateを用い、stableで解決・コンパイルし、RT-07の必要API（特にローカルソケット／再試行禁止・厳格JSON／ハッシュ）と試験用feature構成を確認する。これは依存確認用コードであり製品ロジックの先行実装ではない。実際の製品依存と確認用依存の一致を後で再検証する。取得完了後もCargo.lockを使った --locked と、必要物のキャッシュまたはvendorを用いる --frozen（locked＋offline）で再解決なしの検証を行う。
4. cargo-llvm-covとnightlyの固定版を確認し、独立した既知の分岐を持つ計測較正用フィクスチャで、分岐片側未実行を失敗、両側実行を合格と検知できることを証明。通常stableビルドと計測ビルドの同じテスト対象・featureを照合する。
5. llama.cppの固定コミット／配下の外部ソースの同一性を照合。RT-07 §2.1の候補設定を使い、固定版の実際のCMakeオプションと、CPU命令指定（SSE4.2、AVX、AVX2、FMA、F16C、BMI2以下の候補）とその他の有効featureを確認してReleaseのllama-serverを生成する。CMakeCache、コンパイルコマンド、ビルドログを検査し、native/AVX512/VNNI/AMXなど想定外の命令要求・GPU/自動取得機能がない構成を求める。共有ライブラリ・libc要求、必要シンボル、--version、--help、ハッシュを記録。Ubuntu 24.04ビルド環境で起動可能性を確認しても、VMでの実CPU適合性は別確認。
6. ソース・依存・ビルド成果物のmanifestと結果を照合し、未確認項目を明示する。テスト仕様（test-spec.md）を確定後、番号付きテストコード作成に移る。製品コードはその後。VMへの配布、GGUF取得と導入は別承認・別手順。モデルの予約表記やtokenizeの実例など、実モデルを必要とする検証は後続のテストで確定する。

実際に固定するmanifestの項目: ソースcommit、ビルド環境識別、ターゲット、コンパイラ・ツール・依存版、Cargo.lockのSHA-256、feature一覧、配布・依存ライセンスと確認結果、設定・コンパイルコマンド、成果物のファイル名・byte数・SHA-256・実行に必要な共有ライブラリ、試験結果。モデルはRT-06期待値を参照し取得時のリビジョン・ハッシュ等を別管理。再現性とは入力・手順・成果物の照合を意味し、独立ビルド成果物が常にビット単位で一致するとの保証ではない。Gitにはmanifest、lock、設定、必要なライセンス記録を登録可能とし、モデル/ビルドバイナリ/vendor実体は通常登録しない。管理領域に保存した実物の位置とハッシュを記録する。

## 4. Coverage方針（試験仕様に共通）

Rustのsource-based coverageは行・領域（region）・関数・分岐を区別する。通常のstable計測だけで分岐率を満たしたとはみなさない。Rust公式資料でbranch instrumentationの unstable option を確認した。候補のcargo-llvm-covは `--branch` を使用可能とするが、実行前に固定版のhelp・計測結果を確認する。

- 全ての自作Runtime・バックエンドアダプタ・監督・境界処理を対象とする。上流llama.cpp・外部crate・テストフィクスチャそのものは自作製品コードの単体母数から除く。ビルドスクリプトや実行ドライバ等に製品ロジックを移して母数から外さない。
- 単体テストのみを実行する計測と結合テストを分ける。LLVMの測定行・region・関数について100%、分岐も検出された全分岐の100%を合格基準とする。Rustでのstatementに相当する実行箇所を行/regionと照合し、測定外・計測不能な実行箇所または判断分岐は個別の仕様・実行証拠で確認する。ツールの制限による未計測箇所を100%と主張しない。未計測や計測不能が残れば技術的制約を報告し、計測手段を見直す。
- 総計だけではなく自作ファイル毎の母数・未実行数・対象ソース一覧、JSON/HTML/テキスト報告を保存する。空の分岐母数は無条件PASSではない。手続きエラー・計測漏れ・対象除外で100%を達成した扱いにしない。
- nightlyの版やcargo-llvm-covの利用可能性・JSONスキーマが合わない場合はテスト作成前に代替計測を検討する。実測していないコマンドの動作保証はしない。

## 5. 情報源

- [Rust 1.101.0公式発表（2026-12-24）](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/)
- [serde 1.0.230](https://docs.rs/crate/serde/1.0.230)、[serde_json 1.0.157](https://docs.rs/crate/serde_json/1.0.157)、[sha2 0.11.3](https://docs.rs/crate/sha2/0.11.3)、[reqwest公式manifest](https://docs.rs/crate/reqwest/latest/source/Cargo.toml.orig)（閲覧時0.13.5）、[blocking API](https://docs.rs/reqwest/latest/reqwest/blocking/struct.ClientBuilder.html)
- [Cargo fetch](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html)、[Cargo vendor](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html)、[Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html)
- [Rust source-based coverage](https://doc.rust-lang.org/rustc/instrument-coverage.html)、[Unstable Book coverage-options](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/coverage-options.html)、[cargo-llvm-cov公式](https://github.com/taiki-e/cargo-llvm-cov)、[0.9.1リリース](https://github.com/taiki-e/cargo-llvm-cov/releases/tag/v0.9.1)、[serde docs.rsのビルド履歴](https://docs.rs/crate/serde/1.0.230/builds)
- [RT-06 選定](backend-selection.md)、[RT-07 詳細設計](backend-design.md)の固定llama.cpp・systemd資料。

## 6. RT-P01 実施結果（2026-12-27 JST）

公開リポジトリの標準GitHub-hosted runner（ubuntu-24.04/x64）を利用し、[RT-P01結果](../../verification/runtime/build-preparation/p01-result.md)を記録した。初回はCMake/Ninjaのdpkg未登録を理由とする検査不備でFAIL、実ファイルの版・パス・SHA-256を記録するよう修正し再検証で全5ステップPASS。

再検証の実環境: Ubuntu 24.04.5 LTS、image 20261129.29.1、gcc/g++ 13.3.0、CMake 3.31.6、Ninja 1.13.2、glibc 2.39。Rust 1.101.0 stable、nightly-2026-12-07（1.102.0-nightly）とLLVM 23.1.7の取得・実行を確認。crates.io indexへの疎通・llama.cpp v1.2.0の固定commitを照合した。これは一時runnerでの実証であり、後続runnerでは識別・版を再照合する。P02～P05は未実施。依存graph、lock、実ビルド、計測較正、Azure VM適合は引き続き未確認。

## 7. RT-P02 実施結果（2026-12-27 JST）

[RT-P02結果](../../verification/runtime/build-preparation/p02-result.md) PASS（初回のG++ハッシュ書式不備を検出、厳格再検証で合格）。P01と同じrunner image・9実行物SHA-256・Rust stableを照合。直接4 crateの版は候補から変更せず、crate実物96、Linux対象83、全96の公式index・lock・配布archive checksum一致、yank 0、OSV非withdrawn該当0（陽性control確認）。配布manifestと同梱ライセンス文書候補を記録し、正式配布の条件は後続で確認する。

依存確認用[Cargo.toml](../../verification/runtime/build-preparation/dependency-probe/Cargo.toml)、[Cargo.lock](../../verification/runtime/build-preparation/dependency-probe/Cargo.lock)（SHA-256 ec9c8baa8073f70343dbe1c16e97293f71a595c656cfbcab4b5d7f4fa18e556c）を次のP03で変更せず使用する。P03では実ビルド・必要API・locked/frozen確認を行う。Linux有効依存の宣言MSRV最高1.88、未宣言9件はコンパイルで確認。P04/P05、Azure実機適合・モデル導入・製品実装は未実施。

## 8. RT-P03 実施結果（2026-12-27 JST）

[RT-P03結果](../../verification/runtime/build-preparation/p03-result.md) PASS。P01環境の9hash、固定Rust 1.101.0、P02のCargo.toml／Cargo.lockおよびLinux feature treeを照合し、確認用crateを別々の空targetで --locked／--frozen 実コンパイルした。各84 package（P02 Linux metadataの全83依存＋確認用crateと名前・版の集合が完全一致）。各17番号付きAPIケース（計34実行）PASS、コンパイラ警告なし、入力hash不変。固定reqwest blockingで実UNIX socket、HTTP/1.1、redirect/retry禁止設定と代表的異常、期限、本文上限、途中切断を確認し、厳格JSON・SHA-256の必要APIが動作した。MSRV未宣言の9件も固定stableで実コンパイルできた（最低対応版の確認ではない）。準備フィクスチャであり、製品テスト、全異常・実機契約、カバレッジ、P04/P05は未実施。Azure操作・モデル取得なし。

## 9. RT-P04 実施結果（2026-12-28 JST）

[RT-P04結果](../../verification/runtime/build-preparation/p04-result.md) PASS（初回は実HTMLの出力階層と検査期待不一致で証跡検査FAIL、修正後再検証PASS）。P01固定環境・stable 1.101.0・nightly-2026-12-07／LLVM 23.1.7を再照合、上流immutable releaseのcargo-llvm-cov 0.9.1公式archive SHA-256・実binary hashを照合して固定。独立crateの同一ソース／lock／featureを用いstableとnightly各2条件で同じテスト名・成功数。片側は行4/5、region 4/5、関数1/1、分岐1/2、合否gate exit 1。両側は行5/5、region 5/5、関数1/1、分岐2/2、exit 0。計測JSON schema 3.1.0、分岐位置7:8～7:17・方向計数[1,0]／[1,1]。母数0、計測情報・対象欠落、total矛盾は各exit 2。JSON/HTML/テキスト、各指標の母数と実行数、ツール/実行ID/ハッシュを保存。計測較正の合格であって製品コードの100%実証ではない。--branchはunstable警告あり、固定版やツール変更時は再較正。P05、製品コード・Runtime本テスト、Azure操作・モデル取得は未実施。

## 10. RT-P05 実施結果（2026-12-28 JST）

[RT-P05結果](../../verification/runtime/build-preparation/p05-result.md) PASS（初回は隔離経路検査FAIL、修正後全7番号PASS）。上流v1.2.0 commit 7b923e60af99239b876f33c192b736623ab573cf/tree固定、P01環境9hash、固定CMake cache/全204 compile unit（CPU16）/target command planを照合。非特権UID 1001、loのみ、IPv4/IPv6経路空の独立net namespaceにて、llama-serverをNinja 190/190でビルド。UI asset 0、上流追跡ソース不変。実体19,899,440 byte、SHA-256 3790a8bceaab70023fb5b8ba26cb2a8780135a176646d3d0825eba1992b63430、NEEDED 5、ldd未解決なし、明示上位ISA兆候0、version/CLI/offloadなしスモークPASS。ZIP及び内部40hash、実binary hash照合、主要証跡と固定設定はGit登録、実binaryはActions artifact保持30日。OpenMP/llamafile OFF、CPU_REPACKは既定ON。初期性能、実機互換・必要共有ライブラリの提供状況・モデル実行は保証せず、RT-V01以降で確認する。

準備試験RT-P01～05完了。次は番号付きRuntimeテストコード作成・実装前確認（別工程承認）。製品コード・モデル取得/実行、Azure操作なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > [バックエンド詳細設計](backend-design.md) > ビルド・依存関係準備
