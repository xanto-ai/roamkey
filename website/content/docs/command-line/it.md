---
title: Eseguire RoamKey dalla riga di comando o come servizio in background
description: I comandi roamkey per la finestra, l’interfaccia a riga di comando e la modalità daemon, le porte del firewall, il servizio systemd e dove si trovano i registri.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla riga di comando, accanto al logo di RoamKey su sfondo scuro
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Eseguendo `roamkey` si apre la finestra. `roamkey cli` dà accesso ai comandi dell’interfaccia a riga di comando, e `roamkey daemon` tiene RoamKey in esecuzione in background senza finestra, per esempio come servizio systemd. RoamKey scrive sempre il proprio registro in un file, quindi ne resta traccia anche quando è stato avviato senza un terminale.

## Aprire la finestra

Per impostazione predefinita, quando esegui `roamkey` si apre il frontend GTK. I passi da lì sono in [Come configurare RoamKey](/docs/getting-started/): apri RoamKey su ogni computer, premi **Usa come computer principale** su quello con la tastiera e il mouse, e trascina ogni computer che riconosci dalla sezione **Computer in attesa di essere aggiunti** nella disposizione.

Se il rilevamento non trova un computer, aggiungilo tramite indirizzo IP nelle **Impostazioni**; vedi [Aggiungere un computer](/docs/adding-a-computer/#add-a-computer-by-ip-address). Le impronte digitali autorizzate possono essere tenute nel file di configurazione; vedi [Il file di configurazione](/docs/configuration/).

Per avviare senza la finestra principale, esegui `roamkey --hidden`; vedi [Avvio all’accesso](/docs/installation/#launch-at-login).

## Interfaccia a riga di comando

Passa `cli` come argomento per raggiungere l’interfaccia a riga di comando. Per elencare i comandi disponibili:

```sh
roamkey cli help
```

![Tre comandi digitati in un terminale: roamkey cli help, roamkey firewall e roamkey daemon](/media/terminal-commands.webp)

Per informazioni su come usare un comando specifico:

```sh
roamkey cli <cmd> help
```

Non esiste un equivalente da riga di comando per aggiungere o scartare un nuovo computer; questo si fa nella finestra del computer principale.

Un limite noto: su Windows, un comando inviato con `roamkey cli` può andare perso.

## Modalità daemon

RoamKey può essere avviato in modalità daemon per tenerlo in esecuzione in background, per esempio in un servizio systemd. Usa il sottocomando `daemon`:

```sh
roamkey daemon
```

## Su Windows

`roamkey.exe` è un’applicazione con interfaccia grafica, quindi scrive nel terminale solo quando gli dai qualcosa da fare: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Un semplice `roamkey.exe` digitato al prompt resta silenzioso e scollegato, quindi chiudere quel terminale non chiude l’app. Imposta `ROAMKEY_LOG_LEVEL` (per esempio su `debug`) per far scrivere comunque nel terminale un avvio con l’interfaccia grafica.

Come per qualsiasi programma Windows con interfaccia grafica, il prompt ritorna subito e non aspetta che il comando finisca.

Con in esecuzione solo `roamkey daemon`, le notifiche di Windows non vengono mostrate, perché sono notifiche a fumetto dell’area di notifica dell’app RoamKey.

## Firewall e porte

Se un computer continua a non comparire, assicurati che la porta UDP `4252` (o quella che hai scelto) sia aperta nel tuo firewall. Anche la copia di file e di testi lunghi tra computer richiede aperto lo stesso numero di porta per TCP. Il rilevamento automatico richiede inoltre che il multicast (mDNS) passi sulla rete locale.

Su Windows, RoamKey aggiunge da solo la regola del firewall; vedi [Installare RoamKey](/docs/installation/#windows). Su Linux, esegui `sudo roamkey firewall`. Con ufw o firewalld aggiunge da solo la regola; con nftables o iptables mostra soltanto il comando, e lo esegui tu. Apre solo UDP. Per i testi lunghi, consenti anche tu stesso lo stesso numero di porta su TCP.

## Servizio systemd

Per avviare RoamKey automaticamente con una sessione grafica, usa il [file del servizio systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) del codice sorgente. Copia il file in `~/.config/systemd/user/` e abilita il servizio:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Assicurati che `ExecStart=/usr/bin/roamkey daemon` nel file punti al vero binario `roamkey`. Cambialo se il binario non è in `/usr/bin`, per esempio quando lo hai installato a mano.

Scegliere **Esci da RoamKey** dall’area di notifica di Linux ferma il servizio utente in esecuzione senza disabilitarlo. Un servizio abilitato riparte quindi automaticamente con la sessione grafica successiva.

## Registri

RoamKey scrive sempre il proprio registro in un file oltre che su stderr. C’è quindi una traccia da consultare anche quando l’app è stata avviata dal Dock, dal Finder, da una voce di accesso o dal menu Start, dove stderr viene scartato.

| Sistema | Cartella |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Il servizio in background scrive `roamkey.log` e la finestra scrive `roamkey-gui.log`. Ogni file viene ruotato a 20 MiB e conserva tre generazioni più vecchie (`roamkey.log.1` è la più recente), quindi i registri non usano mai più di circa 160 MiB in totale. I crash vanno in `panic.log` nella stessa cartella; su Windows è `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Due variabili d’ambiente cambiano questo comportamento:

- `ROAMKEY_LOG_LEVEL` imposta il filtro, nella sintassi di `env_logger`. Il valore predefinito è `info`, più `debug` per il codice che gestisce il passaggio di un bordo e il passaggio di consegne (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` disattiva il file e scrive solo su stderr.
