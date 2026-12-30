# Arabic: new versions of RoamKey.

## Card in the main window: titles

update-available = يتوفر RoamKey { $version }
update-behind = بعض أجهزة الكمبيوتر عليها إصدار أقدم
update-preparing = يجري تجهيز RoamKey { $version }…
update-waiting-files = بانتظار وصول الملفات
update-blocked-one = الكمبيوتر «{ $name }» غير جاهز
update-blocked-here = هذا الكمبيوتر غير جاهز
update-blocked-some =
    { $n ->
        [zero] كل أجهزة الكمبيوتر جاهزة
        [one] كمبيوتر واحد غير جاهز
        [two] جهازا كمبيوتر غير جاهزين
        [few] { $n } أجهزة كمبيوتر غير جاهزة
        [many] { $n } جهاز كمبيوتر غير جاهز
       *[other] { $n } جهاز كمبيوتر غير جاهز
    }
update-countdown =
    { $n ->
        [zero] يبدأ التثبيت الآن
        [one] يبدأ التثبيت بعد ثانية واحدة
        [two] يبدأ التثبيت بعد ثانيتين
        [few] يبدأ التثبيت بعد { $n } ثوانٍ
        [many] يبدأ التثبيت بعد { $n } ثانية
       *[other] يبدأ التثبيت بعد { $n } ثانية
    }
update-installing = يجري تثبيت RoamKey { $version }…
update-done = تم التحديث إلى RoamKey { $version }
update-one-more-step = تم التحديث، وبقيت خطوة واحدة
update-not-all = لم يتم تحديث بعض أجهزة الكمبيوتر
update-not-done = تعذّر التحديث

## Card in the main window: explanations below the title

update-this-has = الإصدار الحالي على هذا الكمبيوتر: { $version }
update-this-is-new = هذا الكمبيوتر عليه الإصدار { $version } بالفعل
update-count = أجهزة الكمبيوتر التي سيتم تحديثها: { $n } من أصل { $m }
update-on-host = يُرجى التحديث من الكمبيوتر الرئيسي «{ $name }»
update-by-hand = لأجهزة الكمبيوتر التي يجب تحديثها يدويًا، يمكن الحصول على برنامج التثبيت من «صفحة التنزيل»
update-keep-working = يمكنك متابعة العمل. سيبدأ التثبيت عند اكتمال التجهيز
update-keep-working-all = يمكنك متابعة العمل. لن يبدأ التثبيت قبل أن تصبح كل أجهزة الكمبيوتر جاهزة
update-files-moving = سيُستكمل التحديث بعد وصول كل الملفات
update-nothing-installed = لم يتم تثبيت أي شيء بعد
update-will-reopen = سيُغلق RoamKey ويُفتح من جديد تلقائيًا؛ ستتوقف لوحة المفاتيح والماوس للحظات
update-started-by = بدأ التحديث من الكمبيوتر الرئيسي «{ $name }»
update-all-done =
    { $n ->
        [zero] لا توجد أجهزة كمبيوتر محدّثة
        [one] الكمبيوتر محدّث
        [two] جهازا الكمبيوتر محدّثان
        [few] أجهزة الكمبيوتر كلها محدّثة، وعددها { $n }
        [many] أجهزة الكمبيوتر كلها محدّثة، وعددها { $n }
       *[other] أجهزة الكمبيوتر كلها محدّثة، وعددها { $n }
    }

## Card in the main window: list of computers

