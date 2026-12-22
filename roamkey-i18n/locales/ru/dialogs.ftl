# Russian: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = Настройка RoamKey
perm-accessibility-title = Универсальный доступ
perm-accessibility-hint = Позволяет RoamKey перемещать указатель и вводить текст на этом Mac, когда вы управляете им с другого компьютера.
perm-open-settings = Открыть настройки
perm-input-monitoring-title = Мониторинг ввода
perm-input-monitoring-hint = Позволяет RoamKey отслеживать клавиатуру и мышь этого Mac, чтобы с ними можно было переходить на другие ваши компьютеры.
perm-restart-explain = Разрешение «Универсальный доступ» включено, и этого достаточно для работы RoamKey. Чтобы начать, перезапустите RoamKey; разрешение «Мониторинг ввода» можно включить позже.
perm-restart = Перезапустить RoamKey
perm-headline-missing =
    { $n ->
        [one] RoamKey нужно ещё { $n } разрешение
        [few] RoamKey нужно ещё { $n } разрешения
        [many] RoamKey нужно ещё { $n } разрешений
       *[other] RoamKey нужно ещё { $n } разрешения
    }
perm-summary-waiting = В macOS включить их можете только вы сами. Для каждого пункта, который ещё не разрешён, нажмите «Открыть настройки» и включите RoamKey.
perm-footer-waiting = Это окно обновляется само. Когда всё будет разрешено, RoamKey перезапустится автоматически.
perm-headline-all-allowed = Всё разрешено
perm-summary-checking = Повторная проверка…
perm-headline-all-set = Всё готово
perm-summary-relaunching = Все разрешения получены. RoamKey перезапускается, чтобы они вступили в силу…
perm-headline-restarting = Перезапуск RoamKey
perm-summary-relaunching-ax = Разрешение «Универсальный доступ» включено. RoamKey перезапускается, чтобы оно вступило в силу…
perm-summary-reopen-all = Все разрешения получены. Завершите RoamKey и откройте снова, чтобы они вступили в силу.
perm-footer-cannot-restart = Эта копия RoamKey не может перезапуститься сама.
perm-headline-almost-done = Почти готово
perm-summary-reopen-ax = Разрешение «Универсальный доступ» включено. Завершите RoamKey и откройте снова, чтобы оно вступило в силу.
perm-allowed = Разрешено
perm-not-allowed = Не разрешено

## Lock recovery window (macOS only)
lock-hide = Скрыть
lock-hide-tooltip = Скрыть эту подсказку; Mac при этом не блокируется и не разблокируется
lock-locked-title = Mac заблокирован
lock-locked-instructions = RoamKey приостановил передачу ввода и вернул клавиатуру компьютеру Mac. Используйте клавиатуру, физически подключённую к самому Mac: один раз нажмите Shift, чтобы вывести его из сна, не вводя символов, и подождите. Если в этом окне по-прежнему написано, что Mac заблокирован, введите на той же клавиатуре свой пароль для Mac и нажмите Return.
lock-locked-assurance = Здесь ничего не вводится. RoamKey никогда не считывает, не сохраняет и не отправляет ваш пароль.
lock-locked-status = Ожидание подтверждения разблокировки…
lock-unavailable-title = Состояние Mac неизвестно
lock-unavailable-instructions = RoamKey больше не может подтвердить, заблокирован ли Mac. Не вводите пароль, пока показано это сообщение. Переключите монитор на Mac, используйте Touch ID или Apple Watch либо свой аппаратный переключатель ввода.
lock-unavailable-assurance = RoamKey никогда не попросит пароль от вашего Mac и не станет его передавать.
lock-unavailable-status = Ожидание повторного подключения Mac…
lock-unlocked-title = Mac разблокирован
lock-unlocked-instructions = Чтобы начать новый сеанс передачи ввода, переведите указатель через настроенный край экрана.
lock-unlocked-assurance = Предыдущий сеанс управления не возобновлён автоматически.
lock-unlocked-status = Разблокировка подтверждена
lock-peer-source = Состояние сообщено с { $addr }, подлинность проверена

## Windows for adding and confirming a computer
authorize-title = Неавторизованный компьютер
authorize-explain = Неавторизованный компьютер пытается подключиться. Авторизовать его?
fingerprint-sha256 = Отпечаток SHA-256
fingerprint-title = Добавление отпечатка сертификата
fingerprint-explain = Отпечаток сертификата — это уникальный идентификатор компьютера.
fingerprint-where = Его можно найти в разделе `Основные` на компьютере, который вы хотите подключить.
fingerprint-description = Описание
fingerprint-confirm = Подтвердить

## Clipboard privacy window
privacy-suppressed-hint = Если активное приложение на этом компьютере есть в списке ниже, содержимое его буфера обмена не передаётся на другие компьютеры.
privacy-empty = Исключённых приложений пока нет — добавьте приложение ниже.
privacy-add-title = Добавить приложение
privacy-add-button = Добавить в список исключений
privacy-app-picker-title = Приложение
privacy-pick-hint = Выберите запущенное приложение, которое нужно исключить.
privacy-remove-tooltip = Удалить из списка исключений
