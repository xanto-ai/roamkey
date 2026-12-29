---
title: Perché il testo che ho copiato non è arrivato sull’altro computer?
description: "Quando il testo copiato non arriva sull’altro computer: una breve prova, poi le cause una per una, dagli interruttori e dalle app escluse ai testi lunghi e alla porta TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Di solito per uno di questi motivi: i computer non erano connessi quando hai copiato, un interruttore degli appunti è disattivato su uno di essi, l’app è nell’elenco delle app escluse, oppure il testo è lungo e richiede qualcosa in più. Per prima cosa copia di nuovo una sola riga breve. Se arriva o no ti dice dove cercare.

## Inizia con una riga breve

Apri un editor di testo semplice, copia qualche parola, sposta il puntatore sull’altro computer e incolla lì.

![Una riga di testo copiata su un Mac viene incollata in un messaggio su un computer Windows](/media/clipboard.en.webp)

| Cosa succede | Dove cercare |
| --- | --- |
| La riga breve arriva, e anche il tuo testo quando lo copi di nuovo | La prima copia è stata fatta troppo presto. Vedi “La copia è stata fatta troppo presto” |
| La riga breve arriva, un testo lungo no | Vedi “Il testo è lungo” |
| La riga breve arriva, una copia da una certa app no | Vedi “L’app è esclusa” e “Non era testo semplice” |
| Il testo arriva in una sola direzione | Vedi “Un interruttore è disattivato” |
| Non arriva nulla in nessuna delle due direzioni | Vedi “I computer non sono connessi”, poi “Un interruttore è disattivato” |

## I computer non sono connessi

Il testo passa solo tra computer connessi. Guarda la finestra del computer principale: il riquadro dell’altro computer deve dire “Connesso”. Se dice “Connessione…”, “Disconnesso” o “Offline”, risolvi prima questo; [I computer non si trovano o non si connettono](/guides/computers-cannot-connect/) illustra i passi.

![La finestra del computer principale con quattro computer intorno a esso: uno è connesso, uno si sta connettendo, uno è disconnesso e uno è offline](/media/window-offline.en.webp)

Nemmeno un computer che aspetta ancora come scheda sotto **Computer in attesa di essere aggiunti** riceve testo, e il computer principale ignora ciò che vi viene copiato. Trascina la scheda nella disposizione.

Quando copi tra due computer controllati, il testo passa dal computer principale. Entrambi devono essere connessi a esso.

## La copia è stata fatta troppo presto

RoamKey non invia in un secondo momento ciò che si è perso. Il testo va copiato di nuovo in questi casi:

- L’hai copiato prima di aggiungere l’altro computer.
- L’hai copiato mentre l’altro computer era in stop, offline o disconnesso. Una copia del genere non viene conservata per dopo, in nessuna delle due direzioni.
- Hai copiato due cose quasi nello stesso momento. RoamKey controlla gli appunti a intervalli, e due copie molto ravvicinate possono contare come una.

**Copia qualcos’altro nel mezzo.** RoamKey non invia lo stesso testo breve due volte di seguito, anche se la prima copia non è mai arrivata. Copia prima una qualsiasi altra parola, aspetta un secondo, poi copia di nuovo il tuo testo. Questo vale per ogni “copia di nuovo” in questa pagina.

C’è un caso particolare. Se il computer principale si è connesso da solo a un computer in una vecchia versione, che non chiedeva ancora dei nuovi computer, quel computer non riceve testo finché non hai spostato il puntatore su di esso una volta.

## Un interruttore è disattivato

Ogni direzione ha il proprio interruttore, ed entrambi i computer devono consentirla. Un solo interruttore disattivato, da una parte o dall’altra, blocca quella direzione e lascia funzionare l’altra.

![Due computer con un interruttore per ogni direzione degli appunti: quando uno è disattivato, la copia si ferma a una barriera, e l’altra direzione resta aperta](/media/clipboard-direction.webp)

Questi sono gli interruttori quando un computer è il computer principale e controlla l’altro:

| Direzione | Sul computer principale | Sul computer controllato |
| --- | --- | --- |
| Dal computer principale al computer controllato | **Condividi gli appunti con l’altro computer** | **Accetta gli appunti dall’altro computer** |
| Dal computer controllato al computer principale | **Accetta gli appunti dall’altro computer** | **Rimanda gli appunti all’altro computer** |

1. Sul computer principale, apri il menu sul riquadro del computer e scegli **Dettagli…**. Le Impostazioni si aprono con la sua riga espansa.
2. Sul computer controllato, apri le **Impostazioni** ed espandi la riga del computer principale sotto Connessioni in entrata.
3. Attiva ciò che manca. La modifica ha effetto subito. Poi copia un’altra parola e, dopo, di nuovo il tuo testo.