update-this-computer = هذا الكمبيوتر
update-plan-update = سيتم تحديثه
update-plan-current = محدّث
update-plan-offline = غير متصل بالشبكة، لن يتم تحديثه هذه المرة
update-plan-too-old = إصداره قديم جدًا ولا يدعم التحديث التلقائي؛ يجب تحديثه يدويًا
update-plan-platform = يجب التحديث يدويًا على هذا النظام؛ الطريقة موضّحة في «صفحة التنزيل»
update-plan-disk-image = يُرجى نقل RoamKey إلى مجلد «التطبيقات» أولًا، ثم فتحه من هناك
update-plan-not-writable = لا يمكن استبدال RoamKey في مكانه الحالي؛ يجب تحديثه يدويًا
update-plan-not-installed = لم يتم تثبيته باستخدام برنامج التثبيت؛ يجب تحديثه يدويًا
update-plan-there = يُرجى التحديث على ذلك الكمبيوتر
update-stage-idle = قيد الانتظار
update-stage-downloading = يجري التنزيل، { $n }%
update-stage-checking = يجري فحص ما تم تنزيله
update-stage-ready = جاهز
update-stage-installing = يجري التثبيت
update-stage-done = تم التحديث
update-rolled-back = لم يتم التحديث؛ تمت استعادة الإصدار القديم
update-needs-permission = تم التحديث، لكن لوحة المفاتيح والماوس لا يعملان بعد. على ذلك الكمبيوتر، يُرجى اتباع الخطوات التي يعرضها RoamKey للسماح له من جديد
update-needs-permission-here = تم التحديث، لكن لوحة المفاتيح والماوس لا يعملان بعد. يُرجى اتباع الخطوات التي يعرضها RoamKey للسماح له من جديد

## Why something did not work

update-error-no-info = لم يستجب GitHub ولا Gitee ولا roamkey.ai. يُرجى التحقق من الاتصال بالإنترنت
update-error-bad-info = المعلومات الواردة عن الإصدارات الجديدة غير موثوقة، لذلك لم يتم استخدامها. يُرجى إعادة المحاولة لاحقًا
update-error-not-offered = تم سحب هذا الإصدار ولم يعد من الممكن تثبيته
update-error-download = لم يكتمل التنزيل. يُرجى التحقق من الاتصال بالإنترنت
update-error-corrupt = الملف الذي تم تنزيله ليس الملف الصحيح، لذلك لم يتم تثبيته
update-error-publisher = التطبيق الذي تم تنزيله ليس من مطوّري RoamKey، لذلك لم يتم تثبيته
update-error-no-space = لا توجد مساحة كافية
update-error-not-writable = لا يوجد إذن باستبدال RoamKey؛ يجب تحديثه يدويًا
update-error-system-too-old = نظام التشغيل قديم جدًا ولا يدعم هذا الإصدار
update-error-install = تعذّر التثبيت؛ لا يزال الإصدار القديم قيد الاستخدام
update-error-did-not-start = تعذّر فتح الإصدار الجديد، لذلك تمت استعادة الإصدار القديم
update-error-busy = يجري تحديث آخر حاليًا
update-error-interrupted = تم إغلاق RoamKey أو إيقاف تشغيل الكمبيوتر أثناء التحديث
update-error-offline = أصبح الكمبيوتر غير متصل بالشبكة
update-error-missing = لم يتصل من جديد بعد التحديث. يُرجى التأكد من أن الكمبيوتر قيد التشغيل وأن RoamKey مفتوح
update-error-other = حدث خطأ غير متوقع. يُرجى إعادة المحاولة

## Card in the main window: buttons

update-start = تحديث
update-start-all = تحديث الكل
update-skip = تخطي هذا الإصدار
update-whats-new = ما الجديد
update-details = التفاصيل
update-less = عرض أقل
update-page = صفحة التنزيل
update-retry = إعادة المحاولة
update-without-failed = تحديث الأجهزة الأخرى أولًا
update-cancel = إلغاء
update-dismiss = حسنًا

## Settings window, "About" group

update-auto-title = التحقق من الإصدارات الجديدة تلقائيًا
update-auto-hint = يتصل RoamKey بمواقع GitHub وGitee وroamkey.ai مرة واحدة يوميًا. لا يتم إرسال أي معلومات عنك.
update-check-title = الإصدارات الجديدة
update-check-button = التحقق الآن
update-view = عرض
update-check-never = لم يتم التحقق بعد
update-checking = يجري التحقق…
update-up-to-date = لديك أحدث إصدار
update-check-failed = تعذّر التحقق من وجود إصدار جديد

## System notifications, once per version while the window is closed

update-notify-available = يتوفر RoamKey { $version }. يُرجى فتح RoamKey للتحديث.
update-notify-on-host = يتوفر RoamKey { $version }. يُرجى التحديث من الكمبيوتر الرئيسي «{ $name }».
