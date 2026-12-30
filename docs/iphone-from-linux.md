# Сборка и установка на iPhone из Linux

Проверено 27.12.2026: Arch Linux, iOS 27.2.1, бесплатный аккаунт Apple.

## Каждую неделю
Подпись бесплатного аккаунта действует **7 дней**, потом клавиатуры перестают открываться. Подключить iPhone кабелем, разблокировать и выполнить:

```bash
./build-ios.sh run
```

Это же ставит новую версию после правок. Повторный вход в Apple ID обычно не нужен. После установки закрыть и открыть приложение, в котором набирается текст: до этого работает старая версия клавиатуры.

## Что нужно на компьютере
- Swift 6.4.4 (`swift-bin` из AUR), Rust с целью `aarch64-apple-ios`, `zip`, `unzip`, `libimobiledevice`, `usbmuxd`.
- SDK iOS: `Xcode_27.1.xip` скачать самому с сайта Apple, затем его подключает `xtool`.
- `xtool` 2.0.0-beta.5 **с правкой** [PR 567](https://github.com/xtool-org/xtool/pull/567). Без неё Apple с 25.12.2026 отвечает на вход ошибкой `-20970`, даже если пароль верный ([xtool#566](https://github.com/xtool-org/xtool/issues/566)). Когда правка выйдет в официальной версии, перейти на неё.

## Вход в Apple ID
Пароль и код вводить самому, в своём терминале:

```bash
ios/apple.py xtool auth login --mode password
```

`ios/apple.py` нужен по двум причинам: сообщает Apple современную версию macOS ([xtool#538](https://github.com/xtool-org/xtool/issues/538)) и ждёт, когда сервер данных устройства `ani.sidestore.io` занят. Пароль через него не проходит.

| Ошибка | Что значит |
|---|---|
| `-20970` | `xtool` без правки PR 567; пароль менять не нужно |
| `-29004` | Apple не приняла виртуальное «устройство»: `xtool auth logout --reset-2fa` и войти снова |
| 503, `server busy` | перегружен сервер данных устройства: подождать. Если сборка уже прошла, повторить только установку: `cd ios && ./apple.py xtool install --usb xtool/BaliKeyboard.app` |
| телефон не виден, в `journalctl -k` ошибка `-71` | плохой контакт: другой порт или другой кабель (31.12.2026 помог соседний порт) |
| `Executable "zip" is not found` | поставить `zip` |

Много попыток входа подряд не делать: Apple может заблокировать аккаунт.

При первой установке `xtool` просит отозвать прежний сертификат разработчика. Приложений из App Store это не касается, но приложения, поставленные напрямую с тем сертификатом, могут перестать открываться.

## Как собрать xtool с правкой
Нужно около 4 ГБ на диске и 6 ГБ свободной памяти, сборка занимает примерно 45 минут.

```bash
git clone --depth 1 --branch 2.0.0-beta.5 https://github.com/xtool-org/xtool.git && cd xtool
git fetch --depth 2 origin d4cdf273a0739dd6f4b1bae47b33c7d8d3c417b1
git diff FETCH_HEAD~1 FETCH_HEAD | git apply
PATH=/usr/lib/swift/usr/bin:$PATH XTOOL_VERSION=2.0.0-beta.5+pr567 \
    swift build --force-resolved-versions -c release --product xtool -j 2
```

Затем положить в одну папку `.build/release/xtool` и все `.build/release/*.bundle`, а в `xtool_XToolSupport.bundle` добавить папку `darwin-toolchain` из официального AppImage той же версии (`xtool --appimage-extract`).

## На Mac
Не проверено. `./build-ios.sh` подготовит ядро, мост и ресурсы, затем `cd ios && xcodegen` создаст проект из `ios/project.yml`. В Xcode выбрать свою команду для приложения и обоих расширений. Если идентификатор `dev.balikeyboard` занят, сменить его.
