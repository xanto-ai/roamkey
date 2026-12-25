---
title: Бесплатные программные KVM для связки Mac и ПК с Windows
description: Какие бесплатные программы делят одну клавиатуру и мышь между Mac и ПК с Windows, что они копируют и шифруют и какие названия не подходят, с источниками.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Заголовок этого сравнения рядом с логотипом RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] и Lan Mouse[^lmreadme] бесплатны, имеют открытый исходный код и работают и в macOS, и в Windows. У ShareMouse для этой пары тоже есть бесплатная редакция для личного использования, без общего буфера обмена[^smshop]. RoamKey копирует простой текст и файлы между двумя компьютерами; его установщик для Mac требует Apple silicon и macOS 15 или новее. Deskflow тоже делит буфер обмена и поддерживает также Mac с процессором Intel[^dreadme]. Lan Mouse пока не делит буфер обмена[^lmreadme].

![RoamKey: Указатель переходит с Mac на компьютер с Windows, там набирается текст на той же клавиатуре, и указатель возвращается](/media/mac-windows.webp)

## Бесплатные программы для этой пары

В таблице только то, что важно при одном Mac и одном ПК с Windows на одном столе. «Не проверено» означает, что страницы, прочитанные нами 2026-12-24, не ответили на вопрос.

| Программа | Что значит бесплатно | На Mac | На ПК | Копирование и вставка | Шифрование |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Всё, по лицензии GPL-3.0-or-later, дома и на работе | macOS 15 или новее на Apple silicon; подписанный и заверенный Apple (notarized) установщик | 64-разрядная Windows 10 или новее; подписанный установщик | Простой текст до 100 МиБ за одно копирование и файлы; без изображений | Всегда включено[^rk] |
| [Deskflow](/compare/deskflow/) | Всё, по лицензии GPL-2.0 с исключением для OpenSSL[^dreadme] | macOS 13 или выше на Apple silicon, macOS 12 или выше на Intel; приложение не заверено Apple (not notarized)[^dreadme] | Windows 10 v1809 или выше, плюс Visual C++ Redistributable[^dreadme] | Общий буфер обмена[^dreadme]; файлы: Не проверено | TLS, по умолчанию включено[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Всё, по лицензии GNU GPL версии 3[^lmlicense] | Пакеты для Intel и ARM; приложение не заверено Apple (not notarized)[^lmreadme]; минимальная версия macOS: Не проверено | Установщик или `winget install lan-mouse`[^lmreadme]; минимальная версия Windows: Не проверено | Пока нет[^lmreadme] | Весь трафик, с DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), редакция Free | Личное использование, 2 компьютера по одному экрану[^smshop] | macOS 14-15 и 26-27[^smdl] | Windows 10 и 11[^smdl] | Нет в редакции Free[^smshop] | Нет в редакции Free: шифрование включается, когда задан пароль[^smnet], а защита паролем есть только в платных редакциях[^smshop] |

Input Leap и Barrier бесплатны[^illicense][^blicense] и тоже называют обе системы[^ilreadme][^breadme], но ни один из них больше не развивается: репозиторий Input Leap заархивирован 26 июля 2026 года[^ilreadme], а в последних примечаниях к выпуску Barrier сказано, что он больше не поддерживается[^b240]. Мы не стали бы начинать с ними новую настройку. [Их страница](/compare/input-leap-and-barrier/) рассказывает, что делать, если вы уже пользуетесь одной из них.

## Названия, которые встречаются, но не подходят

Эти четыре названия вы можете встретить в том же поиске. Каждое решает свою задачу, но ни одно не является бесплатной программой, связывающей Mac и ПК с Windows при любой мыши.

