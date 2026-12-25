---
title: Rendere un altro computer il computer principale senza perdere la disposizione
description: Fai clic su Rendi questo il computer principale su un computer controllato per spostare lì il ruolo. Cosa fanno gli altri computer e cosa fare quando il computer principale è offline.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sul cambio del computer principale, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Su un computer controllato, fai clic su **Rendi questo il computer principale**. Questo computer diventa il computer principale e il vecchio computer principale diventa un computer controllato. La disposizione resta la stessa: tutti i computer mantengono le loro posizioni relative. Gli altri computer seguono da soli il nuovo computer principale.

![Un computer controllato diventa il computer principale con un clic e mostra la stessa disposizione](/media/handover.en.webp)

## Cosa fanno gli altri computer

Il vecchio computer principale avvisa gli altri computer tramite le sue connessioni cifrate, e vengono avvisati solo i computer che gli appartengono. Si uniscono al nuovo computer principale senza chiedere, a due condizioni: il nuovo computer principale è nella disposizione che hanno salvato, e non hai premuto **Disconnetti** su di loro.

- Un computer con **Chiedi prima di unirti a un computer principale** attivo chiede invece: “Il computer principale ha passato il ruolo a “…”. Vuoi unirti?”, con il nome del nuovo computer principale tra virgolette.
- Un computer che era offline in quel momento lo segue quando torna.

![La domanda su un computer controllato dopo che il suo computer principale ha passato il ruolo a un altro, con i pulsanti “Non unirti” e “Unisciti”](/media/window-handed-over.en.webp)

## Quali computer contano come consentiti

I computer che erano già nella disposizione vengono trattati come aggiunti sul nuovo computer principale. Non mostrano “In attesa di aggiunta”, si connettono subito e riprendono le loro vecchie celle.

I computer che compaiono dopo il passaggio aspettano di essere aggiunti, come di consueto, e tu li trascini nella disposizione. Vedi [Aggiungere un computer](/docs/adding-a-computer/).

## Quando il vecchio computer principale è offline

Quando il vecchio computer principale è offline, il pulsante è disattivato e dice “Il computer principale è offline. Prima disconnettiti, poi rendi questo il computer principale”.

1. Premi **Disconnetti**.
2. Premi **Usa come computer principale**.

![La finestra di un computer controllato il cui computer principale è offline](/media/window-host-offline.en.webp)

Non è un passaggio di consegne, quindi gli altri computer vanno aggiunti di nuovo sul nuovo computer principale.

## Altri messaggi

- “Subentro non riuscito: il computer principale non ha risposto”
- “Subentro non riuscito: il computer principale ha rifiutato”
- “Il computer principale usa una versione di RoamKey più vecchia, che non può cedere il ruolo”
- “Il computer principale sta passando il ruolo a un altro computer”

## Limiti

Un computer con una versione precedente all’area di disposizione non può subentrare come computer principale né essere sostituito. Gli altri limiti della disposizione sono elencati in [Disporre i computer](/docs/arranging-computers/#limits).

Cosa fa un computer controllato quando compare un computer principale diverso senza un passaggio di consegne è descritto in [Chi può controllare un computer](/docs/who-may-control/).
