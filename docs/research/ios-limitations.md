# Ограничения iOS

| Тема | Факт | Следствие |
|---|---|---|
| Отдельные клавиатуры | Apple [предлагает](https://developer.apple.com/documentation/uikit/creating-a-custom-keyboard) отдельную цель на язык или раскладку | одно приложение, расширение на каждую клавиатуру |
| Без Full Access | нет сети; общий контейнер [только для чтения](https://developer.apple.com/documentation/uikit/configuring-open-access-for-a-custom-keyboard) | настройки можно передать из приложения в клавиатуру, обратно нельзя |
| Выученные слова | пишутся только в собственный контейнер расширения | у каждой клавиатуры свои |
| Черновик | есть [`setMarkedText`](https://developer.apple.com/documentation/uikit/handling-text-interactions-in-custom-keyboards) | латиницу можно показывать подчёркнутой до выбора |
| Контекст | доступен только текст рядом с курсором через `UITextDocumentProxy` | не рассчитывать на весь документ |
| Пароли, телефон | система [подставляет свою клавиатуру](https://developer.apple.com/documentation/uikit/configuring-a-custom-keyboard-interface) | обойти нельзя |
| Запрет в приложении | приложение может отключить сторонние клавиатуры | предупредить в справке |
| Верхний ряд | [старое руководство](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/CustomKeyboard.html): рисовать выше своей области нельзя | всплывающая буква верхнего ряда займёт место строки подсказок |
| Переключение | кнопка 🌐 нужна, когда `needsInputModeSwitchKey == true` | проверять свойство |
| App Store | [4.4.1](https://developer.apple.com/app-store/review/guidelines/): работать без Full Access, собирать данные только ради клавиатуры | клавиатура так и устроена |

**Память.** Ядро со словарём сначала занимало 27,9 МБ (пик 40,3), после переделки хранения 9,5 МБ (пик 20,3). Официального числа не найдено. Разработчики называют 30–48 МБ и больше. Цель проекта: до 25 МБ на всё расширение. Проверять только на устройстве.

**Шрифт.** На проверенном iPhone обычное письмо видно, ᭽ и ᭾ нет. В [общем списке шрифтов Apple](https://developer.apple.com/fonts/system-fonts/) есть Noto Serif Balinese; для какой именно системы, не проверено.

## Сборка
- Xcode 27 требует macOS 26.6; на macOS 15.6 работает [Xcode до 26.3](https://developer.apple.com/support/xcode/).
- [xtool](https://github.com/xtool-org/xtool) собирает из Linux, но известные ошибки с расширениями ([379](https://github.com/xtool-org/xtool/issues/379), [497](https://github.com/xtool-org/xtool/issues/497)) авторы считают исправленными в версиях 2.0.0-beta. Какая версия нужна и что к ней: [сборка из Linux](../iphone-from-linux.md). Запасной путь: Xcode в macOS, но [Xcode 27.1 выпускается только для arm64](https://xcodereleases.com). На Mac с Intel возможен лишь Xcode 26, и будет ли он ставить приложения на iOS 27, не проверено.
- Бесплатный Apple ID: до 10 App ID и 3 приложений на устройство, [всё истекает через 7 дней](https://developer.apple.com/support/compare-memberships/). Приложение с двумя расширениями занимает 3 App ID.
- App Groups (общее хранилище приложения и клавиатур) проект не использует. Доступны ли они бесплатному аккаунту, не проверено; xtool с версии 1.25.0 разрешает одну группу.
