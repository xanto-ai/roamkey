# Russian: settings window, release shortcut and language setting.

language-save-failed = Не удалось сохранить настройку языка
language-title = Язык
language-follow-system = Как в системе

## Settings window, warnings at the top
settings-capture-status-title = Состояние чтения и выполнения ввода
settings-capture-disabled-title = Чтение клавиатуры и мыши выключено
settings-capture-disabled-hint = Требуется для исходящих и входящих подключений.
settings-emulation-disabled-title = Выполнение полученного ввода выключено
settings-emulation-disabled-hint = Требуется для входящих подключений.
settings-reenable = Включить снова
settings-relaunch-required-title = Требуется перезапуск
settings-relaunch-required-hint = Разрешение «Универсальный доступ» получено. Перезапустите приложение, чтобы включить чтение и выполнение ввода.
settings-relaunch = Перезапустить
settings-grant-hint = Чтобы включить, предоставьте разрешение «Универсальный доступ».
settings-grant = Предоставить
settings-relaunch-manually = Завершите RoamKey и откройте снова.

## Settings window, "General" group
settings-general-title = Основные
settings-hostname-port-title = Имя в сети и порт
settings-hostname-unknown = Не удалось определить имя в сети
settings-fingerprint-title = Отпечаток сертификата
settings-launch-at-login = Запускать при входе в систему
settings-launch-at-login-hint = RoamKey будет запускаться в фоновом режиме, когда вы входите в систему
settings-port-failed = Порт не изменён: { $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = Автоматическое освобождение указателя
settings-auto-release-hint = Запасной способ освободить указатель, когда управляемый компьютер не может сообщить, что указатель дошёл до края его экрана, — обычно потому, что тот экран заблокирован. Не влияет на компьютеры, которые освобождают указатель сами. Сочетание клавиш для освобождения указателя работает в любом случае.
settings-release-threshold-title = Порог освобождения
settings-release-threshold-hint = На сколько пикселей нужно продолжать двигать мышь за край, через который вошёл указатель, чтобы он освободился автоматически.
settings-threshold-disabled = Выключено
settings-threshold-px = { $n } px
settings-threshold-off = выкл.

## Settings window, "Outgoing Connections" group
settings-outgoing-title = Исходящие подключения
settings-add = Добавить
settings-no-connections-title = Нет подключений
settings-no-connections-hint = Добавьте новый компьютер кнопкой «+».

## Settings window, "Incoming Connections" group
settings-incoming-title = Входящие подключения
settings-authorize = Авторизовать
settings-no-devices-title = Нет зарегистрированных компьютеров
settings-no-devices-hint = Чтобы авторизовать новый компьютер, нажмите кнопку «Авторизовать».

## Settings window, "Network Discovery" group
settings-discovery-title = Обнаружение в сети
settings-discovery-hint = Публиковать и читать записи Bonjour, чтобы для компьютера с несколькими сетевыми подключениями другие компьютеры могли выбрать то, которое предпочитает его система. Выключите в сетях, где многоадресную рассылку mDNS блокирует брандмауэр.
settings-mdns-title = Обнаружение по mDNS
settings-mdns-hint = Использовать _roamkey._udp.local. для подсказок о порядке сетевых служб.

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = Конфиденциальность буфера обмена
settings-clipboard-privacy-hint = Приложения из этого списка никогда не делятся своим буфером обмена с другими компьютерами. Это полезно для менеджеров паролей и других программ, буфер обмена которых вы не хотите синхронизировать.
settings-suppressed-apps = Исключённые приложения
settings-apps-count =
    { $n ->
        [one] { $n } приложение
        [few] { $n } приложения
        [many] { $n } приложений
       *[other] { $n } приложения
    }
settings-manage = Настроить

## Settings window, "Release Shortcut" group
shortcut-title = Сочетание клавиш для освобождения
shortcut-hint = Удерживайте это сочетание клавиш, чтобы освободить курсор и вернуть его на этот компьютер, когда его захватил другой компьютер. Чтобы изменить сочетание, щёлкните кнопку с клавишами и нажмите новое.
shortcut-release-title = Освободить мышь
shortcut-release-hint = По умолчанию: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Щёлкните и нажмите сочетание клавиш, которое будет освобождать мышь. Esc — отмена.
shortcut-click-to-set = Щёлкните, чтобы задать
shortcut-press = Нажмите сочетание клавиш…

## Settings window, "About" group
settings-about-title = О приложении
settings-version-title = Версия
settings-version-value = { $version } · сборка { $commit }
settings-copy-version-tooltip = Скопировать полные сведения о версии
settings-built-title = Дата сборки
settings-source-title = Исходный код

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Mac разблокирован. Чтобы возобновить передачу ввода, переведите указатель через настроенный край экрана.
settings-local-unsupported = На компьютере «{ $name }» скопировали файлы, но этот компьютер пока не поддерживает передачу файлов.
settings-local-unsupported-no-name = На другом компьютере скопировали файлы, но этот компьютер пока не поддерживает передачу файлов.
