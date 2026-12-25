---
title: RoamKey installeren op macOS, Windows en Linux, en bijwerken
description: Installeer RoamKey met het installatieprogramma voor macOS of Windows of op Linux, stel toestemmingen en de firewall in, start het bij het inloggen en werk bij vanaf oudere versies.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over installeren en bijwerken, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Haal het installatieprogramma voor macOS of Windows op via de [downloadpagina](/download/) en voer het uit. Voor Linux is er nog geen pakket, dus je bouwt RoamKey vanuit de broncode. RoamKey werkt zichzelf niet bij: om bij te werken stop je het en installeer je de nieuwe versie over de oude heen, op elke computer. Instellingen, verbindingen en autorisaties blijven behouden.

## macOS

1. Download de `.dmg`. Hiervoor zijn Apple silicon en macOS 15 of hoger nodig. Op een Intel-Mac [bouw je vanuit de broncode](/docs/building-from-source/).
2. Open de `.dmg` en sleep `RoamKey.app` naar `Applications`.
3. Start de app. Releasebuilds zijn ondertekend met een Developer ID en door Apple genotariseerd, dus macOS opent de app zonder de waarschuwing die het toont voor apps van niet-geïdentificeerde ontwikkelaars.
4. Geef de systeemtoestemmingen die RoamKey nodig heeft. Als Toegankelijkheid nog niet is toegestaan, opent een venster **RoamKey instellen**. Het toont Toegankelijkheid en Invoer vastleggen met hun huidige status en bij elk een knop **Instellingen openen**, die naar het bijbehorende onderdeel van Systeeminstellingen springt. Het venster ververst zichzelf, en zodra alles is toegestaan, start RoamKey vanzelf opnieuw.

![Het installatievenster op een Mac met de twee rechten waar RoamKey om vraagt, “Toegankelijkheid” en “Invoer vastleggen”, allebei nog niet toegestaan](/media/window-permissions.en.webp)

Over de toestemmingen:

