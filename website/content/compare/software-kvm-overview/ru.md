---
title: "Сравнение программных KVM: RoamKey и ещё девять программ"
description: Одна таблица для RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control и ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Заголовок этого обзора рядом с логотипом RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

На этой странице десять способов заставить одну клавиатуру и мышь работать на нескольких компьютерах. Они различаются тем, в каких системах работают, сколько стоят и как настраиваются. Таблица ставит их рядом, а раздел после неё говорит, что подходит для какого стола. У каждого утверждения о программе, кроме RoamKey, есть источник в сносках, прочитанный 2026-12-24. Там, где страница производителя не ответила на вопрос, в таблице написано «Не проверено».

![RoamKey: Три компьютера с тремя клавиатурами и тремя мышами; два комплекта уходят со стола, и одного хватает для всех трёх компьютеров](/media/one-desk.webp)

## Все программы в одной таблице

Каждое название ведёт на страницу с полным сравнением.

| Программа | Цена и лицензия | Операционные системы | Учётная запись или особое оборудование | Буфер обмена и файлы | Шифрование | Настройка | Сопровождение |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Бесплатно; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; под X11 только управляемый) | Без учётной записи | Текст до 100 МиБ за одно копирование; файлы в macOS и Windows; без изображений | Всегда включено | Находится автоматически, затем перетаскивается на своё место | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Платно, по продуктам и тарифам; Synergy 3 от $49 до $69, один раз, в долларах США, как показано 2026-12-24; 2026-12-25 некоторым посетителям также предлагалась подписка за $5 в месяц[^spurchase] | Windows, macOS, Linux[^sfeatures] | Личная лицензия активируется при первом запуске программы[^spurchase]; без активации в Synergy 4 Dragon во время раннего доступа[^sfeatures] | Текст и изображения; передача файлов только в Synergy 4 Dragon Plus и Max[^sfeatures] | TLS зависит от тарифа; нет в Synergy 1 Basic и Synergy 3 Lite[^sfeatures] | Автоматическое обнаружение в Synergy 3 и Synergy 4 Dragon; IP-адрес в Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Бесплатно; GPL-2.0 с исключением для OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Не проверено | Общий буфер обмена[^dreadme]; файлы: Не проверено | TLS, включён по умолчанию[^dreadme] | Адрес сервера вводится на клиенте[^dconfig]; автоматического обнаружения нет[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Бесплатно; GNU GPL версии 2 с исключением для OpenSSL[^illicense] | Windows 10 и 11, macOS 10.12 и новее, Linux, FreeBSD, OpenBSD[^ilreadme] | Не проверено | Общий буфер обмена, не в Linux с Wayland[^ilreadme] | Не проверено | Экраны перетаскиваются на сетку; адрес сервера на клиенте[^ilreadme] | Репозиторий заархивирован 26 июля 2026 года[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Бесплатно; GNU GPL версии 2 с исключением для OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 и 11, macOS, Linux, FreeBSD, OpenBSD; без Wayland[^breadme] | Не проверено | Общий буфер обмена[^breadme] | Значение по умолчанию в командной строке начиная с v2.4.0[^b240] | Экраны перетаскиваются на сетку; адрес сервера на клиенте[^breadme] | Больше не поддерживается, сказано в примечаниях к v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Бесплатно; GNU GPL версии 3[^lmlicense] | Linux (GNOME, KDE Plasma, композиторы на основе wlroots), Windows, macOS; X11 только на принимающей стороне[^lmreadme] | Учётная запись: Не проверено | Буфер обмена пока не поддерживается[^lmreadme] | Весь трафик, с DTLS[^lmreadme] | Вводится имя в сети, авторизуется отпечаток[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Бесплатно, часть Microsoft PowerToys[^pt]; лицензия MIT[^ptlicense] | Windows 11 или Windows 10 версии 2004 или новее; в требованиях указана только Windows[^ptinstall] | Учётная запись: Не проверено; до 4 компьютеров[^mwb] | Буфер обмена; один файл за раз, до 100 МБ[^mwb] | Не проверено | Имя компьютера и ключ безопасности вводятся вручную[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Цена: Не проверено; нужна совместимая с Flow мышь Logitech[^flow] | Windows 10 и выше, macOS 14 и выше[^flow]; без Linux[^lplus] | Поддерживаемая Flow мышь Logitech[^flow]; до 3 компьютеров[^lplus] | Текст, изображения и файлы копированием и вставкой[^flow] | Шифруется, сказано в статье о прежнем программном обеспечении Logitech Options[^lold]; для Logi Options+: Не проверено | Компьютеры, сопряжённые с одной и той же мышью, находятся автоматически, сказано в той же статье[^lold] | Версия: Не проверено; статья поддержки изменена 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Часть macOS и iPadOS; страница поддержки не упоминает цену[^uc] | macOS Monterey 12.4 или новее, iPadOS 15.4 или новее; только Mac и iPad[^uc] | Одна и та же учётная запись Apple на каждом устройстве; до 3 устройств[^uc] | Копирование содержимого; перетаскивание между устройствами[^uc] | Не проверено | Переведите указатель за край экрана[^uc] | Системная возможность; у страницы поддержки нет отдельного номера версии[^uc] |
| [ShareMouse](/compare/sharemouse/) | Бесплатная редакция для личного использования[^smhome]; платные редакции Standard и Professional[^smshop], цены: Не проверено | Windows 10/11, macOS 14-15, 26-27[^smdl]; без Linux[^smfaq] | Учётная запись: Не проверено; 2 компьютера, а в Professional до 9[^smshop] | Платные редакции: форматированный текст, растровые изображения, файлы и папки[^smfeatures]; редакция Free: ничего[^smshop] | AES 128 после установки пароля[^smnet]; только платные редакции[^smshop] | Другие установки в локальной сети добавляются автоматически[^smnet] | 7.0.33, выпущена 12/15/2026[^smdl] |

Цены считывались из сети в Соединённых Штатах и в других регионах могут отличаться. Synergy выпускается в трёх продуктах с тарифами[^sfeatures], а ShareMouse — в трёх редакциях[^smshop], поэтому одна ячейка не вмещает все случаи; на страницах по ссылкам для каждого утверждения названы продукт, тариф или редакция.

## Что для кого

- **Только Mac и iPad, с одной учётной записью Apple, не более трёх устройств:** Universal Control. Он входит в macOS и iPadOS и поддерживает iPad[^uc].
- **Только ПК с Windows, не более четырёх:** Mouse Without Borders, входящий в Microsoft PowerToys[^mwb].
- **Поддерживаемые Flow мышь и клавиатура Logitech, в Windows и macOS:** Logitech Flow, возможность приложения Logi Options+[^flow].
- **Компания с поддержкой клиентов или бизнес-лицензии с приоритетной поддержкой и помощью в установке на многих компьютерах:** Synergy[^sdeskflow].
- **Бесплатно и с открытым исходным кодом во многих системах, включая FreeBSD и Mac с процессором Intel, или компьютеры, на которых уже работает родственная программа:** Deskflow, сетевым образом совместимый с Input Leap, Barrier и Synergy 1[^dreadme].
- **Linux с пакетом из вашего дистрибутива и без нужды в общем буфере обмена:** Lan Mouse[^lmreadme].
- **Windows и macOS с форматированным текстом и картинками в буфере обмена, платная редакция допустима:** ShareMouse[^smfeatures].
- **Input Leap или Barrier уже установлен и делает то, что вам нужно:** можно остаться на нём, но сначала прочитайте уведомление об архивации Input Leap[^ilreadme] и замечание о сопровождении Barrier[^b240].
- **Mac, ПК с Windows и рабочие столы Linux с Wayland вместе, бесплатно, с шифрованием, которое всегда включено, и без ввода адресов:** RoamKey.

![RoamKey: Окно основного компьютера с Mac посередине и четырьмя подключёнными компьютерами вокруг: два с Windows, один с Linux и ещё один Mac](/media/window-cross.en.webp)

## Когда RoamKey не подходит

RoamKey подходит не для каждого стола, и лучше узнать об этом до установки.

- Версии для телефонов и планшетов нет.
- Изображения и форматированный текст не синхронизируются; буфер обмена переносит обычный текст и файлы.
- Под X11 компьютером с Linux можно управлять, но он не может быть основным.
- Пакета для Linux и установщика для Mac с процессором Intel пока нет; оба варианта собираются из исходного кода.
- Копирование файлов в Linux пока не поддерживается, а в Windows оно новое и требует больше проверок.
- RoamKey не обновляется сам.

Полный список — в статье [Поддержка систем](/docs/os-support/). Если сама идея вам нова, начните с материала [Что такое программный KVM?](/guides/what-is-a-software-kvm/). Чтобы попробовать RoamKey, перейдите на [страницу загрузки](/download/).

[^rk]: README RoamKey для версии 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; дата выпуска указана на странице выпуска, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Сайт Synergy, страница покупки, <https://symless.com/synergy/purchase>.
[^sfeatures]: Сайт Synergy, возможности по продуктам и тарифам, <https://symless.com/synergy/features>.
[^sdownload]: Сайт Synergy, страница загрузки, <https://symless.com/synergy/download>.
[^sdeskflow]: Сайт Synergy, страница о Synergy и Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Репозиторий Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Репозиторий Deskflow, документация по конфигурации, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Вики Deskflow, «Project Forks», <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Интерфейс GitHub, последний выпуск Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Репозиторий Input Leap, README и уведомление об архивации, <https://github.com/input-leap/input-leap>.
[^illicense]: Репозиторий Input Leap, файл лицензии, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Интерфейс GitHub, последний выпуск Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Репозиторий Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Репозиторий Barrier, файл лицензии, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, примечания к выпуску v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Интерфейс GitHub, последний выпуск Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Репозиторий Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Репозиторий Lan Mouse, файл лицензии, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Интерфейс GitHub, последний выпуск Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, установка PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Репозиторий PowerToys, файл лицензии, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Интерфейс GitHub, последний выпуск PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, страница продукта Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, статья о Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, статья «Logitech Flow» о прежнем программном обеспечении Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, статья о Logi Options+ через интерфейс справочного центра, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, статья 102459 об Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Сайт ShareMouse, главная страница, <https://www.sharemouse.com/>.
[^smshop]: Сайт ShareMouse, страница магазина с таблицей редакций, <https://www.sharemouse.com/shop/>.
[^smdl]: Сайт ShareMouse, страница загрузки, <https://www.sharemouse.com/download/>.
[^smfaq]: Сайт ShareMouse, часто задаваемые вопросы, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Сайт ShareMouse, возможности, <https://www.sharemouse.com/features/>.
[^smnet]: Документация ShareMouse, сетевые настройки, <https://www.sharemouse.com/doc/settings/network/>.
