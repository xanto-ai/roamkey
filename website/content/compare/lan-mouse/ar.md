---
title: مقارنة بين RoamKey وLan Mouse
description: RoamKey نسخة معدّلة من Mousehop، وهو تفرّع عن Lan Mouse. ما الذي يشترك فيه البرنامجان، وأين يختلفان، وأيهما يناسب أي مكتب.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه المقارنة بجانب شعار RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

يشترك RoamKey وLan Mouse في الجذور: فـ RoamKey نسخة معدّلة من Mousehop، وهو نفسه تفرّع عن lan-mouse[^roamkey]. وRoamKey غير تابع لأي من المشروعين ولا يحظى بتأييدهما، ولا يستطيع الاتصال بهما. والفرق الرئيسي هو ما أُضيف فوق الأساس. يعثر RoamKey على أجهزة الكمبيوتر بنفسه، ويرتب أي عدد منها على لوحة، ويزامن نص الحافظة والملفات؛ أما Lan Mouse فله حزم في عدة توزيعات Linux ولا يدعم الحافظة بعد[^lmreadme]. Lan Mouse لمن يريدون المشروع الأصلي، وخاصة على Linux. وRoamKey للمكاتب المختلطة من أجهزة Mac وأجهزة Windows التي تحتاج أيضًا إلى النسخ واللصق.

## ما يشترك فيه البرنامجان

كلاهما برنامج حر بموجب GPL، الإصدار 3[^lmlicense]. وكلاهما يشفّر إدخال لوحة المفاتيح والماوس بـ DTLS، ويحمل README الخاص بـ Lan Mouse الملاحظة نفسها الواردة في دليل RoamKey: لا توجد حاليًا أي إجراءات تخفيف ضد هجمات القنوات الجانبية الزمنية[^lmreadme]. وكلاهما يسرد بيئات سطح مكتب Linux نفسها، وفي كليهما لا يكون كمبيوتر Linux تحت X11 إلا في جهة الاستلام[^lmreadme]. ولكليهما واجهة سطر أوامر ووضع خلفية[^lmreadme].

## جنبًا إلى جنب

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| السعر والترخيص | مجاني. GPL-3.0-or-later. | مجاني ومفتوح المصدر. ملف الترخيص هو GNU GPL الإصدار 3[^lmlicense]، وينص `Cargo.toml` على `GPL-3.0-or-later`[^lmcargo]. |
| أنظمة التشغيل | مثبّتات لنظام macOS 15 أو أحدث على شرائح Apple وWindows 10 أو أحدث بنظام 64 بت. ويُبنى Linux من الشفرة المصدرية: GNOME 45 أو أحدث، وKDE Plasma 6.1 أو أحدث، ومعظم المُركِّبات المعتمدة على wlroots. وفي X11 يمكن التحكم في كمبيوتر Linux لكنه لا يستطيع التحكم في أجهزة أخرى. | GNOME >= 45؛ وKDE Plasma >= 6.1؛ ومعظم المُركِّبات المعتمدة على wlroots، ومنها Sway (>= 1.8) وHyprland وWayfire؛ وWindows؛ وmacOS. في X11 محاكاة الإدخال فقط، فلا يكون إلا في جهة الاستلام. ويقول README إن تطبيق macOS غير موثَّق (notarized) لدى Apple. ويذكر أيضًا تطبيقًا تجريبيًا لإثبات الفكرة لنظامي Android وiOS من مؤلف آخر، يمكن استخدامه جهاز تحكم عن بعد[^lmreadme]. أدنى إصدارات Windows وmacOS: لم يتم التحقق. |
| حساب أو عتاد خاص | لا حساب. الكمبيوتر الرئيسي هو الكمبيوتر المتصل بلوحة المفاتيح والماوس. | هل يلزم حساب: لم يتم التحقق. يُعدّ الاتصال بتخويل بصمة شهادة الكمبيوتر الآخر، بـ **Authorize** في الواجهة[^lmreadme]. |
| الحافظة والملفات | نص عادي، حتى 4 KiB في كل نسخة. ملفات ومجلدات على macOS وWindows (جديد على Windows ويحتاج إلى مزيد من الاختبار؛ وغير متوفر على Linux بعد). ولا تُزامَن الصور ولا النص المنسّق. | الحافظة غير مدعومة بعد: "Clipboard support" بند مفتوح في خارطة الطريق في README[^lmreadme]. نقل الملفات: لم يتم التحقق؛ ولا يذكره README. |
| التشفير | مفعّل دائمًا: DTLS لإدخال لوحة المفاتيح والماوس، وTLS للملفات. | كل حركة الشبكة مشفّرة، بتنفيذ DTLS من WebRTC.rs[^lmreadme]. |
| الإعداد | انقر **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس. تُكتشف الأجهزة الأخرى تلقائيًا؛ انقر **السماح** على كل منها. اسحب البطاقات إلى أي جهة، وبأي عدد. وإضافة كمبيوتر بعنوان IP هي الحل البديل. | في الواجهة انقر **Add** وأدخل اسم مضيف الكمبيوتر الآخر؛ ويخوّل الكمبيوتر المستلِم البصمة. وفي ملف إعدادات، `$XDG_CONFIG_HOME/lan-mouse/config.toml`، المواضع يسار ويمين وأعلى وأسفل. وتوجد واجهة سطر أوامر ووضع خلفية، `lan-mouse daemon`. ويجب فتح المنفذ UDP 4242، أو المنفذ الذي تختاره، في جدار الحماية[^lmreadme]. الاكتشاف التلقائي: لم يتم التحقق. |
| الصيانة | الإصدار 0.19.0، الذي صدر في 2026-12-22، هو أول إصدار علني. | في 2026-12-24 الساعة 15:23 بالتوقيت العالمي المنسق (UTC)، كان آخر إصدار على GitHub هو v0.11.0، نُشر في 2026-06-12[^lmlatest]؛ وكان الذي قبله، v0.10.0، في 2024-11-07[^lmreleases]. وفي المستودع أيضًا وسم v0.12.0[^lmtags]، على إيداع بتاريخ 2026-12-24، الساعة 12:48 UTC، برسالة "chore: Release"[^lmcommits]، وعرض crates.io الإصدار 0.12.0 بوصفه أحدث إصدار مستقر[^lmcrates]. وفي ذلك الوقت لم تكن قائمة الإصدارات على GitHub تتضمن v0.12.0[^lmreleases]. والمستودع غير مؤرشف، وآخر دفع (push) فيه في 2026-12-24[^lmrepo]. |