- Staat Toegankelijkheid aan maar zegt Invoer vastleggen na ongeveer tien seconden nog steeds “Niet toegestaan”, dan biedt het venster een knop **RoamKey opnieuw starten**. Toegankelijkheid alleen is genoeg om RoamKey te laten werken.
- Het venster eerder sluiten is prima. Bij de volgende start wordt opnieuw gecontroleerd en verschijnt het venster weer zolang Toegankelijkheid nog ontbreekt.
- De eerste keer dat je in Finder bestanden plakt die op een andere computer zijn gekopieerd, vraagt macOS ook of RoamKey Finder mag besturen; zie [Bestanden kopiëren en slepen](/docs/copying-files/#copy-and-paste).
- Een ontwikkelbuild, die niet vanuit een `.app`-bundel draait, vraagt je om te stoppen en opnieuw te openen in plaats van zelf opnieuw te starten.

De geïnstalleerde app draait als app in de menubalk en houdt geen pictogram in het Dock zichtbaar. Gebruik het onderdeel in de menubalk om het RoamKey-venster te openen of om RoamKey te stoppen.

### Schermbeveiliging en een vergrendelde Mac

Terwijl deze Mac een andere computer bestuurt, voorkomt RoamKey dat macOS de schermbeveiliging bij inactiviteit start of het scherm uitzet. Dit eindigt zodra de aanwijzer terugkeert naar deze Mac.

Wordt de Mac toch vergrendeld nadat een bestuurde computer in de slaapstand gaat of de verbinding verbreekt, dan geeft RoamKey het doorsturen vrij en toont het de bevestigde herstelstatus op die computer. Gebruik het toetsenbord dat fysiek op de Mac is aangesloten: Shift is een onschuldige toets om te wekken. Wacht dan op de status en typ het wachtwoord van de Mac alleen zolang de andere computer nog **vergrendeld** meldt. Het dialoogvenster heeft geen wachtwoordveld, en RoamKey leest of verstuurt het wachtwoord nooit. Wordt de status **niet beschikbaar**, schakel dan de monitor naar de Mac over, of gebruik Touch ID, Apple Watch of je hardwareschakelaar voor invoer.

## Windows

1. Download de `-setup.exe` en voer hem uit. Hiervoor is 64-bits Windows 10 of hoger nodig; hij installeert voor de huidige gebruiker in `%LOCALAPPDATA%\Programs\RoamKey` en heeft geen beheerdersrechten nodig.
2. Start RoamKey vanaf de laatste pagina van het installatieprogramma of vanuit het Startmenu.

Een nieuwer installatieprogramma uitvoeren vervangt de geïnstalleerde versie en sluit RoamKey eerst af. Verwijderen laat je instellingen staan.

**Systeemvak.** Het RoamKey-venster sluiten stopt RoamKey niet. Het verdwijnt in het systeemvak en blijft invoer delen.

- Klik met de linkermuisknop op het pictogram in het systeemvak om het RoamKey-venster te tonen of te verbergen.
- Klik met de rechtermuisknop voor **RoamKey openen** en **RoamKey stoppen**. Stoppen via dat menu is het enige wat het delen van invoer stopt.
- Windows 11 zet nieuwe pictogrammen in het systeemvak standaard in het uitklapmenu voor extra pictogrammen (de pijl `^`). Sleep het RoamKey-pictogram uit dat menu naar de taakbalk om het zichtbaar te houden, of vind het onder Instellingen → Persoonlijke instellingen → Taakbalk → Andere systeemvakpictogrammen.

**Windows Firewall.** Als RoamKey start en de firewall nog geen regel voor dit programma heeft, vraagt het één keer om bevestiging als beheerder en voegt het een inkomende regel toe die `roamkey.exe` toestaat voor TCP en UDP. Als je weigert, vraagt RoamKey het niet opnieuw. Voer `roamkey firewall` uit vanaf een prompt met verhoogde rechten om de regel later toe te voegen; `roamkey firewall --remove` verwijdert hem en `--dry-run` toont de opdrachten.

**Starten met Windows.** RoamKey registreert zichzelf om te starten als je inlogt; je hoeft niets met de hand in te stellen. Zie [Openen bij inloggen](#launch-at-login).

## Linux

RoamKey is nog niet verpakt in de repositories van distributies (Arch, Fedora, nixpkgs). Bouw het vanuit de broncode, of gebruik de Nix-flake, die is beschreven in de [README van de flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). De stappen staan in [RoamKey bouwen vanuit de broncode](/docs/building-from-source/).

Na het bouwen installeren de optionele opdrachten hieronder het programma, het app-pictogram, het bureaubladbestand en een regel voor firewalld. De regel dekt alleen UDP; sta voor lange tekst ook zelf hetzelfde poortnummer via TCP toe.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Openen bij inloggen

RoamKey start op de achtergrond als je inlogt, zodat een machine die alleen wordt bestuurd na een herstart klaar is zonder dat iemand de app opent. Het start met `--hidden`: geen hoofdvenster, alleen het pictogram in de menubalk of het systeemvak. Op macOS verschijnt het venster **RoamKey instellen** nog steeds als er een systeemtoestemming ontbreekt.

Het staat standaard aan. Zet het uit met **Openen bij inloggen** in het gedeelte Algemeen van het instellingenvenster, of met `launch_at_login = false` in `config.toml`. Bij elke start vergelijkt de achtergrondservice het inlogonderdeel met de instelling en het huidige programmapad, en corrigeert het onderdeel als de app is verplaatst.

![De groep “Algemeen” van het venster “Instellingen”: taal, hostnaam en poort, vingerafdruk van het certificaat en “Openen bij inloggen”](/media/window-general.en.webp)

| Systeem | Waar het inlogonderdeel staat |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, die de `.app`-bundel opent met `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Waarde `RoamKey` onder `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, die `"<path>\roamkey.exe" --hidden` uitvoert |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (standaard `~/.config/autostart/`), die `roamkey --hidden` uitvoert |

Beperkingen:

- De Flatpak-build registreert zichzelf niet om bij het inloggen te starten, omdat de sandbox zijn configuratiemap en programmapad voor het bureaublad verbergt. Gebruik de instellingen voor automatisch starten van je bureaubladomgeving als je dat wilt.
- Als je `launch_at_login` met de hand op `false` zet in `config.toml`, wordt het inlogonderdeel pas verwijderd de volgende keer dat RoamKey start. De schakelaar in het instellingenvenster werkt direct.
- Op Windows kan RoamKey de uitvoer van `reg` en `netsh` niet betrouwbaar lezen als het programmapad niet-ASCII-tekens bevat (bijvoorbeeld een Chinese gebruikersnaam). Het schrijft het inlogonderdeel dan bij elke start opnieuw, en de eenmalige firewallvraag kan opnieuw verschijnen, ook al bestaat de regel. Alles blijft werken.
- Een build die vanuit een uitgecheckte broncode draait (een programmapad onder een map `target`, of op macOS ergens buiten een `.app`-bundel) wordt nooit geregistreerd.

`--hidden` werkt bij elke start (`roamkey --hidden`), en de omgevingsvariabele `ROAMKEY_HIDDEN` heeft hetzelfde effect. Als op Windows het pictogram in het systeemvak niet kan worden gemaakt, wordt het hoofdvenster toch getoond, zodat de app bereikbaar blijft. De achtergrondservice negeert de vlag.

## Bijwerken naar een nieuwe versie

RoamKey werkt zichzelf niet bij. Stop het, installeer de nieuwe versie over de oude heen en doe hetzelfde op je andere computers. Gebruik op alle computers dezelfde versie.

### Vanaf een versie met met de hand ingestelde verbindingen

Verbindingen en autorisaties die je al hebt, blijven werken en er hoeft niets opnieuw te worden ingesteld. RoamKey kiest het scherm op basis van wat de configuratie bevat:

- Een computer met uitgaande verbindingen opent als **hoofdcomputer**, ook als hij ook geautoriseerde inkomende computers heeft.
- Een computer met alleen inkomende autorisaties opent als **bestuurd**.
- Een computer met geen van beide opent op het beginscherm.

Een geautoriseerde computer geldt als een hoofdcomputer waar deze computer al bij hoort: hij maakt zonder te vragen opnieuw verbinding, en elke andere hoofdcomputer moet het je eerst vragen. Als zo’n hoofdcomputer verschijnt, verbindt en zich als hoofdcomputer aankondigt, legt RoamKey hem vast als de hoofdcomputer van deze computer.

Een hoofdcomputer houdt nu actief een verbinding met elke ingeschakelde verbinding, ook met die je met de hand hebt toegevoegd. Eerder werd de verbinding gemaakt toen de aanwijzer voor het eerst naar die kant ging. Elke tegel toont daardoor een juiste status verbonden of offline. Een computer die niet de hoofdcomputer is, gedraagt zich zoals voorheen.

Terug naar een oudere versie is mogelijk. De oudere versie negeert de nieuwe configuratiesleutels en leest het bestand zoals gewoonlijk, maar zodra hij de configuratie bewaart, laat hij ze vallen. Als je daarna opnieuw bijwerkt, wordt de rol opnieuw uit de inhoud bepaald en worden de vastgelegde vingerafdrukken bij verbindingen opnieuw geleerd. De sleutels worden beschreven in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Vanaf een versie zonder het opstellingscanvas

Er hoeft niets opnieuw te worden ingesteld. De eerste keer dat een hoofdcomputer start, bouwt RoamKey de opstelling op uit wat er is: de hoofdcomputer staat in het midden en elke verbinding gaat naar de cel aan de kant die ze had (`position`). Hadden twee verbindingen dezelfde kant, dan wordt de tweede automatisch geplaatst. De opstelling wordt meteen bewaard.

Verbindingen die al bestaan, gelden als toegevoegd, dus ze verbinden zonder dat je ze erin sleept. Over computers die je had afgewezen maar niet toegevoegd, wordt eenmalig opnieuw gevraagd, omdat die keuze vroeger alleen werd bewaard zolang RoamKey draaide.

RoamKey blijft `position` schrijven als de kant naast de hoofdcomputer en laat het ongewijzigd voor een computer die niet naast de hoofdcomputer staat. Een versie zonder het canvas vindt de computers die de hoofdcomputer raken dus nog steeds aan de kant waar ze stonden. Teruggaan naar zo’n versie heeft deze gevolgen:

- Computers die de hoofdcomputer niet raken, kunnen daar niet worden geplaatst. Elk verschijnt aan de kant waar het de hoofdcomputer het laatst raakte, mogelijk bovenop een andere computer, en van twee computers aan dezelfde kant wordt er maar één ingeschakeld.
- De tabel `[arrangement]` en de andere nieuwe sleutels worden genegeerd en gaan verloren zodra de oudere versie de configuratie bewaart. Als je daarna opnieuw bijwerkt, wordt de opstelling opnieuw opgebouwd uit `position`, zoals hierboven, dus computers die verder weg stonden, moeten opnieuw worden verplaatst.
- Ga je terug naar een versie die bij nieuwe computers met **Toestaan** en **Negeren** om een keuze vroeg maar nog geen canvas had, dan wordt over computers die je had afgewezen na een herstart opnieuw gevraagd. Computers die bij een wissel van hoofdcomputer waren meegekomen en nog niet verbonden waren, tonen daar “Wacht op je toestemming”.

## Bijwerken vanaf Mousehop

RoamKey en Mousehop gebruiken verschillende protocolidentificaties en kunnen niet met elkaar verbinden. Vervang Mousehop op al je computers tegelijk door RoamKey.

RoamKey bewaart zijn instellingen in `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` op Windows). Mousehop, de vorige release, gebruikte de map `mousehop`. Bij het starten importeert RoamKey de instellingen van Mousehop als aan twee voorwaarden is voldaan:

- RoamKey heeft nog geen eigen configuratie: er is geen `roamkey.pem` en `config.toml` ontbreekt of is leeg.
- De map van Mousehop bestaat.

RoamKey kopieert dan de `config.toml` van Mousehop en zijn certificaat, hernoemd naar `roamkey.pem`. De map van Mousehop blijft onaangeroerd. Mislukt het kopiëren, dan worden de gedeeltelijke bestanden verwijderd en wordt de import bij de volgende start opnieuw geprobeerd. Er wordt niets geïmporteerd als je `--config` meegeeft, of als RoamKey al een certificaat of een niet-lege `config.toml` heeft.

Omdat het certificaat wordt overgenomen, blijft de vingerafdruk hetzelfde en houden verbindingen en autorisaties hun instellingen. Zie [Standaardinstellingen voor delen](/docs/configuration/#sharing-defaults).
