---
title: RoamKey e ShareMouse a confronto
description: ShareMouse è un software commerciale per Windows e macOS con un’edizione gratuita per uso personale. Come si confrontano le sue edizioni con RoamKey, con le fonti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse è un software commerciale per Windows e macOS che esiste nelle edizioni Free, Standard e Professional[^shop][^dl]. RoamKey è un software libero e open source per macOS, Windows e Linux con una sola edizione. ShareMouse è per chi usa Windows e macOS e vuole appunti più ricchi, funzioni per i monitor e una configurazione senza computer principale, e accetta per questo un’edizione a pagamento. RoamKey è per chi vuole un solo programma gratuito con cifratura sempre attiva, anche al lavoro e su Linux.

![RoamKey: Tre computer con tre tastiere e tre mouse; due dei set lasciano la scrivania, e uno basta per tutti e tre i computer](/media/one-desk.webp)

## A confronto

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. Nessun livello a pagamento e nessun limite al numero di computer. | Software commerciale in tre edizioni: Free, Standard e Professional. Le edizioni a pagamento sono un pagamento unico per una licenza valida a vita che include 12 mesi di manutenzione; non esiste una politica di rimborso[^shop]. Prezzi di Standard e Professional: Non verificato. L’edizione Free è per uso personale[^home]. Numero di computer: Free 2, Standard 2, Professional fino a 9[^shop]. Il download permette di provare tutte le funzioni per 30 minuti, e per altri 30 dopo un riavvio[^dl]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente, per i desktop Wayland; sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | “ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27”[^dl]. Non compatibile con Linux, senza piani al momento; niente iPhone, iPad o Android[^faq]. |
| Account o hardware speciale | Nessun account e nessuna chiave di licenza. Il computer principale è quello con la tastiera e il mouse collegati. | Se serva un account: Non verificato; le pagine che abbiamo letto non ne menzionano nessuno. Le edizioni a pagamento richiedono una breve connessione a internet quando la licenza viene attivata. ShareMouse è per la rete locale e non si può usare attraverso internet[^faq]. |
| Appunti e file | Testo semplice, fino a 100 MiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | Nelle edizioni a pagamento gli appunti trasportano “formatted text, bitmaps, files and folders containing multiple files”[^features]. File e cartelle si possono trascinare[^drag], anche tra Mac e Windows[^shop]. Gli appunti vengono trasferiti quando premi una scorciatoia di incolla dedicata sul computer di destinazione, non nel momento della copia[^clip]. L’edizione Free non ha condivisione degli appunti né trascinamento di file[^shop]. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | La cifratura viene con la protezione con password facoltativa[^features]. Impostare una password attiva la cifratura AES 128 (modalità CBC) dei dati di rete: input da tastiera, coordinate del mouse, trasferimento degli appunti e trasmissione dei file[^net]. La protezione con password è solo in Standard e Professional[^shop]. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; trascina ciascuno nella disposizione, nel punto in cui si trova sulla tua scrivania. | Per impostazione predefinita ShareMouse aggiunge automaticamente alla configurazione ogni altra installazione di ShareMouse sulla rete locale[^net]. Si descrive come “Zero configuration” e calcola da solo le posizioni dei monitor. Non c’è un computer principale fisso: qualsiasi computer può controllare gli altri[^features]. Disposizione dei monitor a mano: Non verificato. |
| Manutenzione | Versione 0.19.2, rilasciata il 25/12/2026. La prima versione pubblica è stata la 0.19.0, il 22/12/2026. RoamKey non si aggiorna da solo. | La pagina di download mostra la versione 7.0.33 per Windows e per Mac, entrambe rilasciate il 12/15/2026[^dl]. |

## Quando ShareMouse è la scelta migliore

