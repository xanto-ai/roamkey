---
title: برامج KVM البرمجية المجانية التي تعمل بين Mac وكمبيوتر Windows
description: أي البرامج المجانية تشارك لوحة مفاتيح وماوسًا واحدًا بين Mac وكمبيوتر Windows، وماذا ينسخ كل منها وماذا يشفّر، وأي الأسماء تخرج من القائمة، مع المصادر.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: عنوان هذه المقارنة بجانب شعار RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey وDeskflow[^dreadme] وLan Mouse[^lmreadme] برامج مجانية ومفتوحة المصدر وتعمل على macOS وWindows معًا. ولبرنامج ShareMouse أيضًا إصدار مجاني لهذا الزوج، للاستخدام الشخصي، دون حافظة مشتركة[^smshop]. ينسخ RoamKey النص العادي والملفات بين الكمبيوترين، ويحتاج مثبّته على Mac إلى شريحة Apple وmacOS 15 أو أحدث. ويشارك Deskflow الحافظة أيضًا، ويدعم كذلك أجهزة Mac بمعالجات Intel[^dreadme]. أما Lan Mouse فلا يشارك الحافظة بعد[^lmreadme].

![RoamKey: ينتقل المؤشر من جهاز Mac إلى كمبيوتر Windows، ويُكتب نص هناك بلوحة المفاتيح نفسها، ثم يعود المؤشر](/media/mac-windows.webp)

## البرامج المجانية لهذا الزوج

يتناول الجدول ما يهم فقط عند وجود جهاز Mac واحد وكمبيوتر Windows واحد على المكتب نفسه. تعني عبارة «لم يتم التحقق» أن الصفحات التي قرأناها في 2026-12-24 لم تجب عن السؤال.

| البرنامج | معنى «مجاني» | على Mac | على الكمبيوتر | النسخ واللصق | التشفير |
| --- | --- | --- | --- | --- | --- |
| RoamKey | كل شيء، بترخيص GPL-3.0-or-later، في البيت وفي العمل | macOS 15 أو أحدث على شريحة Apple؛ مثبّت موقّع وموثَّق (notarized) | Windows 10 أو أحدث بنظام 64 بت؛ مثبّت موقّع | نص عادي حتى 100 MiB في كل نسخة، وملفات؛ ولا صور | مفعّل دائمًا[^rk] |
| [Deskflow](/compare/deskflow/) | كل شيء، بترخيص GPL-2.0 مع استثناء OpenSSL[^dreadme] | macOS 13 أو أعلى على شريحة Apple، وmacOS 12 أو أعلى على Intel؛ والتطبيق غير موثَّق (notarized)[^dreadme] | Windows 10 الإصدار 1809 أو أعلى، مع Visual C++ Redistributable[^dreadme] | مشاركة الحافظة[^dreadme]؛ والملفات: لم يتم التحقق | TLS، مفعّل افتراضيًا[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | كل شيء، بترخيص GNU GPL الإصدار 3[^lmlicense] | حزم لـ Intel وARM؛ والتطبيق غير موثَّق (notarized)[^lmreadme]؛ أدنى إصدار من macOS: لم يتم التحقق | مثبّت، أو `winget install lan-mouse`[^lmreadme]؛ أدنى إصدار من Windows: لم يتم التحقق | ليس بعد[^lmreadme] | كل حركة الشبكة، بـ DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/)، الإصدار المجاني | استخدام شخصي، و2 من أجهزة الكمبيوتر لكل منها شاشة واحدة[^smshop] | macOS 14-15 و26-27[^smdl] | Windows 10 و11[^smdl] | غير موجودة في الإصدار المجاني[^smshop] | غير موجود في الإصدار المجاني: يُفعَّل التشفير عند تعيين كلمة سر[^smnet]، والحماية بكلمة سر موجودة في الإصدارات المدفوعة فقط[^smshop] |

Input Leap وBarrier مجانيان[^illicense][^blicense] ويذكران النظامين معًا[^ilreadme][^breadme]، لكن أيًّا منهما لم يعد قيد التطوير: فقد أُرشف مستودع Input Leap في 26 يوليو 2026[^ilreadme]، وتصف ملاحظات الإصدار الأخير من Barrier البرنامج بأنه لم يعد يُصان[^b240]. لن نبدأ بهما إعدادًا جديدًا. وتشرح [صفحتهما](/compare/input-leap-and-barrier/) ما يمكن فعله إن كنت تستخدم أحدهما بالفعل.

## أسماء تظهر لكنها لا تناسب

قد تصادف هذه الأسماء الأربعة في البحث نفسه. لكل منها مهمته، لكن ليس أيٌّ منها برنامجًا مجانيًا يربط جهاز Mac وكمبيوتر Windows بأي ماوس لديك.

