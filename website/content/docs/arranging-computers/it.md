---
title: Disponi i computer come sono sulla tua scrivania
description: Trascina i riquadri nell’area di disposizione del computer principale per stabilire quale bordo dello schermo porta a quale computer. Come si muovono i riquadri, come passa il puntatore e i limiti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla disposizione dei computer, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Sul computer principale, la finestra principale mostra un’area di disposizione con un riquadro per computer. Trascina i riquadri finché non corrispondono a dove si trovano i computer sulla tua scrivania. Due riquadri che condividono un bordo sono vicini: spingi il puntatore oltre quel bordo e passa all’altro computer. La disposizione viene salvata automaticamente.

![Trascinamento del riquadro di un computer su un altro lato dell’area di disposizione; un contorno tratteggiato mostra dove andrà a finire](/media/arrange.en.webp)

## I riquadri

Il riquadro del computer principale stesso è contrassegnato con **Computer principale**. Ogni riquadro mostra il nome del computer sopra lo sfondo della scrivania di quel computer, nitido per impostazione predefinita. Sposta il puntatore su un riquadro e lo sfondo diventa un vetro smerigliato in circa 0,2 secondi; allontanati e torna nitido. Il riquadro di questo computer nella prima schermata e nella finestra di un computer controllato si comporta allo stesso modo. Un riquadro non connesso è in grigio e dice “Offline”.

## Dove finisce un nuovo computer

I riquadri stanno su una griglia di celle uguali, una per computer. Non c’è un limite al numero di computer che puoi disporre.

Un computer che trascini finisce dove rilasci la sua scheda. Un computer che aggiungi con **Aggiungi** nel menu della sua scheda prende la cella libera più vicina al computer principale che tocca un computer già presente nell’area di disposizione. I computer aggiunti in questo modo uno dopo l’altro finiscono quindi nell’ordine in cui li aggiungi. I primi quattro finiscono a destra, poi a sinistra, poi sotto, poi sopra il computer principale. I successivi riempiono gli angoli e l’anello più esterno successivo.

![Una disposizione cresce da tre computer in fila a cinque e poi a nove intorno al computer principale, e il puntatore li visita attraversando i bordi che condividono](/media/grid-nine.webp)

## Spostare un riquadro

- Trascina un riquadro (anche quello del computer principale) e rilascia. Un contorno tratteggiato mostra dove andrà a finire. Rilascialo al centro di un altro riquadro e i due si scambiano di posto. Rilascialo tra due riquadri vicini, affiancati o uno sopra l’altro, vicino al bordo che condividono, e si inserisce tra i due: i riquadri di un lato si spostano di una cella verso l’esterno e tutto mantiene il proprio ordine. Rilascialo nello spazio vuoto e finisce nel punto più vicino che tocca un altro computer.
- Oppure seleziona un riquadro e premi un tasto freccia, oppure apri il menu del riquadro e scegli **Sposta a sinistra**, **Sposta a destra**, **Sposta in alto** o **Sposta in basso**. Il riquadro si sposta di una cella, o si scambia con il computer in quella cella. Se quella cella non può essere usata, il riquadro va nel posto utilizzabile più vicino in quella direzione. Se non ce n’è nessuno, vedi “Non c’è spazio su quel lato”.
- I computer restano sempre in un unico blocco connesso. Quando uno spostamento lascerebbe un computer da solo, viene riportato contro gli altri. Il contorno tratteggiato mostra il punto finale.
- La nuova disposizione ha effetto subito sul puntatore e viene salvata automaticamente. Resta uguale dopo un riavvio e quando un computer va offline e torna.

![Un riquadro viene trascinato tra due computer, e i riquadri di un lato gli fanno spazio](/media/window-insert.en.webp)

## Spostare il puntatore tra i computer

Spingi il puntatore oltre il bordo che due riquadri hanno in comune e passa al vicino, alla stessa altezza o larghezza. Gli angoli non si collegano, e un bordo senza vicino ferma il puntatore dentro lo schermo.

Il puntatore può attraversare più computer di seguito (il computer principale, poi B, poi C) e tornare indietro nello stesso modo. Restano sempre la tastiera e il mouse del computer principale. Un computer con più monitor conta come un solo riquadro; il puntatore passa dal bordo esterno dell’intera scrivania.

Il testo degli appunti viene condiviso anche con i computer che non sono accanto al computer principale, secondo i consueti interruttori. La copia e il trascinamento dei file funzionano tra Mac e computer Windows; vedi [Copiare e trascinare i file](/docs/copying-files/).

Se un computer lungo il percorso è offline, il puntatore lo supera in linea retta fino al computer online successivo. Un computer raggiungibile solo aggirando quello offline per il momento non è raggiungibile. Il suo riquadro dice “Un computer intermedio è offline: questo non è raggiungibile ora”.

![Un computer è offline, e il riquadro dietro di esso indica che al momento non è raggiungibile](/media/window-unreachable.en.webp)

## Il menu di un riquadro

- **Identifica** fa mostrare a quel computer il proprio nome sul suo schermo per qualche secondo. È offerto solo per i computer con una versione che ha questa funzione.
- **Dettagli…** apre le **Impostazioni** con la riga di quel computer espansa.
- **Rimuovi** chiede conferma, poi toglie il computer dall’area di disposizione; non è più aggiunto su questo computer principale. Il computer torna alla sua schermata iniziale, e gli altri chiudono il vuoto. Non torna da solo: dopo il prossimo **Cerca** compare di nuovo sotto **Computer in attesa di essere aggiunti**, e devi aggiungerlo di nuovo. Viene poi collocato da capo, non nella sua vecchia cella. Il computer principale non può essere rimosso, e nemmeno un computer che hai aggiunto tramite indirizzo IP (eliminalo nelle **Impostazioni**).

