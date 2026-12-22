# Italian: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Configura RoamKey
perm-accessibility-title = Accessibilità
perm-accessibility-hint = Permette a RoamKey di muovere il puntatore e di digitare su questo Mac mentre lo controlli da un altro computer.
perm-open-settings = Apri Impostazioni
perm-input-monitoring-title = Monitoraggio input
perm-input-monitoring-hint = Permette a RoamKey di seguire la tastiera e il mouse di questo Mac così che possano passare agli altri computer.
perm-restart-explain = “Accessibilità” è attiva, ed è tutto ciò che serve a RoamKey per funzionare. Riavvia RoamKey per iniziare a usarlo; potrai attivare “Monitoraggio input” più tardi.
perm-restart = Riavvia RoamKey
perm-headline-missing =
    { $n ->
        [one] A RoamKey serve { $n } permesso in più
       *[other] A RoamKey servono { $n } permessi in più
    }
perm-summary-waiting = macOS permette di attivarli solo a te. Per ogni voce non ancora consentita, fai clic su “Apri Impostazioni” e attiva RoamKey.
perm-footer-waiting = Questa finestra si aggiorna da sola. Quando tutto è consentito, RoamKey si riavvia da solo.
perm-headline-all-allowed = Tutto è consentito
perm-summary-checking = Nuovo controllo…
perm-headline-all-set = Tutto pronto
perm-summary-relaunching = Tutti i permessi sono consentiti. RoamKey si riavvia perché abbiano effetto…
perm-headline-restarting = Riavvio di RoamKey
perm-summary-relaunching-ax = “Accessibilità” è attiva. RoamKey si riavvia perché abbia effetto…
perm-summary-reopen-all = Tutti i permessi sono consentiti. Esci da RoamKey e aprilo di nuovo perché abbiano effetto.
perm-footer-cannot-restart = Questa copia di RoamKey non può riavviarsi da sola.
perm-headline-almost-done = Quasi fatto
perm-summary-reopen-ax = “Accessibilità” è attiva. Esci da RoamKey e aprilo di nuovo perché abbia effetto.
perm-allowed = Consentito
perm-not-allowed = Non consentito

## Lock recovery window (macOS only)

lock-hide = Nascondi
lock-hide-tooltip = Nascondi queste indicazioni; non cambia lo stato di blocco del Mac
lock-locked-title = Mac bloccato
lock-locked-instructions = RoamKey ha sospeso l’inoltro e restituito la tastiera al Mac. Usa la tastiera collegata fisicamente al Mac: premi una volta Maiusc per riattivarlo senza inserire un carattere, poi attendi. Se questa finestra indica ancora “bloccato”, digita la password del Mac, solo su quella tastiera, e premi Invio.
lock-locked-assurance = Qui non viene inserito nulla. RoamKey non legge, non memorizza e non invia mai la tua password.
lock-locked-status = In attesa della conferma dello sblocco…
lock-unavailable-title = Stato del Mac non disponibile
lock-unavailable-instructions = RoamKey non riesce più a confermare lo stato di blocco del Mac. Non digitare la password finché questo messaggio è visibile. Fai passare il monitor all’ingresso del Mac, usa Touch ID o Apple Watch, oppure usa il commutatore hardware degli input.
lock-unavailable-assurance = RoamKey non chiederà né trasmetterà mai la password del tuo Mac.
lock-unavailable-status = In attesa che il Mac si riconnetta…
lock-unlocked-title = Mac sbloccato
lock-unlocked-instructions = Sposta il puntatore oltre il bordo dello schermo configurato per avviare una nuova sessione di inoltro.
lock-unlocked-assurance = L’acquisizione precedente non è stata ripresa automaticamente.
lock-unlocked-status = Sblocco confermato
lock-peer-source = Stato autenticato da { $addr }

## Windows for adding and confirming a computer

authorize-title = Computer non autorizzato
authorize-explain = Un computer non autorizzato sta cercando di connettersi. Vuoi autorizzare questo computer?
fingerprint-sha256 = Impronta digitale SHA-256
fingerprint-title = Aggiungi l’impronta digitale di un certificato
fingerprint-explain = L’impronta digitale del certificato è l’identificativo univoco di un computer.
fingerprint-where = La trovi nella sezione `Generali` del computer che vuoi connettere.
fingerprint-description = Descrizione
fingerprint-confirm = Conferma

## Clipboard privacy window

privacy-suppressed-hint = Quando l’app in primo piano su questo computer corrisponde a una voce qui sotto, il contenuto dei suoi appunti non viene trasmesso agli altri computer.
privacy-empty = Nessuna app esclusa finora — aggiungine una qui sotto.
privacy-add-title = Aggiungi un’app
privacy-add-button = Aggiungi all’elenco di esclusione
privacy-app-picker-title = App
privacy-pick-hint = Scegli un’app in esecuzione da escludere.
privacy-remove-tooltip = Rimuovi dall’elenco di esclusione
