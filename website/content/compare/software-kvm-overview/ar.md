---
title: "مقارنة برامج KVM البرمجية: RoamKey وتسعة برامج أخرى"
description: جدول واحد لـ RoamKey وSynergy وDeskflow وInput Leap وBarrier وLan Mouse وMouse Without Borders وLogitech Flow وUniversal Control وShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: عنوان هذه النظرة العامة بجانب شعار RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

تغطي هذه الصفحة عشر طرق لجعل لوحة مفاتيح واحدة وماوس واحد يعملان على عدة أجهزة كمبيوتر. وهي تختلف في الأنظمة التي تعمل عليها وفي كلفتها وفي طريقة إعدادها. يضعها الجدول جنبًا إلى جنب، ويذكر القسم الذي يليه أيها يناسب أي مكتب. ولكل عبارة عن برنامج غير RoamKey مصدر في الحواشي، قُرئ في 2026-12-24. وحيث لم تجب صفحة الجهة المنتجة عن سؤال، يقول الجدول «لم يتم التحقق».

![RoamKey: ثلاثة أجهزة كمبيوتر بثلاث لوحات مفاتيح وثلاثة أجهزة ماوس؛ تغادر مجموعتان المكتب، وتكفي مجموعة واحدة للأجهزة الثلاثة](/media/one-desk.webp)

## كل البرامج في جدول واحد

يؤدي كل اسم إلى صفحة فيها المقارنة الكاملة.

| البرنامج | السعر والترخيص | أنظمة التشغيل | حساب أو عتاد خاص | الحافظة والملفات | التشفير | الإعداد | الصيانة |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | مجاني؛ GPL-3.0-or-later | macOS وWindows وLinux (Wayland؛ وتحت X11 يُتحكَّم فيه فقط) | لا حساب | نص حتى 100 MiB في كل نسخة؛ وملفات على macOS وWindows؛ ولا صور | مفعّل دائمًا | يُكتشف تلقائيًا، ثم يُسحب إلى مكانه | 0.19.2، 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | مدفوع، بحسب المنتج والفئة؛ Synergy 3 من $49 إلى $69، تُدفع مرة واحدة، بالدولار الأمريكي كما ظهرت في 2026-12-24؛ وفي 2026-12-25 عُرض على بعض الزوار أيضًا اشتراك بسعر $5 شهريًا[^spurchase] | Windows وmacOS وLinux[^sfeatures] | ترخيص شخصي يُفعَّل عند أول بدء للبرنامج[^spurchase]؛ ولا تفعيل في Synergy 4 Dragon خلال الوصول المبكر[^sfeatures] | نص وصور؛ ونقل الملفات فقط في Synergy 4 Dragon Plus وMax[^sfeatures] | يعتمد TLS على الفئة؛ وهو غير موجود في Synergy 1 Basic وSynergy 3 Lite[^sfeatures] | اكتشاف تلقائي في Synergy 3 وSynergy 4 Dragon؛ وعنوان IP في Synergy 1[^sfeatures] | Synergy 1 v1.22.5 وSynergy 3 v3.9.1 وSynergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | مجاني؛ GPL-2.0 مع استثناء OpenSSL[^dreadme] | Windows وmacOS وLinux وFreeBSD[^dreadme] | لم يتم التحقق | مشاركة الحافظة[^dreadme]؛ والملفات: لم يتم التحقق | TLS، مفعّل افتراضيًا[^dreadme] | يُدخل عنوان الخادم على العميل[^dconfig]؛ ولا اكتشاف تلقائي[^dforks] | v1.27.0، 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | مجاني؛ GNU GPL الإصدار 2 مع استثناء OpenSSL[^illicense] | Windows 10 و11، وmacOS 10.12 وما بعده، وLinux، وFreeBSD، وOpenBSD[^ilreadme] | لم يتم التحقق | مشاركة الحافظة، وليس على Linux مع Wayland[^ilreadme] | لم يتم التحقق | شاشات تُسحب إلى شبكة؛ وعنوان الخادم على العميل[^ilreadme] | المستودع مؤرشف في 26 يوليو 2026[^ilreadme]؛ v3.0.3، 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | مجاني؛ GNU GPL الإصدار 2 مع استثناء OpenSSL[^blicense] | Windows 7 و8 و8.1 و10 و11، وmacOS، وLinux، وFreeBSD، وOpenBSD؛ ولا Wayland[^breadme] | لم يتم التحقق | مشاركة الحافظة[^breadme] | الافتراضي في سطر الأوامر منذ v2.4.0[^b240] | شاشات تُسحب إلى شبكة؛ وعنوان الخادم على العميل[^breadme] | لم يعد يُصان، كما تقول ملاحظات v2.4.0[^b240]؛ v2.4.0، 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | مجاني؛ GNU GPL الإصدار 3[^lmlicense] | Linux (GNOME وKDE Plasma ومُركِّبات wlroots)، وWindows، وmacOS؛ وX11 في جهة الاستلام فقط[^lmreadme] | الحساب: لم يتم التحقق | الحافظة غير مدعومة بعد[^lmreadme] | كل حركة الشبكة، بـ DTLS[^lmreadme] | يُدخل اسم المضيف، وتُخوَّل البصمة[^lmreadme] | v0.12.0، 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | مجاني، جزء من Microsoft PowerToys[^pt]؛ MIT License[^ptlicense] | Windows 11، أو Windows 10 الإصدار 2004 أو أحدث؛ وتسرد المتطلبات Windows فقط[^ptinstall] | الحساب: لم يتم التحقق؛ حتى 4 أجهزة كمبيوتر[^mwb] | الحافظة؛ وملف واحد في كل مرة، حتى 100 MB[^mwb] | لم يتم التحقق | يُدخل اسم الكمبيوتر ومفتاح الأمان يدويًا[^mwb] | PowerToys v0.103.3551، 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | السعر: لم يتم التحقق؛ ويحتاج إلى فأرة Logitech متوافقة مع Flow[^flow] | Windows 10 وما بعده، وmacOS 14 وما بعده[^flow]؛ ولا Linux[^lplus] | فأرة Logitech مدعومة بـ Flow[^flow]؛ حتى 3 أجهزة كمبيوتر[^lplus] | نصوص وصور وملفات بالنسخ واللصق[^flow] | مشفّر، كما تقول مقالة عن برنامج Logitech Options الأقدم[^lold]؛ أما Logi Options+: لم يتم التحقق | تُكتشف تلقائيًا أجهزة الكمبيوتر المقترنة بالفأرة نفسها، كما تقول المقالة نفسها[^lold] | الإصدار: لم يتم التحقق؛ وعُدّلت مقالة الدعم في 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | جزء من macOS وiPadOS؛ ولا تذكر صفحة الدعم سعرًا[^uc] | macOS Monterey 12.4 أو أحدث، وiPadOS 15.4 أو أحدث؛ أجهزة Mac وiPad فقط[^uc] | حساب Apple نفسه على كل جهاز؛ حتى 3 أجهزة[^uc] | نسخ المحتوى؛ والسحب والإفلات بين الأجهزة[^uc] | لم يتم التحقق | ادفع المؤشر عبر حافة الشاشة[^uc] | ميزة في النظام؛ ولا تعطيها صفحة الدعم رقم إصدار خاصًا بها[^uc] |
| [ShareMouse](/compare/sharemouse/) | إصدار مجاني للاستخدام الشخصي[^smhome]؛ وإصدارات مدفوعة Standard وProfessional[^smshop]، والأسعار: لم يتم التحقق | Windows 10/11، وmacOS 14-15 و26-27[^smdl]؛ ولا Linux[^smfaq] | الحساب: لم يتم التحقق؛ 2 من أجهزة الكمبيوتر، أو حتى 9 في Professional[^smshop] | الإصدارات المدفوعة: نص منسّق وصور نقطية وملفات ومجلدات[^smfeatures]؛ والإصدار المجاني: لا شيء[^smshop] | AES 128 بعد تعيين كلمة سر[^smnet]؛ وفي الإصدارات المدفوعة فقط[^smshop] | تُضاف التثبيتات الأخرى على الشبكة المحلية تلقائيًا[^smnet] | 7.0.33، صدر في 12/15/2026[^smdl] |

