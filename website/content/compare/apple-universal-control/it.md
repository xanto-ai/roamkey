---
title: RoamKey e Apple Universal Control a confronto
description: Universal Control collega un Mac ad altri Mac e iPad con lo stesso Apple Account. RoamKey collega i Mac a computer Windows e Linux. Un confronto con le fonti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control è un’impostazione integrata in macOS e iPadOS. Con essa, la tastiera, il mouse o il trackpad di un Mac controlla fino ad altri due Mac o iPad nelle vicinanze che hanno effettuato l’accesso con lo stesso Apple Account[^uc]. RoamKey è un programma a parte che collega i Mac a computer Windows e Linux e non richiede un account. Universal Control è per chi ha solo Mac e iPad. RoamKey è per le scrivanie in cui un Mac sta accanto a un PC Windows o a un computer Linux, o in cui i Mac appartengono ad account diversi.

![RoamKey: Il puntatore passa da un Mac a un computer Windows, lì si digita del testo con la stessa tastiera e il puntatore torna indietro](/media/mac-windows.webp)

## A confronto

| | RoamKey | Universal Control |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. | Parte del sistema: si attiva in Impostazioni di Sistema > Schermi, e i passi di configurazione nella pagina di supporto non contengono nessuna installazione. La pagina di supporto non menziona un prezzo[^uc]. Condizioni di licenza: Non verificato. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente, per i desktop Wayland; sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. Nessuna versione per telefoni o tablet. | macOS Monterey 12.4 o successivo e iPadOS 15.4 o successivo. Mac: iMac e iMac Pro del 2017 o successivi, e l’iMac (Retina 5K, 27 pollici, fine 2015); altri Mac del 2016 o successivi, tranne il MacBook Air (13 pollici, 2017). iPad: ogni iPad Pro, iPad (6ª generazione) o successivo, iPad Air (3ª generazione) o successivo, iPad mini (5ª generazione) o successivo. La pagina elenca solo Mac e iPad, non Windows o Linux[^uc]. |
| Account o hardware speciale | Nessun account. Il computer principale è quello con la tastiera e il mouse collegati. I computer sono sulla stessa rete locale, via cavo o Wi-Fi. Nessun limite al numero di computer. | Ogni dispositivo ha effettuato l’accesso con lo stesso Apple Account, con autenticazione a due fattori. I dispositivi si trovano a meno di 10 metri (30 piedi) l’uno dall’altro, con Bluetooth, Wi-Fi e Handoff attivi. L’iPad non deve condividere la propria connessione cellulare e il Mac non deve condividere la propria connessione a internet. Un Mac e fino ad altri due Mac o iPad, tre dispositivi in tutto[^uc]. |
| Appunti e file | Testo semplice, fino a 4 KiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | I contenuti si possono copiare tra i dispositivi. Il trascinamento tra dispositivi è supportato, per esempio file tra Mac, o un file nell’app File su un iPad; dove il trascinamento non funziona, si possono usare Comando-C e Comando-V[^uc]. Cosa trasportino esattamente gli appunti, come immagini e file: Non verificato. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | Non verificato. La pagina di supporto non menziona la cifratura[^uc]. |
| Configurazione | Installa RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; fai clic su **Consenti** su ciascuno, poi trascina i riquadri in modo che corrispondano alla tua scrivania. | Spingi il puntatore oltre il bordo dello schermo per connetterti a un dispositivo vicino; in seguito può riconnettersi automaticamente. Nelle impostazioni Schermi, trascina le immagini dei dispositivi per disporli; un iPad o un altro Mac può stare a sinistra, a destra o sotto, e lo schermo di un Mac può stare anche sopra[^uc]. |
| Manutenzione | La versione 0.19.0, rilasciata il 22/12/2026, è la prima versione pubblica. RoamKey non si aggiorna da solo. | Una funzione di macOS e iPadOS; la pagina di supporto non le dà un numero di versione proprio e mostra la data di pubblicazione 15/07/2026[^uc]. |

