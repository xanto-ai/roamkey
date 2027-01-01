---
title: Come RoamKey cifra la connessione
description: Cosa cifra RoamKey, cosa verifica il computer principale prima di connettersi, perché aggiungi tu stesso ogni nuovo computer e i rischi che restano su una rete non fidata.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla cifratura, accanto al logo di RoamKey su sfondo scuro
product: 0.19.5
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey cifra gli input di tastiera e mouse con DTLS e i file con TLS, e ogni computer ha il proprio certificato. Ogni connessione è cifrata. Un computer appena trovato non riceve nulla finché non lo aggiungi sul computer principale. Gli annunci sulla rete locale non sono autenticati, quindi usa RoamKey solo su una rete di cui ti fidi.

## Cosa viene cifrato

RoamKey usa l’implementazione DTLS di [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Al momento non esistono contromisure contro gli attacchi side-channel basati sui tempi.

Un computer che si è unito automaticamente a un computer principale è protetto esattamente come uno che hai autorizzato a mano: la stessa cifratura DTLS per tastiera, mouse e testi brevi degli appunti, e lo stesso TLS per i file e i testi più lunghi. L’unione decide solo quale impronta digitale viene scritta nell’elenco degli autorizzati. Le impostazioni di cifratura sono le stesse.

![Le sequenze di tasti e il contenuto degli appunti viaggiano tra il computer principale e gli altri computer su connessioni cifrate all’interno della rete locale; nessuna linea porta al cloud all’esterno](/media/local-only.webp)

Quando il computer principale si connette a un computer che si è unito a lui, verifica che l’impronta del certificato del computer sia quella annunciata da quel computer. Se non corrisponde, la connessione viene chiusa, il riquadro mostra Offline e viene registrato un avviso. Le connessioni senza un’impronta registrata, cioè quelle aggiunte tramite indirizzo IP, non vengono controllate.

## Perché aggiungi tu stesso ogni nuovo computer

Il computer principale non si connette da solo a un nuovo computer. Un computer che annuncia “Appartengo a te” viene solo mostrato come scheda sotto **Computer in attesa di essere aggiunti** finché non lo trascini nella disposizione o non scegli **Aggiungi** nel suo menu. Prima di allora il computer principale non si connette a lui, non gli dà un lato, non gli invia input di tastiera o mouse, testo degli appunti né notifiche di file, e non gli lascia modificare gli appunti del computer principale. È la protezione principale contro un dispositivo che si limita a dichiarare di appartenere al computer principale.

Aggiungere un computer significa consenso alla condivisione. Un computer che aggiungi viene connesso subito e condivide testo degli appunti e file secondo i consueti interruttori fin dal primo momento; il computer principale non aspetta che il puntatore vi entri. Questo viene ricordato nella configurazione del computer principale (`entered = true`). L’inoltro di tastiera e mouse e il trascinamento dei file tra Mac non ne sono toccati.

**Non aggiungere**, come **Rimuovi**, viene salvato nella configurazione, quindi la scheda resta assente anche dopo un riavvio. **Cerca** o il diventare di nuovo il computer principale la riporta. La finestra del computer principale non dà nessuna notifica quando non è visibile, quindi una scheda in attesa può passare inosservata. I passi sono in [Aggiungere un computer](/docs/adding-a-computer/).

![La finestra del computer principale con un computer connesso nell’area di disposizione e, sotto, le schede di due nuovi computer in attesa di essere aggiunti](/media/window-allow.en.webp)

## Come un computer decide di unirsi

- Un computer che appartiene già a un computer principale non lascia mai che un altro computer principale lo controlli senza la tua risposta su quel computer.
- Un computer che non appartiene a nessun computer principale si unisce da solo solo quando ha visto esattamente un computer principale dall’avvio di RoamKey. Ricorda ogni computer principale che vede durante un’esecuzione (fino a 32; oltre, conta come se ne avesse visti più di uno). Una volta che ne ha visti due o più, chiede invece, anche se ne è rimasto uno solo: una domanda con **Unisciti** e **Non unirti** quando c’è un solo computer principale sulla rete, un elenco da cui scegliere quando ce ne sono diversi.
- Questa memoria viene cancellata quando RoamKey si riavvia. Premere tu stesso **Unisciti** o **Riconnettiti** non viene mai bloccato da essa.

Tutte le situazioni sono elencate in [Chi può controllare un computer](/docs/who-may-control/).

## Gli annunci non sono autenticati

Gli annunci sulla rete locale non sono autenticati, quindi RoamKey non si fida ciecamente di essi. Se più annunci rivendicano la stessa impronta del certificato e non concordano tra loro, il computer principale considera quel computer contestato. Finché non tornano a concordare, non crea una connessione per esso, non lo disattiva, non cambia il suo indirizzo e non rileva una connessione più vecchia sulla base di quegli annunci. Un computer viene mostrato come offline solo dopo che ogni annuncio che ne rivendica l’impronta è sparito.

Questo protegge solo da interferenze maldestre. Un dispositivo che copia esattamente l’annuncio di un altro computer, o lo ritira a nome di quel computer, può comunque farlo risultare offline, disattivato o non raggiungibile sul computer principale. Non può prendere il controllo di nulla in questo modo, perché il computer principale controlla comunque l’impronta del certificato quando si connette.

## Connessioni di versioni precedenti

Le connessioni che il computer principale ha creato automaticamente in una versione che non chiedeva ancora dei nuovi computer vengono trattate come già consentite e non chiedono nulla. Mantengono la regola più vecchia: un computer del genere non riceve testo degli appunti né file finché non hai spostato il puntatore su di esso almeno una volta, con la connessione attiva e lo scambio delle versioni completato. Il primo spostamento su di esso apre entrambe le direzioni, e il computer principale gli invia una volta il testo degli appunti che aveva registrato per ultimo.

I computer che hai aggiunto tramite indirizzo IP, e le connessioni manuali precedenti che il computer principale ha rilevato quando il computer si è annunciato, non vengono trattenuti. La regola è applicata dal computer principale; il computer controllato non la verifica.

## Cambiare il computer principale

Il passaggio del ruolo di computer principale viene annunciato dal vecchio computer principale sulla sua connessione cifrata, e solo ai computer che gli appartengono. Un computer controllato segue solo un nuovo computer principale che è nella disposizione che ha salvato, e non dopo che hai premuto **Disconnetti**. I computer che erano nella disposizione ceduta contano come consentiti sul nuovo computer principale. I computer che compaiono dopo devono comunque essere aggiunti, e lo stesso vale per ogni computer dopo un **Disconnetti** seguito da **Usa come computer principale**. Vedi [Rendere un altro computer il computer principale](/docs/changing-the-host/).

## Lo sfondo e l’elenco degli autorizzati

Lo sfondo di un computer lo lascia in due forme. I 40 colori medi nel suo annuncio di rete possono essere letti da qualsiasi dispositivo sulla rete locale. La versione ridotta nitida (lato più lungo di 640 pixel) viaggia solo sulla connessione cifrata verso il computer principale a cui questo computer è connesso, e resta in memoria. I dettagli sono in [Disporre i computer](/docs/arranging-computers/#wallpaper-on-the-tiles).

Rimuovere un computer dall’elenco degli autorizzati, nelle **Impostazioni** (Connessioni in entrata) o modificando il file di configurazione, chiude subito la connessione aperta di quel computer con questo e interrompe i suoi trasferimenti di file in corso.

## Rischi noti

L’unione è automatica sul lato controllato, e il rilevamento si basa su annunci che qualsiasi dispositivo della rete locale può inviare. RoamKey limita ciò che un dispositivo del genere può fare, ma non elimina il rischio.

- **Su un computer principale.** Un computer principale crede ancora a un annuncio che dice “Appartengo a te”, quindi un dispositivo non fidato può comparire nella sezione **Computer in attesa di essere aggiunti**. Finché non lo aggiungi non riceve nulla. Il rischio che resta è aggiungere un impostore. Il nome e l’indirizzo sulla scheda possono essere falsificati: un impostore può usare lo stesso nome di uno dei tuoi computer. L’impronta del certificato non si può falsificare, ma la scheda non la mostra. Una volta aggiunto, il dispositivo viene trattato come qualsiasi computer controllato: riceve subito i tuoi input di tastiera e mouse e condivide appunti e file, e può lasciare il tuo puntatore bloccato su di sé finché non premi la combinazione di tasti di rilascio o non spingi indietro. Aggiungi solo i computer che riconosci.
- **Connessioni che saltano questo passo.** Le connessioni aggiunte tramite indirizzo IP in una versione precedente non aspettano di essere aggiunte. Non lo fanno nemmeno una connessione manuale precedente che il rilevamento prende in carico la prima volta che il computer si annuncia, né una connessione che il computer principale ha creato in una versione che non chiedeva ancora dei nuovi computer. Un computer a cui questo si è unito in precedenza come al suo computer principale è un caso a parte; vedi [Computer su cui non viene chiesto nulla](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Su un computer che non appartiene a nessun computer principale.** Un computer che non si è mai unito a un computer principale si unisce all’unico computer principale che vede dopo l’avvio. Se compare per primo il computer principale di un attaccante, o se si impedisce al vero computer principale di comparire, quel computer si unisce a quello dell’attaccante. Vedere due o più computer principali lo porta a chiedere invece, ma questo protegge solo se noti la domanda. Attiva **Chiedi prima di unirti a un computer principale** (**Impostazioni**, Connessioni in entrata) su quel computer per chiudere questa falla.
- **Su una rete non fidata**, come un Wi-Fi per ospiti o una rete pubblica. I controlli descritti sopra riducono i danni; non rendono sicure queste reti. Un dispositivo può comunque interferire con il rilevamento, per esempio facendo apparire offline un computer o inondando la sezione **Computer in attesa di essere aggiunti** di schede. È un attacco di negazione del servizio, non di controllo. Usa RoamKey solo su una rete di cui ti fidi. Dove non puoi, attiva **Chiedi prima di unirti a un computer principale**, chiudi le schede dei computer che non riconosci (**Non aggiungere**) ed elimina un computer nelle **Impostazioni** (Connessioni in uscita) se è stato aggiunto per errore.

L’eliminazione non è permanente. Significa che il computer non è più aggiunto. Il computer principale dimentica che hai eliminato un computer quando premi **Cerca** o rendi di nuovo questo computer il computer principale; un riavvio non lo riporta. Se a quel punto quel dispositivo continua ad annunciare di appartenerti, compare di nuovo sotto **Computer in attesa di essere aggiunti** e va aggiunto di nuovo.
