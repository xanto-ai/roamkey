---
title: RoamKey 0.19.5
description: Riprendi il controllo di un Mac dopo il riavvio del servizio dello schermo e tieni il puntatore sugli schermi reali invece che su quelli virtuali invisibili.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Le parole RoamKey 0.19.5 accanto al logo RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 è stato pubblicato il 2026-12-30. Risolve due problemi di macOS che potevano rendere irraggiungibile un Mac controllato o inviare il puntatore a uno schermo che non si poteva vedere. La versione pubblica precedente era la 0.19.2.

![La finestra di un Mac controllato mostra Studio Mac connesso a MacBook, con i pulsanti Disconnect e Make This the Host Instead](/media/window-member.en.webp)

## Un Mac può essere controllato di nuovo dopo il riavvio del servizio dello schermo

Se lo schermo di un Mac diventava nero e macOS chiedeva la password senza che il Mac fosse riavviato, RoamKey poteva continuare a funzionare senza una connessione attiva allo schermo di quel Mac. Il puntatore quindi rifiutava di entrarci, e chiudere RoamKey o installare una versione più recente non sostituiva il processo rimasto in background.

Nella 0.19.5 il processo in background termina insieme all’app che lo ha avviato e RoamKey sostituisce all’avvio quello rimasto. Installa questa versione sul Mac verso cui sposti il puntatore, soprattutto se quel Mac ha mostrato questo problema.

## Il puntatore resta sugli schermi visibili

Alcuni programmi di controllo remoto aggiungono uno schermo virtuale accanto a un monitor. Le versioni precedenti di RoamKey potevano mandare lì il puntatore, dove i clic funzionavano ma non si vedeva nulla. RoamKey 0.19.5 usa invece gli schermi reali e quelli AirPlay. Un Mac senza monitor continua a usare il proprio schermo virtuale, quindi può essere controllato.

## Aggiorna ogni computer

Installa la 0.19.5 su tutti i computer, così usano la stessa versione. Questa versione non cambia il comportamento di Windows, ma usare una sola versione evita differenze tra l’host e i computer che controlla.

L’installer macOS è autenticato da Apple. L’installer Windows, il programma principale e il disinstallatore sono firmati e con marca temporale. Scarica gli installer dalla [pagina dei download](/download/) oppure consulta la [release su GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Installando questa versione sopra quella precedente, impostazioni e connessioni vengono conservate.

[^release]: Note di rilascio e file di RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
