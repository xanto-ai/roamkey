---
title: مقارنة بين RoamKey وDeskflow
description: RoamKey وDeskflow كلاهما مجاني ومفتوح المصدر. تقارن هذه الصفحة الأنظمة والحافظة والتشفير والإعداد والصيانة، مع مصادر خاصة بـ Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه المقارنة بجانب شعار RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey وDeskflow كلاهما برنامج مجاني ومفتوح المصدر يشارك لوحة مفاتيح واحدة وماوسًا واحدًا، ويشفّر Deskflow الاتصال افتراضيًا مثل RoamKey[^dreadme]. والفرق الرئيسي هو بين سعة الدعم وسهولة الإعداد. يسرد Deskflow أنظمة أكثر، منها FreeBSD وأجهزة Mac بمعالجات Intel، ويذكر توافقًا شبكيًا مع Input Leap وBarrier وSynergy 1[^dreadme]. أما RoamKey فيعثر على أجهزة الكمبيوتر الأخرى بنفسه وله مثبّتات موقّعة لنظامي macOS وWindows. Deskflow لمن يحتاجون إلى تلك الأنظمة أو ذلك التوافق. وRoamKey لمن لديهم أجهزة Mac وأجهزة Windows وبيئات Linux بـ Wayland ولا يريدون كتابة العناوين.

![RoamKey: ينتقل المؤشر من جهاز Mac إلى كمبيوتر Windows، ويُكتب نص هناك بلوحة المفاتيح نفسها، ثم يعود المؤشر](/media/mac-windows.webp)

## جنبًا إلى جنب

| | RoamKey | Deskflow |
| --- | --- | --- |
| السعر والترخيص | مجاني. GPL-3.0-or-later. بلا فئة مدفوعة. | مجاني ومفتوح المصدر، بموجب GPL-2.0 مع استثناء OpenSSL[^dreadme]. |
| أنظمة التشغيل | مثبّتات لنظام macOS 15 أو أحدث على شرائح Apple وWindows 10 أو أحدث بنظام 64 بت. ويُبنى Linux من الشفرة المصدرية: GNOME 45 أو أحدث، وKDE Plasma 6.1 أو أحدث، ومعظم المُركِّبات المعتمدة على wlroots. وفي X11 يمكن التحكم في كمبيوتر Linux لكنه لا يستطيع التحكم في أجهزة أخرى. | Windows 10 v1809 أو أعلى. macOS 13 أو أعلى لبنيات المشروع الخاصة بشرائح Apple؛ وmacOS 12 أو أعلى لأجهزة Mac بمعالجات Intel أو البنيات المحلية. يحتاج Linux إلى libei 1.3+ وlibportal 0.8+ للخادم والعميل، وQt 6.7+ للواجهة؛ وللأنظمة التي لا تستوفي ذلك يقترح ملف README استخدام Flatpak. FreeBSD مدعوم رسميًا. وWayland مدعوم، مع الملاحظة "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| حساب أو عتاد خاص | لا حساب. الكمبيوتر الرئيسي هو الكمبيوتر المتصل بلوحة المفاتيح والماوس. | لم يتم التحقق. لا تذكر الصفحات التي قرأناها حسابًا ولا عتادًا خاصًا. |
| الحافظة والملفات | نص عادي، حتى 100 MiB في كل نسخة. ملفات ومجلدات على macOS وWindows (جديد على Windows ويحتاج إلى مزيد من الاختبار؛ وغير متوفر على Linux بعد). ولا تُزامَن الصور ولا النص المنسّق. | مشاركة الحافظة مدعومة[^dreadme]. يحدّ أحد الإعدادات حجم الحافظة بالميغابايت، ويوقف إعداد آخر مشاركة الحافظة[^dconfig]. وتسرد ملاحظات الإصدار v1.27.0 دعم الحافظة على Wayland[^d127]. أي الصيغ، مثل النص والصور: لم يتم التحقق. نسخ الملفات أو سحبها: لم يتم التحقق. |
| التشفير | مفعّل دائمًا: DTLS لإدخال لوحة المفاتيح والماوس، وTLS للملفات. ولكل كمبيوتر شهادته الخاصة. | تشفير TLS مفعّل افتراضيًا[^dreadme]. والإعداد `tlsEnabled` قيمته الافتراضية `true`[^dconfig]. |
| الإعداد | افتح RoamKey على كل كمبيوتر وانقر **جعل هذا الكمبيوتر رئيسيًا** على الكمبيوتر المتصل بلوحة المفاتيح والماوس. تُكتشف الأجهزة الأخرى تلقائيًا؛ اسحب كلًا منها إلى الترتيب. المثبّتات موقّعة، وتطبيق macOS موثَّق (notarized) لدى Apple. | واجهة وملف إعدادات بنص عادي؛ ويُعطى العميل عنوان IP أو اسم مضيف الخادم[^dconfig]. لا اكتشاف تلقائي، والمشروع لا ينوي تطويره، بحسب صفحة ويكي موسومة بأنها دقيقة حتى أكتوبر 2024[^forks]. ويمكن تشغيله من سطر الأوامر دون الواجهة[^dwiki]. ويقول ملف README إن macOS يُبلغ عن التطبيقات غير الموقّعة بأنها تالفة، لأن المشروع لا يستخدم شهادة Apple للتوثيق، وإن Windows يحتاج إلى تثبيت Microsoft Visual C++ Redistributable بصورة منفصلة[^dreadme]. ترتيب أجهزة الكمبيوتر بالسحب: لم يتم التحقق. |
| الصيانة | الإصدار 0.19.2، صدر في 2026-12-25. أما أول إصدار علني فكان 0.19.0، في 2026-12-22. ولا يحدّث RoamKey نفسه بنفسه. | آخر إصدار v1.27.0، نُشر في 2026-10-01[^dlatest]. وبنية تجريبية مستمرة، "Continuous v1.27.0.38"، مؤرخة 2026-12-23[^dreleases]. والمستودع غير مؤرشف، وآخر دفع (push) فيه في 2026-12-23[^drepo]. |

