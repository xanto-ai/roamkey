# German: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Dateien von „{ $name }“ werden empfangen…
        [1] „{ $what }“ wird von „{ $name }“ empfangen…
       *[other] { $count } Dateien werden von „{ $name }“ empfangen…
    }
notify-receiving-no-name =
    { $count ->
        [0] Dateien von einem anderen Computer werden empfangen…
        [1] „{ $what }“ wird von einem anderen Computer empfangen…
       *[other] { $count } Dateien werden von einem anderen Computer empfangen…
    }
notify-receiving-sized =
    { $count ->
        [0] Dateien von „{ $name }“ werden empfangen ({ $size })…
        [1] „{ $what }“ wird von „{ $name }“ empfangen ({ $size })…
       *[other] { $count } Dateien werden von „{ $name }“ empfangen ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Dateien von einem anderen Computer werden empfangen ({ $size })…
        [1] „{ $what }“ wird von einem anderen Computer empfangen ({ $size })…
       *[other] { $count } Dateien werden von einem anderen Computer empfangen ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Die Dateien sind bereit. Drücken Sie erneut die Tastenkombination zum Einfügen
        [1] „{ $what }“ ist bereit. Drücken Sie erneut die Tastenkombination zum Einfügen
       *[other] { $count } Dateien sind bereit. Drücken Sie erneut die Tastenkombination zum Einfügen
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Dateien nicht empfangen: Die Verbindung zu „{ $name }“ wurde unterbrochen
        [1] „{ $what }“ nicht empfangen: Die Verbindung zu „{ $name }“ wurde unterbrochen
       *[other] { $count } Dateien nicht empfangen: Die Verbindung zu „{ $name }“ wurde unterbrochen
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Dateien nicht empfangen: Die Verbindung zu einem anderen Computer wurde unterbrochen
        [1] „{ $what }“ nicht empfangen: Die Verbindung zu einem anderen Computer wurde unterbrochen
       *[other] { $count } Dateien nicht empfangen: Die Verbindung zu einem anderen Computer wurde unterbrochen
    }
notify-failed-no-space =
    { $count ->
        [0] Dateien nicht empfangen: Auf diesem Computer ist kein Speicherplatz mehr frei
        [1] „{ $what }“ nicht empfangen: Auf diesem Computer ist kein Speicherplatz mehr frei
       *[other] { $count } Dateien nicht empfangen: Auf diesem Computer ist kein Speicherplatz mehr frei
    }
notify-failed-not-writable = Ablegen in diesem Ordner nicht möglich: keine Berechtigung zum Schreiben
notify-failed-path-too-long =
    { $count ->
        [0] Dateien nicht empfangen: Der Zielpfad ist zu lang
        [1] „{ $what }“ nicht empfangen: Der Zielpfad ist zu lang
       *[other] { $count } Dateien nicht empfangen: Der Zielpfad ist zu lang
    }
notify-failed-contains-link =
    { $count ->
        [0] Dateien nicht übertragen: Sie enthalten symbolische Links, die sich nicht per Ziehen übertragen lassen. Verwenden Sie stattdessen Kopieren und Einfügen
        [1] „{ $what }“ nicht übertragen: Enthält symbolische Links, die sich nicht per Ziehen übertragen lassen. Verwenden Sie stattdessen Kopieren und Einfügen
       *[other] { $count } Dateien nicht übertragen: Sie enthalten symbolische Links, die sich nicht per Ziehen übertragen lassen. Verwenden Sie stattdessen Kopieren und Einfügen
    }
notify-failed-return-lost =
    { $count ->
        [0] Dateien nicht empfangen, als sie auf diesen Computer zurückgezogen wurden. Ziehen Sie erneut oder verwenden Sie Kopieren und Einfügen
        [1] „{ $what }“ nicht empfangen, als es auf diesen Computer zurückgezogen wurde. Ziehen Sie erneut oder verwenden Sie Kopieren und Einfügen
       *[other] { $count } Dateien nicht empfangen, als sie auf diesen Computer zurückgezogen wurden. Ziehen Sie erneut oder verwenden Sie Kopieren und Einfügen
    }
