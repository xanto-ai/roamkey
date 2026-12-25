---
title: "Aggiungere un computer: trascinarlo, Cerca o il suo indirizzo IP"
description: Come trascinare un nuovo computer nella disposizione del computer principale o lasciarlo fuori, quando premere Cerca e come aggiungerlo tramite indirizzo IP se non viene trovato.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sull’aggiunta di un computer, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un nuovo computer compare sul computer principale come scheda sotto **Computer in attesa di essere aggiunti**. Trascina la scheda nella disposizione per connetterlo, oppure chiudila (**Non aggiungere**) per lasciarlo fuori. Se manca un computer, premi **Cerca** per cercare di nuovo. Se il rilevamento non lo trova, aggiungilo tramite il suo indirizzo IP nelle **Impostazioni**.

![Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

## Trascinare un nuovo computer nella disposizione

Un computer che non è mai stato aggiunto su questo computer principale e che annuncia “Appartengo a te” non viene connesso. Viene mostrato come scheda nella sezione **Computer in attesa di essere aggiunti** della finestra del computer principale, sotto l’area di disposizione. Una scheda somiglia a un riquadro: ha lo sfondo del computer, sfocato finché il computer non viene aggiunto, il suo nome, il sistema e l’indirizzo, e lo stato “In attesa di aggiunta”. Finché non hai trascinato un primo computer, una breve animazione mostra come si fa.

![La finestra del computer principale con un computer connesso nell’area di disposizione e, sotto, le schede di due nuovi computer in attesa di essere aggiunti](/media/window-allow.en.webp)

Trascina la scheda nella disposizione e rilascia. Un contorno tratteggiato mostra dove andrà a finire il computer; può essere anche tra due computer. Se la rilasci su un computer già presente, il nuovo computer va nel posto libero più vicino e non sposta nient’altro. Se rilasci fuori dalla disposizione o premi Esc, non viene aggiunto nulla e la scheda resta.

![Una scheda viene trascinata in un posto libero dell’area di disposizione; un contorno tratteggiato mostra dove andrà a finire il computer](/media/window-drag-card.en.webp)

Il computer principale si connette subito al computer, lo mette dove hai rilasciato e lo ricorda. La registrazione è la connessione stessa nella configurazione del computer principale. Quando quel computer si riavvia o cambia indirizzo, o quando smetti di essere il computer principale e lo diventi di nuovo, si riconnette senza chiedere. Appunti e file vengono condivisi secondo i consueti interruttori fin dal momento in cui si connette (vedi [Impostazioni di condivisione predefinite](/docs/configuration/#sharing-defaults)); non devi prima spostare il puntatore su di esso. Ciò che hai copiato prima di aggiungerlo non viene inviato dopo; copialo di nuovo.

Aggiungere un computer significa che riceve i tuoi input di tastiera e mouse e condivide gli appunti e i file con questo computer. Aggiungi solo i computer che riconosci.

## Aggiungerlo dal menu o lasciarlo fuori

Il menu di una scheda si apre con un clic destro, oppure con Invio quando la scheda è selezionata con la tastiera.

- **Aggiungi** fa la stessa cosa senza trascinare. Il computer va nel posto automatico descritto in [Disporre i computer](/docs/arranging-computers/#where-a-new-computer-lands).
- **Non aggiungere** non si connette e toglie la scheda. Il pulsante di chiusura che compare nell’angolo della scheda mentre il puntatore è su di essa fa lo stesso. Un computer che hai scartato resta in silenzio, anche se va offline e torna o cambia indirizzo, finché non premi **Cerca** o non rendi di nuovo questo computer il computer principale. La scelta viene salvata nella configurazione, quindi vale anche dopo il riavvio di RoamKey.

![Il menu aperto di una scheda con le voci “Aggiungi” e “Non aggiungere”](/media/window-card-menu.en.webp)

Più computer possono aspettare nello stesso momento, e ognuno viene aggiunto o scartato per conto suo. Non esiste un equivalente da riga di comando per aggiungere o scartare un computer.

## Prima di aggiungerlo

Finché non lo aggiungi, il computer principale non si connette a quel computer e non gli dà un posto sull’area di disposizione. Non gli invia input di tastiera o mouse, testo degli appunti né notifiche di file, e ignora qualsiasi modifica agli appunti che quel computer tenti di fare.

La scheda resta finché non agisci; non scade. Scompare quando il computer lascia la rete (circa dieci secondi dopo che i suoi annunci si interrompono) e ricompare se il computer sta ancora aspettando. Una finestra del computer principale non visibile non si apre da sola e non invia nessuna notifica; la scheda c’è quando apri la finestra. Smettere di essere il computer principale cancella tutte le schede. I computer che hai scartato restano scartati fino al prossimo **Cerca**.

Sul computer in attesa di essere aggiunto, che si è già unito a questo computer principale, la finestra dice “In attesa che il computer principale si connetta”. Sotto c’è una riga con il nome del computer principale tra virgolette: “Su “…”, trascina questo computer nella disposizione”. Lo stesso testo compare anche quando il computer principale non ha ancora avviato la connessione, quindi non significa sempre che una scheda sia in attesa.

![La finestra di un computer che si è unito a un computer principale e attende di essere trascinato lì nella disposizione](/media/window-member-waiting.en.webp)

Un computer che non ha ancora accettato di unirsi a questo computer principale, perché la sua domanda sull’unione è ancora aperta, non viene mostrato nella finestra del computer principale. La sua scheda compare una volta che ha accettato.

## Computer su cui non viene chiesto nulla

I computer a cui questo computer principale si è connesso in una versione che non chiedeva ancora dei nuovi computer, e i computer che hai aggiunto tramite indirizzo IP, si connettono senza una scheda del genere. Vedi [Come RoamKey cifra la connessione](/docs/encryption/#known-risks).

Il fatto di dover aggiungere un computer protegge dai computer di cui il computer principale non si è mai fidato. Non ritira la fiducia che questo computer ha dato in precedenza. Un computer a cui questo si è unito una volta, come al suo computer principale, resta nell’elenco dei computer autorizzati di questo computer (**Impostazioni**, Connessioni in entrata) finché non ti disconnetti da esso o non ti unisci a un altro computer principale. Rendere questo computer il computer principale non lo rimuove, quindi quel vecchio computer principale può ancora connettersi senza essere aggiunto di nuovo. Rimuovilo da quell’elenco se non deve più poterlo fare.

## Annullare l’aggiunta di un computer

Scegli **Rimuovi** sul riquadro del computer, oppure elimina il computer nelle **Impostazioni** sotto Connessioni in uscita. Verrà chiesto di nuovo dopo il prossimo **Cerca**, o la prossima volta che questo computer diventa il computer principale.

## Cercare di nuovo con Cerca

**Cerca** esegue di nuovo la ricerca e mostra “Ricerca di computer nelle vicinanze…”. La ricerca termina dopo 15 secondi, oppure prima se sono stati trovati nuovi computer e per 4 secondi non è comparso nulla di nuovo. Poi mostra uno di questi risultati:

- “Trovati N computer”, oppure “Nessun nuovo computer nelle vicinanze”. Il secondo non viene mostrato finché ci sono computer in attesa di essere aggiunti, così non compare mai accanto alle loro schede.
- “Trovati N nuovi computer; trascinali nella disposizione per aggiungerli” quando tutti i nuovi computer sono in attesa di essere aggiunti, oppure “Trovati N nuovi computer, M in attesa di essere aggiunti” quando solo alcuni di loro aspettano. Quando li hai aggiunti o scartati tutti, la riga cambia in “Trovati N computer”.

I computer già presenti nella finestra mantengono posizione e connessione. Un computer che hai tolto dall’area di disposizione o eliminato nelle **Impostazioni** non viene ricreato da solo. Torna la prossima volta che premi **Cerca** o rendi il computer un computer principale, e va aggiunto di nuovo. Premere **Cerca** riporta anche le schede dei computer che avevi scartato.

Una scheda diventa grigia subito dopo che l’hai rilasciata. Se il computer non è stato aggiunto, la scheda si può usare di nuovo dopo cinque secondi.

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
