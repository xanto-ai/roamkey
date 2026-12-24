# Spanish: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Recibiendo los archivos de “{ $name }”…
        [1] Recibiendo “{ $what }” de “{ $name }”…
       *[other] Recibiendo { $count } archivos de “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Recibiendo los archivos de otro equipo…
        [1] Recibiendo “{ $what }” de otro equipo…
       *[other] Recibiendo { $count } archivos de otro equipo…
    }
notify-receiving-sized =
    { $count ->
        [0] Recibiendo los archivos de “{ $name }” ({ $size })…
        [1] Recibiendo “{ $what }” de “{ $name }” ({ $size })…
       *[other] Recibiendo { $count } archivos de “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Recibiendo los archivos de otro equipo ({ $size })…
        [1] Recibiendo “{ $what }” de otro equipo ({ $size })…
       *[other] Recibiendo { $count } archivos de otro equipo ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Los archivos están listos. Presiona de nuevo el atajo de pegar para pegarlos
        [1] “{ $what }” está listo. Presiona de nuevo el atajo de pegar para pegarlo
       *[other] { $count } archivos están listos. Presiona de nuevo el atajo de pegar para pegarlos
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] No se recibieron los archivos: se perdió la conexión con “{ $name }”
        [1] No se recibió “{ $what }”: se perdió la conexión con “{ $name }”
       *[other] No se recibieron { $count } archivos: se perdió la conexión con “{ $name }”
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] No se recibieron los archivos: se perdió la conexión con otro equipo
        [1] No se recibió “{ $what }”: se perdió la conexión con otro equipo
       *[other] No se recibieron { $count } archivos: se perdió la conexión con otro equipo
    }
notify-failed-no-space =
    { $count ->
        [0] No se recibieron los archivos: este equipo se quedó sin espacio
        [1] No se recibió “{ $what }”: este equipo se quedó sin espacio
       *[other] No se recibieron { $count } archivos: este equipo se quedó sin espacio
    }
notify-failed-not-writable = No se puede soltar en esta carpeta: no hay permiso de escritura
notify-failed-path-too-long =
    { $count ->
        [0] No se recibieron los archivos: la ruta de destino es demasiado larga
        [1] No se recibió “{ $what }”: la ruta de destino es demasiado larga
       *[other] No se recibieron { $count } archivos: la ruta de destino es demasiado larga
    }
notify-failed-contains-link =
    { $count ->
        [0] No se transfirieron los archivos: contienen enlaces simbólicos, que no se pueden llevar arrastrando. Usa copiar y pegar
        [1] No se transfirió “{ $what }”: contiene enlaces simbólicos, que no se pueden llevar arrastrando. Usa copiar y pegar
       *[other] No se transfirieron { $count } archivos: contienen enlaces simbólicos, que no se pueden llevar arrastrando. Usa copiar y pegar
    }
notify-failed-return-lost =
    { $count ->
        [0] No se recibieron los archivos arrastrados de vuelta a este equipo. Arrástralos de nuevo o usa copiar y pegar
        [1] No se recibió “{ $what }”, arrastrado de vuelta a este equipo. Arrástralo de nuevo o usa copiar y pegar
       *[other] No se recibieron { $count } archivos arrastrados de vuelta a este equipo. Arrástralos de nuevo o usa copiar y pegar
    }
notify-failed-not-sent =
    { $count ->
        [0] No se enviaron los archivos a “{ $name }”: ese equipo no está conectado o el envío de archivos a él está desactivado
        [1] No se envió “{ $what }” a “{ $name }”: ese equipo no está conectado o el envío de archivos a él está desactivado
       *[other] No se enviaron { $count } archivos a “{ $name }”: ese equipo no está conectado o el envío de archivos a él está desactivado
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] No se enviaron los archivos a otro equipo: ese equipo no está conectado o el envío de archivos a él está desactivado
        [1] No se envió “{ $what }” a otro equipo: ese equipo no está conectado o el envío de archivos a él está desactivado
       *[other] No se enviaron { $count } archivos a otro equipo: ese equipo no está conectado o el envío de archivos a él está desactivado
    }
notify-send-failed =
    { $count ->
        [0] No se enviaron los archivos: no se pudo leer un archivo o cambió durante el envío
        [1] No se envió “{ $what }”: no se pudo leer un archivo o cambió durante el envío
       *[other] No se enviaron { $count } archivos: no se pudo leer un archivo o cambió durante el envío
    }
