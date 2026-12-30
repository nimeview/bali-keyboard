# Сборка, тесты и релиз

## Android
Нужны JDK 21, Android SDK (платформа 36, build-tools 36.1.0, NDK 30.0.16248370), `cargo-ndk` и цели Rust `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`.

```bash
./build-android.sh
```

APK появится в `android/app/build/outputs/apk/debug/`.

## iPhone
[Сборка и установка из Linux](iphone-from-linux.md). В macOS `./build-ios.sh` готовит файлы, дальше нужны `xcodegen` и Xcode.

## Тесты
- Ядро и мост: `cargo test --workspace`
- Раскладки: `node --test tests/`
- Android: `./build-android.sh testDebugUnitTest`
- Имитация набора: `cargo test --release -p aksara-core --test typing -- --nocapture`

## Словарь и смайлики
1. `data/fetch_wiktionary.py`, `data/extract_web.py` (нужен pyarrow), `data/extract_kamus.py` (нужен pdftotext), `data/extract.py`
2. `cargo run --release -p aksara-packer`
3. Список смайликов: `data/emoji/build.py`

## Файлы для релиза
```bash
./build-release.sh
```

В `release/` появятся `BaliKeyboard.apk`, `BaliKeyboard.ipa` и `SHA256SUMS`. Имена без номера версии: на них ведут постоянные ссылки из README. Номер версии: `Cargo.toml`, `android/app/build.gradle.kts`, `ios/project.yml` и `ios/Info/*.plist`.
