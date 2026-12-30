#!/bin/sh
# Готовит файлы для GitHub Releases в папке release/ (только Linux):
#   ./build-release.sh            оба файла
#   ./build-release.sh android    только APK
#   ./build-release.sh ios        только IPA
# Собирает копию исходников под нейтральным путём: имя пользователя и домашняя папка не попадают в файлы.
# Ключ подписи APK лежит вне проекта: BALI_KEYSTORE или ~/.config/bali-keyboard/release.jks.
# Ключ нельзя терять: без него новые версии не поставятся поверх старых.
set -e
cd "$(dirname "$0")"
what="${1:-all}"
copy="$HOME/.cache/bali-keyboard-release"
out="$PWD/release"
clean=/tmp/bali-keyboard-home
mkdir -p "$copy" "$out" "$clean"

[ -z "$(git status --porcelain)" ] || echo "Внимание: есть незакоммиченные изменения, в файлы попадут и они."
# Удалённое из проекта удаляется и из копии, иначе старый файл попал бы в сборку.
git -c core.quotePath=off ls-files -co --exclude-standard | while read -r f; do [ ! -f "$f" ] || echo "$f"; done > "$copy/.files.new"
if [ -f "$copy/.files" ]; then
    grep -vxFf "$copy/.files.new" "$copy/.files" | while read -r f; do rm -f "$copy/$f"; done
fi
mv "$copy/.files.new" "$copy/.files"
rsync -a --files-from="$copy/.files" ./ "$copy/"

neutral() {
    bwrap --dev-bind / / --bind "$HOME" "$clean" --setenv HOME "$clean" \
        --setenv PATH "$(echo "$PATH" | sed "s#$HOME#$clean#g")" --chdir "$clean/.cache/bali-keyboard-release" "$@"
}

# Личного в файлах быть не должно.
check() {
    dir=$(mktemp -d)
    unzip -q "$1" -d "$dir"
    if grep -rqaF -e "$HOME" "$dir" || find "$dir" -name 'embedded.mobileprovision' | grep -q .; then
        echo "СТОП: в $1 остались личные данные" >&2
        rm -rf "$dir"
        exit 1
    fi
    rm -rf "$dir"
}

if [ "$what" != ios ]; then
    neutral ./build-android.sh --offline assembleRelease
    unsigned="$copy/android/app/build/outputs/apk/release/app-release-unsigned.apk"
    check "$unsigned"
    key="${BALI_KEYSTORE:-$HOME/.config/bali-keyboard/release.jks}"
    if [ -f "$key" ]; then
        # Пароль спрашивает сам apksigner.
        "${ANDROID_HOME:-$HOME/Android/Sdk}/build-tools/36.1.0/apksigner" sign --ks "$key" \
            --out "$out/BaliKeyboard.apk" "$unsigned"
        rm -f "$out/BaliKeyboard.apk.idsig"
    else
        echo "APK собран, но не подписан: нет ключа $key"
    fi
fi

if [ "$what" != android ]; then
    neutral ./build-ios.sh -c release --ipa
    check "$copy/ios/xtool/BaliKeyboard.ipa"
    cp "$copy/ios/xtool/BaliKeyboard.ipa" "$out/BaliKeyboard.ipa"
fi
rmdir "$clean" 2>/dev/null || true
cd "$out"
rm -f SHA256SUMS
for f in BaliKeyboard.apk BaliKeyboard.ipa; do [ ! -f "$f" ] || sha256sum "$f" >> SHA256SUMS; done
ls -l "$out"
