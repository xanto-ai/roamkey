---
title: Come usare una tastiera e un mouse con tre o più computer
description: Come disporre tre o più computer in RoamKey, in fila o in una griglia, cosa succede a un bordo senza vicino e come cambiare il computer principale in seguito.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t006
product: 0.19.2
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Rendi un computer il computer principale e trascina ciascuno degli altri nella disposizione. Ogni computer diventa un riquadro su una griglia, e tu collochi i riquadri in modo che corrispondano alla tua scrivania. Il puntatore passa ovunque due riquadri condividano un bordo, e può attraversare più computer di seguito. Non c’è un limite al numero.

## Aggiungere i computer

1. Apri RoamKey su ogni computer.
2. Sul computer con la tastiera e il mouse, fai clic su **Usa come computer principale**.
3. Gli altri compaiono come schede sotto **Computer in attesa di essere aggiunti**. Trascina nella disposizione ciascuno che riconosci e rilascia nel punto in cui si trova sulla tua scrivania. Un contorno tratteggiato mostra dove andrà a finire; può essere anche tra due computer.

Se scegli **Aggiungi** nel menu di una scheda, il computer prende la cella libera più vicina al computer principale. Il primo aggiunto in questo modo finisce a destra del computer principale, il secondo a sinistra, il terzo sotto e il quarto sopra. I successivi riempiono gli angoli, poi l’anello seguente. Puoi cambiare la disposizione in qualsiasi momento.

![Una disposizione cresce da tre computer in fila a cinque e poi a nove intorno al computer principale, e il puntatore li visita attraversando i bordi che condividono](/media/grid-nine.webp)

## Come funziona la griglia

- L’area di disposizione è una griglia di celle uguali, e ogni computer occupa una cella.
- Un computer con più monitor è un solo riquadro. Il puntatore passa dal bordo esterno dell’intera scrivania.
- Due riquadri che condividono un bordo sono vicini. Il puntatore supera quel bordo alla stessa altezza o larghezza.
- Gli angoli non si collegano. Il puntatore raggiunge un riquadro in diagonale rispetto a un altro solo passando per riquadri che condividono un bordo.
- I computer restano sempre in un unico blocco connesso. Se uno spostamento lascerebbe un computer da solo, viene riportato contro gli altri.

## Una fila

Tre schermi affiancati sono un esempio semplice: il computer principale al centro, un computer a sinistra, uno a destra.

Il computer principale non deve per forza stare al centro. Con il computer principale a sinistra, poi il computer B, poi il computer C, raggiungi C attraversando B: spingi il puntatore oltre il bordo destro del computer principale e poi oltre il bordo destro di B. Torna indietro nello stesso modo. Ovunque sia il puntatore, restano sempre la tastiera e il mouse del computer principale.

![Trascinamento del riquadro di un computer su un altro lato dell’area di disposizione; un contorno tratteggiato mostra dove andrà a finire](/media/arrange.en.webp)

## Una griglia

I computer possono stare anche sopra e sotto. Un portatile che sta sotto un monitor prende la cella sotto il riquadro di quel computer.

![Nove computer in una griglia nell’area di disposizione: il computer principale al centro e otto computer connessi intorno](/media/window-nine.en.webp)

## Spostare un riquadro

- Trascina un riquadro e rilascia. Un contorno tratteggiato mostra dove andrà a finire. Vale anche per il riquadro del computer principale.
- Rilascia un riquadro al centro di un altro riquadro e i due si scambiano di posto.
- Rilascia un riquadro tra altri due, vicino al bordo che condividono, e si inserisce tra i due. I riquadri di un lato fanno spazio.
- Oppure seleziona un riquadro e premi un tasto freccia, oppure apri il menu del riquadro e scegli **Sposta a sinistra**, **Sposta a destra**, **Sposta in alto** o **Sposta in basso**. Quando in quella direzione non c’è posto libero, RoamKey dice “Non c’è spazio su quel lato”.
- Con molti riquadri, **Adatta alla finestra** ridimensiona l’area di disposizione.

![Un riquadro viene trascinato tra due computer, e i riquadri di un lato gli fanno spazio](/media/window-insert.en.webp)

La nuova disposizione ha effetto subito e viene salvata. C’è ancora dopo un riavvio e dopo che un computer è andato offline ed è tornato.

Ogni riquadro mostra lo sfondo del suo computer. Se non sei ancora sicuro di quale sia quale, **Identifica** nel menu di un riquadro fa mostrare a quel computer il proprio nome sul suo schermo per qualche secondo.

## Bordi senza vicino

Un bordo senza nessun riquadro accanto si comporta come il bordo di un normale schermo: il puntatore si ferma lì.

Quando un computer nel mezzo è offline, il puntatore lo supera in linea retta fino al computer online successivo. Un computer raggiungibile solo aggirando quello offline per il momento non è raggiungibile. Il suo riquadro lo dice.

![Un computer è offline, e il riquadro dietro di esso indica che al momento non è raggiungibile](/media/window-unreachable.en.webp)

## Appunti e file con più computer

Il testo degli appunti viene condiviso con ogni computer connesso, anche con quelli che non sono accanto al computer principale. Tra due computer controllati passa dal computer principale.

I file si possono copiare e incollare tra Mac e computer Windows allo stesso modo. Il trascinamento dei file ha dei limiti:

- Il trascinamento di file da un computer controllato a un altro computer controllato non è supportato. Copiali e incollali.
- Il trascinamento di file dal computer principale attraverso un computer fino a uno più lontano non è stato verificato.

## Altri limiti da conoscere

- Mentre un pulsante del mouse è premuto, il puntatore non passa da un computer controllato al successivo. Rilascia il pulsante e spingi di nuovo. Fa eccezione un trascinamento di file che inizia sul computer principale.
- La disposizione di più computer non è ancora stata testata su Linux.

## Cambiare il computer principale

Per lavorare con la tastiera e il mouse di un altro computer, fai clic su **Rendi questo il computer principale** nella sua finestra di RoamKey.

- La disposizione resta. Tutti i computer mantengono le loro posizioni reciproche.
- Gli altri computer seguono da soli il nuovo computer principale, e non devi aggiungerli di nuovo. Un computer con **Chiedi prima di unirti a un computer principale** attivo chiede prima, e un computer su cui hai premuto **Disconnetti** non lo segue.
- Se il vecchio computer principale è offline, il pulsante è disattivato. Fai clic su **Disconnetti**, poi su **Usa come computer principale**. È un nuovo inizio, e gli altri computer vanno aggiunti di nuovo.

I dettagli e i messaggi che potresti vedere sono in [Cambiare il computer principale](/docs/changing-the-host/).
