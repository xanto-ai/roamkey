---
title: Come condividere una tastiera e un mouse tra un Mac e un PC Windows
description: Passo dopo passo, dal download al primo passaggio. Installa RoamKey sul Mac e sul PC Windows, scegli il computer principale, trascina l’altro nella disposizione e passa al suo schermo.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t003
product: 0.19.2
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Installa RoamKey su entrambi i computer e aprilo su entrambi. Su quello con la tastiera e il mouse, fai clic su **Usa come computer principale**. Quando compare l’altro computer, trascinalo nella disposizione. Poi spingi il puntatore oltre il bordo dello schermo: continua sull’altro computer, e la tastiera lo segue. RoamKey è gratuito.

![Il puntatore passa da un Mac a un computer Windows, lì si digita del testo con la stessa tastiera e il puntatore torna indietro](/media/mac-windows.webp)

## Cosa serve

- Un Mac con Apple silicon e macOS 15 o successivo. Su un Mac Intel, RoamKey va compilato dal codice sorgente; vedi [Compilare dal codice sorgente](/docs/building-from-source/).
- Un PC con Windows 10 o successivo a 64 bit.
- Entrambi i computer sulla stessa rete locale, via cavo o Wi-Fi. Usa una rete di cui ti fidi.
- Uno schermo per ogni computer. RoamKey condivide la tastiera e il mouse, non l’immagine.
- La stessa versione di RoamKey su entrambi.

## Passo 1: Installa RoamKey sul Mac

1. Scarica il file `.dmg` dalla [pagina di download](/download/).
2. Aprilo e trascina RoamKey in Applicazioni.
3. Avvia RoamKey. L’app è firmata con un Developer ID e notarizzata da Apple.
4. Una finestra **Configura RoamKey** elenca due permessi, Accessibilità e Monitoraggio input, ciascuno con un pulsante **Apri Impostazioni**. Consentili nelle Impostazioni di Sistema. RoamKey si riavvia da solo quando sono consentiti. La sola Accessibilità basta a RoamKey per funzionare.

![La finestra di configurazione su un Mac con i due permessi che RoamKey richiede, “Accessibilità” e “Monitoraggio input”, entrambi ancora non consentiti](/media/window-permissions.en.webp)

RoamKey funziona nella barra dei menu e non ha un’icona nel Dock. Usa la voce nella barra dei menu per aprire la sua finestra.

## Passo 2: Installa RoamKey sul PC Windows

1. Scarica il file `-setup.exe` dalla [pagina di download](/download/) ed eseguilo. Si installa per l’utente attuale e non richiede i diritti di amministratore.
2. Avvia RoamKey dall’ultima pagina dell’installer o dal menu Start.
3. Al primo avvio, RoamKey chiede una sola volta la conferma dell’amministratore per poter aggiungere una regola a Windows Firewall. Confermala. Senza la regola, i due computer potrebbero non raggiungersi.

Chiudere la finestra non chiude RoamKey. Resta nell’area di notifica. Windows 11 mette le nuove icone nell’area nascosta dietro la piccola freccia; puoi trascinare l’icona di RoamKey sulla barra delle applicazioni.

## Passo 3: Scegli il computer principale

Entrambi i computer mostrano ora la stessa piccola finestra: il nome del computer, il suo indirizzo sulla rete locale e un pulsante **Usa come computer principale**.

Il computer principale è quello con la tastiera e il mouse. Può esserlo sia il Mac sia il PC Windows. Fai clic su **Usa come computer principale** su quello. La sua finestra si ingrandisce e inizia a cercare i computer nelle vicinanze.

## Passo 4: Trascina l’altro computer nella disposizione

L’altro computer compare nella finestra del computer principale come scheda sotto **Computer in attesa di essere aggiunti**. Non digiti nessun indirizzo. Trascina la scheda nella disposizione che si trova sopra e rilasciala dal lato del computer principale in cui quel computer si trova sulla tua scrivania. Il computer principale si connette e mette lì il suo riquadro. Da quel momento si connette da solo e non ti viene più chiesto nulla.

![Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

Aggiungi solo i computer che riconosci. Un computer che aggiungi riceve i tuoi input di tastiera e mouse e condivide gli appunti e i file con il computer principale.

## Passo 5: Controlla il lato

Se il riquadro non è dal lato in cui si trova l’altro computer, trascinalo dal lato giusto del riquadro del computer principale e rilascia. Un contorno tratteggiato mostra dove andrà a finire. La modifica ha effetto subito e viene salvata.

![Trascinamento del riquadro di un computer su un altro lato dell’area di disposizione; un contorno tratteggiato mostra dove andrà a finire](/media/arrange.en.webp)

## Passo 6: Passa all’altro computer

Spingi il puntatore oltre il bordo dello schermo in cui i due riquadri si toccano. Continua sull’altro computer, e ciò che digiti ora va lì. Spingi indietro oltre lo stesso bordo per tornare.

Se il puntatore dovesse restare sull’altro computer, premi la scorciatoia di rilascio. Per impostazione predefinita è Ctrl + Maiusc + Alt + Super, e riporta la tastiera e il mouse sul computer principale.

## Mac e Windows: cosa sapere

- **Comando e Control.** Se il Mac è il computer principale, puoi attivare **Usa Comando come Control** per il PC Windows. Comando+C, V, A e Z arrivano allora su Windows come Ctrl+C, V, A e Z. Il tasto Control continua a funzionare come Control. Sul riquadro del PC Windows, apri il menu e scegli **Dettagli…** per trovare l’interruttore. È disattivato per impostazione predefinita.
- **Un puntatore invisibile su Windows.** Se al PC Windows non è collegato un mouse reale, il puntatore è invisibile lì mentre un altro computer lo controlla. È un problema noto.
- **Copia e incolla.** Il testo che copi su un computer si può incollare sull’altro, fino a 100 MiB per copia. La copia di testi lunghi è una novità e non è ancora stata testata su Windows. Vedi [Copiare e incollare tra computer](/guides/copy-and-paste-between-computers/).
- **File.** Copia i file nel Finder e incollali in Esplora file con Ctrl+V, o viceversa con Comando+V. Il Mac li riceve in background, quindi puoi passare ad altro. La copia dei file da e verso Windows è una novità e richiede ulteriori test. Vedi [Copiare i file](/docs/copying-files/).

## Se l’altro computer non compare

Fai clic su **Cerca** sul computer principale. Se non viene trovato nulla, segui [I computer non si trovano o non si connettono](/guides/computers-cannot-connect/).

## Più di due computer

Gli stessi passi valgono per un terzo e un quarto computer. Vedi [Tre o più computer](/guides/three-or-more-computers/).
