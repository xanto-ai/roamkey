# Arabic: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = جعل هذا الكمبيوتر رئيسيًا
home-hint = الكمبيوتر الرئيسي هو الكمبيوتر الموصول بلوحة المفاتيح والماوس
home-status-waiting = بانتظار كمبيوتر رئيسي…
home-no-network = غير متصل بأي شبكة
home-discovering = يجري البحث عن أجهزة كمبيوتر قريبة…
home-found-count =
    { $n ->
        [zero] لم يتم العثور على أي كمبيوتر
        [one] تم العثور على كمبيوتر واحد
        [two] تم العثور على جهازي كمبيوتر
        [few] تم العثور على { $n } أجهزة كمبيوتر
        [many] تم العثور على { $n } جهاز كمبيوتر
       *[other] تم العثور على { $n } جهاز كمبيوتر
    }
home-found-awaiting =
    { $n ->
        [zero] لا يوجد كمبيوتر جديد بانتظار الإضافة
        [one] تم العثور على كمبيوتر جديد واحد؛ اسحبه إلى الترتيب لإضافته
        [two] تم العثور على جهازي كمبيوتر جديدين؛ اسحبهما إلى الترتيب لإضافتهما
        [few] تم العثور على { $n } أجهزة كمبيوتر جديدة؛ اسحبها إلى الترتيب لإضافتها
        [many] تم العثور على { $n } جهاز كمبيوتر جديدًا؛ اسحبها إلى الترتيب لإضافتها
       *[other] تم العثور على { $n } جهاز كمبيوتر جديد؛ اسحبها إلى الترتيب لإضافتها
    }
home-found-some-awaiting =
    { $n ->
        [zero] لم يتم العثور على أي كمبيوتر جديد
        [one] تم العثور على كمبيوتر جديد واحد
        [two] تم العثور على جهازي كمبيوتر جديدين
        [few] تم العثور على { $n } أجهزة كمبيوتر جديدة
        [many] تم العثور على { $n } جهاز كمبيوتر جديدًا
       *[other] تم العثور على { $n } جهاز كمبيوتر جديد
    }، { $m ->
        [zero] ولا ينتظر أي منها الإضافة
        [one] منها واحد بانتظار الإضافة
        [two] منها اثنان بانتظار الإضافة
        [few] منها { $m } بانتظار الإضافة
        [many] منها { $m } بانتظار الإضافة
       *[other] منها { $m } بانتظار الإضافة
    }
home-none-new = لا توجد أجهزة كمبيوتر جديدة قريبة
home-troubleshoot-title = لم يتم العثور على أجهزة كمبيوتر أخرى
home-troubleshoot-1 = يجب التأكد من أنها متصلة بالشبكة نفسها التي يتصل بها هذا الكمبيوتر
home-troubleshoot-2 = يجب التأكد من أن RoamKey مفتوح عليها
home-troubleshoot-3 = يمكن أيضًا إضافة كمبيوتر باستخدام عنوان IP
home-discover-button = بحث

## Host screen

host-pending-title = أجهزة كمبيوتر بانتظار الإضافة
host-pending-admit = إضافة
host-pending-dismiss = عدم الإضافة
host-pending-card-label = { $name }، بانتظار الإضافة. اسحبه إلى الترتيب لإضافته، أو اضغط مفتاح الإدخال لفتح القائمة
host-pending-drag-hint = أفلته على الترتيب أعلاه لإضافته؛ وأفلته في أي مكان آخر للإلغاء
host-pending-drop-hint = أفلت لإضافته في مكان الإطار المتقطع
host-connected-count =
    { $n ->
        [zero] غير متصل بأي كمبيوتر
        [one] متصل بكمبيوتر واحد
        [two] متصل بجهازي كمبيوتر
        [few] متصل بـ { $n } أجهزة كمبيوتر
        [many] متصل بـ { $n } جهاز كمبيوتر
       *[other] متصل بـ { $n } جهاز كمبيوتر
    }
