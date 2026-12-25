---
title: RoamKey 0.19.0
description: La prima versione pubblica di RoamKey. I riquadri mostrano lo sfondo reale di ogni computer, c’è una nuova icona e gli installer contengono le licenze. Con limiti noti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le parole RoamKey 0.19.0 accanto al logo di RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 è stato rilasciato il 22/12/2026. È la prima versione pubblica di RoamKey: una tastiera e un mouse per ogni computer sulla tua scrivania. L’elenco qui sotto dice cosa è cambiato rispetto alla 0.18.1.

![La finestra del computer principale con un Mac al centro e quattro computer connessi intorno: due con Windows, uno con Linux e un altro Mac](/media/window-cross.en.webp)

## Novità

- **Sfondi reali sui riquadri.** Un riquadro ora mostra lo sfondo reale del suo computer, nitido per impostazione predefinita. Mentre il puntatore è su un riquadro, lo sfondo diventa un vetro smerigliato. La prima schermata e la finestra di un computer controllato fanno lo stesso. Finché lo sfondo non è arrivato, o quando non è possibile ottenerlo, il riquadro mantiene i blocchi di colore o il gradiente.
- **Come viaggia lo sfondo.** Il computer principale ottiene una copia ridotta dello sfondo, di al massimo 640 pixel sul lato più lungo, da ogni computer connesso tramite la connessione cifrata. La copia resta in memoria e non fa parte dell’annuncio sulla rete locale. Servono questa versione su entrambi i computer.
- **Chiaro e scuro.** Uno sfondo che ha una versione chiara e una scura viene mostrato in quella usata dal desktop, e segue il passaggio tra modalità chiara e scura.
- **Una nuova icona** per l’app, l’area di notifica e la barra dei menu: un tasto diviso tra due computer, con il puntatore che attraversa la giunzione.
- **Licenze negli installer.** Gli installer contengono la licenza di RoamKey e quelle delle librerie che includono.

## Correzioni

- Un evento inviato alla finestra che è più grande del buffer del socket non viene più troncato.
- Una finestra che smette di leggere viene disconnessa invece di bloccare le altre.

## Limiti noti

- Il testo di oltre circa 4 KB non viene copiato sull’altro computer.
- La copia dei file da e verso Windows è una novità e richiede ulteriori test.
- Su Windows, un comando inviato con `roamkey cli` può andare perso.

## Aggiornamento

RoamKey non si aggiorna ancora da solo. Esci da RoamKey, installa questa versione sopra la vecchia e fai lo stesso sugli altri computer. Impostazioni e connessioni vengono conservate.

## Download

Gli installer sono nella [pagina di download](/download/).

| Sistema | Requisiti |
| --- | --- |
| macOS | Apple silicon, macOS 15 o successivo |
| Windows | Windows 10 o successivo a 64 bit, nessun diritto di amministratore |
| Linux e Mac Intel | Compilazione dal codice sorgente; vedi [Compilare dal codice sorgente](/docs/building-from-source/) |

Entrambi gli installer sono firmati e quello per macOS è notarizzato da Apple. I loro checksum SHA-256 sono nel file `SHA256SUMS.txt` del rilascio. Sono compilati dal codice sorgente di questa versione, che è sotto GPL-3.0-or-later. RoamKey è una versione modificata di [Mousehop](https://github.com/jondkinney/mousehop).
