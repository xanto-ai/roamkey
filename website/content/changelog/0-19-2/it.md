---
title: RoamKey 0.19.2
description: Trascina un nuovo computer al suo posto, copia testo fino a 100 MiB, ricevi file in background su un Mac e digita con una connessione scadente senza perdere tasti.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Le parole RoamKey 0.19.2 accanto al logo di RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 è stato rilasciato il 25/12/2026. Migliora quattro cose: aggiungere un computer, copiare testi lunghi, ricevere file su un Mac e digitare con una connessione scadente. La versione pubblica precedente era la 0.19.0.

Il [registro delle modifiche nel codice sorgente](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) elenca anche una versione tra le due, con due correzioni per i computer che passano a un’altra rete. Non è mai stata pubblicata da sola. Le sue correzioni arrivano con questa versione, e tutto ciò che segue è nuovo rispetto alla 0.19.0.

## Trascina un nuovo computer al suo posto

Trascina la scheda di un nuovo computer da **Computer in attesa di essere aggiunti** nella disposizione e rilascia. Il computer si connette e va a finire dove rilasci, anche tra altri due. Questo sostituisce i pulsanti **Consenti** e **Ignora**.

![Una scheda viene trascinata in un posto libero dell’area di disposizione; un contorno tratteggiato mostra dove andrà a finire il computer](/media/window-drag-card.en.webp)

Per lasciare fuori un computer, chiudi la sua scheda (**Non aggiungere**). Per aggiungerlo senza trascinare, scegli **Aggiungi** nel menu della scheda. Trovi di più in [Aggiungere un computer](/docs/adding-a-computer/).

## Copia testo fino a 100 MiB

Ora puoi copiare su un altro computer testo fino a 100 MiB. Nella 0.19.0 il testo di oltre circa 4 KB andava perso senza alcun avviso. I testi lunghi viaggiano sulla stessa connessione cifrata dei file.

- Una notifica ti avvisa quando un testo è troppo lungo, quando l’altro computer ha una versione troppo vecchia e quando un testo non è arrivato. Durante un trasferimento lento, una notifica dice che il testo è in fase di ricezione e la successiva che ora puoi incollarlo.
- Entrambi i computer hanno bisogno della 0.19.2. Un computer con una versione più vecchia riceve comunque i testi brevi.
- La copia di testi lunghi finora è stata testata solo su macOS, non ancora su Windows o Linux.

Le condizioni e i limiti sono in [Come funziona la sincronizzazione degli appunti](/docs/clipboard-sync/#long-text).

## I file arrivano su un Mac in background

Rilascia dei file in una finestra del Finder o sulla scrivania di un Mac, oppure premi lì ⌘V una volta, e passa ad altro. I file compaiono in quella cartella quando sono completi. La prima volta che incolli in questo modo, macOS chiede se RoamKey può controllare il Finder.

![Dei file vengono rilasciati in una cartella, il lavoro continua altrove e i file compaiono nella cartella quando sono completi](/media/files-background.webp)

Una piccola finestra nell’angolo dello schermo mostra cosa sta arrivando, da quale computer e quanto è arrivato, con un pulsante per annullare. Alla fine dice dove sono finiti i file, o perché non sono arrivati. Appartiene a RoamKey stesso, quindi non dipende dalle impostazioni delle notifiche del Mac. Trovi di più in [Copiare e trascinare file](/docs/copying-files/#the-transfer-window-on-a-mac).

![La piccola finestra nell’angolo di un Mac: un trasferimento in corso con la sua barra di avanzamento e uno completato](/media/window-transfer.en.webp)

## Digitare con una connessione scadente

Mentre controlli un altro computer, ogni pressione di tasto e ogni clic viene ripetuto finché quel computer non lo conferma. Una breve interruzione della rete quindi non fa più perdere né raddoppiare un tasto: ciò che hai digitato viene eseguito in ordine.

- Se la connessione resta interrotta per più di 5 secondi, il mouse e la tastiera tornano al computer principale. Una notifica dice quante pressioni di tasti non sono arrivate e a quale computer. Non vengono digitate da sole più tardi.
- La scorciatoia che riporta indietro il mouse funziona sempre, anche mentre la connessione è interrotta.
- Entrambi i computer hanno bisogno della 0.19.2. Con una versione più vecchia da una delle due parti, i tasti si comportano come prima.
- È stato testato tra Mac, non ancora su un vero computer Windows o Linux.

I dettagli sono in [Digitare con una connessione scadente](/docs/arranging-computers/#typing-over-a-poor-connection).

## Altre modifiche e correzioni

- **Cambio di rete.** I computer si riconnettono da soli dopo essere passati a un’altra rete o esserne tornati. Nella 0.19.0 a volte bisognava riavviare RoamKey per questo.
- **Connessioni precedenti alla ricerca automatica.** Ritrovano il loro computer quando il suo nome host cambia con la rete, e non lo confondono più con un altro computer dallo stesso nome.
- **Mettere un computer tra altri due.** Un riquadro rilasciato tra altri due ora si inserisce tra loro con un solo trascinamento. Se lo rilasci al centro di un riquadro, i due si scambiano ancora di posto.
- **Il puntatore su un Mac controllato.** Non vi resta più bloccato quando il rilascio di un pulsante destro, centrale o laterale del mouse si è perso per strada.
- **File rilasciati in una finestra del Finder.** Nelle versioni recenti di macOS andavano persi se toccavi il mouse o la tastiera durante il trasferimento. Ora non succede più.
- **File rilasciati in un’altra app su un Mac.** Se un clic, una pressione di tasto o uno scorrimento annulla la consegna, i file ora vengono conservati per un giorno invece di essere eliminati.
- **Dischi exFAT.** Su un Mac ora si possono mettere file in una cartella su un disco exFAT.
- **Computer che non hanno ancora accettato di unirsi.** Non vengono più mostrati nella finestra del computer principale. La loro scheda compare una volta che hanno accettato.

## Limiti noti

- La copia dei file da e verso Windows è ancora una novità. Non è ancora stata testata dall’inizio alla fine su un vero desktop Windows.
- Su Windows, un comando inviato con `roamkey cli` può andare perso.

## Aggiornamento

Aggiorna tutti i tuoi computer insieme. La copia di testi lunghi e la ripetizione dei tasti persi funzionano solo quando entrambi i computer hanno la 0.19.2.

RoamKey non controlla se ci sono nuove versioni e non si aggiorna da solo. Scarica l’installer dalla [pagina di download](/download/), esci da RoamKey, installa questa versione sopra la vecchia e fai lo stesso sugli altri computer. Impostazioni e connessioni vengono conservate. Su Linux e sui Mac Intel, compilalo dal codice sorgente; vedi [Compilare dal codice sorgente](/docs/building-from-source/).