notify-failed-not-sent =
    { $count ->
        [0] Dateien nicht an „{ $name }“ gesendet: Der Computer ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
        [1] „{ $what }“ nicht an „{ $name }“ gesendet: Der Computer ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
       *[other] { $count } Dateien nicht an „{ $name }“ gesendet: Der Computer ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Dateien nicht an einen anderen Computer gesendet: Er ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
        [1] „{ $what }“ nicht an einen anderen Computer gesendet: Er ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
       *[other] { $count } Dateien nicht an einen anderen Computer gesendet: Er ist nicht verbunden oder das Senden von Dateien an ihn ist ausgeschaltet
    }
notify-send-failed =
    { $count ->
        [0] Dateien nicht gesendet: Eine Datei konnte nicht gelesen werden oder wurde beim Senden geändert
        [1] „{ $what }“ nicht gesendet: Konnte nicht gelesen werden oder wurde beim Senden geändert
       *[other] { $count } Dateien nicht gesendet: Eine Datei konnte nicht gelesen werden oder wurde beim Senden geändert
    }
notify-failed-other =
    { $count ->
        [0] Dateien nicht empfangen: Details im RoamKey-Protokoll
        [1] „{ $what }“ nicht empfangen: Details im RoamKey-Protokoll
       *[other] { $count } Dateien nicht empfangen: Details im RoamKey-Protokoll
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Dateien können hier nicht abgelegt werden. Sie wurden im Empfangsordner gespeichert
notify-failed-moved-away = Der Zeiger hat die Ablageposition verlassen, daher wurde nichts in die App eingefügt. Die Dateien wurden im Empfangsordner gespeichert
notify-failed-input-changed = Während der Übertragung gab es einen Klick, einen Tastendruck oder einen Fensterwechsel, daher wurde nichts in die App eingefügt. Die Dateien wurden im Empfangsordner gespeichert
notify-failed-not-accepted = Die App hat den Empfang der Dateien nicht bestätigt. Sie wurden im Empfangsordner gespeichert. Prüfen Sie die App und ziehen Sie sie bei Bedarf erneut hinein
notify-failed-elevated = Dieses Fenster läuft als Administrator und nimmt keine abgelegten Dateien an. Die Dateien wurden im Empfangsordner gespeichert
notify-failed-folder-gone = Der ursprüngliche Ordner existiert nicht mehr, daher wurde nichts darin abgelegt. Die Dateien wurden im Empfangsordner gespeichert
notify-failed-not-placed = Die Dateien konnten nicht im ursprünglichen Ordner abgelegt werden. Sie wurden im Empfangsordner gespeichert
notify-failed-no-room = Auf dem Laufwerk dieses Ordners ist nicht genug Speicherplatz frei, daher konnten die Dateien nicht darin abgelegt werden. Sie wurden im Empfangsordner gespeichert

## The transfer window (macOS)

notify-window-waiting = Warten darauf, dass der andere Computer sendet…
notify-window-received = Empfangen: { $done }
notify-window-received-of = Empfangen: { $done } von { $total }
notify-window-placing = Wird in „{ $folder }“ abgelegt…
notify-window-done-folder =
    { $count ->
        [0] Die Dateien wurden in „{ $folder }“ abgelegt
        [1] „{ $what }“ wurde in „{ $folder }“ abgelegt
       *[other] { $count } Dateien wurden in „{ $folder }“ abgelegt
    }
notify-window-done-app =
    { $count ->
        [0] Die Dateien wurden in die App eingefügt
        [1] „{ $what }“ wurde in die App eingefügt
       *[other] { $count } Dateien wurden in die App eingefügt
    }
notify-window-pasted =
    { $count ->
        [0] Die Dateien wurden empfangen und eingefügt
        [1] „{ $what }“ wurde empfangen und eingefügt
       *[other] { $count } Dateien wurden empfangen und eingefügt
    }
notify-window-cancelled =
    { $count ->
        [0] Empfang der Dateien abgebrochen
        [1] Empfang von „{ $what }“ abgebrochen
       *[other] Empfang von { $count } Dateien abgebrochen
    }
notify-window-cancel = Abbrechen
notify-window-reveal = Im Finder anzeigen
notify-window-close = Schließen

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } Link wurde nicht übertragen (symbolische Links können nicht an Windows gesendet werden)
       *[other] { $count } Links wurden nicht übertragen (symbolische Links können nicht an Windows gesendet werden)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } Link wurde nicht übertragen (symbolische Links können nicht an Windows gesendet werden); die übrigen Dateien wurden empfangen
       *[other] { $count } Links wurden nicht übertragen (symbolische Links können nicht an Windows gesendet werden); die übrigen Dateien wurden empfangen
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } Link wurde nicht gesendet (symbolische Links und Junctions können nicht an andere Computer gesendet werden)
       *[other] { $count } Links wurden nicht gesendet (symbolische Links und Junctions können nicht an andere Computer gesendet werden)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } Link wurde nicht gesendet (symbolische Links und Junctions können nicht an andere Computer gesendet werden); die übrigen Dateien wurden gesendet
       *[other] { $count } Links wurden nicht gesendet (symbolische Links und Junctions können nicht an andere Computer gesendet werden); die übrigen Dateien wurden gesendet
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } Name auf diesem Computer ungültig, umbenannt:
       *[other] { $count } Namen auf diesem Computer ungültig, umbenannt:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] und { $count } weitere; Liste im RoamKey-Protokoll
       *[other] und { $count } weitere; Liste im RoamKey-Protokoll
    }
