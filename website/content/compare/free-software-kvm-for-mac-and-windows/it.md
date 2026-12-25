---
title: "KVM software gratuiti tra un Mac e un PC Windows"
description: "Quali programmi gratuiti condividono tastiera e mouse tra un Mac e un PC Windows, che cosa copia e cifra ciascuno e quali nomi non vanno bene, con fonti."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questo confronto accanto al logo di RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] e Lan Mouse[^lmreadme] sono gratuiti, open source e funzionano sia su macOS sia su Windows. Anche ShareMouse ha un’edizione gratuita per questa coppia, per uso personale e senza appunti condivisi[^smshop]. RoamKey copia testo semplice e file tra i due computer; il suo installer per Mac richiede Apple silicon e macOS 15 o successivo. Deskflow condivide anche gli appunti e supporta pure i Mac Intel[^dreadme]. Lan Mouse non condivide ancora gli appunti[^lmreadme].

![RoamKey: Il puntatore passa da un Mac a un computer Windows, lì si digita del testo con la stessa tastiera e il puntatore torna indietro](/media/mac-windows.webp)

## I programmi gratuiti per questa coppia

La tabella guarda solo ciò che conta con un Mac e un PC Windows sulla stessa scrivania. “Non verificato” significa che le pagine lette il 2026-12-24 non rispondevano alla domanda.

| Programma | Che cosa significa gratuito | Sul Mac | Sul PC | Copia e incolla | Cifratura |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Tutto, con GPL-3.0-or-later, a casa e al lavoro | macOS 15 o successivo su Apple silicon; installer firmato e notarizzato | Windows 10 o successivo a 64 bit; installer firmato | Testo semplice fino a 100 MiB per copia, e file; niente immagini | Sempre attiva[^rk] |
| [Deskflow](/compare/deskflow/) | Tutto, con GPL-2.0 con un’eccezione OpenSSL[^dreadme] | macOS 13 o successivo su Apple silicon, macOS 12 o successivo su Intel; l’app non è notarizzata[^dreadme] | Windows 10 v1809 o successivo, più il Visual C++ Redistributable[^dreadme] | Condivisione degli appunti[^dreadme]; file: Non verificato | TLS, attiva per impostazione predefinita[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Tutto, con GNU GPL versione 3[^lmlicense] | Pacchetti per Intel e ARM; l’app non è notarizzata[^lmreadme]; versione minima di macOS: Non verificato | Installer, oppure `winget install lan-mouse`[^lmreadme]; versione minima di Windows: Non verificato | Non ancora[^lmreadme] | Tutto il traffico, con DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), edizione Free | Uso personale, 2 computer con uno schermo ciascuno[^smshop] | macOS 14-15 e 26-27[^smdl] | Windows 10 e 11[^smdl] | Non nell’edizione Free[^smshop] | Non nell’edizione Free: la crittografia si attiva impostando una password[^smnet], e solo le edizioni a pagamento hanno la protezione con password[^smshop] |

Input Leap e Barrier sono gratuiti[^illicense][^blicense] e nominano anch’essi entrambi i sistemi[^ilreadme][^breadme], ma nessuno dei due è più sviluppato: il repository di Input Leap è stato archiviato il 26/07/2026[^ilreadme], e le ultime note di rilascio di Barrier dicono che non è più mantenuto[^b240]. Non inizieremmo una nuova configurazione con loro. [La loro pagina](/compare/input-leap-and-barrier/) spiega che cosa fare se ne usi già uno.

## Nomi che compaiono, ma non vanno bene

Puoi incontrare questi quattro nomi nella stessa ricerca. Ognuno ha il suo compito, ma nessuno è un programma gratuito che collega un Mac e un PC Windows con il mouse che hai.

