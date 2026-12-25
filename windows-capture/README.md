# XA401リモコン記録（Windows版）

XA401のBluetoothリモコンをWindows PCにペアリングし、画面の指示どおり
全61ボタンを1つずつ押して、Raw Input（HIDレポート／Usage）単位で記録するツール。
Android版で `KEYCODE_UNKNOWN` に潰れたボタンを区別するためのもの。
記録結果はTVTestプラグイン作成に使う。

## 使い方

1. XA401リモコンをWindowsのBluetooth設定でペアリングする
   （XA401本体とペアリング済みの場合は、リモコンのペアリング操作で
   PC側にも見える状態にしてから接続する）
2. `xa401-remote-capture.exe` を実行する
   - 起動時に検出したHIDデバイスと登録したコレクションが下のログに出る
   - リモコンが見当たらない場合はペアリング後に起動し直す
     （デバイス構成が変われば自動で再登録もする）
3. 画面の指示どおりボタンを押す。操作はマウスで。
   **PCのキーボードを押すとそれも記録されてしまう**ので触らない
4. 届かないボタン（TV電源・入力切換・音量・消音はテレビ向け赤外線の可能性）は
   「スキップ」。押し間違えたら「1つ戻る」
5. 終わると exe と同じフォルダに保存される:
   - `xa401-remote-mapping.json`
   - `xa401-remote-mapping.csv`
   記録のたびに途中保存されるので、途中で閉じてもファイルは残る
6. `xa401-remote-mapping.json` を送り返す

## 自由記録モード

「自由記録モード」ボタンで、ウィザードを進めずに押したボタンの
生レポート（16進）とUsageをそのまま表示する。動作確認用。

## 記録内容

- HID: 生レポート16進、HidP_GetUsagesで取れたUsage（`UsagePage:Usage`）、
  デバイスパス（VID/PIDやBluetooth経由かはパスで分かる）
- キーボード型: VKey、MakeCode、Flags、デバイスパス
- 同一押下で複数レポートが来た場合は `extraReports` に付く
- 離した時の全ゼロレポートは記録を進めない

## ビルド

外部クレートなし（Win32/hid.dllへ直接FFI）。

```
cargo build --release --target x86_64-pc-windows-gnu
```

## 未確認

- 実Windows・実リモコンでの動作（ペアリング、どのボタンがどのUsageで届くか）
- 赤外線疑い5ボタンがBluetoothで届くかどうか
