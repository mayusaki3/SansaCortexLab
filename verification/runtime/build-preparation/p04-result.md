[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正結果

# RT-P04 カバレッジ計測較正結果

状態: PASS（2026-12-28 JST、初回FAIL・再検証PASS）

## 1. 初回 RT-P04-001

- [実施手順](p04-procedure.md)、request commit 966cc5ab35929c9354298e4754d20d466a1e5212、[run 52216548558](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52216548558)、job 161472382629、attempt 1、completed/failure。
- P04-01～05 PASS。片側: 行4/5、領域4/5、関数1/1、分岐1/2（gate exit 1）、両側: 行5/5、領域5/5、関数1/1、分岐2/2（gate exit 0）。分岐位置7:8～7:17、方向計数片側[1,0]、両側[1,1]、JSON schema 3.1.0。
- P04-07 FAIL: HTMLは `partial-html/html/index.html` に実際に正常生成されていたが、検査側の期待が `partial-html/index.html` だったため、No such fileエラー。P04-06の異常入力controlは未実行。初回の全体合格とはしない。
- Artifact 18019051052、20653 byte、ZIP SHA-256 6ebfb008161b8c88bc120bea2188ba0a55102bbbfa945be6f859bb5baf5027d9、ダウンロード実物および内側27ファイルのSHA-256照合PASS。初回の証跡・ログはActionsに保持。
- 公式cargo-llvm-cov release v0.9.1 immutable=true、asset ID 547403171、1719073 byte、公式/実archive SHA-256 b3f68e625481fed9b16444174f3fa5ebcdbde4a1878803a35eabe2dcefcdc41a、binary SHA-256 d8334c0e109a983ea8ecc25b6146cfebbd295a9a71b4f8027e20a68fa2f1dcd4。再検証は同一asset/hashを要求する。固定nightly・fixture・合格基準変更なし。
- 製品コード、Azure、モデル、llama.cpp、main、Studio AI変更なし。

## 2. 再検証 RT-P04-002

- 修正: [検査位置](https://github.com/mayusaki3/SansaCortexLab/commit/be8ccb44ba2fd8e49b8e587dfe0aacbcaf929998)、[同一asset固定](https://github.com/mayusaki3/SansaCortexLab/commit/91c3a5194f9bed67395e0fbf69888ca3f10a5fd8)。actionlint 1.7.7、6 shellステップbash -n、Python py_compile PASS。
- Request commit c9a6f66465054196bc1245e7f81746f8a396bfb5、[run 52216740138](https://github.com/mayusaki3/SansaCortexLab/actions/runs/52216740138)、job 161472994200、attempt 1、completed/success。P01と同じrunner image 20261129.29.1、Ubuntu24.04/x64、全9実行物hash OK。stable1.101.0 commit 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25、nightly-2026-12-07 commit d25cb07212941b71917f49611ea55e2472ac2f40、LLVM23.1.7-rust-1.102.0-nightly。
- cargo-llvm-cov 0.9.1 release ID 383645519、asset ID 547403171、immutable true、公式配布情報・サイズ・archive SHA-256・binary SHA-256を初回と完全一致で照合。LLVM tools実行物hashとidentityは [toolchain.txt](p04-evidence/toolchain.txt)。公式digest照合であり独立署名/attestation検証は未実施。

| テスト | 初回 | 再検証 |
| --- | --- | --- |
| RT-P04-01 固定環境 | PASS | PASS |
| RT-P04-02 固定計測ツール | PASS | PASS |
| RT-P04-03 stable選択 | PASS | PASS |
| RT-P04-04 片側の不合格検出 | PASS | PASS |
| RT-P04-05 両側の合格検出 | PASS | PASS |
| RT-P04-06 不正測定control | NOT_RUN | PASS |
| RT-P04-07 証跡・結果照合 | FAIL | PASS |
| RT-P04 全体 | FAIL | PASS |

## 3. 実測（対象 src/lib.rs 一ファイル）

| 指標 | 片側 covered/count | 片側 未実行 | 両側 covered/count | 両側 未実行 |
| --- | ---: | ---: | ---: | ---: |
| lines | 4/5 (80%) | 1 | 5/5 (100%) | 0 |
| regions | 4/5 (80%) | 1 | 5/5 (100%) | 0 |
| functions | 1/1 (100%) | 0 | 1/1 (100%) | 0 |
| branches | 1/2 (50%) | 1 | 2/2 (100%) | 0 |

JSON schema 3.1.0、同一単一条件分岐位置7:8～7:17、方向実行数 [1,0]／[1,1]、合否gate exit 1／0。stable/nightly別々に片側 CASE-01だけ（1 passed、1 filtered）・両側 CASE-01/02（2 passed、0 filtered）、いずれも0 failed、0 ignored。両計測の全母数・branch位置・テスト選択、fixture inputs SHA-256不変。4種のcontrol（zero-denominator、missing-branches、missing-file、total-mismatch）は全てexit 2。合格基準は正の整数母数と未実行0。coverageの未達と計測異常を区別できた。

## 4. 恒久証跡

- [検証fixture](coverage-probe/src/lib.rs)、[番号付きテスト](coverage-probe/src/calibration_tests.rs)、[gate](verify-p04.py)、[集計](p04-evidence/calibration-summary.json)、[対象一覧/原JSON（片側）](p04-evidence/partial.json)、[原JSON（両側）](p04-evidence/full.json)、[テキスト（片側）](p04-evidence/partial-report.txt)、[テキスト（両側）](p04-evidence/full-report.txt)、[HTML（片側）](p04-evidence/partial-html/html/index.html)、[HTML（両側）](p04-evidence/full-html/html/index.html)、[全ハッシュ](p04-evidence/SHA256SUMS)。
- Artifact 18018556564、24516 byte、ZIP SHA-256 2ca799d7d287308fd312a40d88ca12e605a742277c201d3702c2622b7ea8e704、ダウンロード実物と公式digest、内側32ファイルhash厳格照合PASS。全33ファイル（SHA256SUMS込、HTML資材含む）をGit保存。初回の[ハッシュ](p04-evidence/first-attempt/SHA256SUMS)・[ID](p04-evidence/first-attempt/run-identity.txt)も保存。
- 初回/再検証のcoverage-tool.json、toolchain.txt、fixture-inputs.sha256、partial/fullの原JSON・gate JSON・テキスト報告が同じbytes。ツールbinary本体やZIPはGitに登録しない。
- 測定の `--branch` にunstable warningあり。既存固定actionsのNode20→Node24強制とNode API非推奨警告も継続。今回の検証への実害なし。将来の版変更時に再較正。

## 5. 次工程

RT-P05の固定llama.cppビルド検証への移行承認待ち。今回の較正gateはこの一分岐fixture専用であって将来の製品全ファイル用汎用gateではない。Rustのすべての判断分岐や未計測範囲を識別できるとの保証はしない。製品側の単体テスト・結合テスト・Coverage測定、実機適合は別途。Azure、main、Studio AIに変更なし。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../../README.md) > [ビルド・依存関係準備](../../../docs/runtime/build-preparation.md) > RT-P04 カバレッジ計測較正結果
