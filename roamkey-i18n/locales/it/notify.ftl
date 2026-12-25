# Italian: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Ricezione dei file da “{ $name }”…
        [1] Ricezione di “{ $what }” da “{ $name }”…
       *[other] Ricezione di { $count } file da “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Ricezione dei file da un altro computer…
        [1] Ricezione di “{ $what }” da un altro computer…
       *[other] Ricezione di { $count } file da un altro computer…
    }
notify-receiving-sized =
    { $count ->
        [0] Ricezione dei file da “{ $name }” ({ $size })…
        [1] Ricezione di “{ $what }” da “{ $name }” ({ $size })…
       *[other] Ricezione di { $count } file da “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Ricezione dei file da un altro computer ({ $size })…
        [1] Ricezione di “{ $what }” da un altro computer ({ $size })…
       *[other] Ricezione di { $count } file da un altro computer ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] I file sono pronti. Premi di nuovo la scorciatoia Incolla per incollarli
        [1] “{ $what }” è pronto. Premi di nuovo la scorciatoia Incolla per incollarlo
       *[other] { $count } file sono pronti. Premi di nuovo la scorciatoia Incolla per incollarli
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] File non ricevuti: la connessione con “{ $name }” è stata persa
        [1] “{ $what }” non ricevuto: la connessione con “{ $name }” è stata persa
       *[other] { $count } file non ricevuti: la connessione con “{ $name }” è stata persa
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] File non ricevuti: la connessione con un altro computer è stata persa
        [1] “{ $what }” non ricevuto: la connessione con un altro computer è stata persa
       *[other] { $count } file non ricevuti: la connessione con un altro computer è stata persa
    }
notify-failed-no-space =
    { $count ->
        [0] File non ricevuti: questo computer non ha più spazio
        [1] “{ $what }” non ricevuto: questo computer non ha più spazio
       *[other] { $count } file non ricevuti: questo computer non ha più spazio
    }
notify-failed-not-writable = Impossibile rilasciare i file in questa cartella: nessun permesso di scrittura
notify-failed-path-too-long =
    { $count ->
        [0] File non ricevuti: il percorso di destinazione è troppo lungo
        [1] “{ $what }” non ricevuto: il percorso di destinazione è troppo lungo
       *[other] { $count } file non ricevuti: il percorso di destinazione è troppo lungo
    }
notify-failed-contains-link =
    { $count ->
        [0] File non trasferiti: contengono collegamenti simbolici, che il trascinamento non può trasportare. Usa invece copia e incolla
        [1] “{ $what }” non trasferito: contiene collegamenti simbolici, che il trascinamento non può trasportare. Usa invece copia e incolla
       *[other] { $count } file non trasferiti: contengono collegamenti simbolici, che il trascinamento non può trasportare. Usa invece copia e incolla
    }
notify-failed-return-lost =
    { $count ->
        [0] I file riportati su questo computer trascinandoli non sono stati ricevuti. Trascinali ancora, oppure usa copia e incolla
        [1] “{ $what }”, riportato su questo computer trascinandolo, non è stato ricevuto. Trascinalo ancora, oppure usa copia e incolla
       *[other] { $count } file riportati su questo computer trascinandoli non sono stati ricevuti. Trascinali ancora, oppure usa copia e incolla
    }
notify-failed-not-sent =
    { $count ->
        [0] File non inviati a “{ $name }”: quel computer non è connesso, oppure l’invio di file verso di esso è disattivato
        [1] “{ $what }” non inviato a “{ $name }”: quel computer non è connesso, oppure l’invio di file verso di esso è disattivato
       *[other] { $count } file non inviati a “{ $name }”: quel computer non è connesso, oppure l’invio di file verso di esso è disattivato
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] File non inviati a un altro computer: non è connesso, oppure l’invio di file verso di esso è disattivato
        [1] “{ $what }” non inviato a un altro computer: non è connesso, oppure l’invio di file verso di esso è disattivato
       *[other] { $count } file non inviati a un altro computer: non è connesso, oppure l’invio di file verso di esso è disattivato
    }
notify-send-failed =
    { $count ->
        [0] File non inviati: un file non è leggibile, oppure è cambiato durante l’invio
        [1] “{ $what }” non inviato: non è leggibile, oppure è cambiato durante l’invio
       *[other] { $count } file non inviati: uno non è leggibile, oppure è cambiato durante l’invio
    }
