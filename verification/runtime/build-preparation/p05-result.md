[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 固定llama.cppビルド検証結果

# RT-P05 固定llama.cppビルド検証結果

状態: PASS（再検証）（2026-12-28 JST）。[検証手順](p05-procedure.md)・[固定設定](p05-build-config.json)・[専用Workflow](../../../.github/workflows/runtime-llama-build-preparation.yml)に従う。Azure VM・モデル・製品コードは対象外。

## 1. 初回 RT-P05-001

- [run 52276014970](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276014970)、job 161664370489、request commit `7a72d6d6d875e274d45b3d435eb0b61286bcbcd2`、attempt 1。
- P05-01・02 PASS、P05-03の前提検査でFAIL。エラー `RuntimeError: external route present`。proc routeの行数期待が一致しないため、configure/build実行前に停止。実際の通信可否はこのログだけでは判断できない。P05-04～07未実施。
- P01の固定image・CPU候補・9実行物hash一致。取得sourceはcommit 7b923e60af99239b876f33c192b736623ab573cf、tree a9bae5759585c4ddb18a0978dbae7bb74018ecb4、浅い履歴1、追跡tree 5233件、gitlinkなし、clean。ライセンス候補21、埋込宣言候補4のファイルhashを記録。
- 証跡artifact 18041837383（182110 byte、ZIP SHA-256 `b7d1174211ef40617927a32a1c3bb31a040ad3bfef2b5c63c8c32675e1afa9ab`）、取得した実ZIPと内部11hashを照合PASS。binaryなし。

## 2. 修正と再検証 RT-P05-002

- 修正commit `b0e71e0eaf2b85ddfdac6b43df413a5edcc5fe3c`。非特権UID、独立net namespace、loのみを維持し、ip -jのIPv4/IPv6全テーブルが空であることを確認する。procの生情報も保存。
- 固定版UI生成はconfigureでなくbuild時のcustom target（[上流CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ui/apps/chat/CMakeLists.txt)）で実行されるため、UI asset 0の判定位置をbuildログへ移動。固定ビルド設定、合格条件は変更しない。
- Python構文、actionlint、run shellのbash -n（5ブロック）PASS。
- [run 52276181071](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276181071)、job 161664939957、request commit `c1334b3c31c95e88847f63d92b77b6d675862a07`、attempt 1、completed/success。全7番号PASS、すべてのstep成功。

## 3. RT-P05-002 実測

| 番号 | 判定 | 証拠 |
| --- | --- | --- |
| RT-P05-01 | PASS | Ubuntu 24.04.5／image 20261129.29.1、9固定hash・glibc 2.39・GCC/G++13.3.0一致。 |
| RT-P05-02 | PASS | 固定commit/tree、git fsck、gitlink 0、追跡5233件、初回とsource tree・ref・ライセンス候補hash一致。 |
| RT-P05-03 | PASS | CMake cache固定設定一致、compile_commands 204単位（ggml CPU 16）、Ninjaの対象command plan照合。CPU追加フラグはSSE4.2/AVX/AVX2/FMA/F16C/BMI2。 |
| RT-P05-04 | PASS | uid 1001、loのみDOWN、IPv4/IPv6全経路空、外部通信遮断、Ninja 190/190、UI asset 0、ビルド後source clean。10:30:17～10:34:27 UTC、約250秒。 |
| RT-P05-05 | PASS | ELF64 x86-64、NEEDED 5、ldd未解決なし、RPATH/RUNPATHなし、上位ISA兆候0、GNU ISA note baseline。 |
| RT-P05-06 | PASS | version 1.2.0 build 1 commit 7b923e6、GNU 13.3.0／Linux x86_64、必要CLIフラグ、offload devices (none)。 |
| RT-P05-07 | PASS | 成果物size/SHA-256、証跡、run identity、config/source固定を独立取得照合。 |

### 成果物

- binary: `llama-server`、19,899,440 byte
- SHA-256: `3790a8bceaab70023fb5b8ba26cb2a8780135a176646d3d0825eba1992b63430`
- ELF build ID: `69ba4b8eff84a0124e77f8577af3c8f3297b57e8`
- config SHA-256: `ef1c1155c148523f513cb985cf991caaa0412d6e7068053cf51162986f9870ad`
- 動的依存: libstdc++.so.6、libm.so.6、libgcc_s.so.1、libc.so.6、ld-linux-x86-64.so.2。シンボル版要求の最高値 GLIBC_2.38、GLIBCXX_3.4.32、CXXABI_1.3.13、GCC_3.4。runnerのlibstdc++6/libgcc-s1 14.2.0-4ubuntu2~24.04.1、libc6 2.39-0ubuntu8.12。
- [binary manifest](p05-evidence/binary-manifest.json)／[version](p05-evidence/version.txt)／[devices](p05-evidence/devices.txt)／[ELF version needs](p05-evidence/elf-versions.txt)／[ldd](p05-evidence/ldd.txt)／[packages](p05-evidence/packages.txt)／[isolation](p05-evidence/isolation.txt)。

### 証跡保全

| Artifact | ID | ZIP byte | ZIP SHA-256 |
| --- | --- | ---: | --- |
| runtime-p05-evidence | 18043111041 | 228486 | 5b0861a91a4bc6b841d5f148b81356602def4560ec4741db2a904af27be991b6 |
| runtime-p05-llama-server | 18041539950 | 7854826 | 4a5da958455eec8d2c7615143df516d39c2ae6dc201b0d5170884cee4c536265 |

実ZIPを独立ダウンロードし、各ZIPの公式digestと実SHA-256、証跡内40ファイルの[SHA256SUMS](p05-evidence/SHA256SUMS)、binaryのmanifest内size/hashをすべて照合PASS。初回と再検証のsource tree/ref、ライセンス候補hash、固定configはバイト一致。小容量の主要証跡21ファイルをGitに保存。全compile plan・ログ等は[Actions run](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276181071)のartifact（保持期限2027-01-27 UTC）で取得可能。binaryはGitに入れない。取得後はmanifest hashを再確認、必要なら実行権限を復元する。

警告: build.logの「UI: no assets available」は意図した無効設定による。その他のconfigure/build警告は見つからなかった。固定checkout/upload-artifactのNode20→Node24強制実行の非推奨警告は既知。ISA検査は全命令互換性の証明ではなく、共有ライブラリの実機提供版・CPU実行・systemd/UNIX socketの動作・モデルの実ロードはRT-V01以後の別承認で確認する。ライセンス候補の照合は正式再配布条件監査ではない。

## 4. 次工程

RT-P01～P05準備試験PASS。次は承認済みRT-08の番号付きRuntimeテスト仕様を基に、模擬backend・内部契約のテストコードを先に作成し、実装前の収集/失敗確認を行う。製品コード、製品カバレッジ、モデル取得/実推論、Azure操作、main、Studio AIは対象外。テストコード作成は次工程承認後に進める。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 固定llama.cppビルド検証結果
