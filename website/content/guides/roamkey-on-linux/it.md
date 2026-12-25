---
title: "Usare RoamKey su Linux: Wayland, X11 e compilazione dal codice sorgente"
description: Cosa fa RoamKey su Linux sotto Wayland e sotto X11, cosa non funziona ancora e come compilarlo dal codice sorgente, dato che non esiste un pacchetto.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey funziona su Linux, ma non esiste ancora un pacchetto, quindi lo compili dal codice sorgente. Sotto Wayland, un computer Linux può controllare altri computer ed essere controllato. Sotto X11 può solo essere controllato. Il testo degli appunti funziona. La copia dei file non è ancora supportata su Linux e la disposizione di più computer non è stata testata lì.

## Cosa funziona su Linux

| Funzione | Su Linux |
| --- | --- |
| Controllare altri computer | Sotto Wayland; non sotto X11 |
| Essere controllato | Sotto Wayland e X11 |
| Testo degli appunti | Sì |
| Copiare e trascinare file | Non ancora |
| Disporre più computer | Non ancora testato |
| Installer o pacchetto | Nessuno; compila dal codice sorgente |

La stessa tabella per tutti e tre i sistemi è in [Supporto dei sistemi operativi](/docs/os-support/).

![Una sola tastiera e un solo mouse, collegati al computer Windows al centro, controllano anche un Mac portatile e un computer Linux; una disposizione di più computer con Linux non è ancora stata provata](/media/three-systems.webp)

## Sotto Wayland

Questi desktop sono supportati:

- GNOME 45 o successivo
- KDE Plasma 6.1 o successivo
- La maggior parte dei compositor basati su wlroots, tra cui Sway 1.8 o successivo, Hyprland e Wayfire

RoamKey sceglie da solo come leggere e riprodurre gli input, a seconda del desktop. Su GNOME e KDE Plasma usa libei e, per riprodurre gli input, può usare anche il portale `RemoteDesktop` del desktop. Sui compositor wlroots usa il protocollo layer-shell per leggere gli input e i protocolli wlroots di puntatore e tastiera virtuali per riprodurli.

Tre problemi noti:

- **Tasti modificatori sui compositor wlroots.** Un compositor wlroots senza supporto per libei, quando è il computer controllato, gestisce i tasti modificatori Ctrl, Maiusc, Alt e Super solo se il computer che invia gli input usa il metodo layer-shell. Con un altro computer che invia, questi tasti non funzionano.
- **Wayfire.** Usa una versione recente e aggiungi `shortcuts-inhibit` all’elenco dei plugin nella configurazione di Wayfire. Senza di esso, RoamKey non può leggere gli input.
- **Disposizione di più computer.** L’area di disposizione, il passaggio tra più computer di seguito e i riquadri con lo sfondo non sono stati testati su Linux. Potrebbero non funzionare lì come descritto.

## Sotto X11

Sotto X11, RoamKey può riprodurre gli input ma non può leggerli. In pratica, un computer X11 può essere controllato da un computer principale con macOS, Windows o Linux sotto Wayland, e la sua tastiera e il suo mouse non possono passare ad altri computer. La lettura degli input sotto X11 è nella tabella di marcia e non è ancora realizzata.

## Compilare dal codice sorgente

RoamKey non è ancora nei repository dei pacchetti di Arch, Fedora o nixpkgs. Servono Rust e i pacchetti di sviluppo di GTK 4 e libadwaita. Poi un solo comando lo compila e lo installa:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Il programma finisce in `~/.cargo/bin`. I nomi dei pacchetti per Debian e Ubuntu, Arch, Fedora e Nix sono in [Compilare dal codice sorgente](/docs/building-from-source/).

## Dopo la compilazione

- **Avviarlo.** Esegui `roamkey`. La finestra si apre e i passi sono gli stessi degli altri sistemi: vedi [Per iniziare](/docs/getting-started/).
- **Firewall.** RoamKey usa la porta UDP 4252, a meno che tu non ne abbia scelta un’altra, e lo stesso numero di porta su TCP per i testi lunghi. Esegui `sudo roamkey firewall`. Con ufw o firewalld aggiunge da solo la regola; con nftables o iptables mostra soltanto il comando, e lo esegui tu. Apre solo UDP. Per i testi lunghi, consenti anche tu stesso lo stesso numero di porta su TCP.
- **Avvio all’accesso.** RoamKey si registra da solo per avviarsi quando accedi, con un file in `~/.config/autostart/`. Una copia eseguita dalla cartella `target` di una copia del codice sorgente non viene mai registrata.
- **Senza finestra.** `roamkey daemon` esegue RoamKey in background, per esempio come servizio utente systemd. Vedi [Riga di comando](/docs/command-line/).
- **Impostazioni e registri.** Il file di configurazione è `~/.config/roamkey/config.toml` e il registro si trova in `~/.local/state/roamkey/`. Vedi [Configurazione](/docs/configuration/).

## Cosa non funziona ancora

- **File.** Un computer Linux non partecipa alla copia o al trascinamento dei file. Tastiera, mouse e testo degli appunti funzionano come al solito. Nelle impostazioni degli altri computer, **Invia file** e **Ricevi file** non si possono usare per un computer Linux: sono in grigio.
- **Testi lunghi, non ancora testati.** La copia di testi più lunghi di pochi kilobyte è una novità e non è ancora stata testata su Linux. Ha anche alcuni limiti che valgono solo per Linux. Sono elencati in [Sincronizzazione degli appunti](/docs/clipboard-sync/#long-text).
- **Essere il computer principale sotto X11.** Vedi sopra.
- **Un pacchetto.** Non esiste ancora un pacchetto Linux, e RoamKey non si aggiorna da solo. Per aggiornare, esci da RoamKey, compila la nuova versione e installala sopra la vecchia. Usa la stessa versione su tutti i computer.
- **Alcuni testi nella tua lingua.** La voce del desktop esiste solo in inglese, tedesco e cinese semplificato.

Diverse parti di RoamKey non sono ancora state testate su Linux. Se qualcosa non funziona sul tuo desktop, [apri una segnalazione su GitHub](https://github.com/xanto-ai/roamkey/issues) e indica la tua distribuzione, il tuo desktop e se la sessione è Wayland o X11. Le segnalazioni dai desktop Linux sono ora le più utili.