notify-renamed-more-short =
    { $count ->
        [one] und { $count } weitere
       *[other] und { $count } weitere
    }

## Long text

notify-text-too-long = Dieser Text ist zu lang, um ihn auf Ihre anderen Computer zu kopieren ({ $size }, Limit: { $limit }). Speichern Sie ihn als Datei und kopieren Sie diese.
notify-text-peer-outdated = „{ $name }“ braucht eine neuere RoamKey-Version, um lange Texte zu empfangen. Kurze Texte funktionieren weiterhin.
notify-text-peer-outdated-no-name = Der andere Computer braucht eine neuere RoamKey-Version, um lange Texte zu empfangen. Kurze Texte funktionieren weiterhin.
notify-text-failed = Der lange Text, der auf „{ $name }“ kopiert wurde, ist nicht angekommen. Kopieren Sie ihn erneut.
notify-text-failed-no-name = Der lange Text, der auf einem anderen Computer kopiert wurde, ist nicht angekommen. Kopieren Sie ihn erneut.
notify-text-receiving = Langer Text von „{ $name }“ wird empfangen ({ $size })…
notify-text-receiving-no-name = Langer Text von einem anderen Computer wird empfangen ({ $size })…
notify-text-ready = Der lange Text ist angekommen. Sie können ihn jetzt einfügen.

## Other

notify-peer-unsupported = „{ $name }“ unterstützt die Dateiübertragung noch nicht. Tastatur, Maus und Text-Zwischenablage funktionieren weiterhin.
notify-peer-unsupported-no-name = Der andere Computer unterstützt die Dateiübertragung noch nicht. Tastatur, Maus und Text-Zwischenablage funktionieren weiterhin.
notify-unnamed-files = Dateien

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } Tastendruck ist nicht bei „{ $name }“ angekommen. Prüfen Sie dort den eingegebenen Text.
       *[other] { $count } Tastendrücke sind nicht bei „{ $name }“ angekommen. Prüfen Sie dort den eingegebenen Text.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } Tastendruck ist nicht beim anderen Computer angekommen. Prüfen Sie dort den eingegebenen Text.
       *[other] { $count } Tastendrücke sind nicht beim anderen Computer angekommen. Prüfen Sie dort den eingegebenen Text.
    }
