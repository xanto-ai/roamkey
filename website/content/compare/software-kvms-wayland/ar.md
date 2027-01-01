---
title: ما برامج KVM البرمجية التي تعمل على Wayland؟
description: مقارنة محدثة بين RoamKey وDeskflow وLan Mouse وInput Leap وBarrier على Wayland، مع متطلبات المؤلفات والقيود المعروفة.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: يعرض RoamKey أجهزة Linux وmacOS وWindows مرتبة حول مضيف
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland عائلة من جلسات المؤلفات، لذلك لا يضمن قول «يدعم Wayland» النتيجة نفسها على كل سطح مكتب. يذكر دليل RoamKey العام للإصدار 0.19.2 إصدار GNOME 45 أو أحدث، وKDE Plasma 6.1 أو أحدث، ومعظم مؤلفات wlroots، ومنها Sway 1.8 أو أحدث وHyprland وWayfire. ويسجل الدليل أيضًا قيود X11 وSway وWayfire[^rk].

![يعرض RoamKey جهاز Linux Desk فوق المضيف Studio Mac، مع جهازي Windows على اليسار واليمين وجهاز Mac mini في الأسفل](/media/window-cross.en.webp)

## المقارنة الحالية

يسجل الجدول ما تقوله الصفحة الرسمية لكل مشروع في 2027-01-01. تعني عبارة «غير متحقق منه» أن الصفحة التي فحصناها لم تقدم إجابة واضحة عن ذلك العمود، ولا تعني أن الميزة لا يمكن أن تعمل.

| البرنامج | إدخال Wayland | الشروط أو القيود | الحافظة على Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | نعم | GNOME 45+ وKDE Plasma 6.1+ ومعظم مؤلفات wlroots، ومنها Sway 1.8+ وHyprland وWayfire. يقتصر X11 على الاستقبال. قد تفقد جلسات Sway وبعض جلسات wlroots أحداث مفاتيح التعديل، ويحتاج Wayfire إلى إصدار حديث وإضافة `shortcuts-inhibit`. | غير متحقق منه |
| Deskflow[^deskflow] | نعم | يذكر ملف README أن `libei` و`libportal` يتيحان دعم Wayland. تحتاج حزم Linux إلى `libei` 1.3+ و`libportal` 0.8+، وقد لا تتاح بعض الميزات أو لا تعمل بصورة سليمة. | غير متحقق منه |
| Lan Mouse[^lan] | نعم | تسرد مصفوفتها مؤلفات wlroots وKDE وGNOME. يقتصر X11 على الاستقبال. يحتاج Wayfire إلى إصدار حديث وإضافة `shortcuts-inhibit`، وقد تفقد جلسات wlroots التي تفتقد الواجهة المطلوبة أحداث مفاتيح التعديل. | غير متحقق منه |
| Input Leap[^input] | أضيف في v3.0.0 | تقول ملاحظات الإصدار إن دعم Wayland أضيف، وتحذر من أن XWayland لن يعمل بصورة سليمة. مستودعه مؤرشف[^inputarchive]. | غير متحقق منه |
| Barrier[^barrier] | غير متحقق منه | يصف ملف README دعم Wayland بأنه اهتمام مستقبلي، ويقول إنه حتى أواخر 2021 لم يكن هناك موعد متوقع للإنجاز. | غير متحقق منه |

## ماذا يعني دعم RoamKey لـ Wayland؟

يمكن لـ RoamKey استقبال الإدخال على X11، لكن الدليل العام لا يصف X11 بأنه جلسة إرسال. على سطح مكتب Wayland، يسرد الدليل GNOME 45+ وKDE Plasma 6.1+ ومعظم مؤلفات wlroots ضمن الأنظمة المدعومة. قد تفقد جلسة Sway أو جلسة wlroots أخرى لا تملك دعم `libei` المطلوب في جهة الاستقبال أحداث Control أو Shift أو Alt أو Super عندما لا يستخدم جهاز الإرسال واجهة `layer-shell`. ويحتاج Wayfire إلى إصدار حديث وإضافة `shortcuts-inhibit` في إعداداته[^rk].

