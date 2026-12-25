---
title: Come copiare e incollare tra due computer con RoamKey
description: Cosa fa la sincronizzazione degli appunti di RoamKey, dove sono i suoi limiti (testo semplice fino a 4 KiB, file su macOS e Windows) e come disattivarla per un computer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t004
product: 0.19.0
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Copia del testo su un computer, sposta il puntatore su un altro e incolla: RoamKey porta con sé il testo. Gestisce il testo semplice fino a 4 KiB per copia e, su macOS e Windows, anche file e cartelle. La condivisione è attiva per le nuove connessioni, e ogni direzione ha il proprio interruttore per ogni computer, quindi puoi disattivarla.

## Copiare il testo

1. Seleziona del testo su un computer e copialo come al solito.
2. Sposta il puntatore sull’altro computer.
3. Incolla come al solito.

![Il testo copiato su un Mac viene incollato in una finestra su un computer Windows](/media/clipboard.en.webp)

Funziona in entrambe le direzioni e tra sistemi diversi. Funziona anche con un computer che non è accanto al computer principale. Tra due computer controllati, il testo passa dal computer principale.

La condivisione inizia quando un computer si connette. Non devi prima spostare il puntatore su di esso. Un dettaglio: il testo che hai copiato prima di fare clic su **Consenti** per un computer non viene inviato dopo. Copialo di nuovo.

## Copiare file su macOS e Windows

1. Copia file o cartelle nel Finder o in Esplora file.
2. Sposta il puntatore sull’altro computer.
3. Premi Comando+V su macOS o Ctrl+V su Windows.

Copiare annuncia soltanto l’elenco dei file. I file veri e propri vengono inviati, cifrati, quando incolli. Questo significa che il computer da cui hai copiato deve essere ancora connesso, e avere ancora i file, in quel momento.

![Due file copiati su un Mac compaiono in una cartella di un altro Mac dopo l’incolla](/media/files.en.webp)

- Se un download richiede più di 15 secondi su macOS, RoamKey non incolla da solo. Mostra una notifica e premi di nuovo Comando+V.
- Un download di oltre 50 MB mostra una notifica quando inizia.
- Solo la normale scorciatoia di incolla viene gestita così. Incollare da un menu si comporta come al solito.

La copia dei file da e verso Windows è una novità e richiede ulteriori test. Linux non supporta ancora la copia dei file. I dettagli sono in [Copiare i file](/docs/copying-files/).

## I limiti

- **Solo testo semplice.** La formattazione non viene mantenuta. Le immagini non vengono sincronizzate, e nemmeno il testo formattato.
- **Fino a 4 KiB per copia.** Il limite conta i byte in UTF-8, non i caratteri, e una piccola parte è usata da RoamKey stesso. Una lettera inglese occupa un byte e la maggior parte dei caratteri cinesi ne occupa tre, quindi in alcune lingue il limite si raggiunge prima. Il testo più lungo non viene inviato. Resta negli appunti del computer su cui l’hai copiato.
- **L’altro computer deve essere connesso.** Una copia fatta su un computer controllato mentre il computer principale non è connesso non viene conservata per dopo.
- **Copie molto ravvicinate.** RoamKey controlla gli appunti a brevi intervalli. Due copie fatte quasi nello stesso momento possono arrivare come una.

## Disattivarla per un computer

Ogni connessione ha quattro interruttori. Testo e file sono separati, e lo sono anche le due direzioni.

| Interruttore nelle Impostazioni | Cosa consente |
| --- | --- |
| **Condividi gli appunti con l’altro computer** | Il testo che copi su questo computer va a quel computer |
| **Accetta gli appunti dall’altro computer** | Il testo copiato su quel computer viene messo negli appunti di questo computer |
| **Invia file** | I file che copi o trascini su questo computer possono andare a quel computer |
| **Ricevi file** | I file copiati o trascinati su quel computer possono arrivare su questo computer |

Per cambiarli sul computer principale:

1. Nella finestra del computer principale, apri il menu sul riquadro del computer e scegli **Dettagli…**. Le Impostazioni si aprono con la riga di quel computer espansa.
2. Disattiva gli interruttori che non vuoi.

![I quattro interruttori di condivisione di una connessione nella finestra “Impostazioni”: due per gli appunti e due per i file, tutti attivati](/media/window-sharing.en.webp)

La modifica ha effetto subito e viene mantenuta dopo un riavvio. Per ogni direzione vengono controllati entrambi i computer, quindi una direzione è chiusa non appena uno dei due l’ha disattivata. Su un computer controllato, gli interruttori per il computer principale si trovano nelle **Impostazioni**, sotto Connessioni in entrata.

Disattivare gli interruttori del testo lascia attiva la copia dei file, e viceversa. Per un computer che non può ricevere file, come un computer Linux, **Invia file** e **Ricevi file** sono in grigio.

## Tenere fuori le password

Alcune copie non devono mai lasciare il computer.

- Nelle **Impostazioni**, sotto Privacy degli appunti, scegli **Gestisci** e indica le app le cui copie non vengono mai condivise, per esempio un gestore di password. RoamKey controlla quale app è in primo piano nel momento della copia.
- Su macOS, le copie che un’app contrassegna come nascoste vengono escluse automaticamente. La maggior parte dei gestori di password contrassegna così le proprie copie.

![La finestra “Privacy degli appunti” con due app escluse e un selettore per aggiungerne un’altra](/media/window-clipboard-privacy.en.webp)

L’elenco è conservato per ogni computer, quindi impostalo su ogni computer in cui copi password.

## Dove leggere di più

- [Sincronizzazione degli appunti](/docs/clipboard-sync/) descrive ogni interruttore e le chiavi corrispondenti nel file di configurazione.
- [Copiare i file](/docs/copying-files/) tratta il trascinamento dei file oltre il bordo dello schermo e i limiti su Windows.
- [Cifratura](/docs/encryption/) spiega come è protetta la connessione tra i computer.