- **Vuoi testo formattato, immagini e cartelle negli appunti.** Le edizioni a pagamento di ShareMouse trasportano testo formattato, bitmap, file e cartelle[^features]. RoamKey sincronizza testo semplice e file, non immagini né testo formattato.
- **Vuoi comandare da qualsiasi tastiera.** ShareMouse non ha un computer principale fisso, quindi qualsiasi computer può controllare gli altri[^features]. In RoamKey solo la tastiera e il mouse del computer principale passano agli altri computer; un altro computer subentra con **Rendi questo il computer principale**.
- **Vuoi che si configuri da solo.** ShareMouse aggiunge da solo le altre installazioni sulla rete locale[^net] e calcola le posizioni dei monitor[^features].
- **Ti servono le sue funzioni per i monitor.** La tabella delle edizioni elenca, nell’edizione Professional, la condivisione di un monitor tra più computer, il blocco dei computer e l’avvio insieme dei loro salvaschermo, e l’invio di CTRL-ALT-DEL a un computer Windows remoto[^shop].
- **Il tuo Mac usa macOS 14.** ShareMouse elenca macOS 14-15 e 26-27[^dl]. L’installer di RoamKey richiede macOS 15 o successivo su Apple silicon.
- **Vuoi un’edizione portatile.** La pagina di download di ShareMouse offre una Portable Edition per Windows e per Mac[^dl].

## Quando RoamKey è la scelta migliore

- **Lo usi al lavoro.** RoamKey ha una sola licenza per tutti. L’edizione Free di ShareMouse è per utenti personali[^home]; serve un’edizione a pagamento con più di due schermi in totale, in un’azienda o organizzazione, quando si usa una funzione a pagamento o quando dal lavoro si ricava un reddito[^freeware].
- **Vuoi la cifratura in ogni caso.** RoamKey cifra sempre gli input di tastiera e mouse con DTLS e i file con TLS. In ShareMouse, la cifratura inizia quando si imposta una password[^net], e la protezione con password appartiene alle edizioni a pagamento[^shop].
- **Sulla scrivania c’è un computer Linux.** RoamKey si compila dal codice sorgente su Linux e supporta i desktop Wayland. ShareMouse non è compatibile con Linux[^faq].
- **Hai molti computer.** RoamKey non ha un limite al numero di computer. ShareMouse Professional ne consente fino a 9, e le altre due edizioni 2[^shop].
- **Vuoi leggere il codice sorgente.** RoamKey è software libero con licenza GPL-3.0-or-later e il suo codice è pubblico.

RoamKey ha limiti propri: immagini e testo formattato non vengono sincronizzati, e la copia dei file da e verso Windows è una novità.

## Come passare

RoamKey ha un computer principale, quindi decidi prima quale computer ha la tastiera e il mouse.

1. Installa RoamKey su ogni computer dalla [pagina di download](/download/).
2. Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse.
3. Trascina la scheda di ogni computer che riconosci nella disposizione. Un nuovo computer non riceve nulla prima di questo.
4. Trascina i riquadri finché non corrispondono alla tua scrivania.

Per lavorare in seguito da un’altra tastiera, fai clic lì su **Rendi questo il computer principale**; la disposizione resta la stessa. Vedi [Cambiare il computer principale](/docs/changing-the-host/) e [Sincronizzazione degli appunti](/docs/clipboard-sync/). Gli altri programmi sono nella [panoramica](/compare/software-kvm-overview/).

![RoamKey: La finestra di un computer controllato: connesso al suo computer principale, con i pulsanti “Disconnetti” e “Rendi questo il computer principale”](/media/window-member.en.webp)

[^home]: Sito web di ShareMouse, home page, <https://www.sharemouse.com/>.
[^shop]: Sito web di ShareMouse, pagina del negozio con la tabella delle edizioni, <https://www.sharemouse.com/shop/>.
[^freeware]: Sito web di ShareMouse, condizioni dell’edizione Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Sito web di ShareMouse, pagina di download, <https://www.sharemouse.com/download/>.
[^faq]: Sito web di ShareMouse, domande frequenti, <https://www.sharemouse.com/faq/>.
[^features]: Sito web di ShareMouse, funzioni, <https://www.sharemouse.com/features/>.
[^clip]: Sito web di ShareMouse, condivisione degli appunti, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Documentazione di ShareMouse, trascinamento, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Documentazione di ShareMouse, impostazioni di rete, <https://www.sharemouse.com/doc/settings/network/>.