يقول الدليل نفسه إن اللوحة وعبور عدة أجهزة وبطاقات الخلفيات لم تُختبر على Linux بعد. افحص هذه الأجزاء على سطح مكتبك حتى إذا كان تمرير المؤشر ولوحة المفاتيح يعمل. سلوك الحافظة على Wayland تحديدًا **غير متحقق منه** في هذه المقارنة.

![تتحكم لوحة مفاتيح وفأرة واحدة في حاسوب Mac محمول وشاشة Windows وطرفية Linux](/media/three-systems.webp)

## كيف تختلف الخيارات الأخرى؟

- يوثق **Deskflow** دعم Wayland عبر `libei` و`libportal`، ويحدد إصدارات مكتبات Linux المطلوبة. ويحذر ملف README أيضًا من أن بعض ميزات Wayland قد لا تتاح أو قد لا تعمل بصورة سليمة[^deskflow].
- ينشر **Lan Mouse** مصفوفة للواجهات الخلفية. وهي تسرد التقاط الإدخال عبر wlroots، و`libei` لـ GNOME وKDE، وبوابة سطح المكتب البعيد لمحاكاة الإدخال. وتظهر واجهة X11 فيه على أنها للاستقبال فقط، كما تتضمن إرشادات Wayfire إضافة `shortcuts-inhibit`[^lan].
- أعلن **Input Leap** دعم Wayland في v3.0.0 مع تحذير XWayland. وبما أن المستودع مؤرشف الآن، افحص الإصدار الذي تنوي تثبيته ولا تفترض وصول إصلاحات لاحقة[^input][^inputarchive].
- ما زال **Barrier** يصف Wayland بأنه عمل مستقبلي في ملف README. ولا تقدم الصفحة قائمة حالية بالمؤلفات المدعومة، لذلك تضع هذه المقارنة إدخال Wayland لديه على أنه **غير متحقق منه**[^barrier].

## أي برنامج تجرب أولًا؟

- إذا كان سطح مكتبك GNOME 45+ أو KDE Plasma 6.1+ أو إحدى مؤلفات wlroots المذكورة، فقارن قيود RoamKey بمصفوفة الواجهات الخلفية في Lan Mouse. يوثق المشروعان مسارات Wayland والشروط الخاصة بالمؤلفة[^rk][^lan].
- إذا أردت إعدادًا يعتمد على `libei` و`libportal`، فإن Deskflow يوثق هذه الاعتماديات ومشكلاته المعروفة على Wayland[^deskflow].
- إذا كان لديك إصدار مبني من Input Leap v3.0.0، فتغطي ملاحظات الإصدار Wayland مع تحذير XWayland. ويجعل أرشيف المستودع من الأفضل فحص الإصدار نفسه بدل افتراض استمرار الصيانة[^input][^inputarchive].
- إذا كان Wayland شرطًا أساسيًا، فلا يقدم ملف README الخاص بـ Barrier مسارًا مدعومًا يمكن الاعتماد عليه اليوم[^barrier].

لا ينقل أي برنامج في هذا الجدول شاشة الحاسوب الآخر. تتشارك البرامج الإدخال عبر الشبكة، لذلك تظل المؤلفة وأذونات التقاط الإدخال على كل حاسوب هي التي تحدد ما يعمل. بالنسبة إلى RoamKey، ثبّت الإصدار العام نفسه على كل حاسوب وابدأ بـ[دليل Linux](/guides/roamkey-on-linux/). وتغطي [مقارنة Mac وWindows](/compare/free-software-kvm-for-mac-and-windows/) زوجًا مختلفًا من الأنظمة.

[^rk]: دليل RoamKey العام للإصدار 0.19.2، دعم أنظمة التشغيل والقيود، <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>.
[^deskflow]: ملف README الخاص بـ Deskflow، أسئلة Wayland الشائعة ومتطلبات Linux، <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: ملف README الخاص بـ Lan Mouse، دعم أنظمة التشغيل ومصفوفة الواجهات الخلفية التفصيلية، <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: ملاحظات إصدار Input Leap v3.0.0، <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: إشعار أرشفة مستودع Input Leap، <https://github.com/input-leap/input-leap>.
[^barrier]: ملف README الخاص بـ Barrier، الأسئلة الشائعة عن Wayland، <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
