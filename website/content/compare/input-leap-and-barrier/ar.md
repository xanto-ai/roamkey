---
title: مقارنة بين RoamKey وInput Leap وBarrier
description: Input Leap مؤرشف وBarrier لم يعد يُصان. ما الذي يغطيه البرنامجان، مع مصدر لكل عبارة، وما الذي يفعله RoamKey بطريقة مختلفة.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه المقارنة بجانب شعار RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier وInput Leap برنامجان مجانيان ومفتوحا المصدر من العائلة نفسها: تفرّع Barrier عن الشفرة المصدرية لـ Synergy 1.9[^breadme]، وInput Leap تفرّع عن Barrier على يد من كانوا يصونون Barrier[^ilreadme]. والفرق الرئيسي عن RoamKey اليوم هو الصيانة. فقد أُرشف مستودع Input Leap في 26 يوليو 2026 وأصبح للقراءة فقط[^ilreadme]، وتقول ملاحظات Barrier v2.4.0 إن Barrier لم يعد يُصان[^b240]. ويبقى كلاهما خيارًا لمن يشغّلونهما بالفعل أو لمن لديهم أنظمة لا تغطيها البرامج الأحدث. أما RoamKey فلمن يُعدّون شيئًا جديدًا على أجهزة Mac وأجهزة Windows وبيئات Linux بـ Wayland الحالية.

![RoamKey: ثلاثة أجهزة كمبيوتر بثلاث لوحات مفاتيح وثلاثة أجهزة ماوس؛ تغادر مجموعتان المكتب، وتكفي مجموعة واحدة للأجهزة الثلاثة](/media/one-desk.webp)

