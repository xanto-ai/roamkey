---
title: Copiare e trascinare file tra computer Mac e Windows
description: Copia i file su un computer e incollali su un altro, oppure trascinali oltre il bordo dello schermo. Come funziona il trasferimento, dove finiscono i file e i limiti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla copia dei file, accanto al logo di RoamKey su sfondo scuro
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copia file o cartelle nel Finder su macOS o in Esplora file su Windows, passa a un altro computer e incolla. I file vengono inviati solo quando incolli. Puoi anche trascinarli oltre il bordo dello schermo. Funziona tra Mac e computer Windows. Su Windows è una novità e richiede ulteriori test, e Linux non lo supporta ancora.

![Due file copiati su un Mac compaiono in una cartella di un altro Mac dopo l’incolla](/media/files.en.webp)

## Copiare e incollare

File e cartelle, uno o molti e di qualsiasi dimensione, si possono incollare su un altro computer. Copiare annuncia soltanto l’elenco dei file. I byte si spostano quando premi **⌘V** (macOS) o **Ctrl+V** (Windows) sul computer che riceve.

Su macOS:

1. RoamKey trattiene il ⌘V e scarica i file in `~/Library/Caches/RoamKey/received/`.
2. Li mette negli appunti di sistema come normali URL di file, poi inoltra il ⌘V all’app. Il Finder, o qualsiasi app che accetta file incollati, li copia nella destinazione.
3. Se il download richiede più di 15 secondi, RoamKey non incolla automaticamente. Mostra una notifica; premi di nuovo ⌘V per incollare.

Windows funziona allo stesso modo con Ctrl+V. I file vengono scaricati in `%LOCALAPPDATA%\RoamKey\Cache\received\`, messi negli appunti come elenco di file, e poi Ctrl+V viene inoltrato al programma.

Un download di oltre 50 MB mostra una notifica quando inizia. Anche gli errori mostrano una notifica e vengono scritti nel registro.

## Gli interruttori per i file

La copia dei file e il loro trascinamento oltre il bordo dello schermo sono regolati da due interruttori per ogni coppia di computer: **Invia file** (`file_send`) e **Ricevi file** (`file_receive`). Sono indipendenti dagli interruttori per il testo degli appunti; vedi [Un interruttore per ogni direzione](/docs/clipboard-sync/#one-switch-for-each-direction).

![I quattro interruttori di condivisione di una connessione nella finestra “Impostazioni”: due per gli appunti e due per i file, tutti attivati](/media/window-sharing.en.webp)

I file seguono lo stesso percorso del testo. Questo include un computer principale che fa da tramite tra due computer controllati.

## Come funziona il trasferimento

- **Scorciatoia.** Viene trattenuto solo il semplice ⌘V (macOS) o Ctrl+V (Windows). ⌘⇧V, Ctrl+Maiusc+V e Modifica → Incolla in un menu si comportano come al solito.
- **Trasporto.** I file viaggiano su TLS su TCP, sullo stesso numero di porta del traffico di input UDP (`4252` per impostazione predefinita). Il computer che avvia la connessione di input apre anche la connessione TCP, quindi non serve nessun abbinamento aggiuntivo. La connessione è autenticata con gli stessi certificati; il certificato del server deve corrispondere a quello visto nella sessione di input attiva.
- **Inoltro.** Un computer intermedio fa passare i file direttamente e non li scrive sul proprio disco.
- **Dimensione.** I file vengono trasmessi a blocchi, quindi la loro dimensione non incide sull’uso della memoria. I trasferimenti vengono eseguiti su thread propri, quindi l’input resta reattivo durante una copia grande.
- **File ricevuti.** Gli ultimi due download restano nella cache fino al riavvio, quindi incollare di nuovo gli stessi file funziona senza un secondo download.
- **Disponibilità.** Il computer di origine deve essere ancora connesso e avere ancora i file copiati quando incolli.

## Quali computer possono partecipare

macOS e Windows supportano il trasferimento di file, in ogni combinazione. Un computer lo annuncia quando si connette. Linux non partecipa alle offerte di file né ai trascinamenti, e nemmeno un computer Windows con una versione precedente a questa funzione. Tastiera, mouse e appunti di testo funzionano come al solito con loro.

Per un computer del genere, la finestra delle impostazioni mostra in grigio **Invia file** e **Ricevi file** e dice “L’altro computer non supporta ancora il trasferimento di file”, oppure “Questo computer non supporta ancora il trasferimento di file” quando è questo computer a non poterlo fare. I valori degli interruttori non vengono modificati.

Se trascini file verso un computer che non può riceverli, ricevi una notifica (una notifica di macOS o un fumetto nell’area di notifica su Windows). Se un computer annuncia la copia di file a un computer che non può accettarli, nella finestra delle impostazioni compare una nota.

## Trascinare i file oltre il bordo dello schermo

La copia e il trascinamento di file su Windows sono una novità e richiedono ulteriori test. Aspettati qualche imperfezione e [segnala ciò che trovi](https://github.com/xanto-ai/roamkey/issues).

Su Windows, seleziona file o cartelle in Esplora file o sul desktop, tieni premuto il pulsante sinistro e supera il bordo dello schermo configurato. Una piccola icona con il nome e il numero segue il puntatore sull’altro computer. Rilascia sopra una finestra di Esplora file o sul desktop e i file vengono copiati lì. Premi Esc prima di rilasciare per annullare. I file di origine restano dove sono e gli appunti non vengono toccati.

![Tra due Mac: un file viene trascinato da una cartella oltre il bordo dello schermo e rilasciato in una cartella dell’altro computer; l’originale resta dov’è](/media/drag-file.webp)

Il trascinamento funziona in entrambe le direzioni, tra Windows e macOS e tra due computer Windows.

## Rilasciare in una finestra di un programma su Windows

Rilasciare in una finestra di un programma, come l’area di caricamento di un browser o una finestra di chat, è **sperimentale**. RoamKey consegna i file quando sono arrivati tutti. Tieni la finestra e il puntatore dove hai rilasciato, entro pochi pixel. Un nuovo clic, la pressione di un tasto o uno scorrimento, un’altra finestra in primo piano, o un puntatore che si è allontanato annullano la consegna. Su macOS il puntatore può essere spostato dopo il rilascio; su Windows no.

Dopo una consegna annullata i file vengono conservati in `%LOCALAPPDATA%\RoamKey\Cache\drops\` e mostrati in Esplora file. Le cartelle lì vengono ripulite dopo un giorno. Lo stesso accade quando rilasci sopra la barra delle applicazioni o un altro punto che non può ricevere file. Nemmeno i programmi eseguiti come amministratore possono ricevere un rilascio.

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