notify-failed-other =
    { $count ->
        [0] No se recibieron los archivos: consulta el registro de RoamKey para ver los detalles
        [1] No se recibió “{ $what }”: consulta el registro de RoamKey para ver los detalles
       *[other] No se recibieron { $count } archivos: consulta el registro de RoamKey para ver los detalles
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = No se pueden soltar archivos aquí. Los archivos se guardaron en la carpeta de recepción
notify-failed-moved-away = El puntero salió de la posición de destino, así que no se colocó nada en la aplicación. Los archivos se guardaron en la carpeta de recepción
notify-failed-input-changed = Hubo un clic, una pulsación de tecla o un cambio de ventana durante la transferencia, así que no se colocó nada en la aplicación. Los archivos se guardaron en la carpeta de recepción
notify-failed-not-accepted = La aplicación no confirmó la recepción de los archivos. Se guardaron en la carpeta de recepción. Revisa la aplicación y, si hace falta, arrástralos de nuevo
notify-failed-elevated = Esta ventana se ejecuta como administrador y no admite que se suelten archivos. Los archivos se guardaron en la carpeta de recepción

## Files dropped on an app that did not take them; they are gone (macOS)

notify-discarded-moved-away =
    { $count ->
        [0] No se colocaron los archivos en la aplicación: no los aceptó y el puntero había salido de la posición de destino. Arrástralos de nuevo
        [1] No se colocó “{ $what }” en la aplicación: no lo aceptó y el puntero había salido de la posición de destino. Arrástralo de nuevo
       *[other] No se colocaron { $count } archivos en la aplicación: no los aceptó y el puntero había salido de la posición de destino. Arrástralos de nuevo
    }
notify-discarded-input-changed =
    { $count ->
        [0] No se colocaron los archivos en la aplicación: hubo un clic, una pulsación de tecla o un cambio de ventana durante la transferencia. Arrástralos de nuevo
        [1] No se colocó “{ $what }” en la aplicación: hubo un clic, una pulsación de tecla o un cambio de ventana durante la transferencia. Arrástralo de nuevo
       *[other] No se colocaron { $count } archivos en la aplicación: hubo un clic, una pulsación de tecla o un cambio de ventana durante la transferencia. Arrástralos de nuevo
    }
notify-discarded-not-accepted =
    { $count ->
        [0] No se colocaron los archivos en la aplicación: no confirmó haberlos recibido. Revisa la aplicación antes de intentarlo de nuevo
        [1] No se colocó “{ $what }” en la aplicación: no confirmó haberlo recibido. Revisa la aplicación antes de intentarlo de nuevo
       *[other] No se colocaron { $count } archivos en la aplicación: no confirmó haberlos recibido. Revisa la aplicación antes de intentarlo de nuevo
    }

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] No se transfirió { $count } enlace (los enlaces simbólicos no se pueden enviar a Windows)
       *[other] No se transfirieron { $count } enlaces (los enlaces simbólicos no se pueden enviar a Windows)
    }
notify-links-skipped-rest =
    { $count ->
        [one] No se transfirió { $count } enlace (los enlaces simbólicos no se pueden enviar a Windows); se recibieron los demás archivos
       *[other] No se transfirieron { $count } enlaces (los enlaces simbólicos no se pueden enviar a Windows); se recibieron los demás archivos
    }
notify-links-not-sent =
    { $count ->
        [one] No se envió { $count } enlace (los enlaces simbólicos y los puntos de unión no se pueden enviar a otros equipos)
       *[other] No se enviaron { $count } enlaces (los enlaces simbólicos y los puntos de unión no se pueden enviar a otros equipos)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] No se envió { $count } enlace (los enlaces simbólicos y los puntos de unión no se pueden enviar a otros equipos); se enviaron los demás archivos
       *[other] No se enviaron { $count } enlaces (los enlaces simbólicos y los puntos de unión no se pueden enviar a otros equipos); se enviaron los demás archivos
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } nombre no válido en este equipo se renombró:
       *[other] { $count } nombres no válidos en este equipo se renombraron:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] y { $count } más; consulta el registro de RoamKey
       *[other] y { $count } más; consulta el registro de RoamKey
    }
notify-renamed-more-short =
    { $count ->
        [one] y { $count } más
       *[other] y { $count } más
    }

## Other

notify-peer-unsupported = “{ $name }” aún no admite la transferencia de archivos. El teclado, el ratón y el portapapeles de texto siguen funcionando.
notify-peer-unsupported-no-name = El otro equipo aún no admite la transferencia de archivos. El teclado, el ratón y el portapapeles de texto siguen funcionando.
notify-unnamed-files = Archivo

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } pulsación de tecla no llegó a “{ $name }”. Revisa lo que escribiste allí.
       *[other] { $count } pulsaciones de teclas no llegaron a “{ $name }”. Revisa lo que escribiste allí.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } pulsación de tecla no llegó al otro equipo. Revisa lo que escribiste allí.
       *[other] { $count } pulsaciones de teclas no llegaron al otro equipo. Revisa lo que escribiste allí.
    }
