---
title: "Mouse Without Borders e un Mac: come si confronta RoamKey"
description: Mouse Without Borders fa parte di PowerToys, i cui requisiti elencano solo Windows. Come si confronta con RoamKey su macOS, Windows e Linux, con le fonti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders è uno strumento di Microsoft PowerToys, un insieme di utilità gratuite e open source di Microsoft[^pt]. Controlla fino a quattro computer con una tastiera e un mouse[^mwb], e i requisiti di sistema di PowerToys elencano solo Windows[^ptinstall]. RoamKey funziona su macOS, Windows e Linux. Se ogni computer sulla scrivania usa Windows e sono quattro o meno, Mouse Without Borders è adatto[^mwb]. RoamKey è per le scrivanie che hanno anche un Mac o un computer Linux, o più di quattro computer.

![RoamKey: Il puntatore passa da un Mac a un computer Windows, lì si digita del testo con la stessa tastiera e il puntatore torna indietro](/media/mac-windows.webp)

## A confronto

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Prezzo e licenza | Gratuito. GPL-3.0-or-later. | Gratuito e open source, come parte di Microsoft PowerToys[^pt]. PowerToys ha la licenza MIT[^ptlicense]. |
| Sistemi operativi | Installer per macOS 15 o successivo su Apple silicon e per Windows 10 o successivo a 64 bit. Linux si compila dal codice sorgente, per i desktop Wayland; sotto X11 un computer Linux può essere controllato ma non può controllare altri computer. | Windows 11, o Windows 10 versione 2004 (20H1, build 19041) o successiva, su un processore x64 o ARM64. I requisiti elencano solo Windows; la pagina non menziona macOS né Linux[^ptinstall]. |
| Account o hardware speciale | Nessun account. Il computer principale è quello con la tastiera e il mouse collegati. Nessun limite al numero di computer. | Se serva un account: Non verificato; la pagina non ne menziona nessuno. Due computer vengono collegati con una chiave di sicurezza: viene generata su un computer e inserita sull’altro, insieme al nome del primo computer. Fino a quattro computer[^mwb]. |
| Appunti e file | Testo semplice, fino a 100 MiB per copia. File e cartelle di qualsiasi dimensione su macOS e Windows (una novità su Windows, richiede ulteriori test; non ancora su Linux). Immagini e testo formattato non vengono sincronizzati. | Gli appunti sono condivisi e i file vengono trasferiti tra le macchine. I file vengono copiati tramite gli appunti, con un limite di 100 MB. Copia e incolla funziona con un solo file, e lo stesso vale per il trascinamento, che non funziona con i file di rete. Cartelle e più file vanno prima messi in un file zip[^mwb]. Immagini tramite gli appunti: Non verificato. |
| Cifratura | Sempre attiva: DTLS per gli input di tastiera e mouse, TLS per i file. | Non verificato. La documentazione descrive una chiave di sicurezza e non dice se la connessione è cifrata[^mwb]. |
| Configurazione | Apri RoamKey su ogni computer e fai clic su **Usa come computer principale** su quello con la tastiera e il mouse. Gli altri vengono trovati da soli; trascina ciascuno nella disposizione, nel punto in cui si trova sulla tua scrivania. | Nelle impostazioni di PowerToys. Inserisci a mano il nome dell’altro computer e la chiave di sicurezza, poi trascini le icone dei dispositivi in ordine; la disposizione è una riga o una griglia 2 per 2. Può essere installato come servizio per controllare anche la schermata di blocco e i programmi eseguiti con diritti elevati; Microsoft avverte che questo comporta un rischio di sicurezza aggiuntivo[^mwb]. Rilevamento automatico: Non verificato. |
| Manutenzione | Versione 0.19.2, rilasciata il 25/12/2026. La prima versione pubblica è stata la 0.19.0, il 22/12/2026. RoamKey non si aggiorna da solo. | L’ultima versione di PowerToys è “Release v0.103.3551”, pubblicata il 22/12/2026[^ptlatest]. Il repository non è archiviato e il suo ultimo push è del 24/12/2026[^ptrepo]. La pagina della documentazione è stata aggiornata per l’ultima volta il 13/06/2026[^mwb]. |

## Quando Mouse Without Borders è la scelta migliore

- **Ogni computer usa Windows.** Mouse Without Borders viene da Microsoft, non costa nulla e fa parte di PowerToys[^pt].
- **Vuoi scrivere su tutti i computer insieme.** Una scorciatoia invia lo stesso input a ogni computer, e un’altra scorciatoia li blocca tutti[^mwb].
- **Ti servono la schermata di blocco o i programmi con diritti elevati.** Installato come servizio, Mouse Without Borders controlla la schermata di blocco e i programmi eseguiti con diritti elevati[^mwb].
- **Hai un PC Windows con un processore ARM64.** PowerToys elenca x64 e ARM64[^ptinstall]. L’installer di RoamKey per Windows è una build x64.
- **Resti entro quattro computer e un file alla volta.** Entro questi limiti, gli appunti e i singoli file fino a 100 MB sono coperti[^mwb].

## Quando RoamKey è la scelta migliore

- **Sulla scrivania c’è un Mac o un computer Linux.** RoamKey ha installer per macOS e Windows e si compila dal codice sorgente su Linux. Una tastiera e un mouse funzionano così su tutti e tre i sistemi. La guida [Condividere una tastiera e un mouse tra Mac e Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) mostra la configurazione.
- **Hai più di quattro computer.** RoamKey non ha un limite al numero di computer. Li disponi su un’area di disposizione, su qualsiasi lato, e il puntatore può attraversarne diversi di seguito.
- **Copi cartelle o molti file.** Tra macOS e Windows, RoamKey copia un file o molti, e intere cartelle, di qualsiasi dimensione; vengono inviati quando incolli. Su Windows è una novità e richiede ulteriori test. Vedi [Copiare i file](/docs/copying-files/).
- **Vuoi sapere che la connessione è cifrata.** RoamKey cifra sempre gli input di tastiera e mouse con DTLS e i file con TLS, e ogni computer ha il proprio certificato.
- **Non vuoi digitare nomi e chiavi.** Il computer principale trova da solo gli altri computer sulla rete locale, e un nuovo computer non riceve nulla finché non lo trascini nella disposizione.

RoamKey ha limiti propri: immagini e testo formattato non vengono sincronizzati, e la copia dei file da e verso Windows è una novità.

## Come passare

Se ogni computer usa Windows e la configurazione attuale fa ciò che ti serve, non c’è bisogno di cambiare. Quando un Mac si aggiunge alla scrivania, RoamKey va su ogni computer, compresi i PC Windows.

1. Scarica gli installer dalla [pagina di download](/download/). L’installer per Windows non richiede i diritti di amministratore. Al primo avvio, se Windows Firewall non ha ancora una regola per RoamKey, RoamKey chiede una sola volta la conferma dell’amministratore e ne aggiunge una.
2. Fai clic su **Usa come computer principale** sul computer con la tastiera e il mouse, poi trascina ciascuno degli altri nella disposizione. Su un Mac, macOS ti chiede prima di consentire Accessibilità e Monitoraggio input.

![RoamKey: La finestra del computer principale con un computer connesso nell’area di disposizione e, sotto, le schede di due nuovi computer in attesa di essere aggiunti](/media/window-allow.en.webp)

[Per iniziare](/docs/getting-started/) ha ogni passo, e la [panoramica](/compare/software-kvm-overview/) elenca gli altri programmi.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installazione di PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository di PowerToys, file della licenza, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interfaccia di GitHub, ultima versione di PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Interfaccia di GitHub, repository di PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