## جنبًا إلى جنب

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| السعر والترخيص | مجاني. GPL-3.0-or-later. | مجاني ومفتوح المصدر. ملف الترخيص هو GNU GPL الإصدار 2 مع استثناء يسمح باستخدام OpenSSL[^illicense]. | مجاني ومفتوح المصدر. ملف الترخيص هو GNU GPL الإصدار 2 مع استثناء OpenSSL[^blicense]. |
| أنظمة التشغيل | مثبّتات لنظام macOS 15 أو أحدث على شرائح Apple وWindows 10 أو أحدث بنظام 64 بت. ويُبنى Linux من الشفرة المصدرية، لبيئات Wayland؛ وفي X11 يمكن التحكم في كمبيوتر Linux لكنه لا يستطيع التحكم في أجهزة أخرى. | Windows 10 و11؛ وmacOS 10.12 وما بعده؛ وLinux؛ وFreeBSD؛ وOpenBSD. لا Windows بنظام 32 بت[^ilreadme]. وجاء دعم Wayland مع v3.0.0، مع الملاحظة أن XWayland لن يعمل بصورة صحيحة[^il300]. | Windows 7 و8 و8.1 و10 و11؛ وmacOS، حيث تتطلب الواجهة 10.12 Sierra أو أحدث؛ وLinux؛ وFreeBSD؛ وOpenBSD. لا Windows بنظام 32 بت. وWayland غير مدعوم: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| حساب أو عتاد خاص | لا حساب. الكمبيوتر الرئيسي هو الكمبيوتر المتصل بلوحة المفاتيح والماوس. | لم يتم التحقق. لا تذكر الصفحات التي قرأناها أيًّا منهما. | لم يتم التحقق. لا تذكر الصفحات التي قرأناها أيًّا منهما. |
| الحافظة والملفات | نص عادي، حتى 100 MiB في كل نسخة. ملفات ومجلدات على macOS وWindows (جديد على Windows ويحتاج إلى مزيد من الاختبار؛ وغير متوفر على Linux بعد). ولا تُزامَن الصور ولا النص المنسّق. | مشاركة الحافظة مدعومة، لكن ليس حاليًا على Linux مع Wayland. والسحب والإفلات لا يعمل على Linux[^ilreadme]. وأضاف v3.0.0 حدًا لحجم الحافظة، وتحويلًا في X11 عند نسخ صور png وtiff وjpg وwebp ولصقها[^il300]. | مشاركة الحافظة مدعومة. والسحب والإفلات لا يعمل على Linux[^breadme]. وأضاف v2.4.0 الخيار `--drop-target`، الذي "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| التشفير | مفعّل دائمًا: DTLS لإدخال لوحة المفاتيح والماوس، وTLS للملفات. | لم يتم التحقق. لا يذكر ملف README ولا ملاحظات الإصدار التي قرأناها ما إذا كان التشفير مفعّلًا افتراضيًا. | منذ v2.4.0 أصبح التشفير هو الافتراضي في سطر الأوامر: صار `--enable-crypto` هو الافتراضي ويوقفه `--disable-crypto`. وتُؤكَّد اتصالات SSL ببصمات SHA256. والتحقق من هوية العملاء متوقف افتراضيًا[^b240]. |
| الإعداد | افتح RoamKey على كل كمبيوتر وانقر **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس. تُكتشف الأجهزة الأخرى تلقائيًا؛ اسحب كلًا منها إلى الترتيب، إلى المكان الذي يقف فيه على مكتبك. | على الخادم اسحب شاشة جديدة إلى الشبكة؛ ويجب أن تتطابق أسماء الشاشات تمامًا، بما في ذلك الأحرف الكبيرة والصغيرة. وعلى العميل أدخل عنوان IP للخادم، أو استخدم Bonjour أو الإعداد التلقائي عند الطلب. ويحمّل `--config` ملف إعدادات[^ilreadme]. | الخطوات نفسها: شاشات تُسحب إلى شبكة على الخادم، وعنوان IP للخادم أو الإعداد التلقائي عبر Bonjour على العميل، و`--config` لملف إعدادات[^breadme]. |
| الصيانة | الإصدار 0.19.2، صدر في 2026-12-25. أما أول إصدار علني فكان 0.19.0، في 2026-12-22. | تقول صفحة المستودع: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] آخر إصدار v3.0.3، نُشر في 2025-06-13[^illatest]. وآخر إيداع (commit) على الفرع الافتراضي: 2025-11-27[^ilcommits]. | تقول ملاحظات v2.4.0: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] آخر إصدار v2.4.0، نُشر في 2021-11-01[^blatest]. وآخر إيداع على الفرع الافتراضي: 2022-02-04[^bcommits]. والمستودع نفسه غير مؤرشف[^brepo]. |

## متى يكون Input Leap أو Barrier هو الخيار الأفضل

- **يعملان معك بالفعل.** إذا كان إعدادك يعمل اليوم، فلا شيء يفرض التغيير. وقبل أن تعتمد على أيٍّ منهما لسنوات قادمة، اقرأ إشعار الأرشفة الخاص بـ Input Leap[^ilreadme] وملاحظة الصيانة الخاصة بـ Barrier[^b240] المقتبستين في الجدول.
- **لديك نظام قديم.** يسرد Barrier أنظمة Windows 7 و8 و8.1[^breadme]، ويسرد Input Leap نظام macOS 10.12 وما بعده[^ilreadme]. أما مثبّتات RoamKey فتتطلب Windows 10 أو أحدث بنظام 64 بت، أو macOS 15 أو أحدث على Apple silicon.
- **تستخدم FreeBSD أو OpenBSD.** كلا البرنامجين يسردهما[^ilreadme][^breadme]. أما RoamKey فيغطي macOS وWindows وLinux.
- **تريد حزمة من توزيعتك.** يشير ملف README الخاص بـ Barrier إلى قائمة بحزم في توزيعات كثيرة[^breadme]. ولا توجد حزمة Linux لـ RoamKey بعد، ويُبنى من الشفرة المصدرية.
- **تنسخ صورًا في X11.** أضاف Input Leap v3.0.0 تحويلًا لصور png وtiff وjpg وwebp في الحافظة تحت X11[^il300]. أما RoamKey فيزامن النص العادي والملفات، لا الصور.

