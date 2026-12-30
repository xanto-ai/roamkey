# Italian: new versions of RoamKey.

## Card in the main window: titles
update-available = RoamKey { $version } è disponibile
update-behind = Alcuni computer hanno una versione precedente
update-preparing = Preparazione di RoamKey { $version }…
update-waiting-files = In attesa che arrivino i file
update-blocked-one = “{ $name }” non è pronto
update-blocked-here = Questo computer non è pronto
update-blocked-some =
    { $n ->
        [one] { $n } computer non è pronto
       *[other] { $n } computer non sono pronti
    }
update-countdown =
    { $n ->
        [one] Installazione tra { $n } secondo
       *[other] Installazione tra { $n } secondi
    }
update-installing = Installazione di RoamKey { $version }…
update-done = Aggiornato a RoamKey { $version }
update-one-more-step = Aggiornato, manca un passaggio
update-not-all = Alcuni computer non sono stati aggiornati
update-not-done = L’aggiornamento non è riuscito

## Card in the main window: explanations below the title
update-this-has = Questo computer ha la versione { $version }
update-this-is-new = Questo computer ha già la versione { $version }
update-count =
    { $n ->
        [one] Verrà aggiornato { $n } computer su { $m }
       *[other] Verranno aggiornati { $n } computer su { $m }
    }
update-on-host = Aggiornalo dal computer principale “{ $name }”
update-by-hand = Per i computer da aggiornare manualmente, scarica il programma di installazione da “Pagina di download”
update-keep-working = Puoi continuare a lavorare. L’installazione parte appena è tutto pronto
update-keep-working-all = Puoi continuare a lavorare. L’installazione parte solo quando tutti i computer sono pronti
update-files-moving = L’aggiornamento prosegue quando sono arrivati tutti i file
update-nothing-installed = Non è ancora stato installato nulla
update-will-reopen = RoamKey si chiude e si riapre da solo; la tastiera e il mouse si fermano per un attimo
update-started-by = Avviato sul computer principale “{ $name }”
update-all-done =
    { $n ->
        [2] Entrambi i computer sono aggiornati
        [one] { $n } computer è aggiornato
       *[other] Tutti e { $n } i computer sono aggiornati
    }

## Card in the main window: list of computers
update-this-computer = Questo computer
update-plan-update = Verrà aggiornato
update-plan-current = Già aggiornato
update-plan-offline = Offline, questa volta non verrà aggiornato
update-plan-too-old = Versione troppo vecchia per aggiornarsi da sola; aggiornala manualmente
update-plan-platform = Su questo sistema si aggiorna manualmente; trovi le istruzioni in “Pagina di download”
update-plan-disk-image = Sposta prima RoamKey nella cartella “Applicazioni”, poi aprilo da lì
update-plan-not-writable = RoamKey non si può sostituire dove si trova; aggiornalo manualmente
update-plan-not-installed = Non installato con il programma di installazione; aggiornalo manualmente
update-plan-there = Aggiornalo su quel computer
update-stage-idle = In attesa
update-stage-downloading = Download in corso, { $n }%
update-stage-checking = Controllo del download
update-stage-ready = Pronto
update-stage-installing = Installazione in corso
update-stage-done = Aggiornato
update-rolled-back = Non aggiornato; è tornata la versione precedente
update-needs-permission = Aggiornato, ma la tastiera e il mouse non funzionano ancora. Su quel computer, segui i passaggi mostrati da RoamKey per consentirne di nuovo l’uso
update-needs-permission-here = Aggiornato, ma la tastiera e il mouse non funzionano ancora. Segui i passaggi mostrati da RoamKey per consentirne di nuovo l’uso

## Why something did not work
update-error-no-info = Nessuna risposta da GitHub, Gitee e roamkey.ai. Controlla la connessione a Internet
update-error-bad-info = Le informazioni ricevute sulle nuove versioni non sono affidabili e non sono state usate. Riprova più tardi
update-error-not-offered = Questa versione è stata ritirata e non si può più installare
update-error-download = Il download non è stato completato. Controlla la connessione a Internet
update-error-corrupt = Il file scaricato non è quello giusto, quindi non è stato installato
update-error-publisher = L’app scaricata non è dei creatori di RoamKey, quindi non è stata installata
update-error-no-space = Spazio libero insufficiente
update-error-not-writable = Nessun permesso per sostituire RoamKey; aggiornalo manualmente
update-error-system-too-old = Il sistema operativo è troppo vecchio per questa versione
update-error-install = Installazione non riuscita; resta in uso la versione precedente
update-error-did-not-start = La nuova versione non si è aperta, quindi è tornata quella precedente
update-error-busy = È già in corso un altro aggiornamento
update-error-interrupted = RoamKey è stato chiuso o il computer è stato spento a metà aggiornamento
update-error-offline = Il computer è andato offline
update-error-missing = Non si è più connesso dopo l’aggiornamento. Assicurati che sia acceso e che RoamKey sia aperto
update-error-other = Si è verificato un problema imprevisto. Riprova

## Card in the main window: buttons
update-start = Aggiorna
update-start-all = Aggiorna tutti
update-skip = Salta questa versione
update-whats-new = Novità
update-details = Dettagli
update-less = Mostra meno
update-page = Pagina di download
update-retry = Riprova
update-without-failed = Aggiorna prima gli altri
update-cancel = Annulla
update-dismiss = Ho capito

## Settings window, "About" group
update-auto-title = Cerca automaticamente nuove versioni
update-auto-hint = Visita GitHub, Gitee e roamkey.ai una volta al giorno. Non viene inviato nulla su di te.
update-check-title = Nuova versione
update-check-button = Cerca ora
update-view = Vedi
update-check-never = Nessuna ricerca effettuata
update-checking = Ricerca in corso…
update-up-to-date = Hai la versione più recente
update-check-failed = Impossibile cercare una nuova versione

## System notifications, once per version while the window is closed
update-notify-available = RoamKey { $version } è disponibile. Apri RoamKey per aggiornarlo.
update-notify-on-host = RoamKey { $version } è disponibile. Aggiornalo dal computer principale “{ $name }”.
