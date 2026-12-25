---
title: "RoamKey gebruiken op Linux: Wayland, X11 en bouwen vanuit de broncode"
description: Wat RoamKey op Linux onder Wayland en onder X11 doet, wat daar nog niet werkt en hoe je het vanuit de broncode bouwt, omdat er geen pakket is.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey draait op Linux, maar er is nog geen pakket, dus je bouwt het vanuit de broncode. Onder Wayland kan een Linux-computer andere computers besturen en zelf bestuurd worden. Onder X11 kan hij alleen bestuurd worden. Klembordtekst werkt. Bestanden kopiëren wordt op Linux nog niet ondersteund en het schikken van meerdere computers is er nog niet getest.

## Wat op Linux werkt

| Functie | Op Linux |
| --- | --- |
| Andere computers besturen | Onder Wayland; niet onder X11 |
| Bestuurd worden | Onder Wayland en X11 |
| Klembordtekst | Ja |
| Bestanden kopiëren en slepen | Nog niet |
| Meerdere computers schikken | Nog niet getest |
| Installatieprogramma of pakket | Geen; bouw vanuit de broncode |

Dezelfde tabel voor alle drie de systemen staat in [Ondersteuning per systeem](/docs/os-support/).

![Eén toetsenbord en muis, aangesloten op de Windows-computer in het midden, besturen ook een Mac-laptop en een Linux-computer; een opstelling van meerdere computers met Linux erbij is nog niet getest](/media/three-systems.webp)

## Onder Wayland

Deze bureaubladen worden ondersteund:

- GNOME 45 of hoger
- KDE Plasma 6.1 of hoger
- De meeste compositors op basis van wlroots, waaronder Sway 1.8 of hoger, Hyprland en Wayfire

RoamKey kiest zelf hoe het invoer leest en afspeelt, afhankelijk van het bureaublad. Op GNOME en KDE Plasma gebruikt het libei, en om invoer af te spelen kan het ook de portal `RemoteDesktop` van het bureaublad gebruiken. Op compositors met wlroots gebruikt het het layer-shell-protocol om invoer te lezen en de virtuele aanwijzer- en toetsenbordprotocollen van wlroots om hem af te spelen.

Drie bekende problemen:

- **Modifiertoetsen op wlroots-compositors.** Een wlroots-compositor zonder ondersteuning voor libei verwerkt, als hij de bestuurde computer is, de modifiertoetsen Ctrl, Shift, Alt en Super alleen als de computer die de invoer stuurt de layer-shell-methode gebruikt. Met een andere afzender werken deze toetsen niet.
- **Wayfire.** Gebruik een recente versie en voeg `shortcuts-inhibit` toe aan de lijst met plug-ins in de Wayfire-configuratie. Zonder dat kan RoamKey geen invoer lezen.
- **Meerdere computers schikken.** Het canvas, het achter elkaar oversteken van meerdere computers en de tegels met achtergrond zijn op Linux niet getest. Ze werken daar mogelijk niet zoals beschreven.

## Onder X11

Onder X11 kan RoamKey invoer afspelen maar niet lezen. In de praktijk kan een X11-computer worden bestuurd door een hoofdcomputer met macOS, Windows of Linux onder Wayland, en kunnen zijn eigen toetsenbord en muis niet naar andere computers overgaan. Invoer lezen onder X11 staat op de roadmap en is nog niet klaar.

## Bouwen vanuit de broncode

RoamKey staat nog niet in de pakketrepositories van Arch, Fedora of nixpkgs. Je hebt Rust nodig, en de ontwikkelpakketten van GTK 4 en libadwaita. Daarna bouwt en installeert één opdracht het:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Het programma komt in `~/.cargo/bin` terecht. De pakketnamen voor Debian en Ubuntu, Arch, Fedora en Nix staan in [Bouwen vanuit de broncode](/docs/building-from-source/).

## Na het bouwen

- **Starten.** Voer `roamkey` uit. Het venster opent en de stappen zijn dezelfde als op de andere systemen: zie [Aan de slag](/docs/getting-started/).
- **Firewall.** RoamKey gebruikt UDP-poort 4252 tenzij je een andere hebt gekozen, en hetzelfde poortnummer via TCP voor lange tekst. Voer `sudo roamkey firewall` uit. Bij ufw of firewalld voegt het de regel zelf toe; bij nftables of iptables toont het alleen de opdracht en voer je die zelf uit. Het opent alleen UDP. Sta voor lange tekst ook zelf hetzelfde poortnummer via TCP toe.
- **Starten bij het inloggen.** RoamKey registreert zichzelf om te starten als je inlogt, met een bestand in `~/.config/autostart/`. Een exemplaar dat draait vanuit de map `target` van een uitgecheckte broncode, wordt nooit geregistreerd.
- **Zonder venster.** `roamkey daemon` laat RoamKey op de achtergrond draaien, bijvoorbeeld als systemd-gebruikersservice. Zie [Opdrachtregel](/docs/command-line/).
- **Instellingen en logboeken.** Het configuratiebestand is `~/.config/roamkey/config.toml` en het logboek staat in `~/.local/state/roamkey/`. Zie [Configuratie](/docs/configuration/).

## Wat nog niet werkt

- **Bestanden.** Een Linux-computer doet niet mee met het kopiëren of slepen van bestanden. Toetsenbord, muis en klembordtekst werken zoals gewoonlijk. In de instellingen van de andere computers kunnen **Bestanden verzenden** en **Bestanden ontvangen** niet worden gebruikt voor een Linux-computer: ze zijn grijs.
- **Lange tekst, nog niet getest.** Het kopiëren van tekst die langer is dan een paar kilobyte, is nieuw en nog niet op Linux getest. Het heeft ook enkele beperkingen die alleen voor Linux gelden. Ze staan in [Klembordsynchronisatie](/docs/clipboard-sync/#long-text).
- **Hoofdcomputer zijn onder X11.** Zie hierboven.
- **Een pakket.** Er is nog geen Linux-pakket, en RoamKey werkt zichzelf niet bij. Om bij te werken stop je RoamKey, bouw je de nieuwe versie en installeer je hem over de oude heen. Gebruik op alle computers dezelfde versie.
- **Sommige teksten in jouw taal.** Het bureaubladbestand bestaat alleen in het Engels, Duits en Vereenvoudigd Chinees.

Meerdere onderdelen van RoamKey zijn op Linux nog niet getest. Werkt iets niet op jouw bureaublad, [open dan een issue op GitHub](https://github.com/xanto-ai/roamkey/issues) en noem je distributie, je bureaublad en of de sessie Wayland of X11 is. Meldingen van Linux-bureaubladen helpen op dit moment het meest.
