[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > 内部インターフェース・状態制御

# 最小AI実行環境・内部インターフェース・状態制御

状態: RT-05 承認済み（2026-12-26 JST、利用者の進行指示により承認）。2026-12-30 JST、RT-REV-R03のB案を承認し§5の生成成果物登録境界を明確化。

## 1. 範囲

RT-03/RT-04の承認済み範囲について、Runtime内部の論理型、操作、状態、制限、結果の契約を定義する。Rustのプロセス内APIを初期の実現方式とし、バックエンドは交換可能とする。以下の名称は設計上の識別子であり、Rustの具体的な型構文や公開APIの安定性を規定しない。通信のネットワーク化、永続記憶、動的な計画・役割選択は今回実装しない。

## 2. 設定と識別

| 項目 | 型・条件 |
| --- | --- |
| expert_id / model_id / backend_id | ASCIIの英数字・ハイフン・アンダースコア、1～64文字、大小文字を区別。種類ごとに重複不可。 |
| Expert | expert_id、専門分野、役割集合（GENERATE、EVALUATEのいずれかまたは両方）、主model_id、専門家用指示文。役割集合は空不可。 |
| Model | model_id、backend_id、変更を識別する不変のモデル版／指紋、能力（初期はテキスト推論、コンテキスト分離）、利用許可、モデル固有の設定参照。実物との照合方法は選定後に具体化する。 |
| Route | 送信元expert_id・宛先expert_id・要求種別。許可の完全一致で判断し、未登録は拒否。応答は照合済み要求に対する返送であり、新規Routeではない。 |
| Scenario | S1=生成のみ、S2/S3=生成→評価。役割担当、固定Route、使用モデル、検証用の制作条件。S2/S3は同じ処理定義・役割・Route、モデル割当のみ異なる。 |
| execution_id | 信頼済み検証ドライバが付与する実行単位の識別子。異なる実行の記録を区別する。形式・生成方法は外部の検証経路契約で定める。 |
| activity_id | Runtimeが実行単位の中で発行する正のu64、再利用しない。 |
| request_id / artifact_id / operation_id | 活動内で種類別の正のu64連番。実行ID・活動IDと組で識別する。再利用しない。上限や加算失敗時は処理を拒否し、巻き戻さない。 |

起動時に設定を検証し、活動開始時に使用する設定を固定する。活動中の設定変更を禁止する。S1はA、S2/S3はA・Bを使用し、AとBは別expert_id。S2のモデルIDは同一、S3はモデルIDだけでなく識別するモデル実体も異なることを検証する。モデル名の別名登録だけでS3合格としない。

初期は信頼された固定設定と検証データを使用する。LLMの応答から識別子、役割、権限、コマンド、モデルパスなどを変更しない。

## 3. データ契約

各型を内部のデータ受渡しに用いる。ID参照は同一実行・同一活動内で照合する。

| 型 | 必須項目と制約 |
| --- | --- |
| ActivityInput | scenario、制作条件（文字列）。固定設定で対象を解決。 |
| Request | activity_id、request_id、parent_request_id（rootのみなし）、sender（RootCallerまたは正規expert_id）、recipient、kind、対象artifact_id（EVALUATEのみ必須）、有効期限。senderと親要求はRuntimeが構築する。 |
| Artifact | activity_id、artifact_id、creator_request_id、creator_expert_id、kind、text、target_artifact_id（評価のみ必須）。登録後は不変。入力由来の文字列をコードとして解釈しない。 |
| Response | activity_id、request_id、sender（要求のrecipient）、recipient（要求のsender）、outcome、artifact_id（当該要求の生成物／評価結果が取得できた場合）、error（失敗時）。部分結果はoutcomeと区別する。 |
| InferenceInput | operation_id、request_id、expert_id、割当Model参照、task_kind、明示的な指示・本文、許可された出力トークン上限。Runtimeで生成し、モデルごとの書式変換はアダプタで行う。 |
| InferenceResult | operation_id、結果またはエラー、確認できたモデル識別、終了理由（正常終了／出力上限到達／異常／不明）、計測値。空または契約上限超過の出力、途中打切り、実使用モデルの不一致は正常成果物にしない。 |
| Context | activity_id、expert_id、固定の専門家用指示、共有を許された制作条件、当人の作業情報、受領を許可された成果物。別専門家の作業情報を列挙しない。 |

評価テキストは自由記述でよく、評価尺度やJSONによる知的判断の強制はしない。生成物と評価結果はArtifact.kindとtarget_artifact_idで区別し、評価本文中のID表記は信頼しない。評価の否定的な内容とシステムエラーは別であり、連携処理の成功は評価対象の採用・品質保証を意味しない。

## 4. 内部操作の契約

| 主体・操作 | 入力 | 出力・制約 |
| --- | --- | --- |
| Runtime.run_activity | 検証済み設定、ActivityInput、キャンセル通知 | ActivityResult。1活動ずつ、実行枠が利用不可なら開始前に拒否。 |
| Router.dispatch | 現在の実行主体、要求種別、宛先、承認済みArtifact参照 | 新しいRequestまたは拒否理由。IDと親はRouter/Runtimeが生成する。 |
| Router.respond | 現在の実行主体、対象Request、結果 | 正しい元の要求に一度だけ結び付ける。未知・終了済み・重複・別活動・逆方向不一致は拒否。 |
| Context.build_input | Request、対象専門家の設定・Context、許可されたArtifact | InferenceInput。Bへは必要な制作条件、評価対象、B自身の指示だけを渡す。Aの私的文脈は渡さない。 |
| Backend.inspect | Model参照 | 実物の識別・能力・入力制約・実行可否。未確認／未対応は明示。 |
| Backend.begin | operation_id、操作（LOAD、INFER、UNLOAD）、操作固有の入力 | 開始結果。実行が始まった可能性を否定できない失敗は終了未確認として扱う。 |
| Backend.poll | operation_id | 実行中、または相関した終結情報。操作の終結とモデル・推論資源の状態を区別する。 |
| Backend.request_stop | operation_id | 停止を要求するだけ。成功応答だけで停止確認としない。 |
| Backend.confirm_quiescent | 対象バックエンド・活動所有資源 | 未終了操作がなく、活動用推論セッションとモデル資源が解放済みかの確認。確認不能はUNKNOWN。 |

上記は論理APIであり、同期実装／非同期実装、具体的なプロセス制御方式はバックエンド選定後に決める。ただしinspect・begin・poll・stop・確認処理を含め、Runtimeの監督制御は有限待機で応答できなければならない。推論の停止待ちにより監督側の期限判定が止まる実装は採用しない。未対応の終了確認を成功とみなさない。

推論ごとに独立したセッションを作成するか、状態初期化が確認できる方式を用いる。入力を明示的に構成し、過去の会話やキャッシュの暗黙的な引継ぎを禁止する。同一モデル常駐の再利用は許可するが、他のモデルが必要なら先行モデルの解放を確認してからロードする。

## 5. 要求の配送と状態

初期はRuntimeの固定ルールによりrootの生成タスクR1へ続いて評価タスクR2を配送する。Aが独自に相談先を選ぶことを実証したとはみなさない。

| 順序 | Request／状態 | 処理 |
| --- | --- | --- |
| 1 | R1: RootCaller→A / GENERATE | AのINFER結果を正常に受理した時点で生成Artifact Gを登録（UNLOAD確認とは独立）。 |
| 2 | R1: WAITING_CHILD（S2/S3） | AのUNLOADが正常完了し、資源解放と推論枠返却を確認してから、R2: A→B / EVALUATE、parent=R1、target=Gを発行。 |
| 3 | R2: EXECUTING | Bの推論を行い、評価Artifact E（target=G）を登録。 |
| 4 | R2: 終了 | R2の応答をAへ返し、R1の待機を解除。Aの追加推論はしない。 |
| 5 | R1: 終了 | 生成Gおよび評価EをActivityResultに集約。活動で使用した資源の終了・解放を確認。 |

S1は手順1の処理と正常なUNLOAD・資源解放の確認後にR1を成功として終了し、Gだけを回収する。Aが失敗すればBは実行しない。Bの拒否・失敗・停止時はR1も活動として成功にしない。ただし既に登録されたGは部分結果として保持する。正常に完了したR2の応答はR1の親子系列を閉じる処理であり、B→Aの新規呼出しには数えない。

### 5.1 生成成果物の登録境界（RT-REV-R03 B案、承認済み）

- AのINFER結果が正常終結し、期限・取消・要求／主体／活動／operation・実使用モデルの相関・内容制約を検証して正常受理した時点で、Runtimeが正規のGを一度だけ登録する。UNLOAD完了まで登録を保留しない。未受理の出力、異常出力、遅着結果からGを登録しない。
- G登録後にAのUNLOADが失敗した場合、Gを削除・改変せず、同一のartifact_id・生成主体・要求・本文をActivityResultの部分成果物として保持する。S2/S3の評価BはSKIPPED／NOT_EXECUTEDとし、R2を新規配送しない。S1にBは存在しない。後処理で解放が確認できても失敗した活動を正常継続させない。
- UNLOAD失敗後の終結・資源解放確認は§6に従う。通常のUNLOAD異常で解放確認済みならFAILED／CONFIRMED、未確認ならUNKNOWN／UNKNOWNかつ推論枠QUARANTINEDとする。期限・取消が原因の場合も§6の優先規則に従い、元の原因を保持する。Gの存在は活動成功または資源解放の証拠ではない。
- 本決定はAの生成成果物Gを対象とする。B側失敗時の既存のG部分保持、評価結果Eおよび正常経路の契約は変更しない。

配送の検証順序:
1. 活動が受理済みで実行中、期限内、キャンセルなしであること。
2. 実行主体と親要求、宛先・役割、Route、成果物の所有・共有許可、モデル割当・能力を照合する。rootは事前定義されたシナリオで許可する。
3. 親要求系列にrecipientが既に存在する場合は循環拒否。親が偽造・欠落・別活動の要求である場合も拒否する。
4. 呼出し総数・呼出し深さを検査し、受理時に消費する。rootを1件・深さ1と数える。拒否する要求は配送しない。拒否後のシナリオ自動再試行は行わない。

## 6. 状態と終了の確定

| 管理対象 | 状態 |
| --- | --- |
| 活動 | ACCEPTED → RUNNING → FINALIZING → REPORTED。入口拒否はREJECTEDとして応答し、活動は起動しない。 |
| Request | ACCEPTED → EXECUTING → WAITING_CHILD（必要時）→ TERMINAL。WAITING_CHILDは推論枠を保持しない。拒否はREJECTED、予定された未実行処理はSKIPPEDとして記録する。 |
| 推論枠 | READY → BUSY → READY、またはBUSY → QUARANTINED。READYは進行中操作なしを確認済みの状態であり、活動中は確認済みのモデル常駐を許容する。QUARANTINEDからの自動復帰なし。 |
| 終了理由 | SUCCESS / FAILED / REJECTED / TIMED_OUT / CANCELLED / NOT_EXECUTED / UNKNOWN（終了未確認）。 |
| 活動解放状態 | CONFIRMED（活動の実行・資源解放を確認）／UNKNOWN（確認不能）／NOT_STARTED（入口で拒否、当該要求による操作なし）。 |

REPORTED/TERMINALは結果の報告が確定したことを示す。実装の裏で未終了処理がないという意味ではない。実行中に期限またはキャンセルを検知した時点から新規処理を禁止し、未了の操作に停止要求を行う。通常終了に戻すこと、自動再試行することは禁止。停止と解放のための別の有限時間を活動ごとに一度だけ割り当てる。正常経路の最終解放確認もこの有限時間内で行い、活動期限までに成功が確定しない場合は期限超過とする。ただし解放確認自体は猶予内で継続する。後着した推論テキストは成果物として採用しない。終結確認の限界を超えたらUNKNOWNにして枠を隔離し、活動結果を返す。次の活動は確認済み復旧まで開始しない。Runtime再起動だけを復旧証拠としない。

ActivityResultの全体outcomeは以下で決定する:
- 入口拒否はREJECTED / NOT_STARTED。他の実行中の活動が停止したと主張しない。
- 開始した活動の解放がUNKNOWNなら、全体outcomeはUNKNOWN。既知の元の失敗・期限超過・キャンセル理由は別項目に保持する。
- 解放CONFIRMEDの場合、期限超過・キャンセル・失敗・成功の原因を保持する。予定の全要求がSUCCESSで必要なArtifact・相関が揃い、最終解放もCONFIRMEDの場合だけSUCCESS。
- 時刻はRuntimeの単調時計を使用し、期限と同じ時刻は期限到達として扱う。実行結果の受理直前および全体結果の確定直前に期限・キャンセルを確認する。両方が同じ検査で成立する場合はTIMED_OUTとする。終了確認後の通知で確定済み結果は変更しない。

異常終了後の復旧方法は選定するOSプロセス・推論エンジンに依存する。既存Azure VMの割当解除証拠とは別に設計する。

## 7. 上限・資源

以下は最小構成の提案値。性能目標ではない。モデル選定時に制約と実測を確認し、必要なら設計変更の承認を得る。

| 制限 | 初期案 |
| --- | --- |
| 同時活動／同時推論／常駐モデル | 各1、試行中のモデルも枠に算入 |
| 活動内の受理要求数・深さ | S1は1・1、S2/S3は2・2。Runtimeの設定による有限上限とし、初期フィクスチャで設定。 |
| 制作条件・専門家指示 | 各4 KiB以下（UTF-8バイト数、空白のみ不可） |
| 生成物／評価結果 | 各8 KiB以下（空白のみ不可、不正UTF-8不可） |
| InferenceInputの構成テキスト | 合計32 KiB以下。上限超過は拒否し、暗黙に切り捨てない。 |
| コンテキスト・出力トークン数 | モデルごとに有限の正整数を設定。実際のテンプレート適用後入力＋出力予算が利用可能コンテキスト内であることをアダプタで確認。超過・確認不能は拒否。 |
| 活動期限／通常操作の期限 | 正のミリ秒整数。暫定設定可能範囲は各1～3,600,000ms、操作期限は活動残時間以下。実際の設定値はモデル選定・実機計画で合意する。 |
| 停止・解放確認の猶予 | 全処理合計の正のミリ秒整数、暫定設定可能範囲1～300,000ms。個別操作の再試行により追加延長しない。 |

メモリ上限、モデルの必要ストレージ、モデル固有パラメータ、実際の期限値は選定後に確定する。資源不足や検査失敗は明示的に返し、モデルの同時ロードや暗黙スワップを前提としない。境界値は固定のテスト用設定で検証し、CPUの推論速度を用いて単体テストのタイミングを判定しない。

## 8. 結果とエラー

ActivityResult: execution_id、activity_id（入口拒否はなし）、scenario、outcome、release_state、cause（原因の固定分類）、RequestとResponseの記録、Artifact一覧、各推論の記録（operation_id・request_id・expert_id・model_id・実使用モデル版／指紋・backend_id・結果・終了理由）、計測値。部分結果でも未実行の予定タスクを区別する。Runtimeの結果形式は論理契約であり、外部JSON/Artifactのシリアライズ形式・転送上限をまだ規定しない。

固定エラー分類案: INVALID_INPUT / INVALID_CONFIG / BUSY / NOT_FOUND / ROLE_DENIED / ROUTE_DENIED / INVALID_REFERENCE / RESPONSE_MISMATCH / CYCLE_DENIED / LIMIT_EXCEEDED / MODEL_UNAVAILABLE / CAPABILITY_UNSUPPORTED / MODEL_MISMATCH / RESOURCE_UNAVAILABLE / BACKEND_FAILURE / INVALID_OUTPUT / DEADLINE / CANCELLED / TERMINATION_UNKNOWN。初期はエラーコードと対象の識別子を記録し、OS・エンジンの生エラーや秘密を公開結果に含めない。

時間はms、メモリ・ストレージはbyteを明示する。取得不能は値なしとし、0と混同しない。測定対象（Runtime／バックエンドプロセス／ホスト）を記録する。公開検証は非機密の固定入力・許可した成果物・構造化記録だけを回収し、専門家の私的文脈、秘密、内部推論過程は出力しない。

## 9. 次の確認

| 対応要件 | 本書の箇所 |
| --- | --- |
| RT-R01・02・08 | §2、§4、§6、§7 |
| RT-R03・04・09 | §2、§3、§4 |
| RT-R05・06・07 | §3、§4、§5、§6、§7 |
| RT-R10・11 | §3、§5、§8 |
| RT-R12 | §8、基本設計§6、後続の外部検証経路設計 |

本案承認後に推論エンジン・モデル選定、実行可能性／ライセンス・終了確認方式の調査を行う。既存CPU VM（実測7.75 GiB RAM）での資源制約を確認し、未確定の設定値を具体化する。状態・型・エラー等をテスト可能な形に確定してから、番号付きテスト仕様、テストコード、実装の順で進める。単体ステートメント・分岐カバレッジ100%を計測する。既存AZ-05経路や要求・解放契約の変更、Azure実機操作、Studio AIとの統合は行わない。

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > [SansaCortexLab](../../README.md) > [最小AI実行環境・要件定義](requirements.md) > [最小AI実行環境・基本設計](basic-design.md) > 内部インターフェース・状態制御
