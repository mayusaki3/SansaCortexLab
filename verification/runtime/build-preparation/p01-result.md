[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P01 独立ビルド環境検証結果

# RT-P01 独立ビルド環境検証結果

状態: PASS（2026-12-27 JST、RT-P01-002）

## 1. 概要

承認済みRT-08の最初の準備試験。公開リポジトリの標準GitHub-hosted runner（ubuntu-24.04）を独立ビルド環境として利用する。開発環境としての適合を確認した結果であり、Azure CPU検証VMの実行適合を証明するものではない。各ジョブのrunnerは一時環境であり、後続実行では改めて版・ハッシュを照合する。runnerラベルだけでは版固定とみなさない。

- [専用Workflow](../../../.github/workflows/runtime-build-preparation.yml) はdevelopの [P01要求](p01-request.json) 変更pushだけで起動する。要求値をコマンドや設定として解釈しない。最大12分、固定5ステップ、permissions: {}（実ログでGitHub metadata readのみ）、checkout不要、Azure OIDC/認証情報/権限なし。既存AZ-04/05のトリガーには該当しない。
- 初回: RT-P01-001、commit `9a5e4dee275658dfd3338c945bc5ca189da94a92`、[run 52056869865](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52056869865)、job 160960622284、attempt=1、終了FAIL。P01-01 PASS、P01-02 FAIL、P01-03～05 SKIPPED。原因は実行可能なCMake/Ninjaがdpkg登録外であり、全ツールをdpkgパッケージとして要求した検査コードの不備。実環境上のツール欠落ではなかった。
- 検査修正: commit `492e90dd51e9719bd0fe42af922dae77e45f8086`。必要なaptパッケージ照合を維持し、CMake/Ninjaのdpkg未登録を記録、全実行ツールの解決済みパスとSHA-256を追加。候補版・CPU・OS要件・Azure境界は変更しない。actionlint 1.7.6/1.7.7等の版は今回の確認では出力していないため版の断定はしない。actionlintおよび5ステップのbash -n PASS。
- 再検証: RT-P01-002、commit `aa4f57454801de33ddafb06c774461323070f9b0`、[run 52056937720](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52056937720)、[job 160960845781](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52056937720/job/160960845781)、attempt=1。ログ開始 2026-12-27T04:29:36Z、P01 PASS 04:29:53Z。run/job completed/success、全5ステップsuccess、commit/run/attempt相関・実行結果マーカー・固定tagの照合PASS。

## 2. 取得した環境情報（再検証時）

| 項目 | 実測値 |
| --- | --- |
| runner label / image_os / image version | ubuntu-24.04 / ubuntu24 / 20261129.29.1 |
| GitHub runner | 2.338.2 |
| Provisioner | 20261111.635、commit b8a594ea514ff44cadb5342986c68b1eac6e22ed |
| OS / kernel | Ubuntu 24.04.5 LTS / Linux 7.0.0-1020-azure |
| arch / CPU | x86_64 / AMD EPYC 9V45、vCPU 4 |
| 最低候補CPU命令 | SSE4.2、AVX、AVX2、FMA、F16C、BMI2 全てあり |
| RAM / available | 16,760,320,000 byte / 15,907,794,944 byte |
| root volume available | 91,104,329,728 byte |
| gcc / g++ | 13.3.0（Ubuntu 13.3.0-6ubuntu2~24.04.1） |
| CMake / Ninja / Make | 3.31.6 / 1.13.2 / 4.3 |
| GNU ld / glibc | 2.42 / 2.39 |
| git / curl / rustup | 2.56.1 / 8.5.0 / 1.29.3 (edbc831ce 2026-11-02) |
| CMake/Ninja配置 | /usr/local/bin/cmake、/usr/local/bin/ninja（dpkg未登録） |
| gcc/g++ meta package | 4:13.2.0-7ubuntu1 |
| binutils | 2.42-4ubuntu2.11 |
| libc6/libc6-dev | 2.39-0ubuntu8.12 |
| linux-libc-dev | 6.8.0-151.151 |
| make package | 4.3-4.1build2 |

[実行イメージのソフトウェア一覧](https://github.com/actions/runner-images/blob/ubuntu24/20261129.29/images/ubuntu/Ubuntu2404-Readme.md)、[イメージリリース](https://github.com/actions/runner-images/releases/tag/ubuntu24%2F20261129.29)。

CPUはAzure検証VMより新しく、AVX512/AVX-VNNI等も存在する。P05ではVMで確認済みの命令に限定し、nativeビルドやrunnerで実行できたという事実だけでVM互換と判断しない。

## 3. 実行ツール識別

以下は実行環境で解決した実ファイル自体のSHA-256。配布元アーカイブ全体・リンク依存物・コンパイラの補助実行物まで検証完了を意味しない。実ビルド時に使用した全関連物のmanifestをP05で確認する。

| 実行ファイル | SHA-256 |
| --- | --- |
| `/usr/bin/x86_64-linux-gnu-gcc-13` | `1b99826121ae6682a634e5efe09bd3e3df58ce58e0b28f849114ab5b89139c26` |
| `/usr/bin/x86_64-linux-gnu-g++-13` | `1353e9bdd29a7295c7226bf6c63abccce056d8cac31f112e5cdbecc3f28c2769` |
| `/usr/local/bin/cmake` | `c4b3b237dc7a013590db9e90f70fca2dfdedde09521e920d3339569ea364230a` |
| `/usr/bin/make` | `d78b8f1d099fbcfb6f2f49ab87223b9b68fb3956642f92d6ec6de812e8afa965` |
| `/usr/local/bin/ninja` | `607e668f90dd6cd82e1a42ae572647ad1b1fd43063964295b9547836d8c15d99` |
| `/usr/bin/x86_64-linux-gnu-ld.bfd` | `53573e462af34c7f18048f8f497cc1c8ce586ce398148f40e222d33b58459abb` |
| `/usr/bin/git` | `08ca4d2ee4d8915e86f1faaa52603752507c57af1d16d451dec9992bc9b6d801` |
| `/usr/bin/curl` | `1ccbd3dae948374ba8eef1ebda26c64b783ede50b463196e53666e0880bdac60` |
| `/home/runner/.cargo/bin/rustup` | `b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55` |

## 4. 実取得・確認済みRust toolchain

| 項目 | 製品用stable | 計測用nightly |
| --- | --- | --- |
| 指定 | 1.101.0-x86_64-unknown-linux-gnu | nightly-2026-12-07-x86_64-unknown-linux-gnu |
| rustc | 1.101.0 | 1.102.0-nightly |
| rustc commit | 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25 | d25cb07212941b71917f49611ea55e2472ac2f40 |
| commit date | 2026-12-22 | 2026-12-06 |
| cargo | 1.101.0 (6b5fa4792 2026-12-16) | 1.102.0-nightly (17f7fa48a 2026-12-05) |
| LLVM | 23.1.8 | 23.1.7 |
| component | rustc, rust-std, cargo | rustc, rust-std, cargo, llvm-tools-x86_64-unknown-linux-gnu |

rustup公式固定チャネル・配布対象のインストール成功。nightlyのllvm-cov / llvm-profdataの実行と版23.1.7-rust-1.102.0-nightlyを確認。個々の公式配布アーカイブhashの独立照合・保存は未実施。cargo-llvm-cov 0.9.1の取得・実行、branch計測の較正はRT-P04。

## 5. 判定

| 番号 | 初回 | 再検証 | 根拠 |
| --- | --- | --- | --- |
| RT-P01-01 | PASS | PASS | OS、CPU、image、資源 |
| RT-P01-02 | FAIL | PASS | ツール版、package、実行ファイルhash。CMake/Ninjaはdpkg未登録を正しく記録 |
| RT-P01-03 | SKIPPED | PASS | 指定stable取得、rustc/cargo版/host照合 |
| RT-P01-04 | SKIPPED | PASS | 指定nightly取得、LLVM toolsの版確認 |
| RT-P01-05 | SKIPPED | PASS | crates.io index疎通、llama.cpp v1.2.0 peeled commit 7b923e60af99239b876f33c192b736623ab573cf照合 |
| RT-P01 | FAIL | PASS | 5実行証拠、run/job成功、相関 |

後続のP02（依存graph/lock/checksum/feature/ライセンス/既知脆弱性）、P03（確認crate・locked/frozen再ビルド）、P04（計測較正）、P05（固定llama.cpp実ビルド）は未実施。crate/モデル実体・成果物は取得していない。ユーザー所有のAzureリソース操作、Studio AI/既存Azure workflow/mainの変更、製品コード作成なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > [テスト仕様](../../../docs/runtime/test-spec.md) > RT-P01 独立ビルド環境検証結果
