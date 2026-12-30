#!/bin/sh
# Собирает APK: ядро под три архитектуры, мост Kotlin, общие ресурсы, приложение.
set -e
cd "$(dirname "$0")"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/30.0.16248370}"
export JAVA_HOME="${JAVA_HOME:-/usr/lib/jvm/java-21-openjdk}"
shared=android/app/src/shared
rm -rf "$shared" && mkdir -p "$shared/kotlin" "$shared/assets/layouts" "$shared/jniLibs"

cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -P 28 -o "$shared/jniLibs" build --release -p aksara-ffi
cargo build -q -p aksara-ffi
cargo run -q -p aksara-ffi --features bindgen --bin uniffi-bindgen -- generate target/debug/libaksara_ffi.so \
    --language kotlin --out-dir "$shared/kotlin" --no-format

cut -f1-4 data/packs/wiki/lexicon.tsv > "$shared/assets/words.tsv"
cut -f1-4 data/packs/kamus/lexicon.tsv > "$shared/assets/kamus.tsv"
cp data/packs/wiki/bigrams.tsv "$shared/assets/"
cp layouts/*.json "$shared/assets/layouts/"
cp data/emoji/emoji.tsv "$shared/assets/"
cp fonts/NotoSansBalinese-Regular.ttf "$shared/assets/"

cd android && ./gradlew --console=plain "${@:-assembleDebug}"
