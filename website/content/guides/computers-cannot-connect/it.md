---
title: "I computer non si trovano o non si connettono: cosa controllare"
description: "Cosa controllare, in ordine, quando RoamKey non trova un computer o non si connette: la scheda sul computer principale, la rete, il firewall, l’indirizzo IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t002
product: 0.19.5
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Controlla queste cose in ordine: RoamKey è aperto su ogni computer ed esattamente uno di essi è il computer principale; hai trascinato il nuovo computer nella disposizione; tutti i computer sono sulla stessa rete locale; il firewall lascia passare RoamKey sulla porta 4252. Se la rete impedisce ai dispositivi di vedersi, aggiungi il computer tramite il suo indirizzo IP.

![Quattro cose da controllare una dopo l’altra: RoamKey è aperto, il computer è stato aggiunto, entrambi sono sulla stessa rete e il firewall lascia passare RoamKey](/media/check-connection.webp)

## Leggi cosa dice la finestra

Il testo nella finestra di RoamKey di solito ti dice quale passo manca.

| Cosa vedi | Cosa significa |
| --- | --- |
| “In attesa di un computer principale…” | Nessun computer principale si è ancora connesso a questo computer. Spesso nessun computer è il computer principale, oppure questo computer non riesce a vederlo. Passi 1 e 3. |
| “Nessun altro computer trovato”, sul computer principale | Il rilevamento non ha trovato nulla. Passi 1 e 3. |
| “In attesa di aggiunta”, sul computer principale | Il computer è stato trovato. Passo 2. |
| “In attesa che il computer principale si connetta” | Spesso una scheda è in attesa sul computer principale. Passo 2. |
| Un riquadro grigio che dice “Offline” | Il computer è noto ma ora non è raggiungibile. Passi 3 e 4. |
| “Il computer principale è offline” | Il computer principale è stato chiuso, è andato in stop o ha lasciato la rete. Vedi l’ultima sezione. |

## Passo 1: RoamKey è aperto e un computer è il computer principale

1. Apri RoamKey su ogni computer. Chiudere la sua finestra non lo chiude: su macOS resta nella barra dei menu e su Windows nell’area di notifica.
2. Sul computer a cui sono collegati la tastiera e il mouse, fai clic su **Usa come computer principale**.
3. Assicurati che nessun altro computer sia un computer principale, perché un computer principale non si unisce mai a un altro. Su un computer diventato computer principale per errore, fai clic su **Lascia il ruolo di computer principale**.
4. Sul computer principale, fai clic su **Cerca**. La ricerca termina al massimo dopo 15 secondi e poi dice cosa ha trovato.
5. Usa la stessa versione di RoamKey su tutti i computer.

![La finestra di RoamKey prima che sia connesso qualcosa: il nome e l’indirizzo del computer e il pulsante “Usa come computer principale”](/media/window-home.en.webp)

## Passo 2: Aggiungi il computer sul computer principale

Il computer principale non si connette da solo a un nuovo computer. Il computer aspetta come scheda sotto **Computer in attesa di essere aggiunti**. Trascina la scheda nella disposizione che si trova sopra. Finché non lo fai, il computer non è connesso.

![La finestra del computer principale con un computer connesso nell’area di disposizione e, sotto, le schede di due nuovi computer in attesa di essere aggiunti](/media/window-allow.en.webp)

- La scheda non dà nessuna notifica. Se la finestra del computer principale è chiusa, aprila e guarda.
- Se hai chiuso la scheda (**Non aggiungere**), o hai scelto **Rimuovi** su un riquadro, il computer non torna da solo. Fai clic su **Cerca**; la scheda ricompare e puoi trascinarla nella disposizione.

Anche l’altro lato può chiedere. Un computer che appartiene già a un altro computer principale, o che ha **Chiedi prima di unirti a un computer principale** attivo, mostra una domanda con **Unisciti** e **Non unirti**. Rispondi su quel computer; fino ad allora non ha una scheda sul computer principale. Un computer su cui hai premuto **Disconnetti** aspetta finché non fai clic su “Riconnettiti a” e il nome del computer principale nella sua schermata iniziale. Le regole sono in [Chi può controllare un computer](/docs/who-may-control/).

## Passo 3: Tutti i computer sono sulla stessa rete

Il rilevamento automatico funziona all’interno di una sola rete locale.

