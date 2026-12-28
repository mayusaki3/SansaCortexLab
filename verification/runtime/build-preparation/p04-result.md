[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正結果

# RT-P04 カバレッジ計測較正結果

状態: 初回FAIL、検査修正・再検証予定（2026-12-28 JST）

## 1. 初回 RT-P04-001

- [実施手順](p04-procedure.md)、request commit 966cc5ab35929c9354298e4754d20d466a1e5212、[run 52216548558](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52216548558)、job 161472382629、attempt 1、completed/failure。
- P04-01～05 PASS。片側: 行4/5、領域4/5、関数1/1、分岐1/2（gate exit 1）、両側: 行5/5、領域5/5、関数1/1、分岐2/2（gate exit 0）。分岐位置7:8～7:17、方向計数片側[1,0]、両側[1,1]、JSON schema 3.1.0。
- P04-07 FAIL: HTMLは `partial-html/html/index.html` に実際に正常生成されていたが、検査側の期待が `partial-html/index.html` だったため、No such fileエラー。P04-06の異常入力controlは未実行。初回の全体合格とはしない。
- Artifact 18019051052、20653 byte、ZIP SHA-256 6ebfb008161b8c88bc120bea2188ba0a55102bbbfa945be6f859bb5baf5027d9、ダウンロード実物および内側27ファイルのSHA-256照合PASS。初回の証跡・ログはActionsに保持。
- 公式cargo-llvm-cov release v0.9.1 immutable=true、asset ID 547403171、1719073 byte、公式/実archive SHA-256 b3f68e625481fed9b16444174f3fa5ebcdbde4a1878803a35eabe2dcefcdc41a、binary SHA-256 d8334c0e109a983ea8ecc25b6146cfebbd295a9a71b4f8027e20a68fa2f1dcd4。再検証は同一asset/hashを要求する。固定nightly・fixture・合格基準変更なし。
- 製品コード、Azure、モデル、llama.cpp、main、Studio AI変更なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正結果
