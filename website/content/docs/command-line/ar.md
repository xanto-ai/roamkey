---
title: شغّل RoamKey من سطر الأوامر أو كخدمة في الخلفية
description: أوامر roamkey للنافذة وواجهة سطر الأوامر ووضع الخدمة، ومنافذ جدار الحماية، وخدمة systemd، وأين توجد السجلات.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه الصفحة عن سطر الأوامر، بجانب شعار RoamKey على خلفية داكنة
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

تشغيل `roamkey` يفتح النافذة. و`roamkey cli` يتيح الوصول إلى أوامر واجهة سطر الأوامر، و`roamkey daemon` يُبقي RoamKey يعمل في الخلفية دون نافذة، مثلًا كخدمة systemd. ويكتب RoamKey سجله دائمًا في ملف، فيوجد سجل حتى لو بدأ التشغيل دون طرفية.

## فتح النافذة

افتراضيًا تُفتح الواجهة الرسومية GTK عند تشغيل `roamkey`. والخطوات بعد ذلك في [كيف تُعدّ RoamKey](/docs/getting-started/): افتح RoamKey على كل كمبيوتر، واضغط **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس، واسحب كل كمبيوتر تعرفه من قسم **أجهزة كمبيوتر بانتظار الإضافة** إلى الترتيب.

إذا تعذّر على الاكتشاف العثور على كمبيوتر، فأضفه بعنوان IP في **الإعدادات**؛ راجع [إضافة كمبيوتر](/docs/adding-a-computer/#add-a-computer-by-ip-address). ويمكن حفظ البصمات المخوّلة في ملف الإعدادات؛ راجع [ملف الإعدادات](/docs/configuration/).

للبدء دون النافذة الرئيسية، شغّل `roamkey --hidden`؛ راجع [الفتح عند تسجيل الدخول](/docs/installation/#launch-at-login).

## واجهة سطر الأوامر

مرّر `cli` وسيطًا للوصول إلى واجهة سطر الأوامر. لعرض الأوامر المتاحة:

```sh
roamkey cli help
```

![ثلاثة أوامر مكتوبة في الطرفية: roamkey cli help، وroamkey firewall، وroamkey daemon](/media/terminal-commands.webp)

لمعرفة كيفية استخدام أمر محدد:

```sh
roamkey cli <cmd> help
```

لا يوجد في سطر الأوامر ما يقابل إضافة كمبيوتر جديد أو استبعاده؛ يجري ذلك في نافذة الكمبيوتر الرئيسي.

حد معروف: على Windows قد يضيع أمر مُرسَل بـ `roamkey cli`.

## وضع الخدمة

يمكن تشغيل RoamKey في وضع الخدمة (daemon) ليبقى يعمل في الخلفية، مثلًا في خدمة systemd. استخدم الأمر الفرعي `daemon`:

```sh
roamkey daemon
```

## على Windows

`roamkey.exe` تطبيق رسومي، فلا يطبع في الطرفية إلا عندما تعطيه شيئًا ليفعله: `roamkey.exe cli list` أو `roamkey.exe --help` أو `roamkey.exe daemon`. أما كتابة `roamkey.exe` وحده في موجّه الأوامر فتبقيه صامتًا ومنفصلًا، فلا يؤدي إغلاق تلك الطرفية إلى إغلاق التطبيق. اضبط `ROAMKEY_LOG_LEVEL` (مثلًا على `debug`) ليكتب التشغيل الرسومي سجله في الطرفية رغم ذلك.

وكما في أي برنامج رسومي على Windows، يعود موجّه الأوامر فورًا ولا ينتظر انتهاء الأمر.

عند تشغيل `roamkey daemon` وحده، لا تظهر إشعارات Windows، لأنها بالونات في منطقة الإشعارات تخص تطبيق RoamKey.

## جدار الحماية والمنافذ

إذا بقي كمبيوتر لا يظهر، فتأكد من أن المنفذ `4252` عبر UDP (أو المنفذ الذي اخترته) مفتوح في جدار الحماية. ونسخ الملفات والنصوص الطويلة بين أجهزة الكمبيوتر يحتاج أيضًا إلى فتح رقم المنفذ نفسه عبر TCP. ويحتاج الاكتشاف التلقائي كذلك إلى مرور البث المتعدد (mDNS) على الشبكة المحلية.

على Windows يضيف RoamKey قاعدة جدار الحماية بنفسه؛ راجع [تثبيت RoamKey](/docs/installation/#windows). وعلى Linux شغّل `sudo roamkey firewall`. مع ufw أو firewalld يضيف القاعدة بنفسه؛ ومع nftables أو iptables يطبع الأمر فقط، وتشغّله أنت بنفسك. وهو يفتح UDP فقط. وللنصوص الطويلة، اسمح بنفسك أيضًا برقم المنفذ نفسه عبر TCP.

## خدمة systemd

لبدء RoamKey تلقائيًا مع جلسة رسومية، استخدم [ملف خدمة systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) من الشفرة المصدرية. انسخ الملف إلى `~/.config/systemd/user/` وفعّل الخدمة:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

تأكد من أن `ExecStart=/usr/bin/roamkey daemon` في الملف يشير إلى الملف التنفيذي `roamkey` الفعلي. غيّره إذا لم يكن الملف التنفيذي تحت `/usr/bin`، مثلًا عندما ثبّته يدويًا.

اختيار **إنهاء RoamKey** من أيقونة منطقة الإشعارات على Linux يوقف خدمة المستخدم العاملة دون تعطيلها. ولذلك تبدأ الخدمة المفعّلة من جديد تلقائيًا مع الجلسة الرسومية التالية.

## السجلات

يكتب RoamKey سجله دائمًا في ملف إضافة إلى stderr. فيوجد سجل يمكن فحصه حتى لو بدأ التطبيق من Dock أو Finder أو عنصر تسجيل الدخول أو قائمة ابدأ، حيث يُهمل stderr.

| النظام | المجلد |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (الافتراضي `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

تكتب خدمة الخلفية `roamkey.log` وتكتب النافذة `roamkey-gui.log`. يُدوَّر كل ملف عند 20 MiB ويحتفظ بثلاثة أجيال أقدم (`roamkey.log.1` هو الأحدث)، فلا تستخدم السجلات أكثر من نحو 160 MiB في المجموع. وتذهب الأعطال إلى `panic.log` في المجلد نفسه؛ وعلى Windows هو `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

متغيران في البيئة يغيّران ذلك:

- `ROAMKEY_LOG_LEVEL` يضبط المرشّح، بصيغة `env_logger`. والافتراضي `info`، إضافة إلى `debug` للشفرة التي تتولى عبور الحافة وتسليم الدور (`roamkey::capture` و`roamkey::emulation` و`roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` يوقف الملف ويكتب السجل في stderr فقط.
