---
title: Come configurare RoamKey su due o più computer
description: Apri RoamKey su ogni computer, scegli il computer principale, trascina gli altri nella disposizione e supera il bordo dello schermo. Con i tre ruoli possibili.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla prima configurazione, accanto al logo di RoamKey su sfondo scuro
product: 0.19.5
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Apri RoamKey su ogni computer. Sul computer con la tastiera e il mouse, fai clic su **Usa come computer principale**. Gli altri computer compaiono da soli e tu trascini nella disposizione ognuno che riconosci. Poi spingi il puntatore oltre il bordo dello schermo per controllare il computer successivo. Non devi digitare nessun indirizzo.

## Prima di iniziare

Installa RoamKey su ogni computer; vedi [Installare RoamKey](/docs/installation/). I computer devono trovarsi nella stessa rete locale. Usa RoamKey solo su una rete di cui ti fidi; i motivi sono in [Come RoamKey cifra la connessione](/docs/encryption/).

![La finestra di RoamKey prima che sia connesso qualcosa: il nome e l’indirizzo del computer e il pulsante “Usa come computer principale”](/media/window-home.en.webp)

## Configurare il computer principale e connettere gli altri computer

1. Apri RoamKey su ogni computer. Ognuno mostra la stessa piccola finestra: il nome del computer, il suo indirizzo sulla rete locale, un pulsante **Usa come computer principale** e il suggerimento “Il computer principale è quello con la tastiera e il mouse”. La riga di stato dice “In attesa di un computer principale…”.
2. Sul computer a cui sono collegati la tastiera e il mouse, fai clic su **Usa come computer principale**. La finestra si ingrandisce e inizia con “Ricerca di computer nelle vicinanze…”.
3. Gli altri computer compaiono uno per uno in quella finestra, come schede in una sezione **Computer in attesa di essere aggiunti** sotto l’area di disposizione. Lo stato su ogni scheda dice “In attesa di aggiunta”. Un computer che non si è mai unito a un computer principale non ha nulla da confermare dal proprio lato, ma il computer principale non si connette ancora a lui.
4. Trascina la scheda di ogni computer che riconosci nella disposizione sopra, e rilascia dove vuoi che stia quel computer. Il computer principale si connette, mette lì il suo riquadro e lo ricorda. Da quel momento si connette da solo e non ti viene più chiesto nulla. Il pulsante di chiusura su una scheda (**Non aggiungere**) lascia il computer non connesso e toglie la scheda.
5. Trascina i riquadri finché non corrispondono a come i computer sono disposti sulla tua scrivania.
6. Sposta il puntatore oltre il bordo dello schermo in cui il riquadro di un computer tocca il riquadro di questo computer. Ora la tastiera e il mouse controllano quel computer. Puoi continuare: un riquadro oltre quello si raggiunge superando a sua volta il bordo di quel computer.

![Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

I passi 3 e 4 sono descritti nel dettaglio in [Aggiungere un computer](/docs/adding-a-computer/), il passo 5 in [Disporre i computer](/docs/arranging-computers/). Un computer che appartiene già a un altro computer principale, o che chiede prima, si comporta in modo diverso; vedi [Chi può controllare un computer](/docs/who-may-control/).

## Dopo la prima configurazione

Chiudere la finestra non disconnette nulla: RoamKey continua a funzionare nella barra dei menu o nell’area di notifica.

Un computer che apre RoamKey più tardi, mentre la finestra del computer principale è visibile, compare da solo come scheda in attesa di essere aggiunta. Premi **Cerca** se ne è sfuggito uno.

Se il rilevamento automatico non trova un computer, per esempio su un Wi-Fi per ospiti che impedisce ai dispositivi di vedersi, aggiungilo a mano. Vedi [Aggiungere un computer tramite indirizzo IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## I tre ruoli

Ogni computer si trova in uno solo di tre stati.

| Ruolo | Cosa vedi | Cosa significa |
| --- | --- | --- |
| In attesa | La schermata iniziale con **Usa come computer principale** | Non viene condiviso nulla. Il computer può essere trovato da un computer principale. |
| Computer principale | Una finestra più grande con l’area di disposizione (un riquadro per computer), sotto una sezione **Computer in attesa di essere aggiunti** con una scheda per ogni nuovo computer, **Cerca** e **Lascia il ruolo di computer principale** | La tastiera e il mouse sono collegati qui. Solo la tastiera e il mouse del computer principale possono passare agli altri computer. Il computer principale tiene aperta una connessione con ogni computer abilitato, quindi ogni riquadro mostra se è connesso. Un computer che non è ancora stato aggiunto non è connesso. |
| Controllato | “Connesso al computer principale”, il nome del computer principale, **Rendi questo il computer principale** e **Disconnetti** | Un computer principale controlla questo computer; tastiera, mouse, appunti e file sono condivisi. La tastiera e il mouse di questo computer comandano solo questo computer. |

![La finestra di un computer controllato: connesso al suo computer principale, con i pulsanti “Disconnetti” e “Rendi questo il computer principale”](/media/window-member.en.webp)

Per passare il ruolo di computer principale a un computer controllato, vedi [Rendere un altro computer il computer principale](/docs/changing-the-host/).

## Lasciare il ruolo di computer principale

**Lascia il ruolo di computer principale** riporta il computer principale alla schermata iniziale, e i computer che controllava tornano in attesa. Le connessioni create dal computer principale restano nelle sue impostazioni, disattivate, e lo stesso vale per la disposizione. Le posizioni ci sono ancora la prossima volta che questo computer diventa il computer principale.

Le connessioni che avevi configurato a mano in una versione precedente continuano a funzionare in entrambe le direzioni come prima; vedi [Aggiornare](/docs/installation/#upgrade-to-a-new-version).
