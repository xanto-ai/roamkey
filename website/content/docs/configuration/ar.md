---
title: "ملف إعدادات RoamKey: شرح config.toml"
description: أين يوجد config.toml، ومثال يمكنك نسخه، ومفاتيح المشاركة الأربعة، واستخدام Command كمفتاح Control، والعبور بمفتاح تعديل، وعناوين الاتصال.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه الصفحة عن ملف الإعدادات، بجانب شعار RoamKey على خلفية داكنة
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

يقرأ RoamKey الملف `$XDG_CONFIG_HOME/roamkey/config.toml` عند بدء التشغيل ويحمّل أجهزة الكمبيوتر المدرجة فيه. القيمة الافتراضية لـ `$XDG_CONFIG_HOME` هي `~/.config/`؛ وعلى Windows توجد الإعدادات في `%LOCALAPPDATA%\RoamKey\`. لإنشاء الملف، انسخ المثال أدناه. ويمكن أيضًا ضبط خيارات الاتصال من نافذة الإعدادات.

## مثال على الإعدادات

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

يمكن أن تكون قيمة `position` هي `left` أو `right` أو `top` أو `bottom`.

![يحدّد position في config.toml جهة الكمبيوتر بالنسبة إلى الكمبيوتر الرئيسي: مع left بدلًا من right تكون بطاقته على الجانب الآخر](/media/config-file.webp)

تُسمّى رموز المفاتيح في `release_bind` كما في [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). وهذه الأسماء عرضة للتغيير.

## المفاتيح التي يكتبها RoamKey بنفسه

يُحفظ الترتيب الذي أجريته على لوحة الترتيب في جدول `[arrangement]` فيه `[[arrangement.cell]]` واحد لكل كمبيوتر (`fp` و`x` و`y` و`name` و`os`). يقع الكمبيوتر الرئيسي عند `x = 0, y = 0`. يعيد RoamKey كتابة الجدول كلما تغير الترتيب، ويحتفظ كل كمبيوتر بنسخته الخاصة منه، ويحدّثها الكمبيوتر الرئيسي. لا تعدّله أثناء تشغيل RoamKey: فهذا التغيير لا يسري ويُستبدل.

ويكتب RoamKey أيضًا بعض المفاتيح من تلقاء نفسه عندما تستخدم ميزتي الكمبيوتر الرئيسي والانضمام:

- في المستوى الأعلى: `role` و`owner` و`owner_name` و`require_join_confirm` و`suspended` و`dismissed` و`discover_round` و`declined_rounds` و`handover_to` و`handover_approved` والجدول `[arrangement]`؛
- في الاتصالات التي أنشأها: `fingerprint` و`managed` و`entered` و`cell`.

لا تكتب هذه عادةً بيدك. وهي موصوفة في [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## الإعدادات الافتراضية للمشاركة

لكل اتصال أربعة مفاتيح مشاركة. نص الحافظة والملفات منفصلان: لكل اتجاه مفتاحه الخاص، لكل كمبيوتر.

| المفتاح | أين | المعنى |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | النص الذي تنسخه هنا يذهب إلى هذا الكمبيوتر |
| `clipboard_receive` | `[[clients]]` | النص المنسوخ على هذا الكمبيوتر يُطبَّق هنا |
| `file_send` | `[[clients]]` | الملفات التي تنسخها أو تسحبها هنا يمكن أن تذهب إلى هذا الكمبيوتر |
| `file_receive` | `[[clients]]` | الملفات المنسوخة أو المسحوبة على هذا الكمبيوتر يمكن أن تصل إلى هنا |

المفاتيح الأربعة نفسها موجودة في كل إدخال `[authorized_fingerprints."<fingerprint>"]`. وهناك يعني `*_send` «إلى هذا الكمبيوتر الآخر عبر اتصاله الوارد» ويعني `*_receive` «من هذا الكمبيوتر الآخر». ويوضح [كيف تعمل مزامنة الحافظة](/docs/clipboard-sync/) كيف يعمل الطرفان معًا.

- **الاتصالات الجديدة.** الاتصال الذي تضيفه، والكمبيوتر الذي تخوّله، يبدآن بتفعيل المفاتيح الأربعة كلها. وتعرضها نافذة الإعدادات باسم **مشاركة الحافظة مع الكمبيوتر الآخر** و**قبول الحافظة من الكمبيوتر الآخر** و**إرسال الملفات** و**استلام الملفات**. وتخويل كمبيوتر مخوّل بالفعل يحدّث اسمه فقط؛ وتحتفظ مفاتيحه بقيمها.
- **الإدخالات الموجودة.** يحتفظ الإدخال بالقيم التي له في `config.toml`.
- **الملفات المكتوبة يدويًا.** يُعدّ مفتاح الحافظة المفقود متوقفًا. ويتبع مفتاح الملفات المفقود مفتاح الحافظة في الإدخال نفسه: `file_send` يتبع `clipboard_send`، و`file_receive` يتبع `clipboard_receive`. وفي أول مرة يحفظ فيها RoamKey الملف يكتب مفتاحي الملفات صراحةً، true أو false، فيصبحان مستقلين بعد ذلك. أما الصيغة المختصرة `"<fingerprint>" = "name"` في `authorized_fingerprints` فكل المفاتيح فيها متوقفة.

إيقاف أي مفتاح يسري فورًا ويبقى بعد إعادة التشغيل.

![مفاتيح المشاركة الأربعة لاتصال في نافذة «الإعدادات»: اثنان للحافظة واثنان للملفات، وكلها مفعّلة](/media/window-sharing.en.webp)

## استخدام Command كمفتاح Control على جهاز Mac

على جهاز Mac، لكل عميل صادر مفتاح اختياري هو **استخدام Command كمفتاح Control**. وهو متوقف افتراضيًا. ويفيد عندما يعمل الكمبيوتر الآخر بنظام Windows أو Linux: فتصل Command+C وV وA وZ إلى هناك على أنها Ctrl+C وV وA وZ.

هذا اسم بديل في اتجاه واحد، لا تبديل. يستمر مفتاح Control الفعلي في العمل كمفتاح Control، بينما لا تعمل Command بعد ذلك كمفتاح Super أو Windows في الكمبيوتر الآخر لذلك العميل. وفي الملف، اضبط `command_as_ctrl = true` في إدخال `[[clients]]`. ويُتجاهل المفتاح إذا لم يكن الكمبيوتر المرسِل يعمل بنظام macOS.

## اشتراط مفتاح تعديل للعبور

لكل عميل صادر مفتاح اختياري هو **اشتراط مفتاح تعديل للعبور**. وعندما يكون مفعّلًا، لا يحدث شيء عند التحرك نحو حافة ذلك العميل ما لم يكن مفتاح التعديل المحدد مضغوطًا. ومع ضغط المفتاح يتصرف العبور تمامًا مثل العبور التلقائي. ويعمل المفتاح الأيسر أو الأيمن.

اختر Control أو Alt/Option أو Shift أو Super/Command/Windows في نافذة الإعدادات. وفي الملف، الإعدادات في إدخال `[[clients]]` هي `require_crossing_modifier = true` و`crossing_modifier = "control"` أو `"alt"` أو `"shift"` أو `"super"`. والإعداد الافتراضي متوقف، فيحتفظ العملاء الحاليون بالعبور التلقائي.

في الواجهات الخلفية التي تُبلغ عن مفاتيح التعديل المضغوطة عند الحافة، يتحقق RoamKey من ذلك قبل أن يقفل المؤشر أو يخفيه. فيبقى العبور المحجوب عند حافة الشاشة المحلية دون التقاط وتحرير قصيرين. ويُتخطى هذا الفحص كليًا ما دام المفتاح متوقفًا.

## أجهزة كمبيوتر لها أكثر من عنوان

الكمبيوتر الآخر الذي له أكثر من عنوان، مثل حاسوب محمول متصل بكابل وبشبكة Wi-Fi في الوقت نفسه، يعلن عنوان كل واجهة عبر mDNS. ويكتشفها RoamKey كلها دون أي إعداد. لكن السباق بينها واستخدام أول ما يتصل قد يقع على مسار Wi-Fi بطيء، ولذلك يمكنك الاختيار.

تسرد القائمة المنسدلة **عنوان الاتصال** في نافذة الإعدادات كل مرشح مع عنوان IP ونوع الواجهة (سلكي أو Wi-Fi) وزمن التأخر. يعلن الكمبيوتر الآخر نوع الواجهة؛ ويأتي زمن التأخر من فحص خفيف في الخلفية. وتقدّم القائمة:

- **تلقائي**: سباق بين كل المرشحين، مع تفضيل الواجهة الأساسية المعلنة عبر mDNS. ولا يبدّل من تلقاء نفسه أبدًا.
- **الأسرع** (الافتراضي): يفضّل المرشح الذي يمكن الوصول إليه وله أقل زمن تأخر ويبقى عليه. ولا يبدّل إلا عندما يموت المسار النشط أو يصبح مسار آخر أسرع بكثير لفترة متواصلة. والتبديل يعني إعادة الاتصال، وإعادة الاتصال ترمي المؤشر عائدًا إلى هذا الكمبيوتر. لذلك يمتنع RoamKey عن التبديل لمدة ساعة بعد آخر مرة دخل فيها المؤشر إلى ذلك الكمبيوتر الآخر (إلى أن يُستبدل الاتصال على أي حال)، ويبدّل مرة واحدة على الأكثر كل خمس دقائق لكل كمبيوتر آخر. ويعمل هذا الوضع على أي شبكة دون إعداد.
- **عنوان محدد**: يثبّت الاتصال على عنوان IP ذلك في الشبكة الحالية فقط. ويبقى التثبيت (ولا يوجد تحويل صامت عند الفشل). وهو مرتبط ببصمة للشبكة (عنوان MAC للبوابة الافتراضية)، فلا يؤدي تثبيت أُجري في المنزل إلى كسر الاتصال على شبكة مختلفة. وهناك يعود RoamKey إلى `mode` الأساسي.

يُخزَّن `mode` في إدخال `[[clients]]`. وتُخزَّن التثبيتات لكل شبكة في جدول `network_locks`، مفتاحه بصمة الشبكة، وفيه عناوين IP الرقمية فقط. أما العناوين المكتشفة وزمن التأخر وتسميات الواجهات فهي حالة حية ولا تُخزَّن.