## متى يكون RoamKey هو الخيار الأفضل

- **تريد برنامجًا له إصدار حديث.** صدر RoamKey 0.19.2 في 2026-12-25. ولمعرفة حال Input Leap وBarrier، راجع صف الصيانة أعلاه[^ilreadme][^b240].
- **سطح مكتب Linux لديك يعمل بـ Wayland.** يمكن لـ RoamKey أن يتحكم وأن يُتحكَّم فيه تحت Wayland على GNOME 45 أو أحدث وKDE Plasma 6.1 أو أحدث ومعظم المُركِّبات المعتمدة على wlroots، ويعمل نص الحافظة على Linux. أما Barrier فلا يدعم Wayland[^breadme]، وInput Leap لا يشارك الحافظة حاليًا على Linux مع Wayland[^ilreadme].
- **لا تريد كتابة أسماء الشاشات والعناوين.** في RoamKey يعثر الكمبيوتر الرئيسي على أجهزة الكمبيوتر الأخرى على الشبكة المحلية بنفسه. ولا يحصل الكمبيوتر الجديد على شيء إلى أن تسحبه إلى الترتيب.
- **تنسخ ملفات بين Mac وجهاز Windows.** ينسخ RoamKey الملفات والمجلدات بين macOS وWindows؛ وهذا جديد على Windows ويحتاج إلى مزيد من الاختبار. راجع [نسخ الملفات](/docs/copying-files/).
- **تريد تشفيرًا بلا مفتاح.** يشفّر RoamKey دائمًا إدخال لوحة المفاتيح والماوس بـ DTLS والملفات بـ TLS. ويصف [التشفير](/docs/encryption/) مما يحمي ذلك.

## كيف تنتقل

إذا أردت البقاء قريبًا مما لديك، فانظر إلى Deskflow أولًا: يذكر ملف README الخاص به أن Deskflow ابتداءً من v1.17.0.96 متوافق شبكيًا مع Input Leap وBarrier[^dreadme]. راجع [مقارنة بين RoamKey وDeskflow](/compare/deskflow/).

مع RoamKey يجب أن يعمل RoamKey على كل كمبيوتر، ولذلك تتغير كل الأجهزة معًا:

1. ثبّت RoamKey على كل كمبيوتر من [صفحة التنزيل](/download/).
2. انقر **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس، ثم اسحب كل جهاز من الأجهزة الأخرى إلى الترتيب. تجد التفاصيل في [البدء](/docs/getting-started/).

لا حاجة إلى أسماء الشاشات: يظهر كل كمبيوتر باسمه. وكل البرامج في [النظرة العامة](/compare/software-kvm-overview/).

![RoamKey: ثلاثة أجهزة كمبيوتر جنبًا إلى جنب على اللوحة، لكل منها اسمه، والكمبيوتر الرئيسي في الوسط](/media/window-three.en.webp)

[^ilreadme]: مستودع Input Leap، ملف README وإشعار الأرشفة، <https://github.com/input-leap/input-leap>.
[^illicense]: مستودع Input Leap، ملف الترخيص، <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap، ملاحظات إصدار v3.0.0، <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: واجهة GitHub، آخر إصدار من Input Leap، <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: واجهة GitHub، إيداعات Input Leap، <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: مستودع Barrier، ملف README، <https://github.com/debauchee/barrier>.
[^blicense]: مستودع Barrier، ملف الترخيص، <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier، ملاحظات إصدار v2.4.0، <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: واجهة GitHub، آخر إصدار من Barrier، <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: واجهة GitHub، إيداعات Barrier، <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: واجهة GitHub، مستودع Barrier، <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: مستودع Deskflow، ملف README، <https://github.com/deskflow/deskflow>.