Le nuove connessioni iniziano con tutti questi interruttori attivi. Tre cose possono comunque lasciarli disattivati: qualcuno li ha disattivati, la connessione proviene da una versione precedente alla 0.18.0, oppure la voce in `config.toml` è stata scritta a mano. In una voce del genere, una chiave degli appunti mancante conta come disattivata. Le chiavi sono elencate in [Impostazioni di condivisione predefinite](/docs/configuration/#sharing-defaults).

Gli interruttori **Invia file** e **Ricevi file** non hanno alcuna influenza sul testo.

## L’app è esclusa

RoamKey può trattenere le copie di app scelte da te sul computer in cui vengono fatte. Controlla quale app è in primo piano nel momento in cui copi.

1. Sul computer su cui hai copiato, apri le **Impostazioni**.
2. Sotto Privacy degli appunti, scegli **Gestisci**.
3. Se l’app è nell’elenco e non dovrebbe esserci, rimuovila. Poi copia un’altra parola e, dopo, di nuovo il tuo testo. L’elenco riguarda solo questo computer; l’altro ha il suo.

Su un Mac c’è un secondo motivo. Molti gestori di password contrassegnano le proprie copie come nascoste, e RoamKey non le invia mai, anche quando l’app non è nell’elenco. È un comportamento voluto, e non c’è nulla da riparare. Il contrassegno è una [convenzione tra le app per Mac](https://nspasteboard.org/).

## Il testo è lungo

Un testo più lungo di pochi kilobyte segue un percorso diverso: l’altro computer lo preleva sulla connessione TCP cifrata usata anche dai file. Un testo breve non ha bisogno di nulla di tutto questo, ed è per questo che una riga breve può arrivare mentre un documento lungo no. Controlla tre cose.

- **La versione.** Entrambi i computer hanno bisogno di RoamKey 0.19.2 o successivo. Prima di allora, i testi lunghi andavano persi senza alcun messaggio.
- **La porta TCP.** TCP usa lo stesso numero della porta UDP per tastiera e mouse, 4252 a meno che tu non l’abbia cambiato. Se in un firewall è aperto solo UDP, il puntatore e i testi brevi funzionano e i testi lunghi no. La porta deve essere aperta sul computer controllato, per entrambe le direzioni. Su Windows, la regola che RoamKey aggiunge copre anche TCP. Su Linux, `sudo roamkey firewall` apre solo UDP, quindi consenti tu stesso la porta TCP. Vedi [Firewall e porte](/docs/command-line/#firewall-and-ports).
- **La dimensione.** Una copia può contenere fino a 100 MiB di testo. Un testo più lungo non viene inviato. Salvalo come file; tra Mac e computer Windows puoi invece [copiare il file](/docs/copying-files/).

Le notifiche aiutano a distinguere questi casi. Nessuna nomina la porta TCP, e se è il computer su cui hai copiato ad avere la vecchia versione, non compare nulla.

| Notifica | Dove compare | Cosa fare |
| --- | --- | --- |
| “Questo testo è troppo lungo per essere copiato sugli altri computer” | Dove hai copiato | Salva il testo come file |
| “ha bisogno di una versione più recente di RoamKey per ricevere testi lunghi” | Dove hai copiato | Aggiorna RoamKey sul computer che nomina |
| “non è arrivato. Copialo di nuovo.” | Dove vuoi incollare | Copia di nuovo; se ricompare, controlla la porta TCP |
| “Ricezione di un testo lungo da” | Dove vuoi incollare | Aspetta. Segue “Il testo lungo è arrivato. Ora puoi incollarlo.” oppure il messaggio che non è arrivato |

Tra due computer controllati, tutti i messaggi tranne il primo possono comparire invece sul computer principale. Su Windows e Linux queste notifiche compaiono solo mentre è in esecuzione il processo della finestra di RoamKey, non quando è in esecuzione solo il servizio in background.

Il supporto dei testi lunghi è una novità e finora è stato testato solo su macOS, non ancora su un vero computer Windows o Linux. Linux ha alcuni limiti propri: anche lì lo stesso testo lungo non viene inviato due volte di seguito, e sotto X11 alcuni programmi potrebbero non riuscire a incollare un testo molto lungo. Vedi [Testi lunghi](/docs/clipboard-sync/#long-text).

## Non era testo semplice

RoamKey sincronizza il testo semplice, e i file tra Mac e computer Windows. Le immagini, gli screenshot e la formattazione non vengono sincronizzati. Per inviare un’immagine tra Mac e computer Windows, prima salvala, poi copia il file salvato nel Finder o in Esplora file.

## Se ancora non arriva

Annota quali sistemi usi, la versione su ciascuno, la direzione che non funziona e se una riga breve passa. RoamKey tiene un registro su ogni computer; [Riga di comando](/docs/command-line/) dice dove. Con questi dettagli, [apri una segnalazione su GitHub](https://github.com/xanto-ai/roamkey/issues). Non includere il testo che hai copiato se è privato.
