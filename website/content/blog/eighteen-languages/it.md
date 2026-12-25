---
title: "RoamKey in 18 lingue: l’interfaccia e il sito web"
description: Quali 18 lingue parlano RoamKey e il suo sito, come viene scelta la lingua, come sono state fatte le traduzioni e come segnalare un errore in una di esse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo articolo accanto al logo di RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

L’interfaccia di RoamKey è disponibile in 18 lingue, e lo stesso vale per questo sito. L’articolo le elenca, spiega come viene scelta la lingua nell’app e sul sito e dice chiaramente come sono state fatte le traduzioni: dall’IA, senza una revisione di madrelingua. Se trovi un errore, faccelo sapere; l’ultima sezione spiega come.

## Le lingue

English, 简体中文 (cinese semplificato), 繁體中文 (cinese tradizionale), Español (spagnolo), العربية (arabo), Bahasa Indonesia (indonesiano), Português (Brasil) (portoghese brasiliano), Français (francese), 日本語 (giapponese), Русский (russo), Deutsch (tedesco), Italiano, Nederlands (olandese), Polski (polacco), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) e हिन्दी (hindi).

![La finestra del computer principale che passa da una lingua all’altra, poi alla modalità scura](/media/languages.webp)

## Come sceglie l’app

Per impostazione predefinita l’app segue il sistema. L’impostazione si chiama **Come il sistema**. RoamKey scorre l’elenco delle lingue preferite del sistema e usa la prima che supporta. Se non ne supporta nessuna, usa l’inglese.

Ogni lingua ha una sola traduzione, quindi le varianti regionali la condividono:

- Il portoghese del Portogallo mostra il portoghese brasiliano. Lo spagnolo di qualsiasi regione mostra l’unica traduzione spagnola.
- Il cinese con scrittura tradizionale, o di Taiwan, Hong Kong o Macao, mostra il cinese tradizionale. Qualsiasi altro cinese mostra il cinese semplificato.
- Se il sistema elenca lo svedese per primo e il tedesco per secondo, l’interfaccia è in tedesco.

Per scegliere tu stesso, apri le **Impostazioni**, vai su Generali e cambia **Lingua**. L’interfaccia cambia subito, senza riavvio, e la scelta viene ricordata. Le notifiche di RoamKey usano la stessa lingua. L’output della riga di comando e il registro restano in inglese.

![Il gruppo “Generali” della finestra “Impostazioni”: lingua, nome host e porta, impronta digitale del certificato e “Apri all’accesso”](/media/window-general.en.webp)

L’arabo viene mostrato da destra a sinistra. L’area di disposizione non viene specchiata: un computer a destra della tua scrivania è ancora disegnato a destra.

## Come sceglie il sito

Le pagine di questo sito esistono in tutte e 18 le lingue, ciascuna al proprio indirizzo. Il sito non ti manda da solo a un’altra lingua. Se apri una pagina in inglese e il tuo browser preferisce una delle altre lingue, un piccolo avviso dice che la pagina è disponibile nella tua lingua e ne dà il link. Puoi chiudere l’avviso, e il tuo browser lo ricorda. Il menu della lingua in alto in ogni pagina permette di cambiare in qualsiasi momento.

Gli articoli tradotti sono pensati per usare le stesse parole dell’interfaccia. Un pulsante che nell’app in inglese si chiama **Discover** deve avere, in un articolo in tedesco, il nome che ha nell’app in tedesco.

## Come sono state fatte le traduzioni

Le traduzioni dell’interfaccia e del sito sono state prodotte dall’IA. Non sono state riviste da madrelingua. Per l’app, controlli automatici verificano che nessun testo manchi, che i termini siano usati in modo coerente e che nessun testo sia tagliato. Non possono dire se una frase suona naturale.

Quindi una frase può risultare rigida, o usare una parola che un madrelingua non sceglierebbe. Dove una pagina tradotta di questo sito differisce dalla pagina inglese, vale la pagina inglese.

## Cosa resta non tradotto

- Alcuni testi dell’app provengono dal toolkit dell’interfaccia, non da RoamKey, e non seguono la lingua scelta in RoamKey: il menu dei campi di testo con Taglia, Copia e Incolla, per esempio, e i nomi dei pulsanti letti dagli screen reader.
- Le richieste di permesso di macOS seguono la lingua del sistema.
- Una lingua viene offerta solo se il computer ha i caratteri in grado di mostrarla. Questo viene verificato per cinese, giapponese, coreano, russo, arabo e hindi.
- Su Linux, la voce del desktop esiste solo in inglese, tedesco e cinese semplificato.

## Segnalare un errore

Le correzioni sono benvenute.

- Su questo sito, ogni pagina tradotta ha un link in fondo: “Hai trovato un errore nella traduzione? Segnalacelo”. Gli articoli hanno un link simile sotto il testo.
- Per l’app, [apri una segnalazione su GitHub](https://github.com/xanto-ai/roamkey/issues).

Entrambi portano al tracker delle segnalazioni su GitHub. Indica per favore di quale lingua si tratta, dove compare il testo e cosa dovrebbe dire invece.

L’impostazione della lingua e il resto della finestra Impostazioni sono descritti in [Impostazioni e lingua](/docs/settings-and-language/).
