---
title: RoamKey e Deskflow a confronto
description: RoamKey e Deskflow sono entrambi gratuiti e open source. Questa pagina confronta sistemi, appunti, cifratura, configurazione e manutenzione, con le fonti per Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey e Deskflow sono entrambi programmi gratuiti e open source che condividono una tastiera e un mouse, e Deskflow, come RoamKey, cifra la connessione per impostazione predefinita[^dreadme]. La differenza principale è tra copertura e configurazione. Deskflow elenca più sistemi, compresi FreeBSD e i Mac Intel, e dichiara la compatibilità di rete con Input Leap, Barrier e Synergy 1[^dreadme]. RoamKey trova da solo gli altri computer e ha installer firmati per macOS e Windows. Deskflow è per chi ha bisogno di quei sistemi o di quella compatibilità. RoamKey è per chi ha Mac, PC Windows e desktop Linux Wayland e non vuole digitare indirizzi.

![RoamKey: Il puntatore passa da un Mac a un computer Windows, lì si digita del testo con la stessa tastiera e il puntatore torna indietro](/media/mac-windows.webp)

## A confronto

| | RoamKey | Deskflow |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. Nessun livello a pagamento. | Gratuito e open source, con licenza GPL-2.0 con un’eccezione OpenSSL[^dreadme]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente: GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots. Sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | Windows 10 v1809 o successivo. macOS 13 o successivo per le build del progetto per Apple silicon; macOS 12 o successivo per i Mac Intel o le build locali. Linux richiede libei 1.3+ e libportal 0.8+ per il server e il client, e Qt 6.7+ per l’interfaccia; per i sistemi che non lo soddisfano, il README suggerisce Flatpak. FreeBSD è supportato ufficialmente. Wayland è supportato, con la nota “Some features may be unavailable or broken on Wayland”[^dreadme]. |
| Account o hardware speciale | Nessun account. Il computer principale è quello con la tastiera e il mouse collegati. | Non verificato. Le pagine che abbiamo letto non menzionano né un account né hardware speciale. |
| Appunti e file | Testo semplice, fino a 4 KiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | La condivisione degli appunti è supportata[^dreadme]. Un’impostazione limita la dimensione degli appunti, in megabyte, e un’altra disattiva la condivisione degli appunti[^dconfig]. Le note della v1.27.0 elencano il supporto degli appunti per Wayland[^d127]. Quali formati, come testo e immagini: Non verificato. Copia o trascinamento di file: Non verificato. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. Ogni computer ha il proprio certificato. | La cifratura TLS è attiva per impostazione predefinita[^dreadme]. L’impostazione `tlsEnabled` ha il valore predefinito `true`[^dconfig]. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; fai clic su **Consenti** su ciascuno. Gli installer sono firmati e l’app per macOS è notarizzata da Apple. | Un’interfaccia e un file di configurazione in testo semplice; al client vengono forniti l’indirizzo IP o il nome host del server[^dconfig]. Nessun rilevamento automatico, e il progetto non intende svilupparne uno, secondo una pagina del wiki contrassegnata come accurata a ottobre 2024[^forks]. Può essere eseguito dalla riga di comando senza l’interfaccia[^dwiki]. Il README dice che macOS segnala le app non firmate come danneggiate, perché il progetto non usa un certificato Apple per la notarizzazione, e che Windows richiede l’installazione separata del Microsoft Visual C++ Redistributable[^dreadme]. Disposizione dei computer trascinandoli: Non verificato. |
| Manutenzione | Versione 0.19.0, rilasciata il 22/12/2026, è la prima versione pubblica. RoamKey non si aggiorna da solo. | Ultima versione v1.27.0, pubblicata il 01/10/2026[^dlatest]. Una build continua di pre-rilascio, “Continuous v1.27.0.38”, è datata 23/12/2026[^dreleases]. Il repository non è archiviato e il suo ultimo push è del 23/12/2026[^drepo]. |

## Quando Deskflow è la scelta migliore

