#!/bin/bash
# 手動ビルド（Gradleなし）。redmi-mdm の tools を再利用。
set -euo pipefail
cd "$(dirname "$0")"
TOOLS=../redmi-mdm/tools
BT=$TOOLS/android-14
AJAR=$TOOLS/android-34/android.jar
KOTLINC=$TOOLS/kotlinc/bin/kotlinc
OUT=build
rm -rf "$OUT"; mkdir -p "$OUT/classes" "$OUT/res"

"$BT/aapt2" compile --dir app/src/main/res -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/unsigned.apk" -I "$AJAR" \
  --manifest app/src/main/AndroidManifest.xml \
  --min-sdk-version 26 --target-sdk-version 34 "$OUT/res.zip"

"$KOTLINC" -classpath "$AJAR" -d "$OUT/classes" \
  app/src/main/java/com/toromame/xa401mapper/Main.kt

"$BT/d8" --lib "$AJAR" --min-api 26 --output "$OUT" \
  $(find "$OUT/classes" -name '*.class') \
  "$TOOLS/kotlinc/lib/kotlin-stdlib.jar"

(cd "$OUT" && zip -q unsigned.apk classes.dex && ../"$BT/zipalign" -f 4 unsigned.apk aligned.apk)

if [ ! -f debug.keystore ]; then
  keytool -genkeypair -keystore debug.keystore -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=XA401Mapper" >/dev/null 2>&1
fi
mkdir -p ../your_files
"$BT/apksigner" sign --ks debug.keystore --ks-pass pass:android \
  --key-pass pass:android --out ../your_files/xa401-remote-mapper.apk "$OUT/aligned.apk"
echo "built: ../your_files/xa401-remote-mapper.apk"
