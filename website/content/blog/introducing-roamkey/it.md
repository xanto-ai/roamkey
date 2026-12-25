---
title: "Presentiamo RoamKey: una tastiera e un mouse per tutti i tuoi computer"
description: Cosa fa RoamKey, da dove viene, cosa contiene oggi e cosa non c’è ancora. La prima versione pubblica, la 0.19.0, è uscita a dicembre 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo articolo accanto al logo di RoamKey
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 è stato rilasciato il 22/12/2026. È la prima versione pubblica. Questo articolo dice cos’è RoamKey, da dove viene, cosa contiene e cosa manca ancora. Gli elenchi vengono tenuti aggiornati: descrivono RoamKey com’è oggi, non solo la prima versione.

## Cos’è RoamKey

RoamKey è un KVM software. Condivide una tastiera e un mouse tra i computer sulla tua scrivania tramite la rete locale. Spingi il puntatore oltre il bordo di uno schermo e continua sul computer successivo. La tastiera lo segue, e lo stesso fanno il testo degli appunti e i file.

È pensato per chi lavora a una scrivania con due o più computer, per esempio un Mac e un PC Windows. Se il termine ti è nuovo, leggi [Cos’è un KVM software?](/guides/what-is-a-software-kvm/).

![Un puntatore esce dal Mac al centro, entra nel computer Windows a destra dove viene digitato del testo, poi prosegue fino al MacBook a sinistra, tutto con una sola tastiera e un solo mouse](/media/hero.en.webp)

## Gratuito, e tutto compreso

RoamKey è software libero con licenza GNU General Public License, versione 3 o successiva (GPL-3.0-or-later). Esiste una sola edizione. Non ha un livello a pagamento, né un limite al numero di computer, né un account, né una chiave di licenza. Cifratura, sincronizzazione degli appunti e copia dei file ne fanno parte.

## Da dove viene

RoamKey è una versione modificata di [Mousehop](https://github.com/jondkinney/mousehop) di Jon Kinney e dei collaboratori, che è un fork di [lan-mouse](https://github.com/feschber/lan-mouse) di Ferdinand Schober e dei collaboratori. RoamKey esiste grazie al loro lavoro. È stato modificato da dicembre 2026, e la cronologia dei commit conserva ogni commit e ogni autore originale. RoamKey non è affiliato né approvato da nessuno dei due progetti e non può connettersi a essi.

Se hai usato Mousehop in precedenza, RoamKey copia le sue impostazioni e il suo certificato la prima volta che si avvia, così le tue connessioni continuano a funzionare.

## Cosa contiene RoamKey

- **Una configurazione senza indirizzi.** Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse. Trova gli altri sulla rete locale, e tu trascini nella disposizione ciascuno che riconosci. Vedi [Per iniziare](/docs/getting-started/).
- **Una disposizione come la tua scrivania.** Ogni computer è un riquadro su un’area di disposizione. Trascina i riquadri su qualsiasi lato o tra altri due; il puntatore può attraversare più computer di seguito. Ogni riquadro mostra lo sfondo reale del suo computer.
- **Un computer principale che puoi cambiare.** Fai clic su **Rendi questo il computer principale** su un altro computer, e subentra con la stessa disposizione.
- **Testo degli appunti.** Copia su un computer e incolla su un altro, come testo semplice fino a 100 MiB per copia. La copia di testi lunghi è una novità ed è stata testata finora solo su macOS.
- **File su macOS e Windows.** Copia file o cartelle, passa all’altro computer e incolla. Vengono inviati quando incolli. Un Mac li riceve in background, e una piccola finestra mostra a che punto sono.
- **Cifratura.** Gli input di tastiera e mouse viaggiano su DTLS e i file su TLS. Vedi [Cifratura per impostazione predefinita](/blog/encryption-by-default/).
- **18 lingue.** L’intera interfaccia. Vedi [RoamKey in 18 lingue](/blog/eighteen-languages/).
- **Installer firmati.** Per macOS su Apple silicon, macOS 15 o successivo, e per Windows 10 o successivo a 64 bit. L’app per macOS è notarizzata da Apple. Su Linux, RoamKey si compila dal codice sorgente.

![Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

Cosa è cambiato nella 0.19.0 è nella sua [pagina del registro delle modifiche](/changelog/0-19-0/).

## Cosa non c’è ancora

- **Pacchetti Linux.** Non esistono un pacchetto Linux né un installer per i Mac Intel. Entrambi si compilano dal codice sorgente.
- **File su Linux.** La copia e il trascinamento dei file non sono ancora supportati su Linux, e la copia dei file da e verso Windows è una novità e richiede ulteriori test.
- **Un computer principale Linux sotto X11.** Sotto X11, un computer Linux può essere controllato ma non può controllare altri computer. La disposizione di più computer non è stata testata su Linux.
- **Più del solo testo semplice negli appunti.** Immagini e testo formattato non vengono sincronizzati.
- **Aggiornamenti automatici.** RoamKey non si aggiorna da solo. Le nuove versioni si installano a mano.
- **Telefoni e tablet.** Non esiste una versione per telefoni o tablet.
- **Uso fuori dalla rete locale.** RoamKey funziona solo sulla rete locale.

Un problema noto: su Windows, un comando inviato con `roamkey cli` può andare perso.

## Provalo

[Scarica RoamKey](/download/), installalo su due computer e spingi il puntatore oltre il bordo. Usalo solo su una rete di cui ti fidi e aggiungi solo i computer che riconosci. Se qualcosa non funziona, [apri una segnalazione su GitHub](https://github.com/xanto-ai/roamkey/issues). Le segnalazioni dai desktop Windows e Linux sono ora le più utili.
