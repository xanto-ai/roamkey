---
title: Le impostazioni di RoamKey e come cambiare la lingua
description: Dove si trova ogni impostazione nella finestra Impostazioni, come cambiare la lingua dell’interfaccia tra le sue 18 lingue e cosa non coprono le traduzioni.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulle impostazioni e la lingua, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Apri le **Impostazioni** con il pulsante Impostazioni nella barra del titolo della finestra di RoamKey. Le impostazioni sono ordinate in nove gruppi, dallo stato a Generali fino a Informazioni. Per cambiare la lingua, sceglierne una in **Impostazioni › Generali › Lingua**: l’interfaccia cambia subito, senza riavvio, e la scelta viene ricordata.

## I gruppi nelle Impostazioni

![Il gruppo “Generali” della finestra “Impostazioni”: lingua, nome host e porta, impronta digitale del certificato e “Apri all’accesso”](/media/window-general.en.webp)

La lunga pagina delle impostazioni delle versioni precedenti è ora la finestra **Impostazioni**. C’è ancora tutto, in questi gruppi:

| Gruppo | Contenuto |
| --- | --- |
| Stato della lettura e dell’esecuzione degli input | Se la lettura e l’esecuzione degli input sono attive, con **Riattiva** |
| Generali | **Lingua**, nome host e porta, impronta digitale del certificato, **Apri all’accesso** |
| Rilascio automatico (connessioni in uscita) | Soglia di rilascio |
| Connessioni in uscita | **Aggiungi** (tramite indirizzo IP) e una riga per connessione con le sue opzioni: condivisione di appunti e file, Comando come Control, tasto modificatore di passaggio richiesto, indirizzo di connessione |
| Connessioni in entrata | **Autorizza**, l’elenco dei computer autorizzati, **Chiedi prima di unirti a un computer principale** |
| Rilevamento di rete | Rilevamento mDNS |
| Privacy degli appunti | App escluse |
| Scorciatoia di rilascio | La combinazione di tasti che rilascia il mouse |
| Informazioni | Versione, data di compilazione, codice sorgente |

Scegliere **Dettagli…** su un riquadro dell’area di disposizione apre le **Impostazioni** con la riga di quel computer espansa.

Queste pagine spiegano le opzioni: [Aggiungere un computer](/docs/adding-a-computer/) per **Aggiungi** e **Autorizza**, [Chi può controllare un computer](/docs/who-may-control/) per **Chiedi prima di unirti a un computer principale**, [Come funziona la sincronizzazione degli appunti](/docs/clipboard-sync/) per la condivisione e le app escluse, e [Il file di configurazione](/docs/configuration/) per le opzioni di una connessione.

## Cambiare la lingua

![La finestra del computer principale che passa da una lingua all’altra, poi alla modalità scura](/media/languages.webp)

L’interfaccia è disponibile in 18 lingue. Ognuna è elencata nel selettore della lingua con il proprio nome:

English, 简体中文 (cinese semplificato), 繁體中文 (cinese tradizionale), Español (spagnolo), العربية (arabo), Bahasa Indonesia (indonesiano), Português (Brasil) (portoghese del Brasile), Français (francese), 日本語 (giapponese), Русский (russo), Deutsch (tedesco), Italiano, Nederlands (olandese), Polski (polacco), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) e हिन्दी (hindi).

La prima voce del selettore, **Come il sistema**, è quella predefinita.

La scelta viene memorizzata come `ui_language` in `config.toml`, e le notifiche inviate da RoamKey usano la stessa lingua. L’output della riga di comando e il registro restano in inglese.

L’arabo viene mostrato da destra a sinistra. L’area di disposizione non viene specchiata: un computer a destra è ancora disegnato a destra, così le direzioni reali restano corrette.

## Come sceglie Come il sistema

RoamKey scorre l’elenco delle lingue preferite del sistema e usa la prima che ha. Se non ne ha nessuna, usa l’inglese. Le varianti regionali corrispondono alla lingua a cui appartengono, e ogni lingua ha una sola traduzione:

- Il portoghese del Portogallo mostra il portoghese del Brasile. Lo spagnolo di qualsiasi regione mostra l’unica traduzione spagnola.
- Il cinese con scrittura tradizionale, o di Taiwan, Hong Kong o Macao, mostra il cinese tradizionale. Qualsiasi altro cinese mostra il cinese semplificato.
- Con le lingue di sistema svedese e poi tedesco, l’interfaccia è in tedesco.

## Limitazioni note

- Alcuni testi provengono da GTK e libadwaita e non seguono la lingua scelta in RoamKey: il menu contestuale dei campi di testo (Taglia, Copia, Incolla, Seleziona tutto, Inserisci emoji), il suggerimento “Cerca” nell’elenco delle app, la descrizione comando del pulsante di chiusura delle notifiche e i nomi dei pulsanti letti dagli screen reader.
- Una lingua viene offerta solo se il computer ha i caratteri in grado di mostrarla. Questo viene verificato per cinese, giapponese, coreano, russo, arabo e hindi. Se la lingua del sistema non li ha, RoamKey usa l’inglese.
- Il testo delle richieste di permesso di macOS segue la lingua del sistema, non quella scelta in RoamKey.
- La voce del desktop di Linux e le informazioni per i centri software mantengono le lingue che hanno già (inglese, tedesco e cinese semplificato).
- Le traduzioni sono state prodotte dall’IA e non sono state riviste da madrelingua. I controlli automatici riguardano le traduzioni mancanti, la coerenza dei termini e i testi tagliati, non se una frase suona naturale. Le correzioni sono benvenute.
