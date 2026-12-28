[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 固定llama.cppビルド検証結果

# RT-P05 固定llama.cppビルド検証結果

状態: 再検証中（2026-12-28 JST）。[検証手順](p05-procedure.md)・[固定設定](p05-build-config.json)・[専用Workflow](../../../.github/workflows/runtime-llama-build-preparation.yml)に従う。Azure VM・モデル・製品コードは対象外。

## 1. 初回 RT-P05-001

- [run 52276014970](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276014970)、job 161664370489、request commit `7a72d6d6d875e274d45b3d435eb0b61286bcbcd2`、attempt 1。
- P05-01・02 PASS、P05-03の前提検査でFAIL。エラー `RuntimeError: external route present`。proc routeの行数期待が一致しないため、configure/build実行前に停止。実際の通信可否はこのログだけでは判断できない。P05-04～07未実施。
- P01の固定image・CPU候補・9実行物hash一致。取得sourceはcommit 7b923e60af99239b876f33c192b736623ab573cf、tree a9bae5759585c4ddb18a0978dbae7bb74018ecb4、浅い履歴1、追跡tree 5233件、gitlinkなし、clean。ライセンス候補21、埋込宣言候補4のファイルhashを記録。
- 証跡artifact 18041837383（182110 byte、ZIP SHA-256 `b7d1174211ef40617927a32a1c3bb31a040ad3bfef2b5c63c8c32675e1afa9ab`）、取得した実ZIPと内部11hashを照合PASS。binaryなし。

## 2. 修正と再検証 RT-P05-002

- 修正commit `b0e71e0eaf2b85ddfdac6b43df413a5edcc5fe3c`。非特権UID、独立net namespace、loのみを維持し、ip -jのIPv4/IPv6全テーブルが空であることを確認する。procの生情報も保存。
- 固定版UI生成はconfigureでなくbuild時のcustom target（[上流CMake](https://github.com/ggml-org/llama.cpp/blob/7b923e60af99239b876f33c192b736623ab573cf/ui/apps/chat/CMakeLists.txt)）で実行されるため、UI asset 0の判定位置をbuildログへ移動。固定ビルド設定、合格条件は変更しない。
- Python構文、actionlint、run shellのbash -n（5ブロック）PASS。
- [run 52276181071](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52276181071)、job 161664939957、request commit `c1334b3c31c95e88847f63d92b77b6d675862a07`、attempt 1、実行中。最終結果は未確定。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P05 固定llama.cppビルド検証結果
