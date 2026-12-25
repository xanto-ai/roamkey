---
title: RoamKey e Logitech Flow a confronto
description: Logitech Flow funziona con mouse Logitech compatibili con Flow su Windows e macOS. Come si confronta con RoamKey, che condivide la tastiera e il mouse di un solo computer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow è una funzione dell’app Logi Options+. Sposta un mouse Logitech supportato da Flow, e con esso una tastiera Logitech supportata da Flow, tra computer con Windows o macOS[^flow]. RoamKey è un programma gratuito che condivide la tastiera e il mouse collegati a un solo computer, il computer principale, e funziona anche su Linux. Logitech Flow è per chi possiede già dispositivi Logitech compatibili e ha due o tre computer[^lplus]. RoamKey è per chi non ha dispositivi supportati da Flow, ha un computer Linux o ha più computer.

![RoamKey: Un mouse normale, un mouse verticale e un trackpad si alternano, e con ciascuno di essi il puntatore passa all’altro computer](/media/any-mouse.webp)

## A confronto

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. | Prezzo: Non verificato. La pagina del prodotto offre il download e non indica un prezzo. Serve un mouse Logitech compatibile con Flow[^flow]. Condizioni di licenza: Non verificato. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente, per i desktop Wayland; sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | La pagina di Flow elenca Windows 10 e successivi e macOS 14 e successivi[^flow]. Logi Options+ non ha una versione per Linux: “There is currently no native Linux build.”[^lplus] |
| Account o hardware speciale | Nessun account. RoamKey condivide la tastiera e il mouse collegati al computer principale. Nessun limite al numero di computer. | Un mouse Logitech supportato da Flow, abbinato a ogni computer su un canale proprio; perché la tastiera lo segua, una tastiera Logitech supportata da Flow; Logi Options+ su ogni computer, tutti sulla stessa rete[^flow]. Fino a tre computer[^lplus]: due o tre, a seconda di quanti dispositivi Easy-Switch supporta il mouse[^lold], e la pagina del prodotto parla di due[^flow]. L’accesso con un Logi ID è consigliato per il backup delle impostazioni, e l’installer offline non contiene Flow, che Logitech annovera tra le funzioni che dipendono dal cloud[^lplus]. Se Flow richieda l’accesso: Non verificato. |
| Appunti e file | Testo semplice, fino a 100 MiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | Testo, immagini e file si possono trasferire tra i computer con copia e incolla[^flow]. Il trascinamento di file da un computer all’altro non è supportato, secondo un articolo sul precedente software Logitech Options modificato per l’ultima volta a ottobre 2022[^lold]. Se questo valga ancora per Logi Options+: Non verificato. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | L’articolo sul precedente software Logitech Options dice che i computer creano una rete peer sicura sulla porta TCP 59866 e che tutto il traffico inviato su di essa è cifrato[^lold]. Se questa affermazione valga anche per Logi Options+: Non verificato. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; trascina ciascuno nella disposizione, nel punto in cui si trova sulla tua scrivania. | Secondo l’articolo sul precedente software Logitech Options: i computer abbinati allo stesso mouse vengono trovati automaticamente, un servizio cloud di Logitech aiuta a rilevare i computer dietro un router o un firewall, la prima connessione richiede l’accesso a internet e i computer vengono trascinati nella posizione nell’interfaccia[^lold]. L’articolo su Logi Options+ chiede esattamente la stessa sottorete Wi-Fi o cablata, e dice che Flow si ferma mentre un computer è in stop o mostra la schermata di blocco[^lplus]. |
| Manutenzione | Versione 0.19.2, rilasciata il 25/12/2026. La prima versione pubblica è stata la 0.19.0, il 22/12/2026. | L’articolo di supporto su Logi Options+ è stato modificato per l’ultima volta il 26/11/2026[^lplusapi]. Versione attuale e data di rilascio di Logi Options+: Non verificato. |

## Quando Logitech Flow è la scelta migliore

- **Usi già dispositivi Logitech compatibili con Flow.** Con un mouse supportato da Flow, come i mouse MX presentati nella pagina del prodotto, Logitech Flow si configura in tre passi: installa Logi Options+ su ogni computer, abbina il mouse a ciascuno e connettili alla stessa rete[^flow].
- **Copi immagini tra computer.** Logitech Flow trasferisce testo, immagini e file con copia e incolla[^flow]. RoamKey sincronizza testo semplice e file, non immagini.
- **I tuoi computer usano solo Windows e macOS, e sono due o tre.** Logitech descrive Flow come in grado di controllare fino a tre computer Windows e macOS sulla stessa rete locale[^lplus].
- **Il tuo Mac usa macOS 14.** La pagina di Logitech Flow elenca macOS 14 e successivi[^flow]. L’installer di RoamKey richiede macOS 15 o successivo su Apple silicon.

## Quando RoamKey è la scelta migliore

- **Non hai dispositivi supportati da Flow.** RoamKey condivide la tastiera e il mouse collegati al computer principale, e restano collegati a quel solo computer.
- **Sulla scrivania c’è un computer Linux.** RoamKey si compila dal codice sorgente su Linux e supporta i desktop Wayland. Logi Options+ non ha una versione per Linux[^lplus].
- **Hai più di tre computer.** RoamKey non ha un limite al numero di computer. Li disponi su un’area di disposizione, su qualsiasi lato, e il puntatore può attraversarne diversi di seguito.
- **Vuoi che tutto resti sulla rete locale.** RoamKey non ha un account e funziona solo sulla rete locale, senza nessun server in mezzo.
- **Vuoi leggere il codice sorgente.** RoamKey è software libero con licenza GPL-3.0-or-later e il suo codice è pubblico.

RoamKey ha limiti propri: immagini e testo formattato non vengono sincronizzati, e la copia dei file da e verso Windows è una novità.

## Come passare

Con RoamKey la tastiera e il mouse restano collegati a un solo computer, il computer principale, e RoamKey porta i loro input agli altri sulla rete locale.

1. Installa RoamKey su ogni computer dalla [pagina di download](/download/).
2. Lascia la tastiera e il mouse collegati al computer a cui stai seduto più spesso. Fai clic su **Usa come computer principale** lì.
3. Trascina ciascuno degli altri computer nella disposizione, nel punto in cui si trova sulla tua scrivania.

![La finestra di RoamKey prima che sia connesso qualcosa: il nome e l’indirizzo del computer e il pulsante “Usa come computer principale”](/media/window-home.en.webp)

[Per iniziare](/docs/getting-started/) descrive ogni passo, e [Cambiare il computer principale](/docs/changing-the-host/) mostra come un altro computer subentra nel ruolo. Gli altri programmi sono nella [panoramica](/compare/software-kvm-overview/).

[^flow]: Logitech, pagina del prodotto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, articolo su Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, articolo “Logitech Flow” sul precedente software Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; the date of its last edit is in the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, lo stesso articolo su Logi Options+ tramite l’interfaccia del centro assistenza, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
