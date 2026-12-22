# Arabic: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = إعداد RoamKey
perm-accessibility-title = تسهيلات الاستخدام
perm-accessibility-hint = يتيح لتطبيق RoamKey تحريك المؤشر والكتابة على جهاز Mac هذا أثناء التحكم فيه من كمبيوتر آخر.
perm-open-settings = فتح الإعدادات
perm-input-monitoring-title = مراقبة الإدخال
perm-input-monitoring-hint = يتيح لتطبيق RoamKey متابعة لوحة المفاتيح والماوس على جهاز Mac هذا كي يمكن الانتقال بهما إلى أجهزة الكمبيوتر الأخرى لديك.
perm-restart-explain = تم تشغيل «تسهيلات الاستخدام»، وهذا كل ما يحتاج إليه RoamKey ليعمل. يُرجى إعادة تشغيل RoamKey لبدء استخدامه، ويمكن تشغيل «مراقبة الإدخال» لاحقًا.
perm-restart = إعادة تشغيل RoamKey
perm-headline-missing =
    { $n ->
        [zero] لا يحتاج RoamKey إلى أذونات إضافية
        [one] يحتاج RoamKey إلى إذن إضافي واحد
        [two] يحتاج RoamKey إلى إذنين إضافيين
        [few] يحتاج RoamKey إلى { $n } أذونات إضافية
        [many] يحتاج RoamKey إلى { $n } إذنًا إضافيًا
       *[other] يحتاج RoamKey إلى { $n } إذن إضافي
    }
perm-summary-waiting = يشترط macOS أن تُشغَّل هذه الأذونات يدويًا. لكل عنصر غير مسموح به بعد، يُرجى النقر على «فتح الإعدادات» وتشغيل المفتاح المجاور لاسم RoamKey.
perm-footer-waiting = يتم تحديث هذه النافذة تلقائيًا. عند السماح بكل الأذونات، يعيد RoamKey تشغيل نفسه.
perm-headline-all-allowed = كل الأذونات مسموح بها
perm-summary-checking = يجري التحقق مرة أخرى…
perm-headline-all-set = كل شيء جاهز
perm-summary-relaunching = كل الأذونات مسموح بها. تجري إعادة تشغيل RoamKey ليبدأ مفعولها…
perm-headline-restarting = إعادة تشغيل RoamKey
perm-summary-relaunching-ax = تم تشغيل «تسهيلات الاستخدام». تجري إعادة تشغيل RoamKey ليبدأ مفعول الإذن…
perm-summary-reopen-all = كل الأذونات مسموح بها. يُرجى إنهاء RoamKey ثم فتحه مرة أخرى ليبدأ مفعولها.
perm-footer-cannot-restart = لا يمكن لهذه النسخة من RoamKey إعادة تشغيل نفسها.
perm-headline-almost-done = بقيت خطوة أخيرة
perm-summary-reopen-ax = تم تشغيل «تسهيلات الاستخدام». يُرجى إنهاء RoamKey ثم فتحه مرة أخرى ليبدأ مفعول الإذن.
perm-allowed = مسموح به
perm-not-allowed = غير مسموح به

## Lock recovery window (macOS only)

lock-hide = إخفاء
lock-hide-tooltip = إخفاء هذه الإرشادات؛ لا يغيّر ذلك حالة قفل Mac
lock-locked-title = جهاز Mac مقفل
lock-locked-instructions = أوقف RoamKey إرسال الإدخال مؤقتًا وأعاد لوحة المفاتيح إلى Mac. يجب استخدام لوحة المفاتيح الموصولة فعليًا بجهاز Mac: الضغط على المفتاح Shift مرة واحدة لتنبيه الجهاز دون إدخال أي حرف، ثم الانتظار. إذا ظلت هذه النافذة تشير إلى أن الجهاز مقفل، فيجب كتابة كلمة سر Mac على لوحة المفاتيح نفسها ثم الضغط على Return.
lock-locked-assurance = لا يتم إدخال أي شيء هنا. لا يقرأ RoamKey كلمة السر الخاصة بك ولا يخزّنها ولا يرسلها أبدًا.
lock-locked-status = بانتظار تأكيد فتح القفل…
lock-unavailable-title = حالة Mac غير متاحة
lock-unavailable-instructions = لم يعد بإمكان RoamKey تأكيد حالة قفل Mac. يجب عدم كتابة كلمة السر أثناء ظهور هذه الرسالة. يُرجى تحويل الشاشة إلى Mac، أو استخدام Touch ID أو Apple Watch، أو استخدام مفتاح تبديل الإدخال الفعلي لديك.
lock-unavailable-assurance = لن يطلب RoamKey كلمة سر Mac ولن يرسلها أبدًا.
lock-unavailable-status = بانتظار عودة اتصال Mac…
lock-unlocked-title = جهاز Mac غير مقفل
lock-unlocked-instructions = يُرجى تحريك المؤشر عبر حافة الشاشة المحددة في الإعدادات لبدء جلسة جديدة لإرسال الإدخال.
lock-unlocked-assurance = لم يتم استئناف الجلسة السابقة تلقائيًا.
lock-unlocked-status = تم تأكيد فتح القفل
lock-peer-source = حالة موثّقة واردة من { $addr }

## Windows for adding and confirming a computer

authorize-title = كمبيوتر غير مخوّل
authorize-explain = يحاول كمبيوتر غير مخوّل الاتصال. هل تريد تخويله؟
fingerprint-sha256 = بصمة SHA-256
fingerprint-title = إضافة بصمة شهادة
fingerprint-explain = بصمة الشهادة هي معرّف فريد لكل كمبيوتر.
fingerprint-where = يمكن العثور عليها في القسم `عام` في إعدادات الكمبيوتر المراد توصيله.
fingerprint-description = الوصف
fingerprint-confirm = تأكيد

## Clipboard privacy window

privacy-suppressed-hint = عندما يكون التطبيق الموجود في المقدمة على هذا الكمبيوتر مطابقًا لأحد العناصر أدناه، لا يتم إرسال محتوى حافظته إلى أجهزة الكمبيوتر الأخرى.
privacy-empty = لا توجد تطبيقات مستثناة بعد. يمكن إضافة تطبيق أدناه.
privacy-add-title = إضافة تطبيق
privacy-add-button = إضافة إلى التطبيقات المستثناة
privacy-app-picker-title = التطبيق
privacy-pick-hint = يُرجى اختيار تطبيق قيد التشغيل لاستثنائه.
privacy-remove-tooltip = إزالة من التطبيقات المستثناة
