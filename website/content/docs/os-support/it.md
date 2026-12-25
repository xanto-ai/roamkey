---
title: "RoamKey su macOS, Windows e Linux: cosa funziona dove"
description: Quali sistemi e desktop Linux supporta RoamKey, cosa può fare ciascuno, i problemi noti e il backend che RoamKey usa su ogni desktop.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sui sistemi supportati, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey funziona su macOS, Windows e Linux. macOS e Windows hanno gli installer; Linux si compila dal codice sorgente. Su Linux un computer può essere il computer principale sotto i desktop Wayland supportati, ma sotto X11 può solo essere controllato. La copia dei file funziona su macOS e Windows e su Linux non è ancora supportata. Non esiste una versione per telefoni o tablet.

## Cosa funziona dove

| Funzione | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Controllare altri computer | Sì | Sì | Wayland; non X11 |
| Essere controllato | Sì | Sì | Wayland e X11 |
| Testo degli appunti | Sì | Sì | Sì |
| Copiare e trascinare file | Sì | Novità, da testare | Non ancora |
| Disporre più computer | Sì | Sì | Non ancora testato |

La sincronizzazione degli appunti copre il testo semplice fino a 100 MiB per copia e i file. Immagini e testo formattato non vengono sincronizzati.

![Una sola tastiera e un solo mouse, collegati al computer Windows al centro, controllano anche un Mac portatile e un computer Linux; una disposizione di più computer con Linux non è ancora stata provata](/media/three-systems.webp)

## Sistemi e desktop supportati

- **macOS**: l’installer richiede Apple silicon e macOS 15 o successivo. Su un Mac Intel, compila RoamKey dal codice sorgente.
- **Windows**: l’installer richiede Windows 10 o successivo a 64 bit.
- **Linux**: GNOME 45 o successivo, KDE Plasma 6.1 o successivo e la maggior parte dei compositor basati su wlroots, tra cui Sway 1.8 o successivo, Hyprland e Wayfire. Non esiste ancora un pacchetto Linux; vedi [Compilare RoamKey dal codice sorgente](/docs/building-from-source/).

L’installazione è descritta in [Installare RoamKey](/docs/installation/).

## Problemi noti

- **X11** al momento ha solo l’emulazione degli input. Un computer sotto X11 può essere usato solo come ricevente: può essere controllato, ma non può controllare altri computer.
- **Sway e altri compositor basati su wlroots.** I compositor senza libei sul lato ricevente al momento non gestiscono gli eventi dei tasti modificatori sul lato client. I tasti Ctrl, Maiusc, Alt e Super non funzionano quindi quando il computer che invia non usa il backend `layer-shell`.
- **Wayfire.** Usa una versione recente di [Wayfire](https://github.com/WayfireWM/wayfire) (deve essere successiva al 23 ottobre) e aggiungi `shortcuts-inhibit` all’elenco dei plugin nella configurazione di Wayfire. Altrimenti l’acquisizione degli input non funziona.
- **Windows.** Il cursore del mouse è invisibile quando si inviano input a un sistema Windows se a quella macchina non è collegato un mouse reale.
- **Disposizione dei computer.** L’area di disposizione, il passaggio tra più computer e i riquadri con lo sfondo non sono ancora stati testati su Linux e potrebbero non funzionare lì come descritto. Gli altri limiti della disposizione sono in [Disporre i computer](/docs/arranging-computers/#limits).
- **Testi lunghi.** La copia di testi più lunghi di pochi kilobyte è una novità. Finora è stata testata solo su macOS, non ancora su Windows o Linux, e su Linux ha alcuni limiti propri; vedi [Testi lunghi](/docs/clipboard-sync/#long-text).
- **File.** I limiti della copia e del trascinamento dei file sono in [Copiare e trascinare i file](/docs/copying-files/).

## Telefoni e tablet

RoamKey è un software per desktop, per macOS, Windows e Linux. Non esiste una versione per telefoni o tablet.

## Backend di acquisizione e di emulazione

Per inviare eventi, un computer ha bisogno di un backend di acquisizione degli input. Per riceverli, ha bisogno di un backend di emulazione degli input e di un backend di acquisizione degli input. RoamKey sceglie automaticamente un backend adatto, in base all’ambiente desktop o al compositor attivo.

### Emulazione degli input

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sì | | | | | |
| Wayland (KDE) | | Sì | Sì | | | |
| Wayland (GNOME) | | Sì | Sì | | | |
| Windows | | | | Sì | | |
| macOS | | | | | Sì | |
| X11 | | | | | | Sì |

- `wlroots` usa i protocolli [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) e [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). La maggior parte dei compositor basati su wlroots li ha.
- `libei` usa [libei](https://gitlab.freedesktop.org/libinput/libei). È disponibile su GNOME 45 o successivo e KDE Plasma 6.1 o successivo.
- `xdp` usa il [portale remote-desktop di freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). È disponibile su GNOME e Plasma.
- `x11`, `windows` e `macos` sono i backend per le sessioni X11, Windows e macOS.

### Acquisizione degli input

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sì | | | | |
| Wayland (KDE) | Sì | Sì | | | |
| Wayland (GNOME) | | Sì | | | |
| Windows | | | Sì | | |
| macOS | | | | Sì | |
| X11 | | | | | Non ancora |

- `layer-shell` crea una finestra larga un pixel sui bordi degli schermi per catturare il cursore, usando il [protocollo layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` usa [libei](https://gitlab.freedesktop.org/libinput/libei). È disponibile su GNOME 45 o successivo e KDE Plasma 6.1 o successivo.
- `windows` e `macos` sono i backend per l’acquisizione degli input su Windows e macOS.
- L’acquisizione `x11` non è ancora disponibile; ci si sta lavorando.
- Su Hyprland, RoamKey preferisce automaticamente l’acquisizione `layer-shell`, perché lì il collegamento o scollegamento di un monitor può disturbare l’acquisizione tramite il portale. Una scelta esplicita del backend ha comunque la precedenza.
- I computer con la versione attuale si scambiano la disposizione completa dei monitor. L’ingresso in uno schermo, il ritorno da esso e il posizionamento del cursore seguono quindi i veri bordi esterni, anche quando i monitor sono sfalsati o si trovano a coordinate negative. I computer con versioni più vecchie continuano a usare un rettangolo attorno a tutti gli schermi.
- Su `layer-shell`, quando RoamKey riporta il puntatore su questo computer come ripiego locale, posiziona il cursore sul bordo attuale dello schermo dopo aver rilasciato il blocco del puntatore, se il compositor ha l’input con puntatore virtuale. Gli altri compositor usano il suggerimento di posizione del blocco del puntatore.
