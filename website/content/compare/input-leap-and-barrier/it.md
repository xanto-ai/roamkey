---
title: RoamKey a confronto con Input Leap e Barrier
description: Input Leap è archiviato e Barrier non è più mantenuto. Cosa coprono i due programmi, con una fonte per ogni affermazione, e cosa fa di diverso RoamKey.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier e Input Leap sono programmi gratuiti e open source della stessa famiglia: Barrier è nato come fork del codice di Synergy 1.9[^breadme], e Input Leap è un fork di Barrier fatto dalle persone che mantenevano Barrier[^ilreadme]. La differenza principale rispetto a RoamKey oggi è la manutenzione. Il repository di Input Leap è stato archiviato il 26/07/2026 ed è di sola lettura[^ilreadme], e le note di Barrier v2.4.0 dicono che Barrier non è più mantenuto[^b240]. Entrambi restano un’opzione per chi li usa già o per chi ha sistemi che i programmi più recenti non coprono. RoamKey è per chi configura qualcosa di nuovo su Mac, PC Windows e desktop Linux Wayland attuali.

![RoamKey: Tre computer con tre tastiere e tre mouse; due dei set lasciano la scrivania, e uno basta per tutti e tre i computer](/media/one-desk.webp)

## A confronto

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. | Gratuito e open source. Il file della licenza è la GNU GPL versione 2 con un’esenzione che consente OpenSSL[^illicense]. | Gratuito e open source. Il file della licenza è la GNU GPL versione 2 con un’eccezione OpenSSL[^blicense]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente, per i desktop Wayland; sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | Windows 10 e 11; macOS 10.12 e successivi; Linux; FreeBSD; OpenBSD. Nessun Windows a 32 bit[^ilreadme]. Il supporto di Wayland è arrivato con la v3.0.0, con la nota che XWayland non funzionerà correttamente[^il300]. | Windows 7, 8, 8.1, 10 e 11; macOS, dove l’interfaccia richiede 10.12 Sierra o successivo; Linux; FreeBSD; OpenBSD. Nessun Windows a 32 bit. Wayland non è supportato: “As of late 2021, there is no expected completion date for Wayland support”[^breadme]. |
| Account o hardware speciale | Nessun account. Il computer principale è quello con la tastiera e il mouse collegati. | Non verificato. Le pagine che abbiamo letto non menzionano nessuno dei due. | Non verificato. Le pagine che abbiamo letto non menzionano nessuno dei due. |
| Appunti e file | Testo semplice, fino a 100 MiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | La condivisione degli appunti è supportata, ma al momento non su Linux con Wayland. Il trascinamento non funziona su Linux[^ilreadme]. La v3.0.0 ha aggiunto un limite di dimensione degli appunti e, sotto X11, la conversione quando si copiano e incollano immagini png, tiff, jpg e webp[^il300]. | La condivisione degli appunti è supportata. Il trascinamento non funziona su Linux[^breadme]. La v2.4.0 ha aggiunto `--drop-target`, che “improves drag and drop support on Windows when Barrier is being run as a portable app”[^b240]. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | Non verificato. Il README e le note di rilascio che abbiamo letto non dicono se la cifratura è attiva per impostazione predefinita. | Dalla v2.4.0 la cifratura è l’impostazione predefinita sulla riga di comando: `--enable-crypto` è diventato il valore predefinito e `--disable-crypto` la disattiva. Le connessioni SSL vengono confermate con impronte SHA256. La verifica dell’identità dei client è disattivata per impostazione predefinita[^b240]. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; trascina ciascuno nella disposizione, nel punto in cui si trova sulla tua scrivania. | Sul server, trascina un nuovo schermo sulla griglia; i nomi degli schermi devono corrispondere esattamente, maiuscole e minuscole comprese. Sul client, inserisci l’indirizzo IP del server, oppure usa Bonjour o la configurazione automatica quando richiesto. `--config` carica un file di configurazione[^ilreadme]. | Gli stessi passi: schermi trascinati su una griglia sul server, l’indirizzo IP del server o la configurazione automatica Bonjour sul client e `--config` per un file di configurazione[^breadme]. |
| Manutenzione | Versione 0.19.2, rilasciata il 25/12/2026. La prima versione pubblica è stata la 0.19.0, il 22/12/2026. | La pagina del repository dice: “This repository was archived by the owner on Jul 26, 2026. It is now read-only.”[^ilreadme] Ultima versione v3.0.3, pubblicata il 13/06/2025[^illatest]. Ultimo commit sul ramo predefinito: 27/11/2025[^ilcommits]. | Le note della v2.4.0 dicono: “Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.”[^b240] Ultima versione v2.4.0, pubblicata il 01/11/2021[^blatest]. Ultimo commit sul ramo predefinito: 04/02/2022[^bcommits]. Il repository in sé non è archiviato[^brepo]. |