![Il menu aperto di un riquadro con i quattro spostamenti, “Identifica”, “Dettagli” e “Rimuovi”](/media/window-menu.en.webp)

**Adatta alla finestra**, un pulsante sull’area di disposizione, ridimensiona l’area. Con molti riquadri puoi ingrandire e scorrere.

L’opzione **Posizione** di una connessione (nelle **Impostazioni** e sulla riga di comando) funziona ancora. Ora significa “la cella subito accanto al computer principale su quel lato”. Se lì c’è già un computer, i due si scambiano.

## Lo sfondo sui riquadri

Un riquadro può mostrare due cose, che viaggiano in modo diverso.

- **Lo sfondo nitido.** Ogni computer crea una versione ridotta del proprio sfondo, di al massimo 640 pixel sul lato più lungo. Il computer principale la ottiene tramite la connessione cifrata, e solo da un computer a cui è connesso in quel momento. Non viene mai inserita nell’annuncio sulla rete locale e non viene mai offerta a un computer ancora in attesa di essere aggiunto né a nessun altro computer. Viene tenuta solo in memoria, non su disco né nel registro. Il file dello sfondo in sé non lascia mai il computer. Il computer principale la ottiene quando un computer si connette e quando cambiano i suoi colori, e la richiede di nuovo ogni 30 secondi; senza nessuna finestra aperta non ottiene nulla. Servono questa versione su entrambi i computer: con una versione più vecchia il riquadro mantiene i blocchi di colore.
- **I blocchi di colore.** Ogni computer calcola anche 40 blocchi di colore (8 in orizzontale, 5 in verticale; ognuno è il colore medio della sua parte di sfondo) e li inserisce nel proprio annuncio sulla rete locale. Solo questi 40 colori sono pubblici. Nulla in 40 blocchi può essere letto come testo o come un volto, ma qualsiasi altro dispositivo sulla stessa rete può vederli.

Finché la versione nitida non è arrivata, il riquadro mostra una versione sfocata fatta con i 40 blocchi di colore. Quando non è disponibile nessuno sfondo, il riquadro ha un colore tutto suo che non cambia mai per quel computer.

Quando uno sfondo ha una versione chiara e una scura, il riquadro mostra quella presente sulla scrivania di quel computer: la versione che hai fissato nelle impostazioni di sistema, oppure quella associata alla modalità chiara o scura. Un cambio di sfondo, o della modalità chiara e scura, arriva al computer principale in circa 20 secondi, o fino a circa 50 secondi per la versione nitida se un annuncio va perso.

Uno sfondo non può essere letto se è un colore tinta unita, uno sfondo video o uno di pochi formati di file. Non viene letto nemmeno quando il file si trova in un posto che farebbe chiedere un permesso a macOS: dischi esterni o di rete, le cartelle Scrivania, Documenti o Download e iCloud. RoamKey non legge da lì, così non compare nessuna richiesta di permesso. Il riquadro mostra un colore tutto suo finché non sposti il file altrove.

Nell’interfaccia non c’è un interruttore per questo. La variabile d’ambiente `ROAMKEY_NO_WALLPAPER`, pensata per i test, fa comportare un computer come se non avesse uno sfondo leggibile: non invia nessuna delle due forme.

## Digitare con una connessione scadente

Mentre controlli un altro computer, ogni pressione di tasto e ogni clic viene numerato e ripetuto finché quel computer non lo conferma. Una breve interruzione della rete quindi non fa perdere né raddoppiare un tasto: ciò che hai digitato viene eseguito in ordine, appena il collegamento si ristabilisce.

- Se la connessione resta interrotta per più di 5 secondi, il mouse e la tastiera tornano al computer principale. Una notifica dice quante pressioni di tasti non sono arrivate e a quale computer, mai quali tasti. Non vengono digitate da sole più tardi, perché a quel punto potresti già lavorare altrove. Guarda cosa c’è su quel computer e digita di nuovo ciò che manca.
- La scorciatoia che riporta indietro il mouse funziona sempre, anche mentre la connessione è interrotta.
- Entrambi i computer hanno bisogno di una versione con questa funzione. Con una versione più vecchia da una delle due parti, i tasti si comportano come prima.
- È stato testato tra Mac, non ancora su un vero computer Windows o Linux.

## Limiti

- Il trascinamento di file da un computer controllato a un altro computer controllato non è supportato; usa invece copia e incolla. Il trascinamento di file dal computer principale attraverso un computer fino a uno più lontano non è stato verificato.
- Mentre un pulsante del mouse è premuto, per esempio mentre selezioni del testo o trascini una finestra, il puntatore non passa da un computer controllato al successivo. Resta dentro il bordo dello schermo del primo. Rilascia il pulsante e spingi di nuovo. Fa eccezione un trascinamento di file che inizia sul computer principale.
- Un computer con una versione precedente all’area di disposizione funziona come prima. Si può entrare in esso solo quando si trova subito accanto al computer principale, e non può essere usato come passaggio verso un altro computer. Non ha **Identifica** e non può subentrare come computer principale né essere sostituito.
- La disposizione di più computer non è ancora stata testata su Linux. L’area di disposizione, il passaggio tra più computer e i riquadri con lo sfondo potrebbero non funzionare lì come descritto.
- Modifica a mano la tabella `[arrangement]` del file di configurazione solo mentre RoamKey non è in esecuzione. Una modifica fatta mentre è in esecuzione non ha effetto e viene sovrascritta la prossima volta che RoamKey salva la disposizione. Vedi [Il file di configurazione](/docs/configuration/).
