---
title: Installare RoamKey su macOS, Windows e Linux e aggiornarlo
description: Installa RoamKey con l’installer per macOS o Windows oppure su Linux, imposta permessi e firewall, avvialo all’accesso e aggiorna da versioni precedenti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sull’installazione e l’aggiornamento, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Scarica l’installer per macOS o Windows dalla [pagina di download](/download/) ed eseguilo. Su Linux non esiste ancora un pacchetto, quindi compili RoamKey dal codice sorgente. RoamKey non si aggiorna da solo: per aggiornare, esci da RoamKey e installa la nuova versione sopra la vecchia, su ogni computer. Impostazioni, connessioni e autorizzazioni vengono conservate.

## macOS

1. Scarica il `.dmg`. Richiede Apple silicon e macOS 15 o successivo. Su un Mac Intel, [compila dal codice sorgente](/docs/building-from-source/).
2. Apri il `.dmg` e trascina `RoamKey.app` in `Applications`.
3. Avvia l’app. Le versioni di rilascio sono firmate con un Developer ID e notarizzate da Apple, quindi macOS apre l’app senza l’avviso che mostra per le app di sviluppatori non identificati.
4. Concedi i permessi di sistema di cui RoamKey ha bisogno. Quando “Accessibilità” non è ancora consentita, si apre una finestra **Configura RoamKey**. Elenca Accessibilità e Monitoraggio input con il loro stato attuale e un pulsante **Apri Impostazioni** per ciascuno, che porta al pannello corrispondente delle Impostazioni di Sistema. La finestra si aggiorna da sola e, una volta consentito tutto, RoamKey si riavvia da solo.

![La finestra di configurazione su un Mac con i due permessi che RoamKey richiede, “Accessibilità” e “Monitoraggio input”, entrambi ancora non consentiti](/media/window-permissions.en.webp)

Sui permessi:

- Se Accessibilità è attiva ma Monitoraggio input dice ancora “Non consentito” dopo circa dieci secondi, la finestra offre un pulsante **Riavvia RoamKey**. La sola Accessibilità basta a RoamKey per funzionare.
- Chiudere la finestra in anticipo va bene. L’avvio successivo controlla di nuovo e mostra di nuovo la finestra finché manca Accessibilità.
- La prima volta che incolli nel Finder file copiati su un altro computer, macOS chiede anche se RoamKey può controllare il Finder; vedi [Copiare e trascinare i file](/docs/copying-files/#copy-and-paste).
- Una versione di sviluppo, che non viene eseguita da un bundle `.app`, ti chiede di uscirne e riaprirla invece di riavviarsi da sola.

L’app installata funziona come app della barra dei menu e non tiene visibile un’icona nel Dock. Usa la voce nella barra dei menu per aprire la finestra di RoamKey o per uscire da RoamKey.

### Salvaschermo e Mac bloccato

Mentre questo Mac sta controllando un altro computer, RoamKey impedisce a macOS di avviare il salvaschermo per inattività o di spegnere lo schermo. Questo termina non appena il cursore torna su questo Mac.

Se il Mac si blocca comunque dopo che un computer controllato va in stop o si disconnette, RoamKey rilascia l’acquisizione e mostra su quel computer lo stato di ripristino confermato. Usa la tastiera collegata fisicamente al Mac: Maiusc è un tasto di riattivazione innocuo. Poi attendi lo stato e digita la password del Mac solo finché quel computer indica ancora **bloccato**. La finestra non ha un campo per la password, e RoamKey non legge né trasporta mai la password. Se lo stato diventa **non disponibile**, porta il monitor sul Mac, oppure usa invece Touch ID, Apple Watch o il commutatore hardware degli input.

## Windows

1. Scarica il `-setup.exe` ed eseguilo. Richiede Windows 10 o successivo a 64 bit, si installa per l’utente attuale in `%LOCALAPPDATA%\Programs\RoamKey` e non richiede i diritti di amministratore.
2. Avvia RoamKey dall’ultima pagina dell’installer o dal menu Start.

Eseguire un installer più recente sostituisce la versione installata e prima chiude RoamKey. La disinstallazione conserva le impostazioni.

**Area di notifica.** Chiudere la finestra di RoamKey non equivale a uscire da RoamKey. Si nasconde nell’area di notifica (la “system tray”) e continua a condividere gli input.

- Fai clic con il tasto sinistro sull’icona nell’area di notifica per mostrare o nascondere la finestra di RoamKey.
- Fai clic con il tasto destro per **Apri RoamKey** e **Esci da RoamKey**. Uscire da quel menu è l’unica cosa che ferma la condivisione degli input.
- Windows 11 mette per impostazione predefinita le nuove icone nel riquadro a comparsa (la freccia `^`). Trascina l’icona di RoamKey dal riquadro sulla barra delle applicazioni per tenerla visibile, oppure trovala in Impostazioni → Personalizzazione → Barra delle applicazioni → Altre icone dell’area di notifica.

**Windows Firewall.** Quando RoamKey si avvia e il firewall non ha ancora una regola per questo programma, chiede una sola volta la conferma dell’amministratore e aggiunge una regola in entrata che consente `roamkey.exe` per TCP e UDP. Se rifiuti, RoamKey non lo chiede di nuovo. Esegui `roamkey firewall` da un prompt con privilegi elevati per aggiungere la regola più tardi; `roamkey firewall --remove` la elimina e `--dry-run` stampa i comandi.

**Avvio con Windows.** RoamKey si registra da solo per avviarsi quando accedi; non c’è nulla da impostare a mano. Vedi [Avvio all’accesso](#launch-at-login).

## Linux

RoamKey non è ancora incluso nei repository delle distribuzioni (Arch, Fedora, nixpkgs). Compilalo dal codice sorgente, oppure usa il flake di Nix, descritto nel [README del flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). I passi sono in [Compilare RoamKey dal codice sorgente](/docs/building-from-source/).

Dopo la compilazione, i comandi facoltativi qui sotto installano il programma, l’icona dell’app, la voce del desktop e una regola per firewalld. La regola copre solo UDP; per i testi lunghi, consenti anche tu stesso lo stesso numero di porta su TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Avvio all’accesso

RoamKey si avvia in background quando accedi, così un computer che è solo controllato è pronto dopo un riavvio senza che nessuno apra l’app. Si avvia con `--hidden`: nessuna finestra principale, solo l’icona nella barra dei menu o nell’area di notifica. Su macOS la finestra **Configura RoamKey** compare comunque se manca un permesso di sistema.

È attivo per impostazione predefinita. Disattivalo con **Apri all’accesso** nella sezione Generali della finestra delle impostazioni, oppure con `launch_at_login = false` in `config.toml`. A ogni avvio il servizio in background confronta la voce di accesso con l’impostazione e con il percorso attuale del programma, e corregge la voce se l’app è stata spostata.

![Il gruppo “Generali” della finestra “Impostazioni”: lingua, nome host e porta, impronta digitale del certificato e “Apri all’accesso”](/media/window-general.en.webp)

| Sistema | Dove si trova la voce di accesso |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, che apre il bundle `.app` con `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Valore `RoamKey` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, che esegue `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (default `~/.config/autostart/`), che esegue `roamkey --hidden` |

Limiti:

- La versione Flatpak non si registra per l’avvio all’accesso, perché la sandbox nasconde al desktop la sua cartella di configurazione e il percorso del programma. Usa le impostazioni di avvio automatico del tuo ambiente desktop se lo vuoi.
- Se imposti a mano `launch_at_login` su `false` in `config.toml`, la voce di accesso viene rimossa solo al prossimo avvio di RoamKey. L’interruttore nella finestra delle impostazioni ha effetto immediato.
- Su Windows, quando il percorso del programma contiene caratteri non ASCII (per esempio un nome utente cinese), RoamKey non riesce a leggere in modo affidabile l’output di `reg` e `netsh`. Riscrive quindi la voce di accesso a ogni avvio, e la richiesta una tantum del firewall può ricomparire anche se la regola esiste. Tutto continua a funzionare.
- Una versione eseguita da una copia del codice sorgente (un percorso del programma sotto una cartella `target`, o su macOS qualsiasi posizione fuori da un bundle `.app`) non viene mai registrata.

`--hidden` funziona a ogni avvio (`roamkey --hidden`), e la variabile d’ambiente `ROAMKEY_HIDDEN` ha lo stesso effetto. Su Windows, se l’icona nell’area di notifica non può essere creata, la finestra principale viene mostrata comunque, così l’app resta raggiungibile. Il servizio in background ignora l’opzione.

## Aggiornare a una nuova versione

RoamKey non si aggiorna da solo. Esci da RoamKey, installa la nuova versione sopra la vecchia e fai lo stesso sugli altri computer. Usa la stessa versione su tutti i computer.

### Da una versione con connessioni impostate a mano

Le connessioni e le autorizzazioni che hai già continuano a funzionare, e non occorre impostare nulla di nuovo. RoamKey sceglie la schermata in base a ciò che contiene la configurazione:

- Un computer con connessioni in uscita si apre come **computer principale**, anche se ha anche computer autorizzati in entrata.
- Un computer con sole autorizzazioni in entrata si apre come **controllato**.
- Un computer senza nessuna delle due si apre sulla schermata iniziale.

Un computer autorizzato conta come un computer principale a cui questo computer appartiene già: si riconnette senza chiedere, e ogni altro computer principale deve prima chiederti il permesso. Quando un computer principale del genere compare, si connette e si annuncia come computer principale, RoamKey lo registra come computer principale di questo computer.

Un computer principale ora mantiene attivamente una connessione con ogni connessione abilitata, comprese quelle che hai aggiunto a mano. Prima, la connessione veniva fatta quando il puntatore si spostava per la prima volta verso quel lato. Ogni riquadro mostra quindi con precisione lo stato connesso o offline. Un computer che non è il computer principale si comporta come prima.

Tornare a una versione più vecchia è possibile. La versione più vecchia ignora le nuove chiavi di configurazione e legge il file come al solito, ma non appena salva la configurazione le elimina. Se aggiorni di nuovo in seguito, il ruolo viene ricalcolato dal contenuto e le impronte registrate sulle connessioni vengono apprese di nuovo. Le chiavi sono descritte in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Da una versione senza l’area di disposizione

Non occorre impostare nulla di nuovo. La prima volta che un computer principale si avvia, RoamKey costruisce la disposizione da ciò che c’è: il computer principale sta al centro e ogni connessione va nella cella sul lato che aveva (`position`). Se due connessioni avevano lo stesso lato, la seconda viene collocata automaticamente. La disposizione viene salvata subito.

Le connessioni già esistenti contano come aggiunte, quindi si connettono senza che tu debba trascinarle. Per i computer che avevi scartato ma non aggiunto viene chiesto di nuovo una volta, perché quella scelta prima veniva conservata solo finché RoamKey era in esecuzione.

RoamKey continua a scrivere `position` come il lato accanto al computer principale, e lo lascia invariato per un computer che non è accanto al computer principale. Una versione senza l’area di disposizione trova quindi ancora i computer che toccano il computer principale sui lati in cui erano. Tornare a una versione del genere ha queste conseguenze:

- I computer che non toccano il computer principale non possono esservi collocati. Ognuno compare sul lato in cui ha toccato per ultimo il computer principale, forse sopra un altro computer, e solo uno di due computer sullo stesso lato viene attivato.
- La tabella `[arrangement]` e le altre nuove chiavi vengono ignorate e si perdono non appena la versione più vecchia salva la configurazione. Quando aggiorni di nuovo, la disposizione viene ricostruita da `position` come sopra, quindi i computer che erano più lontani vanno spostati di nuovo.
- Se torni a una versione che chiedeva dei nuovi computer con **Consenti** e **Ignora** ma non aveva l’area di disposizione, per i computer che avevi scartato viene chiesto di nuovo dopo un riavvio. I computer che sono arrivati con un cambio di computer principale e non si erano ancora connessi lì mostrano “In attesa del tuo consenso”.

## Aggiornare da Mousehop

RoamKey e Mousehop usano identificatori di protocollo diversi e non possono connettersi tra loro. Sostituisci Mousehop con RoamKey su tutti i tuoi computer insieme.

RoamKey conserva le sue impostazioni in `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` su Windows). Mousehop, la versione precedente, usava la cartella `mousehop`. All’avvio, RoamKey importa le impostazioni di Mousehop se sono soddisfatte due condizioni:

- RoamKey non ha ancora una configurazione propria: non c’è un `roamkey.pem` e `config.toml` manca o è vuoto.
- La cartella di Mousehop esiste.

RoamKey copia poi il `config.toml` di Mousehop e il suo certificato, rinominato in `roamkey.pem`. La cartella di Mousehop resta intatta. Se la copia fallisce, i file parziali vengono rimossi e l’importazione viene ritentata al prossimo avvio. Non viene importato nulla quando passi `--config`, o quando RoamKey ha già un certificato o un `config.toml` non vuoto.

Poiché il certificato viene riportato, l’impronta resta la stessa e le connessioni e le autorizzazioni mantengono le impostazioni che avevano. Vedi [Impostazioni di condivisione predefinite](/docs/configuration/#sharing-defaults).