قُرئت الأسعار من شبكة في الولايات المتحدة وقد تختلف في مناطق أخرى. ويأتي Synergy بثلاثة منتجات ذات فئات[^sfeatures] وShareMouse بثلاثة إصدارات[^smshop]، فلا تتسع خلية واحدة لكل الحالات؛ وتذكر الصفحات المرتبطة المنتج أو الفئة أو الإصدار لكل عبارة.

## أيها يناسب من

- **أجهزة Mac وiPad فقط، على حساب Apple واحد، وثلاثة أجهزة أو أقل:** Universal Control. وهو جزء من macOS وiPadOS ويدعم أجهزة iPad[^uc].
- **أجهزة Windows فقط، وأربعة أو أقل:** Mouse Without Borders، وهو جزء من Microsoft PowerToys[^mwb].
- **فأرة ولوحة مفاتيح Logitech مدعومتان بـ Flow، على Windows وmacOS:** Logitech Flow، وهو ميزة في تطبيق Logi Options+[^flow].
- **شركة بدعم للعملاء، أو تراخيص أعمال بدعم ذي أولوية ومساعدة في التثبيت على أجهزة كثيرة:** Synergy[^sdeskflow].
- **مجاني ومفتوح المصدر على أنظمة كثيرة، منها FreeBSD وأجهزة Mac بمعالجات Intel، أو أجهزة كمبيوتر تعمل عليها برامج ذات صلة:** Deskflow، المتوافق شبكيًا مع Input Leap وBarrier وSynergy 1[^dreadme].
- **Linux بحزمة من توزيعتك، دون حاجة إلى حافظة مشتركة:** Lan Mouse[^lmreadme].
- **Windows وmacOS مع نص منسّق وصور في الحافظة، وإصدار مدفوع مقبول:** ShareMouse[^smfeatures].
- **Input Leap أو Barrier مثبّت بالفعل ويفي بحاجتك:** يمكنك البقاء معه، لكن اقرأ أولًا إشعار الأرشفة الخاص بـ Input Leap[^ilreadme] وملاحظة الصيانة الخاصة بـ Barrier[^b240].
- **أجهزة Mac وأجهزة Windows وبيئات Linux بـ Wayland معًا، مجانًا، بتشفير مفعّل دائمًا ودون عناوين تُكتب:** RoamKey.