- **Mouse Without Borders** бесплатна[^ptlicense], но в её системных требованиях указана только Windows[^ptinstall]. Для двух ПК с Windows она [хороший кандидат](/compare/mouse-without-borders/).
- **Universal Control** соединяет Mac и iPad[^uc]. ПК с Windows участвовать не может.
- **Synergy** работает в обеих системах, и её можно бесплатно попробовать 30 дней; после этого она платная. Synergy 3 Lite, например, стоит $49, оплата один раз[^spurchase].
- **Logitech Flow** работает между Windows и macOS, но ему нужна мышь с поддержкой Flow[^flow]. Если такая у вас уже есть, посмотрите сначала на него.

## Что выбрать для двух ваших компьютеров

- **Mac с Apple silicon, и вы копируете файлы между двумя компьютерами:** RoamKey. Он копирует файлы и папки в обе стороны обычным копированием и вставкой. В Windows это новая функция, и её нужно проверять больше.
- **Mac с процессором Intel или macOS старше 15:** Deskflow, начиная с macOS 12 на Intel и macOS 13 на Apple silicon[^dreadme]. У RoamKey для таких Mac установщика нет. У Lan Mouse тоже есть пакет для Mac с процессором Intel[^lmreadme].
- **Вы часто копируете длинные фрагменты текста:** Deskflow. Его предел буфера обмена задаётся настройкой в мегабайтах[^dconfig]. RoamKey принимает обычный текст до 100 МиБ за одно копирование, но копирование длинного текста в нём — новая функция, и в Windows она ещё не проверялась.
- **Важны только указатель и клавиши:** Lan Mouse делает это без буфера обмена[^lmreadme], как и редакция Free у ShareMouse, для личного использования[^smshop].
- **Рабочий компьютер:** RoamKey, Deskflow или Lan Mouse. Бесплатный ShareMouse не предназначен для использования в компании или для работы, которая приносит вам доход[^smfreeware].

## Чего ожидать от RoamKey в этой задаче

RoamKey — наша собственная программа. Это изменённая версия Mousehop, которая сама является форком lan-mouse[^rk]. Вот его ограничения для этой пары. Изображения и форматированный текст не синхронизируются. Он не обновляется сам: каждую новую версию вы скачиваете сами. Версия 0.19.0 от 2026-12-22 — его первый публичный выпуск, так что история у него гораздо короче, чем у Deskflow, который существует с 2001 года[^dreadme].

Зато настраивать почти ничего не нужно. Вы открываете его на обоих компьютерах, выбираете компьютер с клавиатурой и мышью как хост и перетаскиваете другой в расположение. Обычно вводить адреса не нужно, учётной записи и платного тарифа нет.

![RoamKey: Нажатие «Сделать основным компьютером», затем перетаскивание карточек двух компьютеров в расположение, где они становятся подключёнными плитками](/media/setup.en.webp)

[Как делить клавиатуру и мышь между Mac и ПК с Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) проводит по шагам, включая разрешения, которые запрашивает macOS. Установщики находятся на [странице загрузки](/download/).

[^rk]: README RoamKey для версии 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; шифрование описано в руководстве, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Репозиторий Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Репозиторий Deskflow, документация по настройке, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Репозиторий Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Репозиторий Lan Mouse, файл лицензии, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Сайт ShareMouse, страница магазина с таблицей редакций, <https://www.sharemouse.com/shop/>.
[^smdl]: Сайт ShareMouse, страница загрузки, <https://www.sharemouse.com/download/>.
[^smnet]: Документация ShareMouse, сетевые настройки, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Сайт ShareMouse, условия редакции Free, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Репозиторий Input Leap, README и уведомление об архивации, <https://github.com/input-leap/input-leap>.
[^illicense]: Репозиторий Input Leap, файл лицензии, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Репозиторий Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Репозиторий Barrier, файл лицензии, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, примечания к выпуску v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, установка PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Репозиторий PowerToys, файл лицензии, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, статья 102459 об Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Сайт Synergy, страница покупки, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, страница продукта Flow, <https://www.logitech.com/en-us/software/flow.html>.
