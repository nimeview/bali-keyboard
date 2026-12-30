#!/bin/sh
# Собирает ядро для iPhone, мост Swift и общие ресурсы, затем передаёт аргументы xtool.
#   ./build-ios.sh            только собрать
#   ./build-ios.sh run        собрать и поставить на подключённый iPhone
# В macOS только готовит файлы: дальше работает Xcode (проект создаёт xcodegen из ios/project.yml).
set -e
cd "$(dirname "$0")"
cargo rustc -q --release -p aksara-ffi --target aarch64-apple-ios --crate-type staticlib
cargo build -q -p aksara-ffi
gen=target/swift-bindings
case "$(uname)" in Darwin) lib=dylib ;; *) lib=so ;; esac
rm -rf "$gen" && cargo run -q -p aksara-ffi --features bindgen --bin uniffi-bindgen -- \
    generate "target/debug/libaksara_ffi.$lib" --language swift --out-dir "$gen" --no-format

mkdir -p ios/lib ios/Sources/AksaraFFI/include ios/Sources/AksaraCore ios/Sources/KeyboardUI/Resources/layouts
cp target/aarch64-apple-ios/release/libaksara_ffi.a ios/lib/
cp "$gen/AksaraFFI.h" ios/Sources/AksaraFFI/include/
cp "$gen/AksaraFFI.modulemap" ios/Sources/AksaraFFI/include/module.modulemap
echo '// SwiftPM требует хотя бы один исходный файл.' > ios/Sources/AksaraFFI/empty.c
cp "$gen/AksaraCore.swift" ios/Sources/AksaraCore/

r=ios/Sources/KeyboardUI/Resources
cut -f1-4 data/packs/wiki/lexicon.tsv > "$r/words.tsv"
cut -f1-4 data/packs/kamus/lexicon.tsv > "$r/kamus.tsv"
cp data/packs/wiki/bigrams.tsv "$r/"
cp layouts/*.json "$r/layouts/"
cp data/emoji/emoji.tsv "$r/"
cp fonts/NotoSansBalinese-Regular.ttf "$r/"

cd ios
if [ "$lib" = dylib ]; then
    echo "Файлы готовы. Дальше: cd ios && xcodegen && open BaliKeyboard.xcodeproj"
    exit 0
fi
# xtool ищет файлы Swift рядом с программой и не идёт по ссылке из /usr/bin, как в пакете Arch.
PATH="$(dirname "$(readlink -f "$(command -v swiftc)")"):$PATH"
export PATH
if [ "$1" = run ]; then shift; exec ./apple.py xtool dev run "$@"; fi
exec xtool dev build "$@"