- **Mouse Without Borders** è gratuito[^ptlicense], ma i suoi requisiti di sistema elencano solo Windows[^ptinstall]. Per due PC Windows è [un buon candidato](/compare/mouse-without-borders/).
- **Universal Control** collega Mac e iPad[^uc]. Un PC Windows non può partecipare.
- **Synergy** funziona su entrambi i sistemi e si può provare gratis per 30 giorni; dopo è un prodotto a pagamento. Synergy 3 Lite, per esempio, costa $49, con pagamento unico[^spurchase].
- **Logitech Flow** funziona tra Windows e macOS, ma richiede un mouse compatibile con Flow[^flow]. Se ne hai già uno, guarda prima quello.

## Quale scegliere per i tuoi due computer

- **Un Mac con Apple silicon, e copi file tra i due:** RoamKey. Copia file e cartelle in entrambe le direzioni con il solito copia e incolla. È una novità su Windows e richiede ulteriori test.
- **Un Mac Intel, o macOS precedente alla 15:** Deskflow, da macOS 12 su Intel e macOS 13 su Apple silicon[^dreadme]. RoamKey non ha un installer per questi Mac. Anche Lan Mouse ha un pacchetto per i Mac Intel[^lmreadme].
- **Copi spesso lunghi passaggi di testo:** Deskflow. Il suo limite degli appunti è un’impostazione espressa in megabyte[^dconfig]. RoamKey accetta testo semplice fino a 100 MiB per copia, ma lì la copia di testi lunghi è una novità e non è ancora stata testata su Windows.
- **Contano solo il puntatore e i tasti:** Lan Mouse lo fa senza appunti[^lmreadme], e così anche l’edizione Free di ShareMouse, per uso personale[^smshop].
- **Un computer di lavoro:** RoamKey, Deskflow o Lan Mouse. ShareMouse gratuito non è pensato per l’uso in un’azienda né per un lavoro con cui guadagni[^smfreeware].

## Che cosa aspettarsi da RoamKey qui

RoamKey è un programma nostro. È una versione modificata di Mousehop, che a sua volta è un fork di lan-mouse[^rk]. Questi sono i suoi limiti per questa coppia. Immagini e testo formattato non vengono sincronizzati. Non si aggiorna da solo: scarichi ogni nuova versione. La versione 0.19.0 del 2026-12-22 è la sua prima versione pubblica, quindi ha una storia molto più breve di Deskflow, che risale al 2001[^dreadme].

In cambio, c’è poco da configurare. Lo apri su entrambi i computer, scegli come host quello con tastiera e mouse e trascina l’altro nella disposizione. Normalmente non ci sono indirizzi da digitare, né account, né livello a pagamento.

![RoamKey: Clic su “Usa come computer principale”, poi trascinamento delle schede di due computer nella disposizione, dove diventano riquadri connessi](/media/setup.en.webp)

[Condividere tastiera e mouse tra un Mac e un PC Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) illustra i passaggi, comprese le autorizzazioni che chiede macOS. Gli installer sono nella [pagina di download](/download/).

[^rk]: README di RoamKey per la versione 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; la cifratura è descritta nella guida, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Repository di Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository di Deskflow, documentazione di configurazione, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repository di Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository di Lan Mouse, file di licenza, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Sito web di ShareMouse, pagina del negozio con la tabella delle edizioni, <https://www.sharemouse.com/shop/>.
[^smdl]: Sito web di ShareMouse, pagina di download, <https://www.sharemouse.com/download/>.
[^smnet]: Documentazione di ShareMouse, impostazioni di rete, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Sito web di ShareMouse, condizioni dell’edizione gratuita, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repository di Input Leap, README e avviso di archiviazione, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository di Input Leap, file di licenza, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repository di Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository di Barrier, file di licenza, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, note di rilascio della v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, installazione di PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository di PowerToys, file di licenza, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Supporto Apple, articolo 102459 su Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Sito web di Synergy, pagina di acquisto, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, pagina del prodotto Flow, <https://www.logitech.com/en-us/software/flow.html>.
