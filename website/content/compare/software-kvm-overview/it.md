---
title: "I programmi KVM software a confronto: RoamKey e altri nove"
description: Una tabella per RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control e ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa panoramica accanto al logo di RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Questa pagina tratta dieci modi per far funzionare una tastiera e un mouse su più computer. Si differenziano per i sistemi su cui funzionano, per il costo e per come si configurano. La tabella li mette uno accanto all’altro, e la sezione successiva dice quale si adatta a quale scrivania. Ogni affermazione su un programma diverso da RoamKey ha una fonte nelle note, letta il 24/12/2026. Dove la pagina di un produttore non rispondeva a una domanda, la tabella dice “Non verificato”.

![RoamKey: Tre computer con tre tastiere e tre mouse; due dei set lasciano la scrivania, e uno basta per tutti e tre i computer](/media/one-desk.webp)

## Tutti i programmi in una tabella

Ogni nome porta a una pagina con il confronto completo.

| Programma | Prezzo e licenza | Sistemi operativi | Account o hardware speciale | Appunti e file | Cifratura | Configurazione | Manutenzione |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Gratuito; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; sotto X11 solo controllato) | Nessun account | Testo fino a 100 MiB per copia; file su macOS e Windows; niente immagini | Sempre attiva | Trovati automaticamente, poi trascinati al loro posto | 0.19.2, 25/12/2026[^rk] |
| [Synergy](/compare/synergy/) | A pagamento, per prodotto e livello; Synergy 3 da $49 a $69, pagamento unico, in dollari statunitensi come indicato il 24/12/2026; il 25/12/2026 ad alcuni visitatori veniva offerto anche un abbonamento a $5 al mese[^spurchase] | Windows, macOS, Linux[^sfeatures] | Licenza personale attivata al primo avvio del programma[^spurchase]; nessuna attivazione in Synergy 4 Dragon durante l’accesso anticipato[^sfeatures] | Testo e immagini; trasferimento di file solo in Synergy 4 Dragon Plus e Max[^sfeatures] | TLS dipende dal livello; non in Synergy 1 Basic e Synergy 3 Lite[^sfeatures] | Rilevamento automatico in Synergy 3 e Synergy 4 Dragon; un indirizzo IP in Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Gratuito; GPL-2.0 con un’eccezione OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Non verificato | Condivisione degli appunti[^dreadme]; file: Non verificato | TLS, attiva per impostazione predefinita[^dreadme] | Indirizzo del server inserito sul client[^dconfig]; nessun rilevamento automatico[^dforks] | v1.27.0, 01/10/2026[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Gratuito; GNU GPL versione 2 con un’esenzione OpenSSL[^illicense] | Windows 10 e 11, macOS 10.12 e successivi, Linux, FreeBSD, OpenBSD[^ilreadme] | Non verificato | Condivisione degli appunti, non su Linux con Wayland[^ilreadme] | Non verificato | Schermi trascinati su una griglia; indirizzo del server sul client[^ilreadme] | Repository archiviato il 26/07/2026[^ilreadme]; v3.0.3, 13/06/2025[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Gratuito; GNU GPL versione 2 con un’eccezione OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 e 11, macOS, Linux, FreeBSD, OpenBSD; senza Wayland[^breadme] | Non verificato | Condivisione degli appunti[^breadme] | L’impostazione predefinita sulla riga di comando dalla v2.4.0[^b240] | Schermi trascinati su una griglia; indirizzo del server sul client[^breadme] | Non più mantenuto, dicono le note della v2.4.0[^b240]; v2.4.0, 01/11/2021[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Gratuito; GNU GPL versione 3[^lmlicense] | Linux (GNOME, KDE Plasma, compositor basati su wlroots), Windows, macOS; X11 solo sul lato ricevente[^lmreadme] | Account: Non verificato | Appunti non ancora supportati[^lmreadme] | Tutto il traffico, con DTLS[^lmreadme] | Nome host inserito, impronta autorizzata[^lmreadme] | v0.12.0, 24/12/2026[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Gratuito, parte di Microsoft PowerToys[^pt]; licenza MIT[^ptlicense] | Windows 11, o Windows 10 versione 2004 o successiva; i requisiti elencano solo Windows[^ptinstall] | Account: Non verificato; fino a 4 computer[^mwb] | Appunti; un file alla volta, fino a 100 MB[^mwb] | Non verificato | Nome del computer e chiave di sicurezza inseriti a mano[^mwb] | PowerToys v0.103.3551, 22/12/2026[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Prezzo: Non verificato; richiede un mouse Logitech compatibile con Flow[^flow] | Windows 10 e successivi, macOS 14 e successivi[^flow]; niente Linux[^lplus] | Mouse Logitech supportato da Flow[^flow]; fino a 3 computer[^lplus] | Testo, immagini e file con copia e incolla[^flow] | Cifrato, dice un articolo sul precedente software Logitech Options[^lold]; per Logi Options+: Non verificato | I computer abbinati allo stesso mouse vengono trovati automaticamente, dice lo stesso articolo[^lold] | Versione: Non verificato; articolo di supporto modificato il 26/11/2026[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Parte di macOS e iPadOS; la pagina di supporto non menziona un prezzo[^uc] | macOS Monterey 12.4 o successivo, iPadOS 15.4 o successivo; solo Mac e iPad[^uc] | Lo stesso Apple Account su ogni dispositivo; fino a 3 dispositivi[^uc] | Copia di contenuti; trascinamento tra dispositivi[^uc] | Non verificato | Spingere il puntatore oltre il bordo dello schermo[^uc] | Una funzione di sistema; la pagina di supporto non le dà un numero di versione proprio[^uc] |
| [ShareMouse](/compare/sharemouse/) | Edizione gratuita per uso personale[^smhome]; edizioni a pagamento Standard e Professional[^smshop], prezzi: Non verificato | Windows 10/11, macOS 14-15, 26-27[^smdl]; niente Linux[^smfaq] | Account: Non verificato; 2 computer, o fino a 9 in Professional[^smshop] | Edizioni a pagamento: testo formattato, bitmap, file e cartelle[^smfeatures]; edizione gratuita: nessuno[^smshop] | AES 128 una volta impostata una password[^smnet]; solo edizioni a pagamento[^smshop] | Le altre installazioni sulla rete locale vengono aggiunte automaticamente[^smnet] | 7.0.33, rilasciata il 12/15/2026[^smdl] |

I prezzi sono stati letti da una rete negli Stati Uniti e possono differire in altre regioni. Synergy esiste in tre prodotti con livelli[^sfeatures] e ShareMouse in tre edizioni[^smshop], quindi una cella non può contenere ogni caso; le pagine collegate indicano il prodotto, il livello o l’edizione per ogni affermazione.

## Quale per chi

- **Solo Mac e iPad, su un solo Apple Account, tre dispositivi o meno:** Universal Control. Fa parte di macOS e iPadOS e supporta gli iPad[^uc].
- **Solo PC Windows, quattro o meno:** Mouse Without Borders, che fa parte di Microsoft PowerToys[^mwb].
- **Un mouse e una tastiera Logitech supportati da Flow, su Windows e macOS:** Logitech Flow, una funzione dell’app Logi Options+[^flow].
- **Un’azienda con assistenza clienti, o licenze aziendali con supporto prioritario e aiuto per installarlo su molti computer:** Synergy[^sdeskflow].
- **Gratuito e open source su molti sistemi, compresi FreeBSD e i Mac Intel, o computer che usano già un programma affine:** Deskflow, che è compatibile in rete con Input Leap, Barrier e Synergy 1[^dreadme].
- **Linux con un pacchetto della tua distribuzione, e nessun bisogno di appunti condivisi:** Lan Mouse[^lmreadme].
- **Windows e macOS con testo formattato e immagini negli appunti, e un’edizione a pagamento è accettabile:** ShareMouse[^smfeatures].
- **Input Leap o Barrier è già installato e fa ciò che ti serve:** puoi restare con quello, ma leggi prima l’avviso di archiviazione di Input Leap[^ilreadme] e la nota di manutenzione di Barrier[^b240].
- **Mac, PC Windows e desktop Linux Wayland insieme, gratuito, con una cifratura sempre attiva e nessun indirizzo da digitare:** RoamKey.

![RoamKey: La finestra del computer principale con un Mac al centro e quattro computer connessi intorno: due con Windows, uno con Linux e un altro Mac](/media/window-cross.en.webp)

## Dove RoamKey non è la scelta giusta

RoamKey non si adatta a ogni scrivania, ed è meglio saperlo prima di installarlo.

- Non esiste una versione per telefoni o tablet.
- Immagini e testo formattato non vengono sincronizzati; gli appunti trasportano testo semplice e file.
- Sotto X11, un computer Linux può essere controllato ma non può essere il computer principale.
- Non esistono ancora un pacchetto Linux né un installer per i Mac Intel; entrambi si compilano dal codice sorgente.
- La copia dei file non è ancora supportata su Linux e su Windows è una novità e richiede ulteriori test.
- RoamKey non si aggiorna da solo.

[Supporto dei sistemi operativi](/docs/os-support/) ha l’elenco completo. Se l’idea stessa ti è nuova, parti da [Cos’è un KVM software?](/guides/what-is-a-software-kvm/). Per provare RoamKey, vai alla [pagina di download](/download/).

[^rk]: README di RoamKey per la versione 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; la data di rilascio è nella pagina del rilascio, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Sito web di Synergy, pagina di acquisto, <https://symless.com/synergy/purchase>.
[^sfeatures]: Sito web di Synergy, funzioni per prodotto e livello, <https://symless.com/synergy/features>.
[^sdownload]: Sito web di Synergy, pagina di download, <https://symless.com/synergy/download>.
[^sdeskflow]: Sito web di Synergy, pagina su Synergy e Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Repository di Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository di Deskflow, documentazione della configurazione, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki di Deskflow, “Project Forks”, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Interfaccia di GitHub, ultima versione di Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Repository di Input Leap, README e avviso di archiviazione, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository di Input Leap, file della licenza, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Interfaccia di GitHub, ultima versione di Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Repository di Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository di Barrier, file della licenza, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, note di rilascio della v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interfaccia di GitHub, ultima versione di Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Repository di Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository di Lan Mouse, file della licenza, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Interfaccia di GitHub, ultima versione di Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installazione di PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository di PowerToys, file della licenza, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interfaccia di GitHub, ultima versione di PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, pagina del prodotto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, articolo su Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, articolo “Logitech Flow” sul precedente software Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, l’articolo su Logi Options+ tramite l’interfaccia del centro assistenza, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, articolo 102459 su Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Sito web di ShareMouse, home page, <https://www.sharemouse.com/>.
[^smshop]: Sito web di ShareMouse, pagina del negozio con la tabella delle edizioni, <https://www.sharemouse.com/shop/>.
[^smdl]: Sito web di ShareMouse, pagina di download, <https://www.sharemouse.com/download/>.
[^smfaq]: Sito web di ShareMouse, domande frequenti, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Sito web di ShareMouse, funzioni, <https://www.sharemouse.com/features/>.
[^smnet]: Documentazione di ShareMouse, impostazioni di rete, <https://www.sharemouse.com/doc/settings/network/>.
