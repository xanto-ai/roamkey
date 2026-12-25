---
title: "Файл конфигурации RoamKey: объяснение config.toml"
description: Где находится config.toml, пример для копирования, четыре переключателя общего доступа, Command как Control, переход с клавишей-модификатором и адреса подключения.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Заголовок страницы о файле конфигурации рядом с логотипом RoamKey на тёмном фоне
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey читает файл `$XDG_CONFIG_HOME/roamkey/config.toml` при запуске и загружает перечисленные в нём компьютеры. `$XDG_CONFIG_HOME` по умолчанию равен `~/.config/`; в Windows настройки лежат в `%LOCALAPPDATA%\RoamKey\`. Чтобы создать файл, скопируйте пример ниже. Параметры подключения можно задать и в окне настроек.

## Пример конфигурации

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` может быть `left`, `right`, `top` или `bottom`.

![В config.toml параметр position указывает, с какой стороны от основного компьютера стоит компьютер: с left вместо right его плитка находится с другой стороны](/media/config-file.webp)

Обозначения клавиш в `release_bind` названы так же, как в [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Эти названия могут измениться.

## Ключи, которые RoamKey записывает сам

Расположение, заданное на холсте, сохраняется в таблице `[arrangement]` с одной `[[arrangement.cell]]` на каждый компьютер (`fp`, `x`, `y`, `name`, `os`). Основной компьютер находится в `x = 0, y = 0`. RoamKey переписывает таблицу при каждом изменении расположения, и у каждого компьютера своя её копия, которую обновляет основной компьютер. Не редактируйте её, пока работает RoamKey: такое изменение не вступает в силу и перезаписывается.

RoamKey также сам записывает несколько ключей, когда вы пользуетесь функциями основного компьютера и присоединения:

- на верхнем уровне: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` и таблица `[arrangement]`;
- у созданных им подключений: `fingerprint`, `managed`, `entered` и `cell`.

Обычно вручную вы их не пишете. Они описаны в [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys).

## Параметры общего доступа по умолчанию

У каждого подключения четыре переключателя общего доступа. Текст буфера обмена и файлы разделены: у каждого направления свой переключатель для каждого компьютера.

| Ключ | Где | Значение |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | текст, который вы копируете здесь, отправляется на этот компьютер |
| `clipboard_receive` | `[[clients]]` | текст, скопированный на этом компьютере, применяется здесь |
| `file_send` | `[[clients]]` | файлы, которые вы копируете или перетаскиваете здесь, могут уходить на этот компьютер |
| `file_receive` | `[[clients]]` | файлы, скопированные или перетащенные на этом компьютере, могут приходить сюда |

Те же четыре ключа есть в каждой записи `[authorized_fingerprints."<fingerprint>"]`. Там `*_send` означает «на тот компьютер по его входящему соединению», а `*_receive` — «с того компьютера». Как работают вместе два конца, описано в статье [Как работает синхронизация буфера обмена](/docs/clipboard-sync/).

- **Новые подключения.** Подключение, которое вы добавляете, и компьютер, который вы авторизуете, начинают с четырьмя включёнными переключателями. В окне настроек они называются **Делиться буфером обмена с тем компьютером**, **Принимать буфер обмена с того компьютера**, **Отправлять файлы** и **Получать файлы**. Авторизация уже авторизованного компьютера лишь обновляет его имя; значения его переключателей сохраняются.
- **Существующие записи.** Запись сохраняет значения, которые у неё есть в `config.toml`.
- **Файлы, написанные вручную.** Отсутствующий ключ буфера обмена считается выключенным. Отсутствующий ключ файлов повторяет ключ буфера обмена той же записи: `file_send` следует за `clipboard_send`, а `file_receive` — за `clipboard_receive`. При первом сохранении файла RoamKey записывает оба ключа файлов явно, true или false, поэтому с этого момента ключи файлов независимы. В краткой форме `"<fingerprint>" = "name"` в `authorized_fingerprints` все переключатели выключены.

Выключение переключателя действует сразу и сохраняется после перезапуска.

![Четыре переключателя общего доступа для соединения в окне «Настройки»: два для буфера обмена и два для файлов, все включены](/media/window-sharing.en.webp)

## Command как Control на Mac

На Mac у каждого исходящего клиента есть необязательный переключатель **Использовать Command как Control**. По умолчанию он выключен. Он полезен, когда на другом компьютере Windows или Linux: Command+C, V, A и Z приходят туда как Ctrl+C, V, A и Z.

Это односторонний псевдоним, а не обмен. Физическая клавиша Control по-прежнему работает как Control, а Command для этого клиента больше не действует как клавиша Super или Windows на том компьютере. В файле задайте `command_as_ctrl = true` в записи `[[clients]]`. Если отправляющий компьютер работает не под macOS, ключ игнорируется.

## Переход только с клавишей-модификатором

У каждого исходящего клиента есть необязательный переключатель **Переход только с клавишей-модификатором**. Когда он включён, перемещение к краю этого клиента ничего не делает, если не удерживается выбранная клавиша-модификатор. При удерживаемой клавише переход ведёт себя точно так же, как автоматический. Подойдёт и левая, и правая клавиша.

В окне настроек выберите Control, Alt/Option, Shift или Super/Command/Windows. В файле настройки в записи `[[clients]]` — это `require_crossing_modifier = true` и `crossing_modifier = "control"`, `"alt"`, `"shift"` или `"super"`. По умолчанию переключатель выключен, поэтому существующие клиенты сохраняют автоматический переход.

В механизмах, которые сообщают, какие клавиши-модификаторы удерживаются у края, RoamKey проверяет это до того, как захватит или скроет указатель. Заблокированный переход тогда останавливается у края локального экрана без короткого захвата и освобождения. Пока переключатель выключен, эта проверка пропускается целиком.

## Компьютеры с несколькими адресами

Компьютер с несколькими адресами, например ноутбук, одновременно подключённый по кабелю и по Wi-Fi, объявляет через mDNS адрес каждого интерфейса. RoamKey обнаруживает их все без всяких настроек. Если пробовать их одновременно и взять тот, что подключится первым, можно попасть на медленный путь по Wi-Fi, поэтому выбор оставлен за вами.

В раскрывающемся списке **Адрес подключения** в окне настроек перечислены все кандидаты с их IP-адресом, типом интерфейса (проводная сеть или Wi-Fi) и задержкой. Тип интерфейса объявляет тот компьютер; задержка берётся из лёгкой фоновой проверки. Список предлагает:

- **Автоматически**: пробовать всех кандидатов сразу, отдавая предпочтение основному интерфейсу, объявленному через mDNS. Сам он никогда не переключается.
- **Самый быстрый** (по умолчанию): предпочитать доступного кандидата с наименьшей задержкой и оставаться на нём. Он переключается, только когда активный путь пропадает или другой заметно быстрее в течение длительного времени. Переключение означает повторное подключение, а повторное подключение возвращает указатель на этот компьютер. Поэтому RoamKey не переключается в течение часа после того, как указатель в последний раз входил на тот компьютер (если только соединение в любом случае не заменяется), и переключается не чаще одного раза в пять минут для каждого компьютера. Этот режим работает в любой сети без настройки.
- **Конкретный адрес**: закрепить соединение за этим IP-адресом только в текущей сети. Закрепление остаётся (тихого переключения на другой адрес нет). Оно привязано к отпечатку сети (MAC-адресу шлюза по умолчанию), поэтому закрепление, заданное дома, не ломает соединение в другой сети. Там RoamKey возвращается к базовому режиму `mode`.

`mode` хранится в записи `[[clients]]`. Закрепления по сетям хранятся в таблице `network_locks`, ключом служит отпечаток сети, и в ней только числовые IP-адреса. Обнаруженные адреса, задержка и метки интерфейсов — текущее состояние и не сохраняются.
