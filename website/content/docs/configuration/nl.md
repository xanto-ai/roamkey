---
title: "Het RoamKey-configuratiebestand: config.toml uitgelegd"
description: Waar config.toml staat, een voorbeeld om te kopiëren, de vier schakelaars voor delen, Command als Control, oversteken met een extra toets en verbindingsadressen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het configuratiebestand, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey leest bij het starten het bestand `$XDG_CONFIG_HOME/roamkey/config.toml` en laadt de computers die daarin staan. `$XDG_CONFIG_HOME` is standaard `~/.config/`; op Windows staan de instellingen in `%LOCALAPPDATA%\RoamKey\`. Om het bestand te maken, kopieer je het voorbeeld hieronder. De opties van een verbinding kun je ook in het instellingenvenster instellen.

## Voorbeeldconfiguratie

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` kan `left`, `right`, `top` of `bottom` zijn.

![In config.toml geeft position aan welke kant van de hoofdcomputer een computer staat: met left in plaats van right staat zijn tegel aan de andere kant](/media/config-file.webp)

De toetssymbolen in `release_bind` heten zoals in [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Deze namen kunnen nog veranderen.

## Sleutels die RoamKey zelf schrijft

De opstelling die op het canvas is gemaakt, wordt bewaard in een tabel `[arrangement]` met één `[[arrangement.cell]]` per computer (`fp`, `x`, `y`, `name`, `os`). De hoofdcomputer staat op `x = 0, y = 0`. RoamKey schrijft de tabel opnieuw telkens als de opstelling verandert, en elke computer bewaart zijn eigen versie ervan, die de hoofdcomputer ververst. Bewerk de tabel niet terwijl RoamKey draait: zo’n wijziging wordt niet doorgevoerd en wordt overschreven.

RoamKey schrijft ook een paar sleutels zelf zodra je de functies voor hoofdcomputer en aanmelden gebruikt:

- op het hoogste niveau: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` en de tabel `[arrangement]`;
- bij verbindingen die RoamKey zelf heeft gemaakt: `fingerprint`, `managed`, `entered` en `cell`.

Je schrijft deze normaal niet met de hand. Ze worden beschreven in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys).

## Standaardinstellingen voor delen

Elke verbinding heeft vier schakelaars voor delen. Klembordtekst en bestanden zijn gescheiden: elke richting heeft per computer een eigen schakelaar.

| Sleutel | Waar | Betekenis |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | tekst die je hier kopieert, gaat naar deze computer |
| `clipboard_receive` | `[[clients]]` | tekst die op deze computer is gekopieerd, wordt hier toegepast |
| `file_send` | `[[clients]]` | bestanden die je hier kopieert of sleept, kunnen naar deze computer gaan |
| `file_receive` | `[[clients]]` | bestanden die op deze computer zijn gekopieerd of gesleept, kunnen hier aankomen |

Dezelfde vier sleutels bestaan bij elke vermelding `[authorized_fingerprints."<fingerprint>"]`. Daar betekent `*_send` “naar deze andere computer via zijn inkomende verbinding” en `*_receive` “van deze andere computer”. Hoe de twee kanten samenwerken, staat in [Hoe klembordsynchronisatie werkt](/docs/clipboard-sync/).

- **Nieuwe verbindingen.** Een verbinding die je toevoegt en een computer die je autoriseert, beginnen met alle vier de schakelaars aan. Het instellingenvenster toont ze als **Klembord delen met de andere computer**, **Klembord van de andere computer accepteren**, **Bestanden verzenden** en **Bestanden ontvangen**. Als je een computer autoriseert die al is geautoriseerd, wordt alleen zijn naam bijgewerkt; zijn schakelaars houden hun waarden.
- **Bestaande vermeldingen.** Een vermelding houdt de waarden die ze in `config.toml` heeft.
- **Met de hand geschreven bestanden.** Een ontbrekende klembordsleutel telt als uit. Een ontbrekende bestandssleutel volgt de klembordsleutel van dezelfde vermelding: `file_send` volgt `clipboard_send` en `file_receive` volgt `clipboard_receive`. De eerste keer dat RoamKey het bestand bewaart, schrijft het beide bestandssleutels expliciet uit, true of false, zodat de bestandssleutels vanaf dan onafhankelijk zijn. De korte vorm `"<fingerprint>" = "name"` van `authorized_fingerprints` heeft elke schakelaar uit.

Een schakelaar uitzetten werkt meteen en blijft na een herstart behouden.

![De vier deelschakelaars van een verbinding in het venster “Instellingen”: twee voor het klembord en twee voor bestanden, allemaal ingeschakeld](/media/window-sharing.en.webp)

## Command als Control op een Mac

Op een Mac heeft elke uitgaande client een optionele schakelaar **Command als Control gebruiken**. Standaard staat hij uit. Hij is handig als de andere computer Windows of Linux draait: Command+C, V, A en Z komen daar aan als Ctrl+C, V, A en Z.

Dit is een alias in één richting, geen omwisseling. De fysieke Control-toets blijft als Control werken, terwijl Command voor die client niet meer als Super- of Windows-toets van de andere computer werkt. Zet in het bestand `command_as_ctrl = true` bij de vermelding `[[clients]]`. De sleutel wordt genegeerd als de verzendende computer geen macOS draait.

## Een extra toets vereisen om over te steken

Elke uitgaande client heeft een optionele schakelaar **Extra toets vereist voor overgang**. Als hij aan staat, gebeurt er niets als je naar de rand van die client beweegt, tenzij de gekozen extra toets wordt ingedrukt. Met de toets ingedrukt gedraagt het oversteken zich precies als automatisch oversteken. De linker of de rechter toets werkt allebei.

Kies in het instellingenvenster Control, Alt/Option, Shift of Super/Command/Windows. In het bestand zijn de instellingen bij de vermelding `[[clients]]` `require_crossing_modifier = true` en `crossing_modifier = "control"`, `"alt"`, `"shift"` of `"super"`. Standaard staat het uit, dus bestaande clients houden automatisch oversteken.

Bij backends die melden welke extra toetsen aan de rand zijn ingedrukt, controleert RoamKey dit voordat het de aanwijzer vergrendelt of verbergt. Een geblokkeerde overgang blijft dan rusten aan de rand van het lokale scherm, zonder kort vastpakken en loslaten. Deze controle wordt helemaal overgeslagen zolang de schakelaar uit staat.

## Computers met meer dan één adres

Een andere computer met meer dan één adres, bijvoorbeeld een laptop die tegelijk bedraad en via wifi verbonden is, kondigt via mDNS het adres van elke interface aan. RoamKey vindt ze allemaal zonder instelling. Ze laten racen en het adres gebruiken dat het eerst verbindt, kan op een traag wifi-pad uitkomen, dus je kunt kiezen.

De keuzelijst **Verbindingsadres** in het instellingenvenster toont elke kandidaat met zijn IP-adres, het type interface (Bedraad of Wi-Fi) en zijn vertraging. Het type interface wordt door de andere computer aangekondigd; de vertraging komt uit een lichte meting op de achtergrond. De keuzelijst biedt:

- **Automatisch**: laat alle kandidaten racen, met voorkeur voor de primaire interface die via mDNS is aangekondigd. Hij schakelt nooit uit zichzelf over.
- **Snelste** (de standaardkeuze): geeft de voorkeur aan de bereikbare kandidaat met de laagste vertraging en blijft daarop. Hij schakelt alleen over als het actieve pad wegvalt of een ander pad gedurende langere tijd veel sneller is. Overschakelen betekent opnieuw verbinden, en bij opnieuw verbinden springt de aanwijzer terug naar deze computer. RoamKey wacht daarom een uur nadat de aanwijzer voor het laatst bij die andere computer was (totdat de verbinding sowieso wordt vervangen) en schakelt hooguit eens per vijf minuten over per computer. Deze modus werkt op elk netwerk zonder configuratie.
- **Een bepaald adres**: legt de verbinding vast op dat IP-adres, alleen op het huidige netwerk. De vastlegging blijft (er is geen stille terugval). Ze is gekoppeld aan een vingerafdruk van het netwerk (het MAC-adres van de standaardgateway), dus een vastlegging die thuis is gemaakt, verbreekt de verbinding op een ander netwerk niet. Daar valt RoamKey terug op de basis-`mode`.

`mode` wordt opgeslagen bij de vermelding `[[clients]]`. De vastleggingen per netwerk worden opgeslagen in een tabel `network_locks`, met de vingerafdruk van het netwerk als sleutel en alleen numerieke IP-adressen. Gevonden adressen, vertraging en interfacelabels zijn actuele toestand en worden niet opgeslagen.