host-stop = إنهاء دور الكمبيوتر الرئيسي
host-badge = الكمبيوتر الرئيسي
host-owner-line = { $name } · { $addr }
host-details = التفاصيل…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = متصل بالكمبيوتر الرئيسي
controlled-hint = تتم مشاركة لوحة المفاتيح والماوس والحافظة والملفات
controlled-host-offline = الكمبيوتر الرئيسي غير متصل بالشبكة
controlled-disconnect = قطع الاتصال

## Choosing and joining a host

choose-host-prompt = يوجد أكثر من كمبيوتر رئيسي قريب. يُرجى اختيار واحد
choose-join = انضمام
stranger-host-prompt = يطلب الكمبيوتر «{ $name }» التحكم في هذا الكمبيوتر. هل تفضّل الانضمام إليه؟
stranger-host-decline = عدم الانضمام
reconnect-host = إعادة الاتصال بـ «{ $name }»

## Settings

settings-open = الإعدادات
settings-ask-before-join = السؤال قبل الانضمام إلى كمبيوتر رئيسي
settings-ask-before-join-hint = عند التشغيل، يطلب هذا الكمبيوتر موافقتك قبل أن يتمكن أي كمبيوتر رئيسي من التحكم فيه

## Main window and computer status

app-title = RoamKey
device-status-connected = متصل
device-status-connecting = يجري الاتصال…
device-status-offline = غير متصل بالشبكة
device-status-disconnected = تم قطع الاتصال
device-status-waiting-confirm = بانتظار قبول الطرف الآخر
controlled-connecting = بانتظار اتصال الكمبيوتر الرئيسي
controlled-approve-hint = على الكمبيوتر «{ $name }»، اسحب هذا الكمبيوتر إلى الترتيب
device-status-waiting-approval = بانتظار الإضافة
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = يمكن سحب أجهزة الكمبيوتر لتطابق أماكنها الفعلية على مكتبك
arrange-step-left = تحريك لليسار
arrange-step-right = تحريك لليمين
arrange-step-up = تحريك لأعلى
arrange-step-down = تحريك لأسفل
arrange-identify = تعريف
arrange-remove = إزالة
arrange-no-room = لا يوجد مكان في هذه الجهة
arrange-fit = ملاءمة لحجم النافذة
arrange-remove-title = هل تريد إزالة «{ $name }»؟
arrange-remove-explain = سيعود ذلك الكمبيوتر إلى شاشته الرئيسية. بعد النقر على «بحث»، سيظهر مرة أخرى ويمكن سحبه إلى الترتيب لإضافته من جديد.
arrange-remove-cancel = إلغاء
device-unreachable = يتعذّر الوصول إليه الآن لأن أحد أجهزة الكمبيوتر في الطريق غير متصل

## Canvas tiles, for screen readers

tile-label = { $name }، { $position }، { $status }
tile-label-no-position = { $name }، { $status }
tile-label-host = { $name }، الكمبيوتر الرئيسي
tile-position-right-below =
    على بُعد { $n ->
        [zero] { $n } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $n } خانات
        [many] { $n } خانة
       *[other] { $n } خانة
    } إلى اليمين و{ $m ->
        [zero] { $m } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $m } خانات
        [many] { $m } خانة
       *[other] { $m } خانة
    } إلى الأسفل من الكمبيوتر الرئيسي
tile-position-right-above =
    على بُعد { $n ->
        [zero] { $n } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $n } خانات
        [many] { $n } خانة
       *[other] { $n } خانة
    } إلى اليمين و{ $m ->
        [zero] { $m } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $m } خانات
        [many] { $m } خانة
       *[other] { $m } خانة
    } إلى الأعلى من الكمبيوتر الرئيسي
