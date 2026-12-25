---
title: RoamKey e Synergy a confronto
description: In cosa differiscono RoamKey e Synergy per prezzo, licenza, sistemi, appunti, file, cifratura e configurazione, con una fonte per ogni affermazione su Synergy.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy è un programma commerciale che condivide una tastiera e un mouse tra computer. Viene venduto come tre prodotti, Synergy 1, Synergy 3 e Synergy 4 Dragon, e ognuno ha dei livelli che stabiliscono il numero di computer e alcune funzioni[^features]. RoamKey è software libero con un solo download e nessun livello. Synergy è per chi vuole un’azienda che testa ogni versione e offre assistenza clienti, o che usa una distribuzione Linux a supporto a lungo termine[^sdeskflow]. RoamKey è per chi vuole un programma gratuito e open source per Mac, PC Windows e desktop Linux Wayland, con una cifratura sempre attiva.

Una nota sui nomi: l’azienda si è chiamata Symless per alcuni anni e a luglio 2026 ha ripreso il nome Synergy[^about]. Il sito web è ancora symless.com, e il suo piè di pagina nomina Synergy App Ltd[^shome]. La pagina di download indica il terzo prodotto come “Synergy 4 Dragon Beta”[^sdownload].

![RoamKey: Tre computer con tre tastiere e tre mouse; due dei set lasciano la scrivania, e uno basta per tutti e tre i computer](/media/one-desk.webp)

## A confronto

| | RoamKey | Synergy |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. Nessun livello a pagamento e nessun limite al numero di computer. | A pagamento. Una licenza personale è un pagamento unico[^purchase]. Prezzi indicati il 24/12/2026 a un visitatore dagli Stati Uniti, in dollari statunitensi: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Il 25/12/2026 la pagina offriva ad alcuni visitatori anche un abbonamento a $5 al mese che copre tutti i prodotti Synergy[^purchase]. Prezzi di Synergy 4 Dragon: Non verificato. La pagina sceglie la valuta in base al paese del visitatore, quindi i prezzi cambiano per regione[^purchase]. Il livello stabilisce il numero di computer: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licenza: Synergy dichiara che Synergy 1, e il Core dentro Synergy 3 e Synergy 4, sono sotto la GPL 2.0[^sdeskflow]; il wiki di Deskflow, in un elenco contrassegnato come accurato a ottobre 2024, indica Synergy 3 come proprietario[^forks]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente: GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots. Sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | Windows 10 e successivi: x64 e Arm per Synergy 1, x64 per Synergy 3 e Synergy 4 Dragon. macOS 12 e successivi su Apple silicon e Intel per tutti e tre. Linux: Synergy 1 elenca la gamma più ampia, tra cui Rocky 8 e Ubuntu 22.04, su x64 e Arm; Synergy 3 elenca deb, rpm, Arch e Flatpak, su x64 e Arm; Synergy 4 Dragon elenca Debian 13, Fedora 43 e successive, Ubuntu 26.04 e Arch, su x64[^features]. Tutti e tre funzionano su Wayland e su X11[^sdeskflow]. La pagina di acquisto nomina anche Raspberry Pi OS[^purchase]. |
| Account o hardware speciale | Nessun account e nessuna chiave di licenza. Il computer principale è quello con la tastiera e il mouse collegati, e i computer sono sulla stessa rete locale. | I requisiti di sistema nella pagina di acquisto: i computer sono sulla stessa rete e ognuno ha il proprio schermo. Una connessione a internet non è necessaria per l’uso. Una licenza personale viene attivata la prima volta che il programma si avvia come server o come client; per le reti offline l’account offre una chiave seriale offline[^purchase]. Synergy 4 Dragon è in accesso anticipato e in questo periodo non ha attivazione[^features]. La pagina di download ha un accesso per scoprire quale prodotto possiedi[^sdownload]. Se per usare il programma si debba aver effettuato l’accesso: Non verificato. |
| Appunti e file | Testo semplice, fino a 100 MiB per copia. File e cartelle su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | Testo e immagini si copiano e incollano in ogni livello di tutti e tre i prodotti. Trasferimento di file: nessuno in Synergy 1 e Synergy 3; in Synergy 4 Dragon solo nei livelli Plus e Max[^features]. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. Ogni computer ha il proprio certificato. | Dipende dal prodotto e dal livello. TLS è in Synergy 1 Pro, in Synergy 3 Plus e Max e in ogni livello di Synergy 4 Dragon, dove è attivo per impostazione predefinita. Synergy 1 Basic e Synergy 3 Lite non lo includono[^features]. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; trascina ciascuno nella disposizione, nel punto in cui si trova sulla tua scrivania. | Synergy 1 non ha un rilevamento automatico: inserisci un indirizzo IP. Synergy 3 e Synergy 4 Dragon trovano i computer automaticamente[^features]. Se i computer si dispongano trascinandoli nell’interfaccia: Non verificato. |
| Manutenzione | Versione 0.19.2, rilasciata il 25/12/2026. La prima versione pubblica è stata la 0.19.0, il 22/12/2026. RoamKey non si aggiorna da solo: le nuove versioni si installano a mano. | La pagina di download mostrava il 24/12/2026: Synergy 1 v1.22.5 (December 16, 2026), Synergy 3 v3.9.1 (October 29, 2026), Synergy 4 Dragon Beta v4.2.0 (December 21, 2026)[^sdownload]. Synergy dichiara che tutti e tre sono sviluppati e ricevono nuove funzioni e correzioni[^sdeskflow]. |