- **Mouse Without Borders** مجاني[^ptlicense]، لكن متطلبات نظامه تذكر Windows فقط[^ptinstall]. وهو [مرشح جيد](/compare/mouse-without-borders/) لكمبيوترين يعملان بـ Windows.
- **Universal Control** يربط أجهزة Mac وiPad[^uc]. ولا يستطيع كمبيوتر Windows المشاركة.
- **Synergy** يعمل على النظامين ويمكن تجربته مجانًا 30 يومًا؛ وبعد ذلك يصبح منتجًا مدفوعًا. فمثلًا يكلّف Synergy 3 Lite مبلغ $49 يُدفع مرة واحدة[^spurchase].
- **Logitech Flow** يعمل بين Windows وmacOS، لكنه يحتاج إلى ماوس يدعم Flow[^flow]. فإن كان لديك واحد فانظر فيه أولًا.

## أيها يناسب كمبيوتريك

- **جهاز Mac بشريحة Apple، وتنسخ ملفات بين الكمبيوترين:** RoamKey. ينسخ الملفات والمجلدات في الاتجاهين بالنسخ واللصق المعتاد. وهذا جديد على Windows ويحتاج إلى مزيد من الاختبار.
- **جهاز Mac بمعالج Intel، أو macOS أقدم من 15:** Deskflow، من macOS 12 فما فوق على Intel ومن macOS 13 فما فوق على شريحة Apple[^dreadme]. ليس لدى RoamKey مثبّت لهذه الأجهزة. ولدى Lan Mouse أيضًا حزمة لأجهزة Mac بمعالجات Intel[^lmreadme].
- **تنسخ كثيرًا مقاطع نصية طويلة:** Deskflow. حدّ الحافظة فيه إعداد يُحسب بالميغابايت[^dconfig]. ويقبل RoamKey النص العادي حتى 100 MiB في كل نسخة، لكن نسخ النصوص الطويلة جديد فيه ولم يُختبر على Windows بعد.
- **المؤشر والمفاتيح فقط هما المهمان:** يفعل Lan Mouse ذلك دون حافظة[^lmreadme]، وكذلك الإصدار المجاني من ShareMouse، للاستخدام الشخصي[^smshop].
- **كمبيوتر عمل:** RoamKey أو Deskflow أو Lan Mouse. أما ShareMouse المجاني فليس مخصصًا للاستخدام في شركة ولا للعمل الذي يدرّ عليك دخلًا[^smfreeware].

## ما الذي تتوقعه من RoamKey هنا

RoamKey برنامجنا نحن. وهو نسخة معدّلة من Mousehop، الذي هو بدوره تفرّع (fork) من lan-mouse[^rk]. وهذه حدوده لهذا الزوج. لا تُزامَن الصور ولا النص المنسّق. ولا يحدّث نفسه: تنزّل كل إصدار جديد بنفسك. والإصدار 0.19.0 المؤرخ في 2026-12-22 هو أول إصدار عام له، فتاريخه أقصر بكثير من تاريخ Deskflow الذي يعود إلى 2001[^dreadme].

في المقابل لا يحتاج إلى إعداد يُذكر. تفتحه على الكمبيوترين، وتختار الكمبيوتر المتصل بلوحة المفاتيح والماوس ليكون الكمبيوتر الرئيسي، وتسحب الكمبيوتر الآخر إلى الترتيب. في الحالة المعتادة لا عناوين تُكتب، ولا حساب، ولا فئة مدفوعة.

![RoamKey: النقر على «جعل هذا الكمبيوتر رئيسيًا»، ثم سحب بطاقتي كمبيوترين إلى الترتيب، فتصبحان فيه بطاقتين متصلتين](/media/setup.en.webp)

يشرح دليل [مشاركة لوحة مفاتيح وماوس بين Mac وكمبيوتر Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) الخطوات، بما فيها الأذونات التي يطلبها macOS. وتجد المثبّتات في [صفحة التنزيل](/download/).

[^rk]: ملف README الخاص بـ RoamKey للإصدار 0.19.2، <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>؛ ويوصف التشفير في الدليل، <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: مستودع Deskflow، ملف README، <https://github.com/deskflow/deskflow>.
[^dconfig]: مستودع Deskflow، وثائق الإعدادات، <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: مستودع Lan Mouse، ملف README، <https://github.com/feschber/lan-mouse>.
[^lmlicense]: مستودع Lan Mouse، ملف الترخيص، <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: موقع ShareMouse، صفحة المتجر مع جدول الإصدارات، <https://www.sharemouse.com/shop/>.
[^smdl]: موقع ShareMouse، صفحة التنزيل، <https://www.sharemouse.com/download/>.
[^smnet]: وثائق ShareMouse، إعدادات الشبكة، <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: موقع ShareMouse، سياسة البرامج المجانية، <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: مستودع Input Leap، ملف README وإشعار الأرشفة، <https://github.com/input-leap/input-leap>.
[^illicense]: مستودع Input Leap، ملف الترخيص، <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: مستودع Barrier، ملف README، <https://github.com/debauchee/barrier>.
[^blicense]: مستودع Barrier، ملف الترخيص، <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier، ملاحظات إصدار v2.4.0، <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn، تثبيت PowerToys، <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: مستودع PowerToys، ملف الترخيص، <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support، المقالة 102459 عن Universal Control، <https://support.apple.com/en-us/102459>.
[^spurchase]: موقع Synergy، صفحة الشراء، <https://symless.com/synergy/purchase>.
[^flow]: Logitech، صفحة منتج Flow، <https://www.logitech.com/en-us/software/flow.html>.