tile-position-left-below =
    على بُعد { $n ->
        [zero] { $n } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $n } خانات
        [many] { $n } خانة
       *[other] { $n } خانة
    } إلى اليسار و{ $m ->
        [zero] { $m } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $m } خانات
        [many] { $m } خانة
       *[other] { $m } خانة
    } إلى الأسفل من الكمبيوتر الرئيسي
tile-position-left-above =
    على بُعد { $n ->
        [zero] { $n } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $n } خانات
        [many] { $n } خانة
       *[other] { $n } خانة
    } إلى اليسار و{ $m ->
        [zero] { $m } خانة
        [one] خانة واحدة
        [two] خانتين
        [few] { $m } خانات
        [many] { $m } خانة
       *[other] { $m } خانة
    } إلى الأعلى من الكمبيوتر الرئيسي
tile-position-right =
    { $n ->
        [1] إلى يمين الكمبيوتر الرئيسي
        [zero] على بُعد { $n } خانة إلى يمين الكمبيوتر الرئيسي
        [two] على بُعد خانتين إلى يمين الكمبيوتر الرئيسي
        [few] على بُعد { $n } خانات إلى يمين الكمبيوتر الرئيسي
        [many] على بُعد { $n } خانة إلى يمين الكمبيوتر الرئيسي
       *[other] على بُعد { $n } خانة إلى يمين الكمبيوتر الرئيسي
    }
tile-position-left =
    { $n ->
        [1] إلى يسار الكمبيوتر الرئيسي
        [zero] على بُعد { $n } خانة إلى يسار الكمبيوتر الرئيسي
        [two] على بُعد خانتين إلى يسار الكمبيوتر الرئيسي
        [few] على بُعد { $n } خانات إلى يسار الكمبيوتر الرئيسي
        [many] على بُعد { $n } خانة إلى يسار الكمبيوتر الرئيسي
       *[other] على بُعد { $n } خانة إلى يسار الكمبيوتر الرئيسي
    }
tile-position-below =
    { $n ->
        [1] تحت الكمبيوتر الرئيسي
        [zero] على بُعد { $n } خانة تحت الكمبيوتر الرئيسي
        [two] على بُعد خانتين تحت الكمبيوتر الرئيسي
        [few] على بُعد { $n } خانات تحت الكمبيوتر الرئيسي
        [many] على بُعد { $n } خانة تحت الكمبيوتر الرئيسي
       *[other] على بُعد { $n } خانة تحت الكمبيوتر الرئيسي
    }
tile-position-above =
    { $n ->
        [1] فوق الكمبيوتر الرئيسي
        [zero] على بُعد { $n } خانة فوق الكمبيوتر الرئيسي
        [two] على بُعد خانتين فوق الكمبيوتر الرئيسي
        [few] على بُعد { $n } خانات فوق الكمبيوتر الرئيسي
        [many] على بُعد { $n } خانة فوق الكمبيوتر الرئيسي
       *[other] على بُعد { $n } خانة فوق الكمبيوتر الرئيسي
    }

## Taking over as host

takeover-button = جعل هذا الكمبيوتر رئيسيًا بدلًا منه
takeover-in-progress = يجري تولّي الدور…
takeover-failed-no-answer = تعذّر تولّي الدور: لم يستجب الكمبيوتر الرئيسي
takeover-failed-denied = تعذّر تولّي الدور: رفض الكمبيوتر الرئيسي الطلب
takeover-host-offline = الكمبيوتر الرئيسي غير متصل بالشبكة. يجب قطع الاتصال أولًا، ثم جعل هذا الكمبيوتر رئيسيًا
takeover-host-too-old = إصدار RoamKey على الكمبيوتر الرئيسي أقدم ولا يدعم تسليم الدور
takeover-busy = يجري تسليم دور الكمبيوتر الرئيسي إلى كمبيوتر آخر
follow-host-prompt = سلّم الكمبيوتر الرئيسي دوره إلى الكمبيوتر «{ $name }». هل تريد الانضمام إليه؟
