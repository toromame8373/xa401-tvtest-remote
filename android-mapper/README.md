# XA401 リモコン記録

XA401のBluetoothリモコンをAndroidにペアリングし、画面の指示どおりにボタンを押して
キーイベント（keyCode / scanCode / source / デバイス名など）を記録するアプリ。
TVTestプラグイン対応のためのマッピング取得用。

- ボタン一覧は実物リモコン写真どおり全61個。TV電源・入力切換・音量・消音は
  テレビ向け赤外線（IR）の可能性があり届かない場合がある旨を画面に表示。
- 開始画面: 入力デバイス一覧、ペアリング済みBluetooth機器一覧、
  Bluetooth設定を開く、近くをスキャンしてタップでペアリング（createBond）。
- 自由記録モード、重複検出、JSON/CSVコピー・共有、進捗の自動保存（SharedPreferences）。
- ネットワークなし。権限はBluetooth（接続/スキャン）のみ。

ビルド: `bash build-apk.sh`（`../redmi-mdm/tools` の aapt2/d8/zipalign/apksigner/kotlinc を使用、Gradleなし）
成果物: `../your_files/xa401-remote-mapper.apk`
