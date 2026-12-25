---
title: "Cifratura per impostazione predefinita: cosa protegge RoamKey e cosa no"
description: RoamKey cifra ogni connessione tra i tuoi computer. Cosa copre, cosa consente e cosa non consente l’unione automatica e quali rischi restano.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo articolo accanto al logo di RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Un programma che condivide una tastiera porta da un computer all’altro tutto ciò che digiti, comprese le password. RoamKey cifra tutto questo traffico. La cifratura fa parte dell’unica edizione gratuita; non è un extra e non costa nulla. Questo articolo descrive cosa è protetto, come i computer si uniscono tra loro e quali rischi restano.

## Cosa viene cifrato

- **Gli input di tastiera e mouse** viaggiano su DTLS. RoamKey usa l’implementazione DTLS di [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **I file** viaggiano su TLS. Il testo degli appunti usa la stessa connessione di tastiera e mouse oppure, quando è lungo, la stessa dei file.
- **Lo sfondo su un riquadro.** Il computer principale ottiene una copia ridotta dello sfondo di ogni computer tramite la connessione cifrata, e solo da un computer a cui è connesso.

Ogni computer ha il proprio certificato, e l’impronta del certificato è il modo in cui i computer si riconoscono.

Un computer che si è unito automaticamente a un computer principale è protetto esattamente come uno che hai configurato a mano. L’unione decide solo quale impronta viene scritta nell’elenco dei computer autorizzati. La cifratura è la stessa.

![Le sequenze di tasti e il contenuto degli appunti viaggiano tra il computer principale e gli altri computer su connessioni cifrate all’interno della rete locale; nessuna linea porta al cloud all’esterno](/media/local-only.webp)

## Cosa è pubblico sulla tua rete

Prima che due computer si connettano, devono trovarsi. Ogni computer si annuncia sulla rete locale, e questi annunci sono pubblici e non autenticati. Qualsiasi dispositivo sulla stessa rete può vederli, e qualsiasi dispositivo può inviarne uno.

Un annuncio contiene il nome e gli indirizzi del computer, il suo sistema e il suo ruolo, l’impronta del suo certificato e 40 colori medi del suo sfondo, che il computer principale usa per un riquadro sfocato. Nulla in 40 blocchi di colore può essere letto come testo o come un volto, ma gli altri dispositivi sulla rete possono vederli.

## Cosa consente l’unione automatica

RoamKey si configura da solo senza indirizzi digitati. Due regole limitano ciò che questo consente.

**Il computer principale non si connette da solo a un nuovo computer.** Un computer che annuncia di appartenere al tuo computer principale viene solo mostrato come scheda sotto **Computer in attesa di essere aggiunti**. Finché non lo trascini nella disposizione, il computer principale non si connette a lui, non gli invia input di tastiera o mouse, testo degli appunti né notifiche di file, e non gli lascia modificare gli appunti del computer principale.

![La finestra del computer principale con un computer connesso nell’area di disposizione e, sotto, le schede di due nuovi computer in attesa di essere aggiunti](/media/window-allow.en.webp)

**Un computer controllato si unisce da solo in un solo caso.** Non si è mai unito a un computer principale e ha visto esattamente un computer principale dall’avvio di RoamKey. In ogni altro caso ti chiede, oppure non fa nulla. Un computer che appartiene già a un computer principale non lascia mai che un altro computer principale lo controlli senza la tua risposta su quel computer. Un cambio di computer principale è gestito a parte: il vecchio computer principale lo annuncia sulla sua connessione cifrata, solo ai computer che gli appartengono, e un computer controllato segue solo un nuovo computer principale che è nella disposizione che ha salvato.

Quando il computer principale si connette a un computer che si è unito a lui, verifica che l’impronta del certificato sia quella annunciata da quel computer. Se non lo è, il computer principale chiude la connessione, il riquadro mostra Offline e un avviso viene scritto nel registro.

## Da cosa non protegge

- **Aggiungere il computer sbagliato.** Il nome e l’indirizzo sulla scheda possono essere falsificati. L’impronta non si può falsificare, ma la scheda non la mostra. Una volta aggiunto, quel computer riceve subito i tuoi input di tastiera e mouse e condivide appunti e file, e può lasciare il tuo puntatore bloccato su di sé finché non premi la scorciatoia di rilascio o non spingi indietro.
- **Un falso computer principale che compare per primo.** Un computer che non si è mai unito a un computer principale si unisce all’unico computer principale che vede. Se il computer principale di un attaccante compare prima del tuo, o se si impedisce al tuo di comparire, il computer si unisce a quello dell’attaccante. Vedere due o più computer principali lo porta a chiedere invece, ma questo protegge solo se noti la domanda.
- **Interferenze su una rete non fidata.** Un dispositivo può far apparire offline un computer, o riempire la sezione **Computer in attesa di essere aggiunti** di schede. È un attacco di negazione del servizio, non di controllo. I controlli in RoamKey riducono i danni; non rendono sicura una rete del genere.
- **Computer aggiunti tramite indirizzo IP.** Una connessione del genere non ha un’impronta registrata, quindi il computer principale non verifica quale computer risponde, e si stabilisce senza aspettare che tu lo aggiunga.
- **Attacchi basati sui tempi.** Al momento non esistono contromisure contro gli attacchi side-channel basati sui tempi.

## Cosa puoi fare

- Usa RoamKey solo su una rete di cui ti fidi.
- Aggiungi solo i computer che riconosci. Se non sei sicuro, chiudi la scheda (**Non aggiungere**).
- Su un computer che non deve mai unirsi da solo a un computer principale, attiva **Chiedi prima di unirti a un computer principale** nelle Impostazioni, sotto Connessioni in entrata. Per ogni nuovo computer principale si chiede allora prima.
- Se hai aggiunto un computer per errore, eliminalo nelle Impostazioni, sotto Connessioni in uscita. L’eliminazione non è permanente: se quel dispositivo continua ad annunciare di appartenerti, compare di nuovo sotto **Computer in attesa di essere aggiunti** quando premi **Cerca** o rendi di nuovo questo computer il computer principale, e va aggiunto di nuovo. Un riavvio non lo riporta. Su un computer controllato, rimuovere un computer principale dall’elenco dei computer autorizzati ne chiude subito la connessione.

Le regole complete sono nella documentazione: [Cifratura](/docs/encryption/) e [Chi può controllare un computer](/docs/who-may-control/). Risposte brevi alle domande più comuni sono nelle [FAQ](/faq/).