## Quando Input Leap o Barrier è la scelta migliore

- **Funzionano già per te.** Se la tua configurazione funziona oggi, nulla ti obbliga a cambiare. Prima di affidarti a uno dei due per gli anni a venire, leggi l’avviso di archiviazione di Input Leap[^ilreadme] e la nota di manutenzione di Barrier[^b240] citati nella tabella.
- **Hai un sistema più vecchio.** Barrier elenca Windows 7, 8 e 8.1[^breadme], e Input Leap elenca macOS 10.12 e successivi[^ilreadme]. Gli installer di RoamKey richiedono Windows 10 o successivo a 64 bit, oppure macOS 15 o successivo su Apple silicon.
- **Usi FreeBSD o OpenBSD.** Entrambi i programmi li elencano[^ilreadme][^breadme]. RoamKey copre macOS, Windows e Linux.
- **Vuoi un pacchetto della tua distribuzione.** Il README di Barrier rimanda a un elenco di pacchetti in molte distribuzioni[^breadme]. RoamKey non ha ancora un pacchetto Linux e si compila dal codice sorgente.
- **Copi immagini sotto X11.** Input Leap v3.0.0 ha aggiunto la conversione per le immagini png, tiff, jpg e webp negli appunti sotto X11[^il300]. RoamKey sincronizza testo semplice e file, non immagini.

## Quando RoamKey è la scelta migliore

- **Vuoi un programma con una versione attuale.** RoamKey 0.19.2 è stato rilasciato il 25/12/2026. Per lo stato di Input Leap e Barrier, vedi la riga sulla manutenzione sopra[^ilreadme][^b240].
- **Il tuo desktop Linux usa Wayland.** RoamKey può controllare ed essere controllato sotto Wayland su GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots, e su Linux il testo degli appunti funziona. Barrier non supporta Wayland[^breadme], e Input Leap al momento non condivide gli appunti su Linux con Wayland[^ilreadme].
- **Non vuoi digitare nomi di schermi e indirizzi.** In RoamKey il computer principale trova da solo gli altri computer sulla rete locale. Un nuovo computer non riceve nulla finché non lo trascini nella disposizione.
- **Copi file tra un Mac e un PC Windows.** RoamKey copia file e cartelle tra macOS e Windows; su Windows è una novità e richiede ulteriori test. Vedi [Copiare i file](/docs/copying-files/).
- **Vuoi una cifratura senza interruttore.** RoamKey cifra sempre gli input di tastiera e mouse con DTLS e i file con TLS. [Cifratura](/docs/encryption/) descrive da cosa protegge.

## Come passare

Se vuoi restare vicino a ciò che hai, guarda prima Deskflow: il suo README dichiara che Deskflow dalla v1.17.0.96 è compatibile in rete con Input Leap e Barrier[^dreadme]. Vedi [RoamKey e Deskflow a confronto](/compare/deskflow/).

Con RoamKey, ogni computer deve usare RoamKey, quindi tutti i computer cambiano insieme:

1. Installa RoamKey su ogni computer dalla [pagina di download](/download/).
2. Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse, poi trascina ciascuno degli altri nella disposizione. [Per iniziare](/docs/getting-started/) ha i dettagli.

I nomi degli schermi non servono: ogni computer compare con il proprio nome. Tutti i programmi sono nella [panoramica](/compare/software-kvm-overview/).

![RoamKey: Tre computer affiancati nell’area di disposizione, ciascuno sotto il proprio nome, con il computer principale al centro](/media/window-three.en.webp)

[^ilreadme]: Repository di Input Leap, README e avviso di archiviazione, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository di Input Leap, file della licenza, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, note di rilascio della v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Interfaccia di GitHub, ultima versione di Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Interfaccia di GitHub, commit di Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Repository di Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository di Barrier, file della licenza, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, note di rilascio della v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interfaccia di GitHub, ultima versione di Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Interfaccia di GitHub, commit di Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Interfaccia di GitHub, repository di Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Repository di Deskflow, README, <https://github.com/deskflow/deskflow>.
