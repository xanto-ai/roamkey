---
title: Aggiungere un computer con Consenti, Cerca o il suo indirizzo IP
description: Come un nuovo computer entra nel computer principale. Cosa fanno Consenti e Ignora, quando premere Cerca e come aggiungere un computer tramite indirizzo IP se non viene trovato.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sull’aggiunta di un computer, accanto al logo di RoamKey su sfondo scuro
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un nuovo computer compare sul computer principale sotto **Nuovi computer trovati**. Fai clic su **Consenti** per connetterlo, oppure su **Ignora** per lasciarlo fuori. Se manca un computer, premi **Cerca** per cercare di nuovo. Se il rilevamento non lo trova, aggiungilo tramite il suo indirizzo IP nelle **Impostazioni**.

![Clic su “Usa come computer principale”, poi su “Consenti” per due computer trovati, che compaiono quindi come riquadri connessi](/media/setup.en.webp)

## Consentire o ignorare un nuovo computer

Un computer che non è mai stato consentito su questo computer principale e che annuncia “Appartengo a te” non viene connesso. Compare nella sezione **Nuovi computer trovati** della finestra del computer principale. La sezione spiega: “Una volta consentito, il nuovo computer riceve ciò che fai con la tua tastiera e il tuo mouse e condivide gli appunti e i file con questo computer. Consenti solo i computer che riconosci.” Ogni riga mostra il nome e l’indirizzo del computer, e due pulsanti.