## Quando Universal Control è la scelta migliore

- **Hai solo Mac e iPad.** Universal Control fa parte di macOS e iPadOS e si attiva nelle impostazioni di ogni dispositivo[^uc].
- **Uno dei dispositivi è un iPad.** Universal Control supporta gli iPad[^uc]. RoamKey è software per desktop e non ha una versione per tablet o telefoni.
- **Trascini file e foto tra dispositivi.** Universal Control supporta il trascinamento tra dispositivi con il mouse o il trackpad, per esempio un file nell’app File su un iPad[^uc]. RoamKey trascina i file solo tra computer con macOS o Windows, e non da un computer controllato a un altro.
- **Il tuo Mac è più vecchio.** Universal Control funziona da macOS Monterey 12.4 sui Mac che Apple elenca[^uc]. L’installer di RoamKey richiede Apple silicon e macOS 15 o successivo.
- **Vuoi usare una qualsiasi delle tastiere.** Una volta collegati i dispositivi, la tastiera, il mouse o il trackpad di ciascuno funziona su tutti[^uc]. Con RoamKey solo la tastiera e il mouse del computer principale passano agli altri computer.
- **Hai tre dispositivi o meno.** Universal Control copre un Mac e fino ad altri due dispositivi[^uc].

## Quando RoamKey è la scelta migliore

- **Sulla scrivania c’è un PC Windows o un computer Linux.** RoamKey ha installer per macOS e Windows e si compila dal codice sorgente su Linux, quindi una tastiera e un mouse funzionano su questi sistemi. La guida [Condividere una tastiera e un mouse tra Mac e Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) mostra la configurazione.
- **I tuoi Mac hanno effettuato l’accesso con account diversi.** Per esempio un Mac del lavoro e un Mac tuo. RoamKey non ha un account: i computer devono solo trovarsi sulla stessa rete locale.
- **Hai più di tre computer.** RoamKey non ha un limite al numero di computer. Li disponi su un’area di disposizione, su qualsiasi lato, e il puntatore può attraversarne diversi di seguito.
- **Non vuoi dipendere dal Bluetooth.** Universal Control richiede Bluetooth, Wi-Fi e Handoff attivi, con i dispositivi a meno di 10 metri l’uno dall’altro[^uc]. RoamKey funziona su qualsiasi rete locale, via cavo o Wi-Fi.
- **Usi una tastiera Mac con Windows.** Con **Usa Comando come Control** attivo per un computer Windows o Linux, Comando+C, V, A e Z arrivano lì come Ctrl+C, V, A e Z.

![RoamKey: La finestra del computer principale con un Mac al centro e quattro computer connessi intorno: due con Windows, uno con Linux e un altro Mac](/media/window-cross.en.webp)

RoamKey ha limiti propri: il testo degli appunti si ferma a 4 KiB per copia, le immagini non vengono sincronizzate e l’app va installata su ogni computer.

## Come passare

Universal Control è un’impostazione di sistema, che si trova in Impostazioni di Sistema > Schermi[^uc].

1. Installa RoamKey su ogni computer dalla [pagina di download](/download/). Su ogni Mac, macOS ti chiede di consentire Accessibilità e Monitoraggio input al primo avvio, e una finestra **Configura RoamKey** ti guida.
2. Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse.
3. Fai clic su **Consenti** su ogni computer che riconosci, poi trascina i riquadri in modo che corrispondano alla tua scrivania.

[Per iniziare](/docs/getting-started/) ha i dettagli, e [Supporto dei sistemi operativi](/docs/os-support/) elenca cosa funziona su ogni sistema. Gli altri programmi sono nella [panoramica](/compare/software-kvm-overview/).

[^uc]: Apple Support, articolo 102459 su Universal Control, <https://support.apple.com/en-us/102459>.
