---
title: Come funziona la sincronizzazione degli appunti tra i computer
description: Cosa invia la sincronizzazione degli appunti di RoamKey, l’interruttore per ogni direzione e ogni computer, come tenere fuori i gestori di password e i suoi limiti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla sincronizzazione degli appunti, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Copia del testo su un computer e incollalo su un altro: RoamKey sincronizza gli appunti in entrambe le direzioni tra i computer connessi. Copre il testo semplice fino a 100 MiB per copia e, su macOS e Windows, anche file e cartelle. Le nuove connessioni la hanno attiva, e ogni direzione si può disattivare per ogni coppia di computer.

![Il testo copiato su un Mac viene incollato in una finestra su un computer Windows](/media/clipboard.en.webp)

## Cosa viene sincronizzato

- **Testo** su macOS, Windows e Linux. Viene inviato appena lo copi.
- **File e cartelle** su macOS e Windows. Vengono inviati solo quando incolli; vedi [Copiare e trascinare i file](/docs/copying-files/).

Il testo degli appunti raggiunge anche i computer che non sono accanto al computer principale nella disposizione. Un computer ancora in attesa di essere aggiunto non riceve nulla; vedi [Aggiungere un computer](/docs/adding-a-computer/).

## Un interruttore per ogni direzione

Ogni direzione è controllata a parte, ed entrambe le estremità devono consentirla perché il testo degli appunti passi in quella direzione.

| Direzione | Chiave in `config.toml` | Dove | Nella finestra delle impostazioni |
| --- | --- | --- | --- |
| In uscita | `clipboard_send` | ogni voce `[[clients]]` | **Condividi gli appunti con l’altro computer** |
| In entrata | `clipboard_receive` | ogni voce `[authorized_fingerprints]` | **Accetta gli appunti dall’altro computer** |

Con `clipboard_send` attivo, ciò che copi su questo computer va a quell’altro computer. Con `clipboard_receive` attivo, il testo degli appunti proveniente da quell’altro computer viene applicato agli appunti di questo computer.

![Ogni direzione degli appunti ha il proprio interruttore: con uno dei due disattivato, le copie si fermano in quella direzione e continuano ad arrivare nell’altra](/media/clipboard-direction.webp)

I file hanno la loro coppia di interruttori, `file_send` e `file_receive`, negli stessi due posti. Il testo è regolato dalle chiavi `clipboard_*` e i file dalle chiavi `file_*`, quindi disattivare i file lascia in funzione la sincronizzazione del testo, e viceversa. In ogni direzione vengono controllate entrambe le estremità.