- **Consenti** si connette subito al computer, lo mette sull’area di disposizione e lo ricorda. La registrazione è la connessione stessa nella configurazione del computer principale. Quando quel computer si riavvia o cambia indirizzo, o quando smetti di essere il computer principale e lo diventi di nuovo, si riconnette senza chiedere. Appunti e file vengono condivisi secondo i consueti interruttori fin dal momento in cui si connette (vedi [Impostazioni di condivisione predefinite](/docs/configuration/#sharing-defaults)); non devi prima spostare il puntatore su di esso. Ciò che hai copiato prima di premere **Consenti** non viene inviato dopo; copialo di nuovo. Dove finisce il riquadro è descritto in [Disporre i computer](/docs/arranging-computers/).
- **Ignora** non si connette e toglie la richiesta. Un computer che hai ignorato resta in silenzio, anche se va offline e torna o cambia indirizzo, finché non premi **Cerca** o non rendi di nuovo questo computer il computer principale. La scelta viene salvata nella configurazione, quindi vale anche dopo il riavvio di RoamKey.

Più computer possono aspettare nello stesso momento, e ognuno viene consentito o ignorato per conto suo. Non esiste un equivalente da riga di comando di **Consenti** e **Ignora**.

![La finestra del computer principale con un computer connesso e due nuovi nell’elenco sotto, ciascuno con un pulsante “Ignora” e un pulsante “Consenti”](/media/window-allow.en.webp)

## Prima di fare clic su Consenti

Finché non premi **Consenti**, il computer principale non si connette a quel computer e non gli dà un posto sull’area di disposizione. Non gli invia input di tastiera o mouse, testo degli appunti né notifiche di file, e ignora qualsiasi modifica agli appunti che quel computer tenti di fare.

La richiesta resta finché non agisci; non scade. Scompare quando il computer lascia la rete (circa dieci secondi dopo che i suoi annunci si interrompono) e ricompare se il computer sta ancora aspettando. Una finestra del computer principale non visibile non si apre da sola e non invia nessuna notifica; la richiesta c’è quando apri la finestra. Smettere di essere il computer principale cancella tutte le richieste. I computer che hai ignorato restano ignorati fino al prossimo **Cerca**.

Sul computer che viene consentito, che si è già unito a questo computer principale, la finestra dice “In attesa che il computer principale si connetta”. Sotto c’è una riga con il nome del computer principale tra virgolette: “Se “…” mostra una richiesta, fai clic su “Consenti” lì”. Lo stesso testo compare anche quando il computer principale non ha ancora avviato la connessione, quindi non significa sempre che una richiesta sia in attesa.

![La finestra di un computer che si è unito a un computer principale e attende che lì si faccia clic su “Consenti”](/media/window-member-waiting.en.webp)

## Computer su cui non viene chiesto nulla

Non viene chiesto nulla per i computer a cui questo computer principale si è connesso in una versione precedente all’esistenza di **Consenti**, e per i computer che hai aggiunto tramite indirizzo IP. Vedi [Come RoamKey cifra la connessione](/docs/encryption/#known-risks).

**Consenti** protegge dai computer di cui il computer principale non si è mai fidato. Non ritira la fiducia che questo computer ha dato in precedenza. Un computer a cui questo si è unito una volta, come al suo computer principale, resta nell’elenco dei computer autorizzati di questo computer (**Impostazioni**, Connessioni in entrata) finché non ti disconnetti da esso o non ti unisci a un altro computer principale. Rendere questo computer il computer principale non lo rimuove, quindi quel vecchio computer principale può ancora connettersi senza un **Consenti**. Rimuovilo da quell’elenco se non deve più poterlo fare.

## Revocare un Consenti

Scegli **Rimuovi** sul riquadro del computer, oppure elimina il computer nelle **Impostazioni** sotto Connessioni in uscita. Verrà chiesto di nuovo dopo il prossimo **Cerca**, o la prossima volta che questo computer diventa il computer principale.

## Cercare di nuovo con Cerca

**Cerca** esegue di nuovo la ricerca e mostra “Ricerca di computer nelle vicinanze…”. La ricerca termina dopo 15 secondi, oppure prima se sono stati trovati nuovi computer e per 4 secondi non è comparso nulla di nuovo. Poi mostra uno di questi risultati:

- “Trovati N computer”, oppure “Nessun nuovo computer nelle vicinanze”. Il secondo non viene mostrato finché dei computer aspettano il tuo **Consenti**, così non compare mai accanto alle loro richieste.
- “Trovati N nuovi computer in attesa del tuo consenso” quando i nuovi computer aspettano il tuo **Consenti**, oppure “Trovati N nuovi computer, M in attesa del tuo consenso” quando solo alcuni di loro aspettano. Quando li hai consentiti o ignorati tutti, la riga cambia in “Trovati N computer”.

I computer già presenti nella finestra mantengono posizione e connessione. Un computer che hai tolto dall’area di disposizione o eliminato nelle **Impostazioni** non viene ricreato da solo. Torna la prossima volta che premi **Cerca** o rendi il computer un computer principale, e va consentito di nuovo. Premere **Cerca** riporta anche le richieste dei computer che avevi ignorato.

Se premi un pulsante e per cinque secondi non succede nulla, i pulsanti tornano a essere cliccabili così puoi ripetere la scelta.

## Se non viene trovato nessun computer

RoamKey mostra “Nessun altro computer trovato” con tre cose da controllare:

- Assicurati che siano sulla stessa rete di questo computer.
- Assicurati che RoamKey sia aperto su di essi.
- Puoi anche aggiungerne uno tramite indirizzo IP.

![La finestra del computer principale quando la ricerca non ha trovato altri computer, con le cose da controllare e un link per aggiungerne uno tramite indirizzo IP](/media/window-not-found.en.webp)

Controlla anche che **Rilevamento mDNS** sia attivo nelle **Impostazioni** (Rilevamento di rete) su ogni computer, e che nulla blocchi il multicast sulla rete locale. Anche il firewall di ogni computer deve lasciar passare RoamKey; vedi [Firewall e porte](/docs/command-line/#firewall-and-ports).

## Aggiungere un computer tramite indirizzo IP

È la soluzione di riserva quando il rilevamento non trova un computer. È la procedura manuale delle versioni precedenti.

1. Sul computer principale, apri le **Impostazioni** e, sotto Connessioni in uscita, premi **Aggiungi**. Inserisci il nome host o l’indirizzo IP dell’altro computer (e la porta e il lato, se richiesti).
2. Sull’altro computer, apri le **Impostazioni** e, sotto Connessioni in entrata, premi **Autorizza**. Inserisci l’impronta digitale del certificato del computer principale, che il computer principale mostra sotto Generali.

Una connessione aggiunta in questo modo non ha un’impronta digitale registrata, quindi il computer principale non verifica quale computer risponde; si comporta come nelle versioni precedenti. Il computer compare nella finestra del computer principale come qualsiasi altro computer.
