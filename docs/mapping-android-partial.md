# Android実機での記録結果（部分）

XA401純正BluetoothリモコンをAndroid端末にペアリングして記録した結果の要約です。デバイス識別子は含みません。

## 標準キーコードで取れたボタン

| ボタン | keyCodeName | scanCode |
|---|---|---|
| 音声検索／マイク | KEYCODE_SEARCH | 217 |
| 上 | KEYCODE_DPAD_UP | 103 |
| 左 | KEYCODE_DPAD_LEFT | 105 |
| 右 | KEYCODE_DPAD_RIGHT | 106 |
| 決定 | KEYCODE_DPAD_CENTER | 353 |
| 戻る | KEYCODE_BACK | 158 |
| 1〜9 | KEYCODE_1〜KEYCODE_9 | 2〜10 |
| 10 | KEYCODE_0 | 11 |
| 11 | KEYCODE_MINUS | 12 |
| 12 | KEYCODE_EQUALS | 13 |
| チャンネル∧ | KEYCODE_CHANNEL_UP | 402 |
| チャンネル∨ | KEYCODE_CHANNEL_DOWN | 403 |

「下」は記録上 KEYCODE_DPAD_UP になっており、押し間違いの可能性があります。再確認が必要です。

## KEYCODE_UNKNOWN（scanCode 240）に潰れたボタン

d、青、赤、緑、黄、お気に入り（★）、サブメニュー、番組表、録画一覧、スタート、VOD／オンデマンド、地デジ、BS、BS4K、CATV、3桁入力／0、画面表示、前選局 など。

Androidのキーイベントでは区別できないため、Windows Raw Input の HID Usage で取り直します。

## 届かなかったボタン

- 電源、ホーム（○）: Android側に取られてアプリに届かない
- TV電源、入力切換、消音: テレビ向け赤外線の可能性があり未確認