![RoamKey: نافذة الكمبيوتر الرئيسي وفي وسطها جهاز Mac وحوله أربعة أجهزة كمبيوتر متصلة: اثنان بنظام Windows وواحد بنظام Linux وجهاز Mac آخر](/media/window-cross.en.webp)

## أين لا يكون RoamKey هو الخيار المناسب

RoamKey لا يناسب كل مكتب، ومن الأفضل أن تعرف ذلك قبل تثبيته.

- لا توجد نسخة للهواتف أو الأجهزة اللوحية.
- لا تُزامَن الصور ولا النص المنسّق؛ فالحافظة تنقل النص العادي والملفات.
- تحت X11 يمكن التحكم في كمبيوتر Linux لكنه لا يمكن أن يكون الكمبيوتر الرئيسي.
- لا توجد حزمة Linux ولا مثبّت لأجهزة Mac بمعالجات Intel بعد؛ ويُبنى كلاهما من الشفرة المصدرية.
- نسخ الملفات غير مدعوم على Linux بعد، وهو جديد على Windows ويحتاج إلى مزيد من الاختبار.
- لا يحدّث RoamKey نفسه بنفسه.

القائمة الكاملة في [دعم الأنظمة](/docs/os-support/). وإذا كانت الفكرة نفسها جديدة عليك، فابدأ بـ [ما هو KVM البرمجي؟](/guides/what-is-a-software-kvm/). ولتجربة RoamKey، انتقل إلى [صفحة التنزيل](/download/).

[^rk]: ملف README الخاص بـ RoamKey للإصدار 0.19.2، <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>؛ وتاريخ الإصدار في صفحة الإصدار، <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: موقع Synergy، صفحة الشراء، <https://symless.com/synergy/purchase>.
[^sfeatures]: موقع Synergy، الميزات بحسب المنتج والفئة، <https://symless.com/synergy/features>.
[^sdownload]: موقع Synergy، صفحة التنزيل، <https://symless.com/synergy/download>.
[^sdeskflow]: موقع Synergy، الصفحة عن Synergy وDeskflow، <https://symless.com/synergy/deskflow>.
[^dreadme]: مستودع Deskflow، ملف README، <https://github.com/deskflow/deskflow>.
[^dconfig]: مستودع Deskflow، وثائق الإعدادات، <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: ويكي Deskflow، "Project Forks"، <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: واجهة GitHub، آخر إصدار من Deskflow، <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: مستودع Input Leap، ملف README وإشعار الأرشفة، <https://github.com/input-leap/input-leap>.
[^illicense]: مستودع Input Leap، ملف الترخيص، <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: واجهة GitHub، آخر إصدار من Input Leap، <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: مستودع Barrier، ملف README، <https://github.com/debauchee/barrier>.
[^blicense]: مستودع Barrier، ملف الترخيص، <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier، ملاحظات إصدار v2.4.0، <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: واجهة GitHub، آخر إصدار من Barrier، <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: مستودع Lan Mouse، ملف README، <https://github.com/feschber/lan-mouse>.
[^lmlicense]: مستودع Lan Mouse، ملف الترخيص، <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: واجهة GitHub، آخر إصدار من Lan Mouse، <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn، Microsoft PowerToys، <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn، Mouse Without Borders، <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn، تثبيت PowerToys، <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: مستودع PowerToys، ملف الترخيص، <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: واجهة GitHub، آخر إصدار من PowerToys، <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech، صفحة منتج Flow، <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: دعم Logitech، مقالة عن Logi Options+، <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: دعم Logitech، المقالة "Logitech Flow" عن برنامج Logitech Options الأقدم، <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: دعم Logitech، مقالة Logi Options+ عبر واجهة مركز المساعدة، <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support، المقالة 102459 عن Universal Control، <https://support.apple.com/en-us/102459>.
[^smhome]: موقع ShareMouse، الصفحة الرئيسية، <https://www.sharemouse.com/>.
[^smshop]: موقع ShareMouse، صفحة المتجر مع جدول الإصدارات، <https://www.sharemouse.com/shop/>.
[^smdl]: موقع ShareMouse، صفحة التنزيل، <https://www.sharemouse.com/download/>.
[^smfaq]: موقع ShareMouse، الأسئلة الشائعة، <https://www.sharemouse.com/faq/>.
[^smfeatures]: موقع ShareMouse، الميزات، <https://www.sharemouse.com/features/>.
[^smnet]: وثائق ShareMouse، إعدادات الشبكة، <https://www.sharemouse.com/doc/settings/network/>.
