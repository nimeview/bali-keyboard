# Существующие решения

Проверено 19.12.2026. **П** = подтверждено источником, **?** = не проверено. Ни одно приложение не устанавливалось и не испытывалось.

## Главный вывод
Бесплатные способы вводить Aksara Bali на телефоне уже есть. Повторять их нет смысла. Свободным выглядит другое: **ввод латиницей со словарными вариантами на Aksara Bali**, офлайн, с открытым кодом и на обеих платформах. Что этого нигде нет, пока предположение: Gboard отдельно не проверен.

## Требования
Автор проекта пробовал доступные клавиатуры: не хватило удобства и подсказок слов. Отсюда два требования: **вид и отклик как у системной клавиатуры** и **подсказки слов**.

## Клавиатуры

| Решение | Платформы | Что известно |
|---|---|---|
| [Gboard](https://support.google.com/gboard/answer/6380730) | Android | **П** в списке языков есть «Balinese, Aksara Bali» и «Balinese, Latin». **?** наличие на iPhone, подсказки, переход латиница → аксара |
| [Keyman: Aksara Bali (PanLex)](https://keyman.com/keyboards/aksarabali_panlex) | Windows, macOS, Linux, web, Android, iOS | **П** бесплатно, MIT. Правила сборки слогов и телефонная раскладка |
| [Tamiang Keyboard](https://apps.apple.com/id/app/tamiang-keyboard/id6739130741) | iOS 16+ | **П** бесплатно, v1.4 от 28.04.2025. Автор из университета Udayana. Раскладка [не QWERTY, по частоте букв](https://tamiang.oss.web.id/). **?** открыт ли код |
| [Aksara Bali: Balinese Keyboard](https://apps.apple.com/us/app/id6760605954) | iOS 18+ | **П** бесплатно, v1.8.1 от 23.11.2026: обучение и клавиатура |
| Aksara Bali (Lontar) | iOS | **П** страницы в App Store US, GB и DE отвечают 404, API их не возвращает. Вероятно, снято с продажи. Ценная [статья автора](https://norbertlindenberg.com/2015/10/bringing-balinese-to-ios/) доступна |
| PaTik Bali (Udayana) | Android | упоминается в научной статье, в магазине не найдено |

## Keyman: важнее, чем казалось
По [исходнику](https://github.com/keymanapp/keyboards/blob/master/release/a/aksarabali_panlex/source/aksarabali_panlex.kmn) это не таблица клавиш, а автомат:
- сам добавляет adeg-adeg между согласными и убирает после гласной;
- собирает `n`+`g` → ᬗ, `n`+`y` → ᬜ, `s`+`h` → ᬰ;
- меняет носовую и шипящую: `n` перед `c`/`j` → ᬜ, `s` перед `c` → ᬰ, `k`+`s` → ᬓ᭄ᬱ;
- превращает конечные `h`, `ng`, `r` в ᬄ, ᬂ, ᬃ.

Телефонная раскладка идёт в порядке Hanacaraka: ряд гласных и конечных знаков, под ним `ᬳ ᬦ ᬘ ᬭ ᬓ ᬤ ᬢ ᬲ ᬯ ᬮ …`. Это почти наш вариант A. Значит, Bali Aksara в варианте A не новинка, а правила и раскладку можно использовать с указанием авторства.

Чего в ней нет: словаря и списка вариантов. Балийской [словарной модели Keyman](https://github.com/keymanapp/lexical-models) нет.

## Национальный стандарт
**П** В Индонезии действует [SNI 9048:2021](https://www.bsn.go.id/main/berita/detail/12629): раскладка aksara Nusantara для компьютеров и **сенсорных телефонов**, с уровнями клавиш. В 2023 году её [пересмотрели](https://kemenkopmk.go.id/kemenko-pmk-apresiasi-sinergi-lintas-pemangku-kepentingan-dalam-penerbitan-sni-aksara-pagon-dan). Текст стандарта мы не видели. Если проект будет передан организации на Бали, соответствие SNI могут спросить первым делом.

## Открытый код

| Проект | Лицензия | Польза |
|---|---|---|
| [keymanapp/keyboards](https://github.com/keymanapp/keyboards) | MIT (эта раскладка) | правила и раскладка |
| [longnow/icu-transliterator-service](https://github.com/longnow/icu-transliterator-service) | MIT | правила Aksara → латиница |
| [jquery.ime, ban](https://github.com/wikimedia/jquery.ime/blob/master/rules/ban/ban-transliteration.js) | GPLv3 в заголовке файла | только изучать, не копировать |
| [doniwirawan/aksara-bali](https://github.com/doniwirawan/aksara-bali) | PolyForm Noncommercial | конвертер, есть офлайн-приложение Android; код брать нельзя |
| [bennylin/transliterasi](https://github.com/bennylin/transliterasi) | не указана | использовать нельзя |
| [raphaelmerx/ban-spellcheck](https://github.com/raphaelmerx/ban-spellcheck) | не указана | проверка орфографии на SymSpell; идея, не код |
| [putuwaw/linggapy](https://github.com/putuwaw/linggapy) | MIT | стемминг балийского |
| [notofonts/balinese](https://github.com/notofonts/balinese) | OFL-1.1 | шрифт |
| [divvun/giellakbd-ios](https://github.com/divvun/giellakbd-ios) | Apache-2.0 | стандартный вид iOS-клавиатуры для малых языков |

**Осторожно:** [справка MediaWiki](https://www.mediawiki.org/wiki/Help:Extension:UniversalLanguageSelector/Input_methods/ban-transliteration) по балийской транслитерации содержит сдвинутую таблицу: ᬆ там названа `i`, а ᬘ `t`. По [Unicode](https://www.unicode.org/charts/PDF/U1B00.pdf) это `ā` и `ca`. Как источник не использовать.

## Что перенять у японских IME
- [Mozc](https://github.com/google/mozc): одно ядро для разных систем, тонкая оболочка на каждой.
- [azooKey](https://github.com/azooKey/azooKey) (MIT): рабочий пример открытой конвертирующей клавиатуры для iPhone.

Общая схема: набранный текст остаётся «черновиком», ядро предлагает варианты, пользователь подтверждает. Нам проще, чем японцам: слово обычно имеет мало вариантов, а не десятки, поэтому полноценная решётка не нужна.
