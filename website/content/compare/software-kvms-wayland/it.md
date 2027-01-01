---
title: Quali KVM software funzionano su Wayland?
description: Confronto aggiornato tra RoamKey, Deskflow, Lan Mouse, Input Leap e Barrier su Wayland, con requisiti dei compositori e limiti noti.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey mostra computer Linux, macOS e Windows disposti attorno a un host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland è una famiglia di sessioni del compositore, quindi «supporta Wayland» non garantisce lo stesso risultato su ogni desktop. La guida pubblica di RoamKey 0.19.2 cita GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositori wlroots, tra cui Sway 1.8 o successivo, Hyprland e Wayfire. Riporta anche limiti per X11, Sway e Wayfire[^rk].

![RoamKey mostra Linux Desk sopra l'host Studio Mac, computer Windows a sinistra e a destra e un Mac mini sotto](/media/window-cross.en.webp)

## Confronto attuale

La tabella riporta ciò che dicono le pagine ufficiali dei progetti al 2027-01-01. «Non verificato» significa che la pagina controllata non fa un'affermazione chiara su quella colonna. Non significa che la funzione non possa funzionare.

| Programma | Input Wayland | Condizioni o limiti | Appunti su Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Sì | GNOME 45+, KDE Plasma 6.1+ e la maggior parte dei compositori wlroots, compresi Sway 1.8+, Hyprland e Wayfire. X11 riceve soltanto input. Sway e alcune sessioni wlroots possono perdere i modificatori; Wayfire richiede una versione recente e `shortcuts-inhibit`. | Non verificato |
| Deskflow[^deskflow] | Sì | La README dice che `libei` e `libportal` abilitano Wayland. I pacchetti Linux richiedono `libei` 1.3+ e `libportal` 0.8+; alcune funzioni possono mancare o non funzionare. | Non verificato |
| Lan Mouse[^lan] | Sì | La matrice elenca backend wlroots, KDE e GNOME. X11 riceve soltanto input. Wayfire richiede una versione recente e `shortcuts-inhibit`; le sessioni wlroots senza il backend necessario possono perdere i modificatori. | Non verificato |
| Input Leap[^input] | Aggiunto in v3.0.0 | La nota di rilascio annuncia il supporto Wayland e avverte che XWayland non funzionerà correttamente. Il repository è archiviato[^inputarchive]. | Non verificato |
| Barrier[^barrier] | Non verificato | La README descrive Wayland come obiettivo futuro e dice che alla fine del 2021 non era prevista una data di completamento. | Non verificato |

## Cosa significa il supporto Wayland di RoamKey

RoamKey può ricevere input su X11, ma la guida pubblica non descrive X11 come sessione trasmittente. Per un desktop Wayland, la guida elenca GNOME 45+, KDE Plasma 6.1+ e la maggior parte dei compositori wlroots come supportati. Una sessione Sway o wlroots senza il supporto `libei` richiesto sul ricevitore può perdere gli eventi Control, Shift, Alt o Super quando il dispositivo trasmittente non usa il backend `layer-shell`. Wayfire richiede una versione recente e il plugin `shortcuts-inhibit` nella configurazione[^rk].

La stessa guida dice che canvas, passaggio attraverso più computer e riquadri dello sfondo non sono ancora stati testati su Linux. Controlla queste parti sul tuo desktop, anche se l'inoltro di tastiera e mouse funziona. Il comportamento degli appunti specifico di Wayland è anch'esso **Non verificato** in questo confronto.

![Un portatile Mac, uno schermo Windows e un terminale Linux sono controllati da una sola tastiera e un solo mouse](/media/three-systems.webp)

## Differenze tra le altre opzioni

- **Deskflow** documenta Wayland tramite `libei` e `libportal` e indica le versioni delle librerie Linux. La README avverte inoltre che alcune funzioni Wayland possono mancare o non funzionare[^deskflow].
- **Lan Mouse** pubblica una matrice dei backend. Elenca la cattura wlroots, `libei` per GNOME e KDE e un portale desktop remoto per l'emulazione dell'input. Il backend X11 è indicato come ricevente soltanto e le istruzioni Wayfire includono `shortcuts-inhibit`[^lan].
- **Input Leap** ha annunciato Wayland in v3.0.0, con un avviso su XWayland. Il repository è ora archiviato: controlla la release che installerai e non dare per scontate correzioni future[^input][^inputarchive].
- **Barrier** descrive ancora Wayland come lavoro futuro nella README. La pagina non offre un elenco attuale di compositori supportati, quindi questo confronto indica l'input Wayland come **Non verificato**[^barrier].

## Quale provare per primo?

- Se il tuo desktop è GNOME 45+, KDE Plasma 6.1+ o un compositore wlroots elencato, confronta i limiti di RoamKey con la matrice di Lan Mouse. Entrambi i progetti documentano percorsi Wayland e condizioni specifiche del compositore[^rk][^lan].
- Se vuoi una configurazione basata su `libei` e `libportal`, Deskflow documenta queste dipendenze e i problemi Wayland noti[^deskflow].
- Se hai già una build Input Leap v3.0.0, le note di rilascio coprono Wayland e avvertono su XWayland. Il repository archiviato è un motivo per controllare la build esatta invece di presumere manutenzione continua[^input][^inputarchive].
- Se Wayland è obbligatorio, la README di Barrier non offre oggi un percorso supportato su cui fare affidamento[^barrier].

Nessun programma di questa tabella trasmette lo schermo dell'altro computer. Condividono l'input sulla rete, quindi il compositore e i permessi di cattura su ogni computer continuano a determinare il risultato. Per RoamKey installa la stessa versione pubblica su tutti i computer e inizia dalla [guida Linux](/guides/roamkey-on-linux/). Il [confronto Mac e Windows](/compare/free-software-kvm-for-mac-and-windows/) tratta un'altra coppia di sistemi.

[^rk]: RoamKey public guide for version 0.19.2, OS support and caveats, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README, Wayland FAQ and Linux requirements, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README, OS support and detailed backend matrix, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 release notes, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap repository archive notice, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README, Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
