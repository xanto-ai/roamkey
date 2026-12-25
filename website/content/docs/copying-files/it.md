---
title: Copiare e trascinare file tra computer Mac e Windows
description: Copia i file su un computer e incollali su un altro, oppure trascinali oltre il bordo dello schermo. Come funziona il trasferimento, dove finiscono i file e i limiti.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Il titolo di questa pagina sulla copia dei file, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copia file o cartelle nel Finder su macOS o in Esplora file su Windows, passa a un altro computer e incolla. I file vengono inviati solo quando incolli. Puoi anche trascinarli oltre il bordo dello schermo. Funziona tra Mac e computer Windows. Su Windows è una novità e richiede ulteriori test, e Linux non lo supporta ancora.

![Due file copiati su un Mac compaiono in una cartella di un altro Mac dopo l’incolla](/media/files.en.webp)

## Copiare e incollare

File e cartelle, uno o molti e di qualsiasi dimensione, si possono incollare su un altro computer. Copiare annuncia soltanto l’elenco dei file. I byte si spostano quando premi **⌘V** (macOS) o **Ctrl+V** (Windows) sul computer che riceve.

Su macOS, premi ⌘V una volta in una finestra del Finder o sulla scrivania e passa ad altro. RoamKey chiede al Finder quale cartella è aperta in quel momento, scarica in background e mette lì i file, per quanto tempo ci voglia. La prima volta macOS chiede se RoamKey può controllare il Finder. Se non lo consenti, incollare nel Finder funziona come nelle altre app, come descritto sotto, tranne che questa prima volta premi ⌘V una volta in più. Puoi cambiarlo più tardi in Impostazioni di Sistema → Privacy e sicurezza → Automazione. Una finestra del Finder che non mostra una cartella vera, come Recenti, i risultati di una ricerca o un tag, non può ricevere direttamente i file: anche lì incollare funziona come nelle altre app.

In qualsiasi altra app su macOS:

1. RoamKey trattiene il ⌘V e scarica i file in `~/Library/Caches/RoamKey/received/`.
2. Li mette negli appunti di sistema come normali URL di file, poi inoltra il ⌘V all’app.
3. Se il download richiede più di 15 secondi, RoamKey non incolla automaticamente, perché a quel punto potresti già fare altro. Ti avvisa quando i file sono pronti; premi di nuovo ⌘V per incollare.

