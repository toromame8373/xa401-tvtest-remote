# xa401-tvtest-remote

J:COM LINK XA401 の純正 Bluetooth リモコンを、Windows の TVTest で使えるようにするプロジェクトです。

## 現在の状態

- ボタン記録ツール2種（Android版 / Windows版）は作成済み
- Windows側の実機マッピング取得待ち
- TVTestプラグイン本体はマッピング確定後に作成予定

## 記録ツール

### android-mapper/

Android端末にリモコンをペアリングし、画面の指示どおり全61ボタンを順に押してキーイベントを記録するアプリです。結果はJSON/CSVでコピー・共有できます。

実機確認で分かったこと（詳細は [docs/mapping-android-partial.md](docs/mapping-android-partial.md)）:

- 数字・十字・決定・戻る・チャンネル上下などは標準キーコードで取れる
- d・色ボタン・番組表など多くは `KEYCODE_UNKNOWN`（scanCode 240）に潰れて区別できない
- 電源・ホームはAndroid側に取られてアプリに届かない

### windows-capture/

Windowsで Raw Input の HID レポートを直接読む記録ツールです。Androidで潰れたボタンも HID Usage で区別できる想定です。同じく全61ボタンを順に指示し、結果を exe と同じフォルダに `xa401-remote-mapping.json` / `.csv` として保存します。

使い方:

1. リモコンをWindowsにBluetoothペアリングする
2. `xa401-remote-capture.exe` を実行する
3. 画面の指示どおりボタンを1つずつ押す（PCキーボードは触らない）
4. 完了したら生成されたJSONを確認する

TV電源・入力切換・音量±・消音はテレビ向け赤外線の可能性があるため、届かない場合はスキップしてください。

## TVTestプラグイン（予定）

マッピング確定後、TVTestプラグイン（.tvtp）として実装します。

- Raw Input でリモコンの HID レポートを受け取り、ボタンごとにTVTestコマンドを実行
- TVTestの設定画面で、各ボタンへのコマンド割り当てを変更・保存できる
- 設定画面に電池残量通知のオン/オフと閾値（何％以下で通知するか）を用意し、閾値を下回ったら通知する

## ライセンス

MIT