- Assicurati che tutti i computer siano sulla stessa rete.
- Alcune reti impediscono ai dispositivi di vedersi, per esempio certi Wi-Fi per ospiti. Lì il rilevamento non può funzionare. Vai al passo 5.
- Il rilevamento usa mDNS, che è una forma di multicast. Nelle **Impostazioni**, sotto Rilevamento di rete, **Rilevamento mDNS** deve essere attivo su ogni computer. Se qualcosa sulla rete blocca il multicast, vai al passo 5.

![La finestra del computer principale quando la ricerca non ha trovato altri computer, con le cose da controllare e un link per aggiungerne uno tramite indirizzo IP](/media/window-not-found.en.webp)

## Passo 4: Il firewall lascia passare RoamKey

RoamKey usa la porta UDP 4252 per tastiera e mouse, a meno che tu non abbia scelto un’altra porta nelle Impostazioni. La copia dei file e dei testi lunghi usa lo stesso numero di porta su TCP.

- **Windows.** Quando RoamKey si avvia e Windows Firewall non ha ancora una regola per esso, RoamKey chiede una sola volta la conferma dell’amministratore e aggiunge la regola. Se hai rifiutato, non lo chiede di nuovo. Apri un prompt dei comandi come amministratore ed esegui `roamkey firewall`.
- **Linux.** Esegui `sudo roamkey firewall`. Con ufw o firewalld aggiunge da solo la regola; con nftables o iptables mostra soltanto il comando, e lo esegui tu. Apre solo UDP. Per i testi lunghi, consenti anche tu stesso lo stesso numero di porta su TCP.
- **Qualsiasi altro firewall.** Assicurati che la porta UDP 4252, o quella che hai scelto, sia aperta, e lo stesso numero di porta su TCP per la copia dei file e dei testi lunghi.

## Passo 5: Aggiungi il computer tramite indirizzo IP

Quando il rilevamento non riesce a trovare un computer, puoi indicarlo tu. Ogni computer mostra il proprio nome e il proprio indirizzo sulla rete locale nella prima finestra di RoamKey.

1. Sul computer principale, apri le **Impostazioni**. Sotto Connessioni in uscita, fai clic su **Aggiungi**. Inserisci il nome host o l’indirizzo IP dell’altro computer, per esempio `192.168.1.20` o `office-pc.local`, e la porta e il lato, se richiesti.
2. Sull’altro computer, apri le **Impostazioni**. Sotto Connessioni in entrata, fai clic su **Autorizza**. Inserisci l’impronta digitale del certificato del computer principale, che il computer principale mostra nelle Impostazioni sotto Generali.

Un computer aggiunto in questo modo compare nella finestra del computer principale come gli altri. Due cose sono diverse: si connette senza aspettare come scheda, e il computer principale non verifica quale computer risponde a quell’indirizzo. Usalo solo su una rete di cui ti fidi. Altri dettagli sono in [Aggiungere un computer](/docs/adding-a-computer/).

## Dopo lo stop, un riavvio o un cambio di rete

- Un computer che hai aggiunto si riconnette da solo dopo un riavvio o quando si riattiva. RoamKey si avvia in background quando accedi, a meno che tu non abbia disattivato **Apri all’accesso**.
- Quando il computer principale va in stop o viene chiuso, gli altri computer mostrano “Il computer principale è offline” e si riprendono da soli quando torna.
- Un computer passato a un’altra rete si riconnette da solo quando è di nuovo sulla stessa rete locale del computer principale. Nella versione 0.19.0 a volte bisognava riavviare RoamKey per questo; da allora è stato corretto. Se succede ancora, esci da RoamKey su quel computer e aprilo di nuovo.

## Quando la connessione cade mentre digiti

Una breve interruzione non fa perdere né raddoppiare un tasto: RoamKey ripete ogni pressione di tasto e ogni clic finché l’altro computer non lo conferma. Se la connessione resta interrotta per più di 5 secondi, la tastiera e il mouse tornano al computer principale, e una notifica dice quante pressioni di tasti non sono arrivate. Guarda cosa c’è sull’altro computer e digita di nuovo ciò che manca. Entrambi i computer hanno bisogno di una versione con questa funzione; vedi [Digitare con una connessione scadente](/docs/arranging-computers/#typing-over-a-poor-connection).

## Se ancora non funziona

RoamKey scrive un registro su ogni computer; [Riga di comando](/docs/command-line/) dice dove. [Apri una segnalazione su GitHub](https://github.com/xanto-ai/roamkey/issues) e indica quali sistemi usi e cosa mostra ogni finestra.