## متى يكون Lan Mouse هو الخيار الأفضل

- **تريد حزمة لنظام Linux.** Lan Mouse موجود في مستودع Arch الرسمي، وفي nixpkgs، وفي مستودع Terra لنظام Fedora، ويمكن تثبيته على Windows بـ winget[^lmreadme]. ولا توجد حزمة Linux لـ RoamKey بعد، ويُبنى من الشفرة المصدرية.
- **Linux هو نظامك الرئيسي.** يغطي Lan Mouse بيئات Linux كثيرة، وخاصة المُركِّبات المعتمدة على wlroots مثل Sway وHyprland، ويصف README خدمة systemd[^lmreadme]. ويسرد RoamKey بيئات سطح المكتب نفسها، لكن لأجزائه الأحدث حدودًا هناك: نسخ الملفات غير مدعوم على Linux بعد، وترتيب عدة أجهزة كمبيوتر لم يُختبر على Linux.
- **تريد المشروع الأصلي.** Lan Mouse هو المكان الذي بدأت فيه هذه الشفرة، وفي مستودعه وسم جديد، v0.12.0، على إيداع من يوم التحقق[^lmtags][^lmcommits]. وRoamKey موجود بفضل ذلك العمل.
- **لا تحتاج إلى حافظة مشتركة.** إذا كان كل ما تريده هو تحريك المؤشر والكتابة، فإن Lan Mouse يفعل ذلك مع تشفير كل الحركة على الشبكة[^lmreadme].

## متى يكون RoamKey هو الخيار الأفضل

- **تريد النسخ واللصق بين أجهزة الكمبيوتر.** يزامن RoamKey نص الحافظة، حتى 4 KiB في كل نسخة، وينسخ الملفات والمجلدات بين macOS وWindows. أما في Lan Mouse فدعم الحافظة لا يزال بندًا مفتوحًا في خارطة الطريق[^lmreadme].
- **لا تريد كتابة أسماء المضيفين.** في RoamKey يعثر الكمبيوتر الرئيسي على أجهزة الكمبيوتر الأخرى على الشبكة المحلية بنفسه، ولا يحصل الكمبيوتر الجديد على شيء إلى أن تنقر **السماح**.
- **تريد وضع أجهزة الكمبيوتر بحرية.** لدى RoamKey لوحة تسحب عليها البطاقات إلى أي جهة، ويمكن للمؤشر أن يعبر عدة أجهزة على التوالي. أما ملف إعدادات Lan Mouse ففيه أربعة مواضع: يسار ويمين وأعلى وأسفل[^lmreadme].
- **تستخدم جهاز Mac.** تطبيق RoamKey لنظام macOS موقّع بـ Developer ID وموثَّق لدى Apple. ويقول README الخاص بـ Lan Mouse إن تطبيقه لـ macOS غير موثَّق[^lmreadme].
- **تريد الواجهة بلغتك.** يتوفر RoamKey بـ 18 لغة ويتبدل بينها دون إعادة تشغيل.

## كيف تنتقل

لا يستطيع RoamKey الاتصال بـ lan-mouse، ولذلك تتغير كل الأجهزة في الوقت نفسه[^roamkey].

1. ثبّت RoamKey على كل أجهزة الكمبيوتر: تجد المثبّتات في [صفحة التنزيل](/download/)، ويغطي [البناء من الشفرة المصدرية](/docs/building-from-source/) نظام Linux.
2. انقر **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس، ثم **السماح** على كل جهاز من الأجهزة الأخرى؛ راجع [البدء](/docs/getting-started/).

يستخدم RoamKey منفذه الخاص، 4252 افتراضيًا: UDP للإدخال، والرقم نفسه عبر TCP للملفات. تحقق من قاعدة جدار الحماية إذا أنشأتها يدويًا. ويغطي [RoamKey على Linux](/guides/roamkey-on-linux/) نظام Linux بمزيد من التفصيل، وفي [النظرة العامة](/compare/software-kvm-overview/) البرامج الأخرى.

[^roamkey]: ملف README الخاص بـ RoamKey للإصدار 0.19.0، قسم "Credits and license"، <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: مستودع Lan Mouse، ملف README، <https://github.com/feschber/lan-mouse>.
[^lmlicense]: مستودع Lan Mouse، ملف الترخيص، <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: مستودع Lan Mouse، `Cargo.toml`، <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: واجهة GitHub، آخر إصدار من Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: واجهة GitHub، إصدارات Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: واجهة GitHub، وسوم Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: واجهة GitHub، إيداعات Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: واجهة crates.io، الحزمة lan-mouse، <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: واجهة GitHub، مستودع Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse>.
