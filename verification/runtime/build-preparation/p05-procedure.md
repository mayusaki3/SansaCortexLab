[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 llama.cpp 固定ビルド検証

# RT-P05 llama.cpp 固定ビルド検証

2026-12-28 JST 利用者「OK」により実施承認。RT-06～08に従い、独立runnerのみで llama-server をビルドする。Azure VM起動・配置・モデル取得/推論・製品コードは対象外。

## 1. 固定入力と合格基準

| 番号 | 検証 | 合格条件 |
| --- | --- | --- |
| RT-P05-01 | P01環境 | Ubuntu24.04/x64、image、CPU候補、固定9ファイルSHA-256、libc、コンパイラ等一致。 |
| RT-P05-02 | 上流ソース | ggml-org/llama.cpp v1.2.0、peeled commit 7b923e60af99239b876f33c192b736623ab573cf、tree a9bae5759585c4ddb18a0978dbae7bb74018ecb4、gitlinks 0、追跡ソース不変。ライセンス候補と入力hashを取得。 |
| RT-P05-03 | CMake設定とcompile plan | GCC/G++13、Ninja、Release、静的内部ライブラリ、CPUのみ。固定設定のcache照合、全compile_commandsとllama-serverのNinjaコマンド列を検査。 |
| RT-P05-04 | ビルド | 取得済みソースから llama-server ターゲットのみ、通信不能の独立ネットワーク名前空間・非特権UID、外部取得なし。終了成功、UI資産0、追跡ソース不変。 |
| RT-P05-05 | ELF・依存・ISA | x86_64 ELF、動的依存をallowlistと照合、ldd未解決なし、実体hash・package版・シンボル要求、readelf ISA note、objdumpの明示的な上位ISA兆候を調査。 |
| RT-P05-06 | 起動前スモーク | --versionで固定commit、--helpでRT-07引数、--list-devicesでCPU以外なし。モデル・公開サーバは起動しない。 |
| RT-P05-07 | 成果物・証拠 | ソース/設定/compile plan/依存/実体サイズ・SHA-256・ログとrun ID照合。上流ライセンス候補を記録。 |

## 2. 固定構成

正本設定 [p05-build-config.json](p05-build-config.json)。C/C++全体は -march=x86-64 -mtune=generic、ggml CPUの追加許可は -msse4.2 -mavx -mavx2 -mfma -mf16c -mbmi2 のみ。GGML_NATIVE、CPU_ALL_VARIANTS、AVX512系、AVX-VNNI、AMX系を明示OFF。非CPUバックエンドOFF。CPU_REPACKは上流既定ONを保持し、任意のllamafileカーネルとOpenMPをOFF（初期は依存を抑制、速度比較未実施）。GGML内部ライブラリは静的、OS共有libは許容。外部SSL/LLGuidance、UI生成・prebuilt UI取得・connect、subprocess・MTMD_VIDEOもOFF。必要なmtmd等上流ターゲット依存は残る。RTX/GPU、UI、モデルルータや外部ツールを対象としない。UIに関する asset無し警告はOFF時の正常な結果として記録し、それ以外の警告を確認する。初期テキスト推論性能を保証しない。

取得以後のconfigure/build/smokeは一時runner内のネットワーク名前空間で実施（sudoは名前空間作成のみ、処理はrunner UID）。通信不能を確認し、使用コンパイラの実パス、cache、全生成コンパイル命令から想定外のCPU指定を拒否。Ninjaの実対象コマンドを保存する。ビルド調査の逆アセンブルは上位ISAの明示的兆候検査に限り、全命令の厳密分類や実CPU互換の証明ではない。ELFのISA noteも補助証拠である。RT-V01のVM CPU・共有ライブラリ実機照合が必要。

ソースはtagの浅い取得と固定tree照合。上流のbuild numberは浅い履歴由来であるため、識別には完全commitとtree/実行ファイルSHA-256を用いる。上流内のvendoredファイルはtreeで固定しライセンスファイル・埋込宣言候補を記録。正式再配布の義務・脆弱性の全項目監査は本試験とは別。成果物の有効保存期限はActions artifactの保持期間。Gitには検証記録/設定/hashを保存しbinary/ソース全体は格納しない。再取得・再ビルドでは固定条件を照合し、同一入力でもbit単位同一を保証しない。

## 3. 情報源

- [固定ソース](https://github.com/ggml-org/llama.cpp/tree/7b923e60af99239b876f33c192b736623ab573cf)、[CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/CMakeLists.txt)、[ggml CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ggml/CMakeLists.txt)、[CPU CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ggml/src/ggml-cpu/CMakeLists.txt)、[UI CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ui/apps/chat/CMakeLists.txt)。
- [CMake compile_commands](https://cmake.org/cmake/help/latest/variable/CMAKE_EXPORT_COMPILE_COMMANDS.html)、[GCC x86 options](https://gcc.gnu.org/onlinedocs/gcc/x86-Options.html)、[unshare](https://man7.org/linux/man-pages/man1/unshare.1.html)。
- [RT-07](../../../docs/runtime/backend-design.md)、[RT-08](../../../docs/runtime/build-preparation.md)、[P01](p01-result.md)。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 llama.cpp 固定ビルド検証