notify-failed-other =
    { $count ->
        [0] File non ricevuti: vedi il registro di RoamKey per i dettagli
        [1] “{ $what }” non ricevuto: vedi il registro di RoamKey per i dettagli
       *[other] { $count } file non ricevuti: vedi il registro di RoamKey per i dettagli
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Qui non si possono rilasciare file. I file sono stati salvati nella cartella di ricezione
notify-failed-moved-away = Il cursore ha lasciato la posizione di rilascio, quindi nulla è stato inserito nell’app. I file sono stati salvati nella cartella di ricezione
notify-failed-input-changed = Durante il trasferimento c’è stato un clic, un tasto premuto o un cambio di finestra, quindi nulla è stato inserito nell’app. I file sono stati salvati nella cartella di ricezione
notify-failed-not-accepted = L’app non ha confermato la ricezione dei file. Sono stati salvati nella cartella di ricezione. Controlla l’app, poi trascinali di nuovo se serve
notify-failed-elevated = Questa finestra è in esecuzione come amministratore e non può ricevere un rilascio. I file sono stati salvati nella cartella di ricezione
notify-failed-folder-gone = La cartella originale non esiste più, quindi non vi è stato inserito nulla. I file sono stati salvati nella cartella di ricezione
notify-failed-not-placed = Non è stato possibile inserire i file nella cartella originale. Sono stati salvati nella cartella di ricezione
notify-failed-no-room = Non c’è abbastanza spazio sul disco di quella cartella, quindi non è stato possibile inserirvi i file. Sono stati salvati nella cartella di ricezione

## The transfer window (macOS)

notify-window-waiting = In attesa che l’altro computer invii…
notify-window-received = Ricevuto: { $done }
notify-window-received-of = Ricevuto: { $done } di { $total }
notify-window-placing = Inserimento in “{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] I file sono stati inseriti in “{ $folder }”
        [1] “{ $what }” è stato inserito in “{ $folder }”
       *[other] { $count } file sono stati inseriti in “{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] I file sono stati inseriti nell’app
        [1] “{ $what }” è stato inserito nell’app
       *[other] { $count } file sono stati inseriti nell’app
    }
notify-window-pasted =
    { $count ->
        [0] I file sono stati ricevuti e incollati
        [1] “{ $what }” è stato ricevuto e incollato
       *[other] { $count } file sono stati ricevuti e incollati
    }
notify-window-cancelled =
    { $count ->
        [0] Ricezione dei file annullata
        [1] Ricezione di “{ $what }” annullata
       *[other] Ricezione di { $count } file annullata
    }
notify-window-cancel = Annulla
notify-window-reveal = Mostra nel Finder
notify-window-close = Chiudi

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } collegamento non è stato trasferito (i collegamenti simbolici non possono essere inviati a Windows)
       *[other] { $count } collegamenti non sono stati trasferiti (i collegamenti simbolici non possono essere inviati a Windows)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } collegamento non è stato trasferito (i collegamenti simbolici non possono essere inviati a Windows); gli altri file sono stati ricevuti
       *[other] { $count } collegamenti non sono stati trasferiti (i collegamenti simbolici non possono essere inviati a Windows); gli altri file sono stati ricevuti
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } collegamento non è stato inviato (i collegamenti simbolici e le giunzioni non possono essere inviati ad altri computer)
       *[other] { $count } collegamenti non sono stati inviati (i collegamenti simbolici e le giunzioni non possono essere inviati ad altri computer)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } collegamento non è stato inviato (i collegamenti simbolici e le giunzioni non possono essere inviati ad altri computer); gli altri file sono stati inviati
       *[other] { $count } collegamenti non sono stati inviati (i collegamenti simbolici e le giunzioni non possono essere inviati ad altri computer); gli altri file sono stati inviati
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } nome non valido su questo computer, rinominato:
       *[other] { $count } nomi non validi su questo computer, rinominati:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] e { $count } altro; vedi il registro di RoamKey
       *[other] e altri { $count }; vedi il registro di RoamKey
    }
notify-renamed-more-short =
    { $count ->
        [one] e { $count } altro
       *[other] e altri { $count }
    }

## Long text

notify-text-too-long = Questo testo è troppo lungo per essere copiato sugli altri computer ({ $size }, il limite è { $limit }). Salvalo come file e copia il file.
notify-text-peer-outdated = “{ $name }” ha bisogno di una versione più recente di RoamKey per ricevere testi lunghi. I testi brevi continuano a funzionare.
notify-text-peer-outdated-no-name = L’altro computer ha bisogno di una versione più recente di RoamKey per ricevere testi lunghi. I testi brevi continuano a funzionare.
notify-text-failed = Il testo lungo copiato su “{ $name }” non è arrivato. Copialo di nuovo.
notify-text-failed-no-name = Il testo lungo copiato su un altro computer non è arrivato. Copialo di nuovo.
notify-text-receiving = Ricezione di un testo lungo da “{ $name }” ({ $size })…
notify-text-receiving-no-name = Ricezione di un testo lungo da un altro computer ({ $size })…
notify-text-ready = Il testo lungo è arrivato. Ora puoi incollarlo.

## Other

notify-peer-unsupported = “{ $name }” non supporta ancora il trasferimento di file. Tastiera, mouse e appunti di testo continuano a funzionare.
notify-peer-unsupported-no-name = L’altro computer non supporta ancora il trasferimento di file. Tastiera, mouse e appunti di testo continuano a funzionare.
notify-unnamed-files = File

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } pressione di tasto non è arrivata a “{ $name }”. Controlla cosa hai digitato lì.
       *[other] { $count } pressioni di tasti non sono arrivate a “{ $name }”. Controlla cosa hai digitato lì.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } pressione di tasto non è arrivata all’altro computer. Controlla cosa hai digitato lì.
       *[other] { $count } pressioni di tasti non sono arrivate all’altro computer. Controlla cosa hai digitato lì.
    }
