---
title: RoamKey e Lan Mouse a confronto
description: RoamKey è una versione modificata di Mousehop, un fork di Lan Mouse. Cosa hanno in comune i due programmi, dove differiscono e quale si adatta a quale scrivania.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey e Lan Mouse hanno le stesse radici: RoamKey è una versione modificata di Mousehop, che a sua volta è un fork di lan-mouse[^roamkey]. RoamKey non è affiliato né approvato da nessuno dei due progetti e non può connettersi a essi. La differenza principale è ciò che è stato aggiunto sopra. RoamKey trova da solo i computer, ne dispone un numero qualsiasi su un’area di disposizione e sincronizza testo degli appunti e file; Lan Mouse ha pacchetti in diverse distribuzioni Linux e non supporta ancora gli appunti[^lmreadme]. Lan Mouse è per chi vuole il progetto originale, soprattutto su Linux. RoamKey è per le scrivanie miste di Mac e PC Windows che hanno bisogno anche di copia e incolla.

## Cosa hanno in comune

Entrambi sono software libero con licenza GPL, versione 3[^lmlicense]. Entrambi cifrano gli input di tastiera e mouse con DTLS, e il README di Lan Mouse riporta la stessa nota della guida di RoamKey: al momento non esistono contromisure contro gli attacchi side-channel basati sui tempi[^lmreadme]. Entrambi elencano gli stessi desktop Linux, e in entrambi un computer Linux sotto X11 può stare solo sul lato ricevente[^lmreadme]. Entrambi hanno un’interfaccia a riga di comando e una modalità in background[^lmreadme].

## A confronto

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. | Gratuito e open source. Il file della licenza è la GNU GPL versione 3[^lmlicense], e `Cargo.toml` indica `GPL-3.0-or-later`[^lmcargo]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente: GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots. Sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | GNOME >= 45; KDE Plasma >= 6.1; la maggior parte dei compositor basati su wlroots, tra cui Sway (>= 1.8), Hyprland e Wayfire; Windows; macOS. X11 ha solo l’emulazione degli input, quindi può stare solo sul lato ricevente. Il README dice che l’app per macOS non è notarizzata da Apple. Nomina anche un’app proof-of-concept per Android e iOS di un altro autore, che può essere usata come telecomando[^lmreadme]. Versioni minime di Windows e macOS: Non verificato. |
| Account o hardware speciale | Nessun account. Il computer principale è quello con la tastiera e il mouse collegati. | Se serva un account: Non verificato. Una connessione si imposta autorizzando l’impronta del certificato dell’altro computer, con **Authorize** nell’interfaccia[^lmreadme]. |
| Appunti e file | Testo semplice, fino a 4 KiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | Gli appunti non sono ancora supportati: “Clipboard support” è una voce aperta della tabella di marcia nel README[^lmreadme]. Trasferimento di file: Non verificato; il README non lo menziona. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | Tutto il traffico di rete è cifrato, con l’implementazione DTLS di WebRTC.rs[^lmreadme]. |
| Configurazione | Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse. Gli altri vengono trovati da soli; fai clic su **Consenti** su ciascuno. Trascina i riquadri su qualsiasi lato, in qualsiasi numero. Aggiungere un computer tramite indirizzo IP è la soluzione di riserva. | Nell’interfaccia, fai clic su **Add** e inserisci il nome host dell’altro computer; il computer ricevente autorizza l’impronta. Un file di configurazione, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, ha le posizioni sinistra, destra, alto e basso. Ci sono un’interfaccia a riga di comando e una modalità in background, `lan-mouse daemon`. La porta UDP 4242, o quella che scegli, deve essere aperta nel firewall[^lmreadme]. Rilevamento automatico: Non verificato. |
| Manutenzione | Versione 0.19.0, rilasciata il 22/12/2026, è la prima versione pubblica. | Il 24/12/2026 alle 15:23 UTC, l’ultima versione su GitHub era la v0.11.0, pubblicata il 12/06/2026[^lmlatest]; la precedente, v0.10.0, è del 07/11/2024[^lmreleases]. Il repository ha anche un tag v0.12.0[^lmtags], su un commit del 24/12/2026, 12:48 UTC, con il messaggio “chore: Release”[^lmcommits], e crates.io mostrava 0.12.0 come ultima versione stabile[^lmcrates]. In quel momento l’elenco delle versioni su GitHub non conteneva la v0.12.0[^lmreleases]. Il repository non è archiviato e il suo ultimo push è del 24/12/2026[^lmrepo]. |

