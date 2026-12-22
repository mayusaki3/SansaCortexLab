[SansaCortexLab](../../../../README.md) > [VM実行検証・要件](../README.md) > [テスト仕様](../test-spec.md) > 発行側手順検証表

# 発行側手順検証表

本書は手動判定手順のテスト入力であり、実行結果・解放記録・利用者承認ではない。
S18/O10はテスト仕様上の発行側責任なので、F項目とともに本表で検証する。実装の単体カバレッジには含めない。実際の要求・Azureリソースは更新しない。

| テストID | 模擬入力・手順 | 期待判定 |
| --- | --- | --- |
| AZ-05-04-S18 | runner中断、cancelled、API遮断、resultなし、run未完了を個別に想定 | 未確認、次要求禁止、復旧確認待ち |
| AZ-05-04-O10 | 結果なし、別ID/SHA/run/attempt、範囲超過、不正型、PASSとUNKNOWNの矛盾、未知項目を個別に想定 | 非合格、次要求禁止 |
| AZ-05-04-F01 | 前回runがrunning/queued、または他者手動操作中、同一要求リラン要求 | 発行しない |
| AZ-05-04-F02 | 終了済み初回run、相関確認済み、全PASS/CLEAR、Artifactとpost cleanup確認済み | RESULT記録の前提成立。次要求には利用者承認 |
| AZ-05-04-F03 | 既知の環境値不一致FAIL、COMPLETED/CONFIRMED/CLEAR、Artifact/後処理正常 | 原因を確認しRESULT記録可能 |
| AZ-05-04-F04 | 強制終了・cancelled・欠落・期限切れ・矛盾・post cleanup不明を個別に想定 | RESULT禁止、明示復旧へ |
| AZ-05-04-F05 | start/probe終結不明、単回deallocated、Activity Log欠落 | 復旧保留 |
| AZ-05-04-F06 | 初期running、他者利用中 | 自動停止・解除しない |
| AZ-05-04-F07 | すべての関連操作終結、必要時に別承認の手動解除、最終deallocated、利用者確認 | Worklogに根拠→RECOVERY記録。いずれか未確認なら記録不可 |
| AZ-05-04-F08 | releaseを別コミット、現在のHEADと前回結果確認、次番号、requestのみの変更、明示承認 | 発行可能。ただし今回の手順テストでは実際に発行しない |

I01～I08は承認済みの実機検証時に[test-spec.md](../test-spec.md)の実機試験表で判定する。手順テストの実施者・時刻・証拠・判定は別途Worklogに記録する。本書作成時は未実施。

---

[SansaCortexLab](../../../../README.md) > [VM実行検証・要件](../README.md) > [テスト仕様](../test-spec.md) > 発行側手順検証表
