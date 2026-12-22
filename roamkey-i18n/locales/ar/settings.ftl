# Arabic: settings window, release shortcut and language setting.

language-save-failed = تعذّر حفظ إعداد اللغة
language-title = اللغة
language-follow-system = لغة النظام نفسها

## Settings window, warnings at the top

settings-capture-status-title = حالة قراءة الإدخال وتنفيذه
settings-capture-disabled-title = قراءة إدخال هذا الكمبيوتر متوقفة
settings-capture-disabled-hint = مطلوبة للاتصالات الصادرة والواردة.
settings-emulation-disabled-title = تنفيذ الإدخال المستلَم متوقف
settings-emulation-disabled-hint = مطلوب للاتصالات الواردة.
settings-reenable = إعادة التفعيل
settings-relaunch-required-title = تلزم إعادة تشغيل RoamKey
settings-relaunch-required-hint = تم منح إذن «تسهيلات الاستخدام». يجب إعادة تشغيل RoamKey لتفعيل قراءة الإدخال وتنفيذه.
settings-relaunch = إعادة التشغيل
settings-grant-hint = يجب منح إذن «تسهيلات الاستخدام» للتفعيل.
settings-grant = منح الإذن
settings-relaunch-manually = يُرجى إنهاء RoamKey ثم فتحه مرة أخرى.

## Settings window, "General" group

settings-general-title = عام
settings-hostname-port-title = اسم المضيف والمنفذ
settings-hostname-unknown = تعذّر تحديد اسم المضيف
settings-fingerprint-title = بصمة الشهادة
settings-launch-at-login = الفتح عند تسجيل الدخول
settings-launch-at-login-hint = تشغيل RoamKey في الخلفية عند تسجيل دخولك
settings-port-failed = لم يتم تغيير المنفذ: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = التحرير التلقائي في الاتصالات الصادرة
settings-auto-release-hint = تحرير احتياطي يعيد المؤشر إلى هذا الكمبيوتر عندما يتعذّر على الكمبيوتر الآخر إبلاغنا بأن المؤشر وصل إلى حافة شاشته، ويحدث ذلك عادةً لأن شاشته مقفلة. لا يؤثر هذا في أجهزة الكمبيوتر التي تحرّر المؤشر بنفسها، ويظل اختصار تحرير المؤشر يعمل في الحالتين.
settings-release-threshold-title = حد التحرير
settings-release-threshold-hint = عدد وحدات البكسل التي يجب دفع المؤشر بها نحو الحافة التي دخل منها قبل أن يبدأ التحرير التلقائي.
settings-threshold-disabled = متوقف
settings-threshold-px = { $n } px
settings-threshold-off = متوقف

## Settings window, "Outgoing Connections" group

settings-outgoing-title = الاتصالات الصادرة
settings-add = إضافة
settings-no-connections-title = لا توجد اتصالات
settings-no-connections-hint = يمكن إضافة كمبيوتر جديد باستخدام الزر +.

## Settings window, "Incoming Connections" group

settings-incoming-title = الاتصالات الواردة
settings-authorize = تخويل
settings-no-devices-title = لا توجد أجهزة كمبيوتر مسجّلة
settings-no-devices-hint = يمكن تخويل كمبيوتر جديد باستخدام الزر «تخويل».

## Settings window, "Network Discovery" group

settings-discovery-title = الاكتشاف على الشبكة
settings-discovery-hint = نشر سجلات Bonjour واستخدامها كي تتمكن أجهزة الكمبيوتر الأخرى من اختيار الواجهة التي يفضّلها النظام عند الاتصال بكمبيوتر له أكثر من اتصال بالشبكة. يُنصح بإيقاف هذا الخيار على الشبكات التي يحظر جدار الحماية فيها بث mDNS المتعدد.
settings-mdns-title = الاكتشاف عبر mDNS
settings-mdns-hint = استخدام ⁦_roamkey._udp.local.⁩ لمعرفة ترتيب الخدمات المقترح.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = خصوصية الحافظة
settings-clipboard-privacy-hint = لا تتم أبدًا مشاركة حافظة التطبيقات الموجودة في هذه القائمة مع أجهزة الكمبيوتر الأخرى. يفيد ذلك مع برامج إدارة كلمات السر وغيرها من الأدوات التي لا ينبغي مزامنة حافظتها.
settings-suppressed-apps = التطبيقات المستثناة
settings-apps-count =
    { $n ->
        [zero] لا توجد تطبيقات
        [one] تطبيق واحد
        [two] تطبيقان
        [few] { $n } تطبيقات
        [many] { $n } تطبيقًا
       *[other] { $n } تطبيق
    }
settings-manage = إدارة

## Settings window, "Release Shortcut" group

shortcut-title = اختصار التحرير
shortcut-hint = عندما يكون المؤشر على كمبيوتر آخر، يؤدي الضغط باستمرار على هذا الاختصار إلى تحرير المؤشر وإعادته إلى هذا الكمبيوتر. لتغيير الاختصار، يُرجى النقر على الزر الذي يعرض المفاتيح ثم الضغط على مجموعة مفاتيح جديدة.
shortcut-release-title = تحرير الماوس
shortcut-release-hint = الافتراضي: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = لتعيين اختصار التحرير، يُرجى النقر ثم الضغط على مجموعة مفاتيح. للإلغاء، يُستخدم المفتاح Esc.
shortcut-click-to-set = النقر للتعيين
shortcut-press = يُرجى الضغط على اختصار…

## Settings window, "About" group

settings-about-title = حول
settings-version-title = الإصدار
settings-version-value = { $version } · البنية { $commit }
settings-copy-version-tooltip = نسخ تفاصيل الإصدار الكاملة
settings-built-title = تاريخ البناء
settings-source-title = الكود المصدري

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = تم فتح قفل Mac. لاستئناف إرسال الإدخال، يُرجى تحريك المؤشر عبر حافة الشاشة المحددة في الإعدادات.
settings-local-unsupported = تم نسخ ملفات على الكمبيوتر «{ $name }»، لكن هذا الكمبيوتر لا يدعم نقل الملفات بعد.
settings-local-unsupported-no-name = تم نسخ ملفات على كمبيوتر آخر، لكن هذا الكمبيوتر لا يدعم نقل الملفات بعد.