## Quando Lan Mouse è la scelta migliore

- **Vuoi un pacchetto per Linux.** Lan Mouse è nel repository ufficiale di Arch, in nixpkgs e nel repository Terra per Fedora, e su Windows si può installare con winget[^lmreadme]. RoamKey non ha ancora un pacchetto Linux e si compila dal codice sorgente.
- **Linux è il tuo sistema principale.** Lan Mouse copre molti desktop Linux, in particolare i compositor basati su wlroots come Sway e Hyprland, e il suo README descrive un servizio systemd[^lmreadme]. RoamKey elenca gli stessi desktop, ma le sue parti più recenti hanno dei limiti lì: la copia dei file non è ancora supportata su Linux e la disposizione di più computer non è stata testata su Linux.
- **Vuoi il progetto originale.** Lan Mouse è dove è iniziato questo codice, e il suo repository ha un nuovo tag, v0.12.0, su un commit del giorno in cui abbiamo controllato[^lmtags][^lmcommits]. RoamKey esiste grazie a quel lavoro.
- **Non ti servono appunti condivisi.** Se tutto ciò che vuoi è spostare il puntatore e digitare, Lan Mouse lo fa con la cifratura di tutto il traffico[^lmreadme].

## Quando RoamKey è la scelta migliore

- **Vuoi copiare e incollare tra computer.** RoamKey sincronizza il testo degli appunti, fino a 4 KiB per copia, e copia file e cartelle tra macOS e Windows. In Lan Mouse, il supporto degli appunti è ancora una voce aperta della tabella di marcia[^lmreadme].
- **Non vuoi digitare nomi host.** In RoamKey il computer principale trova da solo gli altri computer sulla rete locale, e un nuovo computer non riceve nulla finché non fai clic su **Consenti**.
- **Vuoi collocare i computer liberamente.** RoamKey ha un’area di disposizione in cui trascini i riquadri su qualsiasi lato, e il puntatore può attraversare più computer di seguito. Il file di configurazione di Lan Mouse ha quattro posizioni: sinistra, destra, alto e basso[^lmreadme].
- **Usi un Mac.** L’app RoamKey per macOS è firmata con un Developer ID e notarizzata da Apple. Il README di Lan Mouse dice che la sua app per macOS non è notarizzata[^lmreadme].
- **Vuoi l’interfaccia nella tua lingua.** RoamKey è disponibile in 18 lingue e passa dall’una all’altra senza riavvio.

## Come passare

RoamKey non può connettersi a lan-mouse, quindi ogni computer cambia nello stesso momento[^roamkey].

1. Installa RoamKey su tutti i computer: la [pagina di download](/download/) ha gli installer, e [Compilare dal codice sorgente](/docs/building-from-source/) tratta Linux.
2. Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse, poi su **Consenti** su ciascuno degli altri; vedi [Per iniziare](/docs/getting-started/).

RoamKey usa una propria porta, 4252 per impostazione predefinita: UDP per gli input e lo stesso numero su TCP per i file. Controlla la regola del firewall se ne hai creata una a mano. [RoamKey su Linux](/guides/roamkey-on-linux/) tratta Linux più in dettaglio, e la [panoramica](/compare/software-kvm-overview/) ha gli altri programmi.

[^roamkey]: README di RoamKey per la versione 0.19.0, sezione “Credits and license”, <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Repository di Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository di Lan Mouse, file della licenza, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repository di Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Interfaccia di GitHub, ultima versione di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Interfaccia di GitHub, versioni di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Interfaccia di GitHub, tag di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Interfaccia di GitHub, commit di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Interfaccia di crates.io, il crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Interfaccia di GitHub, repository di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.
