# Russian: new versions of RoamKey.

## Card in the main window: titles
update-available = Доступна новая версия: RoamKey { $version }
update-behind = На некоторых компьютерах старая версия
update-preparing = Подготовка RoamKey { $version }…
update-waiting-files = Ожидание окончания передачи файлов
update-blocked-one = Компьютер «{ $name }» не готов
update-blocked-here = Этот компьютер не готов
update-blocked-some =
    { $n ->
        [one] { $n } компьютер не готов
        [few] { $n } компьютера не готовы
        [many] { $n } компьютеров не готовы
       *[other] { $n } компьютера не готовы
    }
update-countdown =
    { $n ->
        [one] Установка через { $n } секунду
        [few] Установка через { $n } секунды
        [many] Установка через { $n } секунд
       *[other] Установка через { $n } секунды
    }
update-installing = Установка RoamKey { $version }…
update-done = Обновлено до RoamKey { $version }
update-one-more-step = Обновлено, остался один шаг
update-not-all = Некоторые компьютеры не обновлены
update-not-done = Обновить не удалось

## Card in the main window: explanations below the title
update-this-has = На этом компьютере версия { $version }
update-this-is-new = На этом компьютере уже версия { $version }
update-count = Будет обновлено компьютеров: { $n } из { $m }
update-on-host = Запустите обновление на основном компьютере «{ $name }»
update-by-hand = Установщик для компьютеров, которые вы обновляете вручную, доступен по кнопке «Страница загрузки»
update-keep-working = Можно продолжать работу. Установка начнётся, когда всё будет готово
update-keep-working-all = Можно продолжать работу. Установка начнётся, только когда все компьютеры будут готовы
update-files-moving = Обновление продолжится, когда все файлы будут переданы
update-nothing-installed = Пока ничего не установлено
update-will-reopen = RoamKey сам закроется и снова откроется; клавиатура и мышь ненадолго перестанут работать
update-started-by = Запущено на основном компьютере «{ $name }»
update-all-done =
    { $n ->
        [2] Оба компьютера обновлены
        [one] Все { $n } компьютер обновлены
        [few] Все { $n } компьютера обновлены
        [many] Все { $n } компьютеров обновлены
       *[other] Все { $n } компьютера обновлены
    }

## Card in the main window: list of computers
update-this-computer = Этот компьютер
update-plan-update = Будет обновлён
update-plan-current = Уже обновлён
update-plan-offline = Не в сети, в этот раз не обновится
update-plan-too-old = Слишком старая версия, сама не обновится; обновите вручную
update-plan-platform = В этой системе обновите вручную; инструкция доступна по кнопке «Страница загрузки»
update-plan-disk-image = Сначала переместите RoamKey в папку «Программы», затем откройте оттуда
update-plan-not-writable = В текущей папке заменить RoamKey нельзя; обновите вручную
update-plan-not-installed = Установлено без установщика; обновите вручную
update-plan-there = Обновите на том компьютере
update-stage-idle = Ожидание
update-stage-downloading = Загрузка, { $n } %
update-stage-checking = Проверка загруженного файла
update-stage-ready = Готов
update-stage-installing = Установка
update-stage-done = Обновлён
update-rolled-back = Не обновлён; возвращена старая версия
update-needs-permission = Компьютер обновлён, но клавиатура и мышь пока не работают. Выполните на нём шаги, которые показывает RoamKey, чтобы снова разрешить доступ
update-needs-permission-here = Компьютер обновлён, но клавиатура и мышь пока не работают. Выполните шаги, которые показывает RoamKey, чтобы снова разрешить доступ

## Why something did not work
update-error-no-info = GitHub, Gitee и roamkey.ai не отвечают. Проверьте подключение к интернету
update-error-bad-info = Полученным сведениям о новых версиях нельзя доверять, поэтому они не использованы. Попробуйте позже
update-error-not-offered = Эта версия отозвана, установить её больше нельзя
update-error-download = Загрузка не завершена. Проверьте подключение к интернету
update-error-corrupt = Загружен не тот файл, поэтому он не установлен
update-error-publisher = Загруженное приложение не от создателей RoamKey, поэтому оно не установлено
update-error-no-space = Недостаточно свободного места
update-error-not-writable = Нет прав на замену RoamKey; обновите вручную
update-error-system-too-old = Операционная система слишком старая для этой версии
update-error-install = Установить не удалось; по-прежнему используется старая версия
update-error-did-not-start = Новая версия не открылась, поэтому возвращена старая
update-error-busy = Уже выполняется другое обновление
update-error-interrupted = Во время обновления RoamKey закрыли или компьютер выключили
update-error-offline = Компьютер больше не в сети
update-error-missing = После обновления не подключился снова. Проверьте, включён ли компьютер и открыто ли на нём приложение RoamKey
update-error-other = Произошла непредвиденная ошибка. Попробуйте ещё раз

## Card in the main window: buttons
update-start = Обновить
update-start-all = Обновить все
update-skip = Пропустить эту версию
update-whats-new = Что нового
update-details = Подробнее
update-less = Свернуть
update-page = Страница загрузки
update-retry = Повторить
update-without-failed = Сначала обновить остальные
update-cancel = Отменить
update-dismiss = Понятно

## Settings window, "About" group
update-auto-title = Автоматически проверять наличие новых версий
update-auto-hint = Раз в день обращается к GitHub, Gitee и roamkey.ai. Сведения о вас не отправляются.
update-check-title = Новая версия
update-check-button = Проверить сейчас
update-view = Показать
update-check-never = Проверки ещё не было
update-checking = Проверка…
update-up-to-date = У вас самая новая версия
update-check-failed = Не удалось проверить наличие новой версии

## System notifications, once per version while the window is closed
update-notify-available = Доступна новая версия: RoamKey { $version }. Откройте RoamKey, чтобы обновить.
update-notify-on-host = Доступна новая версия: RoamKey { $version }. Запустите обновление на основном компьютере «{ $name }».
