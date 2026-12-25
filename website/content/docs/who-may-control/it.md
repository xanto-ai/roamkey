---
title: Chi può controllare un computer e quando chiede prima
description: Quando un computer si unisce da solo a un computer principale, quando ti chiede prima, cosa fa Disconnetti e cosa succede quando il computer principale va offline o cambia.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sull’unione a un computer principale, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Un computer si unisce da solo a un computer principale in una sola situazione: non si è mai unito a un computer principale, ne vede esattamente uno e non ne ha visto altri dall’avvio di RoamKey. In ogni altra situazione ti chiede, oppure non fa nulla. Un computer che si è già unito a un computer principale accetta solo quello.

![La finestra di un computer controllato: connesso al suo computer principale, con i pulsanti “Disconnetti” e “Rendi questo il computer principale”](/media/window-member.en.webp)

## Cosa succede in ogni situazione

La tabella descrive il computer che verrebbe controllato. Nei messaggi, NAME sta per il nome del computer principale.

| Situazione | Cosa succede |
| --- | --- |
| Non si è mai unito a un computer principale, ne vede esattamente uno e non ne ha visto altri dall’avvio di RoamKey | Si unisce automaticamente a quel computer principale, dopo aver osservato per circa 3 secondi nel caso compaia un altro computer principale nello stesso momento. |
| Non si è mai unito a un computer principale, ne vede esattamente uno, ma ne ha visti due o più dall’avvio di RoamKey | Non si unisce da solo. Chiede, come fa per un nuovo computer principale quando **Chiedi prima di unirti a un computer principale** è attivo: “NAME vuole controllare questo computer. Preferisci unirti a quel computer?” con **Unisciti** e **Non unirti**. |
| Non si è mai unito a un computer principale e ne vede diversi | Li elenca (“Ci sono più computer principali nelle vicinanze. Scegline uno”) e aspetta che ne scelga uno con **Unisciti**. Se ne rifiuti uno, gli altri continuano a non essere uniti automaticamente. |
| Si è già unito a un computer principale | Accetta solo quel computer principale. Quando il computer principale torna, la connessione riprende da sola. |
| Compare un computer principale diverso | Non si unisce. Chiede: “NAME vuole controllare questo computer. Preferisci unirti a quel computer?” con **Unisciti** e **Non unirti**. Se ti unisci, il computer principale precedente perde subito l’accesso. **Non unirti** viene ricordato fino al riavvio di RoamKey. |
| **Chiedi prima di unirti a un computer principale** è attivo | Per ogni nuovo computer principale si chiede prima. I computer principali a cui appartiene già si riconnettono senza chiedere. |
| Hai premuto **Disconnetti** | Il computer principale perde subito l’accesso e il computer torna alla schermata iniziale. Non si riconnette mai da solo: quando quel computer principale è sulla rete, la schermata iniziale offre “Riconnettiti a NAME”, e solo facendo clic su di esso la connessione viene ripristinata. Anche fare clic su **Usa come computer principale** su questo computer pone fine allo stato di disconnessione. |

![La domanda che un computer pone prima di unirsi a un computer principale a cui non appartiene, con i pulsanti “Non unirti” e “Unisciti”](/media/window-stranger-host.en.webp)

## Chiedere prima di unirsi a un computer principale

L’interruttore **Chiedi prima di unirti a un computer principale** si trova nelle **Impostazioni**, nel gruppo Connessioni in entrata. Attivalo se un computer non deve mai unirsi a un nuovo computer principale senza la tua risposta. Finché non hai risposto, il computer non viene mostrato nella finestra di quel computer principale.

![L’interruttore “Chiedi prima di unirti a un computer principale” nella finestra “Impostazioni”, attivato](/media/window-ask-before.en.webp)

L’elenco dei computer principali che un computer ha visto viene conservato solo finché RoamKey è in esecuzione. Il motivo è spiegato in [Come RoamKey cifra la connessione](/docs/encryption/#how-a-computer-decides-to-join).

## Quando il computer principale va offline o smette di esserlo

Se il computer principale scompare dalla rete perché è stato chiuso o è andato in stop, il computer controllato resta sul proprio schermo e mostra “Il computer principale è offline”. Si riprende da solo quando il computer principale torna.

Se il computer principale smette di essere tale, il computer torna alla schermata iniziale ma lo ricorda ancora, e vi si riunisce quando diventa di nuovo un computer principale.

## Due computer principali nello stesso momento

Un computer che è esso stesso un computer principale non si unisce mai a un altro computer principale. Se due computer diventano computer principali più o meno nello stesso momento, entrambi restano tali e gli altri ti chiedono di scegliere.

![La finestra di un computer che vede due computer principali nelle vicinanze e chiede a quale unirsi](/media/window-choose-host.en.webp)

Per spostare di proposito il ruolo di computer principale da un computer a un altro, vedi [Rendere un altro computer il computer principale](/docs/changing-the-host/). Come il computer principale tratta un computer che si annuncia è descritto in [Aggiungere un computer](/docs/adding-a-computer/).