- **Ti serve un sistema che RoamKey non copre.** Deskflow nomina Windows, macOS, Linux e i sistemi derivati da BSD, supporta ufficialmente FreeBSD e supporta i Mac Intel da macOS 12[^dreadme]. RoamKey ha installer solo per i Mac con Apple silicon e per Windows a 64 bit.
- **Alcuni dei tuoi computer usano già un programma affine.** Deskflow dalla v1.17.0.96 è compatibile in rete con Input Leap, Barrier e Synergy 1; Synergy 3 non è ancora compatibile[^dreadme]. Con RoamKey, ogni computer deve usare RoamKey.
- **Non vuoi compilare dal codice sorgente su Linux.** Per i sistemi Linux che non soddisfano i suoi requisiti sulle librerie, il README di Deskflow suggerisce il Flatpak[^dreadme]. RoamKey non ha ancora un pacchetto Linux.
- **Vuoi impostare tu il limite degli appunti.** Deskflow ha un’impostazione per il limite di dimensione degli appunti, contato in megabyte[^dconfig]. In RoamKey il limite per il testo è 4 KiB per copia, e il testo più lungo non viene inviato.
- **Apprezzi una lunga storia.** Deskflow nacque come Synergy nel 2001 per opera di Chris Schoeneman[^dreadme]. È il progetto upstream ufficiale di Synergy, che lo sostiene contribuendo con codice e con supporto finanziario[^drel].

## Quando RoamKey è la scelta migliore

- **Non vuoi digitare indirizzi.** In RoamKey il computer principale trova da solo gli altri computer sulla rete locale, e un nuovo computer non riceve nulla finché non fai clic su **Consenti**. Secondo il suo wiki, Deskflow non ha un rilevamento automatico[^forks].
- **Vuoi installer che si aprono senza passaggi aggiuntivi.** L’app RoamKey per macOS è firmata con un Developer ID e notarizzata da Apple, e l’installer per Windows è firmato e non richiede i diritti di amministratore. Per Deskflow, vedi le note sulla notarizzazione e sul Visual C++ Redistributable nel suo README[^dreadme].
- **I tuoi desktop Linux usano Wayland.** RoamKey può controllare ed essere controllato sotto Wayland su GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots, e lì il testo degli appunti funziona. Il README di Deskflow dice che Wayland è supportato e che alcune funzioni possono non essere disponibili o non funzionare su Wayland[^dreadme]. RoamKey ha limiti propri su Linux: ancora nessuna copia di file, e la disposizione di più computer non è stata testata lì.

![RoamKey: La finestra del computer principale con un computer connesso e due nuovi nell’elenco sotto, ciascuno con un pulsante “Ignora” e un pulsante “Consenti”](/media/window-allow.en.webp)

## Come passare

Deskflow si configura con un server e dei client, e a ogni client viene dato l’indirizzo del server[^dconfig]. RoamKey non ha indirizzi da inserire: scegli il computer principale, cioè il computer con la tastiera e il mouse, e lui trova gli altri.

1. Installa RoamKey su ogni computer, dalla [pagina di download](/download/) o, su Linux, [compilandolo dal codice sorgente](/docs/building-from-source/).
2. Segui [Per iniziare](/docs/getting-started/): **Usa come computer principale**, poi **Consenti**.

Se un computer non viene trovato, RoamKey può anche aggiungerlo tramite indirizzo IP; vedi [Aggiungere un computer](/docs/adding-a-computer/). Gli altri programmi sono nella [panoramica](/compare/software-kvm-overview/).

[^dreadme]: Repository di Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository di Deskflow, documentazione della configurazione, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, note di rilascio della v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki di Deskflow, “Project Forks”, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki di Deskflow, home page, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki di Deskflow, “Relationship with Synergy”, <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Interfaccia di GitHub, ultima versione di Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Interfaccia di GitHub, versioni di Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Interfaccia di GitHub, repository di Deskflow, <https://api.github.com/repos/deskflow/deskflow>.
