---
title: RoamKey draaien vanaf de opdrachtregel of als achtergrondservice
description: De roamkey-opdrachten voor het venster, de opdrachtregelinterface en de daemonmodus, de firewallpoorten, de systemd-service en waar de logboeken staan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over de opdrachtregel, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Met `roamkey` open je het venster. `roamkey cli` geeft toegang tot de opdrachten van de opdrachtregelinterface, en `roamkey daemon` houdt RoamKey zonder venster op de achtergrond draaiend, bijvoorbeeld als systemd-service. RoamKey schrijft zijn logboek altijd naar een bestand, dus er is een verslag, ook als het zonder terminal is gestart.

## Het venster openen

Standaard opent de GTK-frontend als je `roamkey` uitvoert. De stappen vanaf dat punt staan in [RoamKey instellen](/docs/getting-started/): open RoamKey op elke computer, klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer** en sleep elke computer die je herkent vanuit het gedeelte **Computers die wachten om toegevoegd te worden** naar de opstelling.

Kan het zoeken een computer niet vinden, voeg hem dan toe via het IP-adres in **Instellingen**; zie [Een computer toevoegen](/docs/adding-a-computer/#add-a-computer-by-ip-address). Geautoriseerde vingerafdrukken kunnen in het configuratiebestand worden bewaard; zie [Het configuratiebestand](/docs/configuration/).

Om zonder hoofdvenster te starten, voer je `roamkey --hidden` uit; zie [Openen bij inloggen](/docs/installation/#launch-at-login).

## Opdrachtregelinterface

Geef `cli` als argument mee om de opdrachtregelinterface te gebruiken. Zo toon je de beschikbare opdrachten:

```sh
roamkey cli help
```

![Drie opdrachten die in een terminal zijn getypt: roamkey cli help, roamkey firewall en roamkey daemon](/media/terminal-commands.webp)

Zo vraag je hoe je een bepaalde opdracht gebruikt:

```sh
roamkey cli <cmd> help
```

Voor het toevoegen of afwijzen van een nieuwe computer is er geen equivalent op de opdrachtregel; dat doe je in het venster van de hoofdcomputer.

Een bekende beperking: op Windows kan een opdracht die met `roamkey cli` wordt verstuurd, verloren gaan.

## Daemonmodus

RoamKey kan in daemonmodus worden gestart om het op de achtergrond te laten draaien, bijvoorbeeld in een systemd-service. Gebruik het subcommando `daemon`:

```sh
roamkey daemon
```

## Op Windows

`roamkey.exe` is een GUI-programma, dus het schrijft alleen naar de terminal als je het iets te doen geeft: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Een gewone `roamkey.exe` die je bij een prompt typt, blijft stil en losgekoppeld, dus als je die terminal sluit, gaat het programma niet mee. Stel `ROAMKEY_LOG_LEVEL` in (bijvoorbeeld op `debug`) om een GUI-start toch naar de terminal te laten loggen.

Zoals bij elk Windows-GUI-programma komt de prompt meteen terug en wacht hij niet tot de opdracht klaar is.

Als alleen `roamkey daemon` draait, worden Windows-meldingen niet getoond, omdat het ballonmeldingen van de RoamKey-app in het systeemvak zijn.

## Firewall en poorten

Verschijnt een computer nog steeds niet, controleer dan of UDP-poort `4252` (of de poort die je hebt gekozen) in je firewall openstaat. Voor het kopiëren van bestanden en lange tekst tussen computers moet hetzelfde poortnummer ook voor TCP openstaan. Voor automatisch zoeken moet bovendien multicast (mDNS) over het lokale netwerk kunnen gaan.

Op Windows voegt RoamKey de firewallregel zelf toe; zie [RoamKey installeren](/docs/installation/#windows). Voer op Linux `sudo roamkey firewall` uit. Bij ufw of firewalld voegt het de regel zelf toe; bij nftables of iptables toont het alleen de opdracht en voer je die zelf uit. Het opent alleen UDP. Sta voor lange tekst ook zelf hetzelfde poortnummer via TCP toe.

## Systemd-service

Om RoamKey automatisch met een grafische sessie te starten, gebruik je het [servicebestand voor systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) uit de broncode. Kopieer het bestand naar `~/.config/systemd/user/` en schakel de service in:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Zorg ervoor dat `ExecStart=/usr/bin/roamkey daemon` in het bestand naar het werkelijke programma `roamkey` wijst. Pas het aan als het programma niet onder `/usr/bin` staat, bijvoorbeeld als je het met de hand hebt geïnstalleerd.

Als je in het systeemvak van Linux **RoamKey stoppen** kiest, stopt de draaiende gebruikersservice zonder uitgeschakeld te worden. Een ingeschakelde service start dus automatisch opnieuw bij de volgende grafische sessie.

## Logboeken

RoamKey schrijft zijn logboek altijd naar een bestand en naar stderr. Zo is er een verslag om te bekijken, ook als de app is gestart vanuit het Dock, Finder, een inlogonderdeel of het Startmenu, waar stderr wordt weggegooid.

| Systeem | Map |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

De achtergrondservice schrijft `roamkey.log` en het venster schrijft `roamkey-gui.log`. Elk bestand wordt bij 20 MiB geroteerd en bewaart drie oudere generaties (`roamkey.log.1` is de nieuwste), zodat de logboeken samen nooit meer dan ongeveer 160 MiB gebruiken. Crashes gaan naar `panic.log` in dezelfde map; op Windows is dat `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Twee omgevingsvariabelen veranderen dit:

- `ROAMKEY_LOG_LEVEL` stelt het filter in, in de syntaxis van `env_logger`. De standaardwaarde is `info`, plus `debug` voor de code die het oversteken van een rand en het overdragen afhandelt (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` zet het bestand uit en logt alleen naar stderr.
