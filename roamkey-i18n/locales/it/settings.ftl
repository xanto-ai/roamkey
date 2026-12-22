# Italian: settings window, release shortcut and language setting.

language-save-failed = Impossibile salvare l’impostazione della lingua
language-title = Lingua
language-follow-system = Come il sistema

## Settings window, warnings at the top

settings-capture-status-title = Stato della lettura e dell’esecuzione degli input
settings-capture-disabled-title = Lettura degli input disattivata
settings-capture-disabled-hint = Necessaria per le connessioni in uscita e in entrata.
settings-emulation-disabled-title = Esecuzione degli input disattivata
settings-emulation-disabled-hint = Necessaria per le connessioni in entrata.
settings-reenable = Riattiva
settings-relaunch-required-title = Riavvio necessario
settings-relaunch-required-hint = “Accessibilità” concessa — riavvia per attivare la lettura e l’esecuzione degli input.
settings-relaunch = Riavvia
settings-grant-hint = Concedi il permesso “Accessibilità” per attivare.
settings-grant = Concedi
settings-relaunch-manually = Esci da RoamKey e aprilo di nuovo.

## Settings window, "General" group

settings-general-title = Generali
settings-hostname-port-title = Nome host e porta
settings-hostname-unknown = Impossibile determinare il nome host
settings-fingerprint-title = Impronta digitale del certificato
settings-launch-at-login = Apri all’accesso
settings-launch-at-login-hint = Avvia RoamKey in background quando accedi
settings-port-failed = La porta non è stata cambiata: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Rilascio automatico (connessioni in uscita)
settings-auto-release-hint = Rilascio di riserva quando l’altro computer non può comunicarci che il cursore ha raggiunto il suo bordo, di solito perché il suo schermo è bloccato. Nessun effetto sui computer che rilasciano da soli il cursore; la scorciatoia per rilasciare il cursore funziona comunque.
settings-release-threshold-title = Soglia di rilascio
settings-release-threshold-hint = Pixel di spinta contro il bordo d’ingresso prima del rilascio automatico.
settings-threshold-disabled = Disattivato
settings-threshold-px = { $n } px
settings-threshold-off = Mai

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Connessioni in uscita
settings-add = Aggiungi
settings-no-connections-title = Nessuna connessione
settings-no-connections-hint = Aggiungi un nuovo computer con il pulsante +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Connessioni in entrata
settings-authorize = Autorizza
settings-no-devices-title = Nessun computer registrato
settings-no-devices-hint = Autorizza un nuovo computer con il pulsante “Autorizza”.

## Settings window, "Network Discovery" group

settings-discovery-title = Rilevamento di rete
settings-discovery-hint = Annuncia (e usa) i record Bonjour così gli altri computer possono scegliere l’interfaccia preferita dal sistema sui computer con più connessioni di rete. Disattiva sulle reti dove il multicast mDNS è bloccato da un firewall.
settings-mdns-title = Rilevamento mDNS
settings-mdns-hint = Usa _roamkey._udp.local. per i suggerimenti sull’ordine dei servizi.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Privacy degli appunti
settings-clipboard-privacy-hint = Le app in questo elenco non condividono mai i loro appunti con gli altri computer — utile per i gestori di password e altri strumenti i cui appunti non vuoi sincronizzare.
settings-suppressed-apps = App escluse
settings-apps-count =
    { $n ->
        [one] { $n } app
       *[other] { $n } app
    }
settings-manage = Gestisci

## Settings window, "Release Shortcut" group

shortcut-title = Scorciatoia di rilascio
shortcut-hint = Tieni premuta questa scorciatoia per rilasciare il cursore su questo computer mentre un altro computer lo ha catturato. Fai clic sul pulsante della scorciatoia e premi una nuova combinazione per cambiarla.
shortcut-release-title = Rilascia il mouse
shortcut-release-hint = Predefinita: Ctrl + Maiusc + Alt + Super.
shortcut-button-tooltip = Fai clic e premi una combinazione di tasti per impostare la scorciatoia di rilascio. Esc annulla.
shortcut-click-to-set = Fai clic per impostare
shortcut-press = Premi una scorciatoia…

## Settings window, "About" group

settings-about-title = Informazioni
settings-version-title = Versione
settings-version-value = { $version } · build { $commit }
settings-copy-version-tooltip = Copia i dettagli completi della versione
settings-built-title = Data di compilazione
settings-source-title = Codice sorgente

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac sbloccato. Supera il bordo dello schermo configurato per riprendere l’inoltro.
settings-local-unsupported = { $name } ha copiato dei file, ma questo computer non supporta ancora il trasferimento di file.
settings-local-unsupported-no-name = Un altro computer ha copiato dei file, ma questo computer non supporta ancora il trasferimento di file.