## Quando Synergy è la scelta migliore

- **Vuoi un’azienda dietro il programma.** Synergy si descrive come il prodotto commerciale costruito su Deskflow, il progetto open source. L’azienda testa le versioni prima di pubblicarle e offre assistenza clienti, e le sue licenze aziendali aggiungono supporto prioritario, impostazioni bloccate e aiuto per installarlo su molti computer[^sdeskflow]. Per RoamKey, errori e domande vanno all’elenco delle segnalazioni su GitHub.
- **Usi una distribuzione Linux a supporto a lungo termine.** Synergy 1 supporta distribuzioni di questo tipo, per esempio Ubuntu 22.04 e Rocky Linux 8[^sdeskflow]. RoamKey non ha ancora un pacchetto Linux e si compila dal codice sorgente.
- **I tuoi computer Linux usano X11.** Synergy dichiara che tutti e tre i prodotti funzionano su X11 oltre che su Wayland[^sdeskflow]. Con RoamKey, un computer Linux sotto X11 può solo essere controllato.
- **Hai un Mac Intel o un macOS più vecchio.** Synergy elenca macOS 12 e successivi, su Apple silicon e su Intel[^features]. L’installer di RoamKey richiede Apple silicon e macOS 15 o successivo; su un Mac Intel, RoamKey si compila dal codice sorgente.
- **Copi immagini tra computer.** Ogni livello di Synergy copia e incolla testo e immagini[^features]. RoamKey sincronizza testo semplice e file, non immagini.
- **Vuoi provarlo prima e pagare una volta sola.** Le licenze personali sono un pagamento unico, con una prova gratuita di 30 giorni che non richiede carta e un rimborso entro 30 giorni[^purchase].
- **Apprezzi una lunga storia.** Synergy è stato rilasciato per la prima volta nel 2001 e l’azienda lo ha rilevato nel 2008[^about].

## Quando RoamKey è la scelta migliore

- **Non vuoi pagare né scegliere un livello.** RoamKey è gratuito e ogni funzione è nell’unico download: cifratura, sincronizzazione degli appunti, copia dei file e un numero qualsiasi di computer. In Synergy il livello decide il numero di computer e, in Synergy 1 e Synergy 3, se TLS è incluso[^features].
- **Copi file tra un Mac e un PC Windows.** RoamKey copia file e cartelle tra macOS e Windows con copia e incolla; su Windows è una novità e richiede ulteriori test. Synergy 1 e Synergy 3 non elencano nessun trasferimento di file[^features]. Vedi [Copiare i file](/docs/copying-files/).
- **Non vuoi un account né un’attivazione.** RoamKey non ha nulla a cui accedere e nulla da attivare. Una licenza personale di Synergy 1 o di Synergy 3 viene attivata al primo avvio del programma[^purchase]; Synergy 4 Dragon non ha attivazione durante l’accesso anticipato[^features].
- **La tua azienda paga il software.** RoamKey ha una sola licenza per tutti e nessuna edizione aziendale separata. Per Synergy, la pagina di acquisto dice che serve una licenza Business quando un’azienda paga Synergy, lo rimborsa, lo distribuisce o lo gestisce, e che una licenza personale è quella giusta quando paghi con i tuoi soldi, anche se usi Synergy per lavoro[^purchase].

RoamKey ha anche limiti che qui contano. La versione 0.19.0 è la sua prima versione pubblica, immagini e testo formattato non vengono sincronizzati e su Linux non esistono ancora un pacchetto né la copia dei file. L’elenco completo è in [Supporto dei sistemi operativi](/docs/os-support/).

## Come passare

1. Installa RoamKey su ogni computer che condivide la tastiera e il mouse. Gli installer sono nella [pagina di download](/download/); [Installare RoamKey](/docs/installation/) ha i dettagli.
2. Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Trascina ogni computer che riconosci nella disposizione. [Per iniziare](/docs/getting-started/) mostra ogni passo.
3. Trascina i riquadri finché non corrispondono alla tua scrivania.

![RoamKey: Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

RoamKey non richiede né una chiave di licenza né un account, quindi non c’è altro da configurare. Per confrontare con altri programmi, vedi la [panoramica dei programmi KVM software](/compare/software-kvm-overview/).

[^features]: Sito web di Synergy, funzioni per prodotto e livello, <https://symless.com/synergy/features>.
[^purchase]: Sito web di Synergy, pagina di acquisto, <https://symless.com/synergy/purchase>.
[^sdownload]: Sito web di Synergy, pagina di download, <https://symless.com/synergy/download>.
[^sdeskflow]: Sito web di Synergy, pagina su Synergy e Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Sito web di Synergy, pagina informativa, <https://symless.com/synergy/about>.
[^shome]: Sito web di Synergy, home page, <https://symless.com/synergy>.
[^forks]: Wiki di Deskflow, “Project Forks”, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