Windows funziona allo stesso modo con Ctrl+V. I file vengono scaricati in `%LOCALAPPDATA%\RoamKey\Cache\received\`, messi negli appunti come elenco di file, e poi Ctrl+V viene inoltrato al programma.

Su Windows, un download di oltre 50 MB mostra un avviso quando inizia, e così anche un errore. Su macOS, una piccola finestra mostra entrambi; è descritta nella prossima sezione. Gli errori vengono anche scritti nel registro.

## La finestra dei trasferimenti su un Mac

Un trasferimento che dura più di un secondo compare in una piccola finestra nell’angolo in alto a destra dello schermo del Mac che riceve: cosa sta arrivando, da quale computer, quanto è arrivato e un pulsante per annullare. Più trasferimenti possono essere in corso insieme, ciascuno con la propria riga; vengono mostrate al massimo cinque righe, prima quelle in corso. La finestra dice dove sono finiti i file e scompare dopo qualche secondo; un errore resta finché non lo chiudi. Appartiene a RoamKey stesso, quindi non dipende dalle impostazioni delle notifiche del Mac.

![La piccola finestra nell’angolo di un Mac: un trasferimento in corso con la sua barra di avanzamento e uno completato](/media/window-transfer.en.webp)

Nella cartella non c’è mai un file a metà. I file vengono raccolti prima nella cache di RoamKey e solo dopo spostati nella cartella, quindi un trasferimento annullato o interrotto non vi lascia nulla. Se nel frattempo la cartella viene eliminata o rinominata, o il suo disco è pieno o scollegato, i file vengono conservati per un giorno in `~/Library/Caches/RoamKey/drops/`, e la finestra lo segnala. Per una cartella su un altro disco, anche il disco di avvio deve avere abbastanza spazio libero, e alla fine i file vengono copiati un’altra volta.

## Gli interruttori per i file

La copia dei file e il loro trascinamento oltre il bordo dello schermo sono regolati da due interruttori per ogni coppia di computer: **Invia file** (`file_send`) e **Ricevi file** (`file_receive`). Sono indipendenti dagli interruttori per il testo degli appunti; vedi [Un interruttore per ogni direzione](/docs/clipboard-sync/#one-switch-for-each-direction).

![I quattro interruttori di condivisione di una connessione nella finestra “Impostazioni”: due per gli appunti e due per i file, tutti attivati](/media/window-sharing.en.webp)

I file seguono lo stesso percorso del testo. Questo include un computer principale che fa da tramite tra due computer controllati.

## Come funziona il trasferimento

- **Scorciatoia.** Viene trattenuto solo il semplice ⌘V (macOS) o Ctrl+V (Windows). ⌘⇧V, Ctrl+Maiusc+V e Modifica → Incolla in un menu si comportano come al solito.
- **Trasporto.** I file viaggiano su TLS su TCP, sullo stesso numero di porta del traffico di input UDP (`4252` per impostazione predefinita). Il computer che avvia la connessione di input apre anche la connessione TCP, quindi non serve nessun abbinamento aggiuntivo. La connessione è autenticata con gli stessi certificati; il certificato del server deve corrispondere a quello visto nella sessione di input attiva.
- **Inoltro.** Un computer intermedio fa passare i file direttamente e non li scrive sul proprio disco.
- **Dimensione.** I file vengono trasmessi a blocchi, quindi la loro dimensione non incide sull’uso della memoria. I trasferimenti vengono eseguiti su thread propri, quindi l’input resta reattivo durante una copia grande.
- **File ricevuti.** Gli ultimi due download restano nella cache fino al riavvio, quindi incollare di nuovo gli stessi file funziona senza un secondo download. Incollare nel Finder su macOS non lascia nulla nella cache e la volta successiva scarica di nuovo.
- **Disponibilità.** Il computer di origine deve essere ancora connesso e avere ancora i file copiati quando incolli.

## Quali computer possono partecipare

macOS e Windows supportano il trasferimento di file, in ogni combinazione. Un computer lo annuncia quando si connette. Linux non partecipa alle offerte di file né ai trascinamenti, e nemmeno un computer Windows con una versione precedente a questa funzione. Tastiera, mouse e appunti di testo funzionano come al solito con loro.

Per un computer del genere, la finestra delle impostazioni mostra in grigio **Invia file** e **Ricevi file** e dice “L’altro computer non supporta ancora il trasferimento di file”, oppure “Questo computer non supporta ancora il trasferimento di file” quando è questo computer a non poterlo fare. I valori degli interruttori non vengono modificati.

Se trascini file verso un computer che non può riceverli, ricevi una notifica (una notifica di macOS o un fumetto nell’area di notifica su Windows). Se un computer annuncia la copia di file a un computer che non può accettarli, nella finestra delle impostazioni compare una nota.

## Trascinare i file oltre il bordo dello schermo

La copia e il trascinamento di file su Windows sono una novità. Il trasferimento in sé è stato testato tra un Mac e un computer Windows, ma copiare, trascinare e incollare non è ancora stato testato dall’inizio alla fine su un vero desktop Windows. Aspettati qualche imperfezione e [segnala ciò che trovi](https://github.com/xanto-ai/roamkey/issues).

Su Windows, seleziona file o cartelle in Esplora file o sul desktop, tieni premuto il pulsante sinistro e supera il bordo dello schermo configurato. Una piccola icona con il nome e il numero segue il puntatore sull’altro computer. Rilascia sopra una finestra di Esplora file o sul desktop e i file vengono copiati lì. Premi Esc prima di rilasciare per annullare. I file di origine restano dove sono e gli appunti non vengono toccati.

Su un Mac il trascinamento funziona allo stesso modo. Rilascia sopra una finestra del Finder, l’icona di una cartella o la scrivania e continua il tuo lavoro. Fare clic, digitare, scorrere, cambiare app o chiudere la finestra non importa: i file compaiono lì quando sono completi. Un nome che esiste già riceve un numero. Una finestra del Finder che non mostra una cartella vera, come Recenti, i risultati di una ricerca o un tag, non può ricevere un rilascio: i file restano allora per un giorno nella cartella di ricezione (`~/Library/Caches/RoamKey/drops/`).

![Dei file vengono rilasciati in una cartella, il lavoro continua altrove e i file compaiono nella cartella quando sono completi](/media/files-background.webp)

Il trascinamento funziona in entrambe le direzioni, tra Windows e macOS e tra due computer Windows.

![Tra due Mac: un file viene trascinato da una cartella oltre il bordo dello schermo e rilasciato in una cartella dell’altro computer; l’originale resta dov’è](/media/drag-file.webp)

## Rilasciare in una finestra di un programma

Rilasciare in una finestra di un programma, come l’area di caricamento di un browser o una finestra di chat, è **sperimentale**, sia su macOS sia su Windows. Il programma ha bisogno dei file completi, quindi RoamKey li consegna quando sono arrivati tutti. Un nuovo clic, la pressione di un tasto o uno scorrimento prima di allora annullano la consegna. Su Windows la annullano anche un’altra finestra in primo piano o un puntatore che si è allontanato di più di qualche pixel, quindi tieni la finestra e il puntatore dove hai rilasciato. Su macOS il puntatore può essere spostato dopo il rilascio, ma il punto in cui hai rilasciato deve restare visibile: se un’altra finestra lo copre quando i file sono arrivati, anche in quel caso la consegna viene annullata.

Dopo una consegna annullata i file vengono conservati per un giorno. Su macOS sono in `~/Library/Caches/RoamKey/drops/`, e la finestra dei trasferimenti propone di mostrarli nel Finder. Su Windows sono in `%LOCALAPPDATA%\RoamKey\Cache\drops\` e vengono mostrati in Esplora file. Su Windows lo stesso accade quando rilasci sopra la barra delle applicazioni o un altro punto che non può ricevere file. Nemmeno i programmi eseguiti come amministratore possono ricevere un rilascio.

## Nomi dei file e collegamenti su Windows

- **Nomi dei file.** I nomi che Windows non consente vengono modificati all’arrivo: i caratteri vietati diventano `_`, i nomi riservati come `CON` ricevono un `_`, gli spazi e i punti finali vengono rimossi e i nomi troppo lunghi vengono accorciati. Un nome già esistente riceve un numero (`report (1).txt`). Una notifica elenca ciò che è stato rinominato. Se il percorso finale fosse più lungo di 259 caratteri, il trasferimento fallisce e lo dice.
- **I collegamenti simbolici** e le giunzioni non vengono trasferiti. Una cartella trascinata che contiene un collegamento non viene trasferita affatto, e una notifica ne spiega il motivo. Quando incolli, i collegamenti vengono lasciati fuori e il resto arriva con una notifica.

## Limiti su Windows

- **Le notifiche richiedono la finestra o l’icona nell’area di notifica.** Le notifiche di Windows sono fumetti dell’area di notifica mostrati dall’app RoamKey. Con in esecuzione solo il servizio in background (`roamkey daemon`) non vengono mostrate; il registro dice solo che una notifica non è stata mostrata, senza il suo testo.
- **Accesso controllato alle cartelle.** Se l’*Accesso controllato alle cartelle* in Sicurezza di Windows è attivo (è disattivato per impostazione predefinita), Windows può impedire a RoamKey di scrivere sul Desktop o in Documenti e mostrare una propria richiesta. Non è stato testato.
- **Schede di Esplora file e posizioni speciali.** Rilasciare in una finestra di Esplora file con schede (Windows 11) funziona solo quando RoamKey riesce a capire quale scheda si trova sotto il puntatore. Se non ci riesce, o se la finestra mostra Home, Questo PC, una raccolta, il Cestino, i risultati di una ricerca o l’interno di uno zip, i file vanno nella cartella di ricezione (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) e vengono mostrati in Esplora file. Rilascia sopra l’icona di una sottocartella e i file vanno nella cartella che la finestra sta mostrando, non nella sottocartella. Le icone rilasciate sul desktop vengono collocate da Windows, non dove si trova il puntatore.
- **I rilasci grandi** mostrano la notifica di “ricezione” quando sono arrivati 50 MB, senza la dimensione totale.

## Limiti su ogni sistema

- **Non accanto al computer principale.** Il trascinamento di file da un computer controllato che non è accanto al computer principale verso il computer principale non è supportato, perché il puntatore dovrebbe passare per un altro computer controllato. Usa invece copia e incolla. Altri due limiti del trascinamento sono in [Disporre i computer](/docs/arranging-computers/#limits).
- **Primi dati lenti.** Un trasferimento che non riceve nulla per 30 secondi viene trattato come una connessione persa; vale anche tra Mac. I primi dati di un trasferimento possono richiedere fino a 2 minuti, per lasciare al sistema il tempo di chiedere l’accesso. I file che esistono solo nel cloud (OneDrive, iCloud) e che il sistema impiega più tempo a scaricare possono essere segnalati come connessione persa.
- **Testo.** I limiti del testo degli appunti sono in [Come funziona la sincronizzazione degli appunti](/docs/clipboard-sync/#limits).