## متى يكون Deskflow هو الخيار الأفضل

- **تحتاج إلى نظام لا يغطيه RoamKey.** يذكر Deskflow أنظمة Windows وmacOS وLinux والأنظمة المشتقة من BSD، ويدعم FreeBSD رسميًا، ويدعم أجهزة Mac بمعالجات Intel ابتداءً من macOS 12[^dreadme]. أما RoamKey فله مثبّتات لأجهزة Mac بشرائح Apple وWindows بنظام 64 بت فقط.
- **بعض أجهزتك تعمل عليها برامج ذات صلة.** Deskflow ابتداءً من v1.17.0.96 متوافق شبكيًا مع Input Leap وBarrier وSynergy 1؛ وSynergy 3 غير متوافق بعد[^dreadme]. أما مع RoamKey فيجب أن يعمل RoamKey على كل كمبيوتر.
- **لا تريد البناء من الشفرة المصدرية على Linux.** للأنظمة التي لا تستوفي متطلبات مكتباته، يقترح ملف README الخاص بـ Deskflow استخدام Flatpak[^dreadme]. ولا توجد حزمة Linux لـ RoamKey بعد.
- **تريد ضبط حد الحافظة بنفسك.** لدى Deskflow إعداد لحد حجم الحافظة، يُحسب بالميغابايت[^dconfig]. وفي RoamKey حد النص ثابت عند 100 MiB في كل نسخة، والنص الأطول لا يُرسل.
- **تقدّر التاريخ الطويل.** أُنشئ Deskflow أول مرة باسم Synergy في 2001 على يد Chris Schoeneman[^dreadme]. وهو المشروع الأصلي الرسمي لـ Synergy، التي ترعاه بالمساهمة بالشفرة وبالدعم المالي[^drel].

## متى يكون RoamKey هو الخيار الأفضل

- **لا تريد كتابة العناوين.** في RoamKey يعثر الكمبيوتر الرئيسي على أجهزة الكمبيوتر الأخرى على الشبكة المحلية بنفسه، ولا يحصل الكمبيوتر الجديد على شيء إلى أن تسحبه إلى الترتيب. أما Deskflow فلا اكتشاف تلقائي فيه بحسب الويكي الخاص به[^forks].
- **تريد مثبّتات تُفتح دون خطوات إضافية.** تطبيق RoamKey لنظام macOS موقّع بـ Developer ID وموثَّق لدى Apple، ومثبّت Windows موقّع ولا يحتاج إلى صلاحيات المسؤول. وبالنسبة إلى Deskflow، راجع ملاحظات التوثيق وMicrosoft Visual C++ Redistributable في ملف README الخاص به[^dreadme].
- **أجهزة Linux لديك تعمل بـ Wayland.** يمكن لـ RoamKey أن يتحكم وأن يُتحكَّم فيه تحت Wayland على GNOME 45 أو أحدث وKDE Plasma 6.1 أو أحدث ومعظم المُركِّبات المعتمدة على wlroots، ويعمل نص الحافظة هناك. ويقول ملف README الخاص بـ Deskflow إن Wayland مدعوم وإن بعض الميزات قد تكون غير متوفرة أو معطلة على Wayland[^dreadme]. ولدى RoamKey حدوده الخاصة على Linux: لا نسخ للملفات بعد، ولم يُختبر هناك النص الطويل ولا ترتيب عدة أجهزة كمبيوتر.

![RoamKey: نافذة الكمبيوتر الرئيسي مع كمبيوتر متصل واحد على لوحة الترتيب، وتحتها بطاقتا كمبيوترين جديدين بانتظار الإضافة](/media/window-allow.en.webp)

## كيف تنتقل

يُعدّ Deskflow بخادم وعملاء، ويُعطى كل عميل عنوان الخادم[^dconfig]. وليس في RoamKey عناوين تُدخل: أنت تختار الكمبيوتر الرئيسي، وهو الكمبيوتر المتصل بلوحة المفاتيح والماوس، فيعثر على البقية.

1. ثبّت RoamKey على كل كمبيوتر، من [صفحة التنزيل](/download/) أو، على Linux، [بالبناء من الشفرة المصدرية](/docs/building-from-source/).
2. اتبع [البدء](/docs/getting-started/): **جعل هذا الكمبيوتر رئيسيًا**، ثم اسحب الأجهزة الأخرى إلى الترتيب.

إذا لم يُعثر على كمبيوتر، يمكن لـ RoamKey أيضًا إضافته بعنوان IP؛ راجع [إضافة كمبيوتر](/docs/adding-a-computer/). أما البرامج الأخرى ففي [النظرة العامة](/compare/software-kvm-overview/).

[^dreadme]: مستودع Deskflow، ملف README، <https://github.com/deskflow/deskflow>.
[^dconfig]: مستودع Deskflow، وثائق الإعدادات، <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow، ملاحظات إصدار v1.27.0، <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: ويكي Deskflow، "Project Forks"، <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: ويكي Deskflow، الصفحة الرئيسية، <https://github.com/deskflow/deskflow/wiki>.
[^drel]: ويكي Deskflow، "Relationship with Synergy"، <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: واجهة GitHub، آخر إصدار من Deskflow، <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: واجهة GitHub، إصدارات Deskflow، <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: واجهة GitHub، مستودع Deskflow، <https://api.github.com/repos/deskflow/deskflow>.