In un `config.toml` scritto a mano, una chiave degli appunti mancante conta come disattivata, e una chiave dei file mancante segue la chiave degli appunti. I valori predefiniti delle nuove connessioni sono in [Impostazioni di condivisione predefinite](/docs/configuration/#sharing-defaults).

## Appunti da un computer controllato

Un computer che è solo controllato non ha una voce `[[clients]]` per il computer che lo controlla. Può comunque inviare i propri appunti: le sue copie tornano indietro sulla connessione in entrata già esistente del controllore. Un computer al centro può quindi comandare gli altri, e non devi configurare ogni computer come client di tutti gli altri. Entrambe le estremità lo consentono:

- **Computer controllato**: `clipboard_send = true` sulla voce `[authorized_fingerprints]` del controllore (nella finestra delle impostazioni: **Rimanda gli appunti all’altro computer**).
- **Controllore**: `clipboard_receive = true` sulla voce `[[clients]]` di quel computer (nella finestra delle impostazioni: **Accetta gli appunti dall’altro computer**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Il controllore applica il testo e lo inoltra agli altri computer con cui condivide gli appunti, così tutti i computer finiscono con gli stessi appunti. Le copie sul computer controllato vengono inviate solo mentre il controllore è connesso. Una copia fatta mentre è disconnesso non viene messa in coda.

## Tenere le app fuori dagli appunti

Un elenco di esclusione indica le applicazioni i cui appunti non devono mai essere inviati, come i gestori di password, gli editor sensibili o Apple Messaggi. RoamKey controlla l’app in primo piano nel momento della copia.

Nella finestra delle impostazioni, apri **Privacy degli appunti → Gestisci**. Contiene un selettore con ricerca delle app in esecuzione in questo momento su questo computer, con nome e icona, e un elenco delle app attualmente escluse, ciascuna rimovibile con un clic.

![La finestra “Privacy degli appunti” con due app escluse e un selettore per aggiungerne un’altra](/media/window-clipboard-privacy.en.webp)

In `config.toml` l’elenco è `clipboard_suppress_apps`, con una voce per ogni sistema:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Ogni computer legge e scrive solo la voce del proprio sistema e lascia intatte le altre. Un unico file di configurazione può quindi essere usato su più computer, per esempio tramite un repository di dotfile, senza che un computer scriva i propri identificatori nella voce sbagliata.

## Esclusione automatica su macOS

In aggiunta al tuo elenco, RoamKey su macOS lascia fuori il contenuto degli appunti che porta il tipo [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). È la convenzione della comunità usata da 1Password, Bitwarden, KeePassXC e dalla maggior parte dei gestori di password moderni, quindi le loro copie vengono escluse senza una voce nell’elenco.

## Tre o più computer

Ogni copia che RoamKey invia porta l’impronta digitale del certificato del computer da cui proviene. RoamKey ricorda l’origine e il contenuto di ogni copia per 1 secondo e non inoltra di nuovo la stessa. Con tre o più computer una copia quindi non torna al punto di partenza: da A a B a C non ritorna ad A.

## Testi lunghi

La copia di testi lunghi è una novità. Finora è stata testata solo su macOS, non ancora su Windows o Linux.

Un testo breve viaggia insieme all’annuncio della copia. Un testo più lungo di pochi kilobyte viene prelevato subito dall’altro computer, sulla stessa connessione TCP cifrata usata dai file. Funziona a queste condizioni:

- **Entrambi i computer hanno bisogno di una versione che supporta i testi lunghi.** Un computer con una versione più vecchia riceve comunque i testi brevi.
- **La porta TCP deve essere raggiungibile.** Ha lo stesso numero della porta UDP per gli input, `4252` per impostazione predefinita; vedi [Firewall e porte](/docs/command-line/#firewall-and-ports).
- **Contano solo gli interruttori degli appunti.** I testi lunghi seguono `clipboard_send` e `clipboard_receive`, non gli interruttori per i file.

Una notifica ti avvisa quando un testo supera il limite, quando un computer connesso ha una versione troppo vecchia per i testi lunghi e quando un testo lungo non è arrivato. Durante un trasferimento lento, una notifica dice che il testo è in fase di ricezione e la successiva che ora puoi incollarlo. Su Windows e Linux queste notifiche richiedono che il processo della finestra di RoamKey sia in esecuzione; se è in esecuzione solo il servizio in background non vengono mostrate, e il registro dice soltanto che un avviso non è stato mostrato, senza il suo testo.

Su Linux i testi lunghi hanno anche alcuni limiti propri:

- Gli appunti vengono letti per intero due volte al secondo finché contengono un testo lungo, perché Linux non offre un modo poco costoso per notare una modifica.
- Copiare di nuovo lo stesso testo lungo non lo invia un’altra volta. Copia qualcos’altro nel mezzo.
- L’elenco delle esclusioni viene controllato dopo la lettura del testo, quindi non lasciare un’app dell’elenco subito dopo aver copiato un testo lungo.
- Sotto X11 alcuni programmi potrebbero non riuscire a incollare un testo molto lungo. Ciò che conta è la dimensione massima delle richieste del server X, spesso intorno a 16 MiB.

## Limiti

- **Solo testo e file**, e i file solo su macOS e Windows. Le immagini e il testo formattato (RTF, HTML) non vengono sincronizzati, e nemmeno gli appunti che contengono più formati insieme.
- **Testo fino a 100 MiB per copia.** Il testo più lungo non viene inviato, e una notifica lo segnala. Gli appunti del computer su cui hai copiato non ne risentono.
- **Solo UTF-8.** Le sequenze di byte non valide vengono rifiutate.
- **Copie molto ravvicinate possono contare come una.** RoamKey nota una modifica controllando gli appunti a intervalli, perché macOS non ha un evento nativo per questo. Due copie fatte in rapidissima successione, all’interno di un solo controllo, possono essere unite.
- **Connessioni di una versione precedente.** Una connessione che il computer principale ha creato automaticamente in una versione che non chiedeva ancora dei nuovi computer non riceve testo degli appunti finché il puntatore non si è spostato su quel computer almeno una volta. Vedi [Come RoamKey cifra la connessione](/docs/encryption/#connections-from-earlier-versions).
