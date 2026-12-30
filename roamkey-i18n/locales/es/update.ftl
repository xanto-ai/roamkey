# Spanish: new versions of RoamKey.

## Card in the main window: titles
update-available = RoamKey { $version } está disponible
update-behind = Algunos equipos tienen una versión anterior
update-preparing = Preparando RoamKey { $version }…
update-waiting-files = Esperando a que lleguen los archivos
update-blocked-one = “{ $name }” no está listo
update-blocked-here = Este equipo no está listo
update-blocked-some =
    { $n ->
        [one] { $n } equipo no está listo
       *[other] { $n } equipos no están listos
    }
update-countdown =
    { $n ->
        [one] Se instalará en { $n } segundo
       *[other] Se instalará en { $n } segundos
    }
update-installing = Instalando RoamKey { $version }…
update-done = Actualizado a RoamKey { $version }
update-one-more-step = Actualizado, falta un paso
update-not-all = Algunos equipos no se actualizaron
update-not-done = No se pudo actualizar

## Card in the main window: explanations below the title
update-this-has = Este equipo tiene la versión { $version }
update-this-is-new = Este equipo ya tiene la versión { $version }
update-count =
    { $n ->
        [one] Se actualizará { $n } de { $m } equipos
       *[other] Se actualizarán { $n } de { $m } equipos
    }
update-on-host = Actualízalo desde el equipo principal “{ $name }”
update-by-hand = Para los equipos que actualices manualmente, descarga el instalador desde “Página de descarga”
update-keep-working = Puedes seguir trabajando. Se instalará en cuanto esté listo
update-keep-working-all = Puedes seguir trabajando. No se instalará nada hasta que todos los equipos estén listos
update-files-moving = La actualización seguirá cuando hayan llegado todos los archivos
update-nothing-installed = Todavía no se ha instalado nada
update-will-reopen = RoamKey se cierra y se vuelve a abrir solo; el teclado y el ratón se detienen un momento
update-started-by = Iniciada en el equipo principal “{ $name }”
update-all-done =
    { $n ->
        [2] Los dos equipos están al día
        [one] { $n } equipo está al día
       *[other] Los { $n } equipos están al día
    }

## Card in the main window: list of computers
update-this-computer = Este equipo
update-plan-update = Se actualizará
update-plan-current = Al día
update-plan-offline = Sin conexión, no se actualizará esta vez
update-plan-too-old = Versión demasiado antigua para actualizarse sola; actualízala manualmente
update-plan-platform = En este sistema se actualiza manualmente; consulta cómo en “Página de descarga”
update-plan-disk-image = Primero mueve RoamKey a la carpeta “Aplicaciones” y luego ábrelo desde ahí
update-plan-not-writable = RoamKey no se puede reemplazar donde está; actualízalo manualmente
update-plan-not-installed = No se instaló con el instalador; actualízalo manualmente
update-plan-there = Actualízalo en ese equipo
update-stage-idle = En espera
update-stage-downloading = Descargando, { $n } %
update-stage-checking = Comprobando la descarga
update-stage-ready = Listo
update-stage-installing = Instalando
update-stage-done = Actualizado
update-rolled-back = No se actualizó; se volvió a la versión anterior
update-needs-permission = Actualizado, pero el teclado y el ratón aún no funcionan. En ese equipo, sigue los pasos que muestra RoamKey para volver a permitir su uso
update-needs-permission-here = Actualizado, pero el teclado y el ratón aún no funcionan. Sigue los pasos que muestra RoamKey para volver a permitir su uso

## Why something did not work
update-error-no-info = GitHub, Gitee y roamkey.ai no responden. Comprueba la conexión a internet
update-error-bad-info = La información recibida sobre nuevas versiones no es de confianza y no se usó. Inténtalo de nuevo más tarde
update-error-not-offered = Esta versión se retiró y ya no se puede instalar
update-error-download = La descarga no se completó. Comprueba la conexión a internet
update-error-corrupt = El archivo descargado no es el correcto, así que no se instaló
update-error-publisher = La aplicación descargada no es de los creadores de RoamKey, así que no se instaló
update-error-no-space = No hay suficiente espacio libre
update-error-not-writable = No hay permiso para reemplazar RoamKey; actualízalo manualmente
update-error-system-too-old = El sistema operativo es demasiado antiguo para esta versión
update-error-install = No se pudo instalar; se sigue usando la versión anterior
update-error-did-not-start = La nueva versión no se abrió, así que se volvió a la anterior
update-error-busy = Ya hay otra actualización en curso
update-error-interrupted = RoamKey se cerró o el equipo se apagó a mitad de la actualización
update-error-offline = El equipo se quedó sin conexión
update-error-missing = No se ha vuelto a conectar desde la actualización. Comprueba que esté encendido y que RoamKey esté abierto
update-error-other = Ocurrió un problema inesperado. Inténtalo de nuevo

## Card in the main window: buttons
update-start = Actualizar
update-start-all = Actualizar todos
update-skip = Omitir esta versión
update-whats-new = Novedades
update-details = Detalles
update-less = Mostrar menos
update-page = Página de descarga
update-retry = Reintentar
update-without-failed = Actualizar primero los demás
update-cancel = Cancelar
update-dismiss = Entendido

## Settings window, "About" group
update-auto-title = Buscar nuevas versiones automáticamente
update-auto-hint = Consulta GitHub, Gitee y roamkey.ai una vez al día. No se envía nada sobre ti.
update-check-title = Nueva versión
update-check-button = Buscar ahora
update-view = Ver
update-check-never = Todavía no se ha buscado
update-checking = Buscando…
update-up-to-date = Tienes la versión más reciente
update-check-failed = No se pudo buscar una nueva versión

## System notifications, once per version while the window is closed
update-notify-available = RoamKey { $version } está disponible. Abre RoamKey para actualizarlo.
update-notify-on-host = RoamKey { $version } está disponible. Actualízalo desde el equipo principal “{ $name }”.
