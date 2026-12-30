#!/bin/bash
# Builds the installable app: Rust library, the small Java shell, pictures, signature. Needs: rustup target aarch64-linux-android, lld, javac, aapt, dalvik-exchange, zipalign, apksigner.
set -e; cd "$(dirname "$0")/.."; export JAVA_TOOL_OPTIONS=; J=/usr/lib/android-sdk/platforms/android-23/android.jar; O=target/apk; KEY=${KEY:?where is the signing key}; : "${KEY_PASS:?its password}"; rm -rf target/apk; mkdir -p $O/classes $O/lib/arm64-v8a $O/assets
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/android/link.sh cargo build --release --lib --target aarch64-linux-android
llvm-strip -o $O/lib/arm64-v8a/librocks_chat.so target/aarch64-linux-android/release/librocks_chat.so; cp assets/Inter-Regular.otf $O/assets/
javac -nowarn -source 8 -target 8 -bootclasspath $J -d $O/classes android/java/com/dotmoon/rockschat/*.java
dalvik-exchange --dex --min-sdk-version=26 --output=$O/classes.dex $O/classes
aapt package -f -M android/AndroidManifest.xml -S android/res -A $O/assets -I $J -0 arsc -F $O/raw.apk
(cd $O && zip -q raw.apk classes.dex && zip -q -9 raw.apk lib/arm64-v8a/librocks_chat.so)
zipalign -f -p 4 $O/raw.apk $O/flat.apk; apksigner sign --ks "$KEY" --ks-pass env:KEY_PASS --key-pass env:KEY_PASS --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled true --out $O/RocksChat.apk $O/flat.apk; ls -la $O/RocksChat.apk
