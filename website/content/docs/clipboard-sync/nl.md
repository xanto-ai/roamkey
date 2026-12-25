---
title: Hoe klembordsynchronisatie tussen je computers werkt
description: Wat de klembordsynchronisatie van RoamKey verstuurt, de schakelaar voor elke richting en elke computer, hoe je wachtwoordbeheerders erbuiten houdt en wat de beperkingen zijn.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over klembordsynchronisatie, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Kopieer tekst op de ene computer en plak hem op een andere: RoamKey synchroniseert het klembord in beide richtingen tussen verbonden computers. Het omvat platte tekst tot 100 MiB per keer kopiëren, en op macOS en Windows ook bestanden en mappen. Nieuwe verbindingen hebben het aan, en elke richting kan per paar computers worden uitgezet.

![Op een Mac gekopieerde tekst wordt geplakt in een venster op een Windows-computer](/media/clipboard.en.webp)

## Wat wordt gesynchroniseerd

- **Tekst** op macOS, Windows en Linux. Hij wordt verstuurd zodra je hem kopieert.
- **Bestanden en mappen** op macOS en Windows. Ze worden alleen verstuurd als je plakt; zie [Bestanden kopiëren en slepen](/docs/copying-files/).

Klembordtekst bereikt ook computers die in de opstelling niet naast de hoofdcomputer staan. Een computer die nog wacht om toegevoegd te worden, krijgt niets; zie [Een computer toevoegen](/docs/adding-a-computer/).

## Eén schakelaar per richting

Elke richting wordt apart bewaakt, en beide kanten moeten het toestaan om klembordtekst die kant op te laten gaan.

| Richting | Sleutel in `config.toml` | Waar | In het instellingenvenster |
| --- | --- | --- | --- |
| Uitgaand | `clipboard_send` | elke vermelding `[[clients]]` | **Klembord delen met de andere computer** |
| Inkomend | `clipboard_receive` | elke vermelding `[authorized_fingerprints]` | **Klembord van de andere computer accepteren** |

Met `clipboard_send` aan gaat wat je op deze computer kopieert naar die andere computer. Met `clipboard_receive` aan wordt klembordtekst van die andere computer op het klembord van deze computer gezet.

![Elke richting van het klembord heeft een eigen schakelaar: als een ervan uit staat, stoppen kopieën in die richting en komen ze in de andere richting nog steeds aan](/media/clipboard-direction.webp)

Bestanden hebben hun eigen paar schakelaars, `file_send` en `file_receive`, op dezelfde twee plekken. Tekst wordt beoordeeld op de sleutels `clipboard_*` en bestanden op de sleutels `file_*`, dus als je bestanden uitzet, blijft de synchronisatie van tekst doorlopen, en omgekeerd. In elke richting worden beide kanten gecontroleerd.

In een met de hand geschreven `config.toml` telt een ontbrekende klembordsleutel als uit, en een ontbrekende bestandssleutel volgt de klembordsleutel. De standaardwaarden van nieuwe verbindingen staan in [Standaardinstellingen voor delen](/docs/configuration/#sharing-defaults).

## Klembord van een bestuurde computer

Een computer die alleen wordt bestuurd, heeft geen vermelding `[[clients]]` voor de computer die hem bestuurt. Hij kan zijn klembord toch versturen: zijn gekopieerde inhoud gaat terug via de bestaande inkomende verbinding van de besturende computer. Eén computer in het midden kan zo de andere aansturen, en je hoeft niet elke computer als client van elke andere in te stellen. Beide kanten staan het toe:

- **Bestuurde computer**: `clipboard_send = true` bij de vermelding `[authorized_fingerprints]` van de besturende computer (in het instellingenvenster: **Klembord terugsturen naar de andere computer**).
- **Besturende computer**: `clipboard_receive = true` bij de vermelding `[[clients]]` van die computer (in het instellingenvenster: **Klembord van de andere computer accepteren**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

De besturende computer past de tekst toe en stuurt hem door naar zijn andere klembordpartners, zodat alle computers hetzelfde klembord krijgen. Wat je op de bestuurde computer kopieert, wordt alleen verstuurd zolang de besturende computer verbonden is. Een kopie die wordt gemaakt terwijl de verbinding is verbroken, komt niet in de wachtrij.

## Apps buiten het klembord houden

Een uitsluitingslijst markeert programma’s waarvan de klembordinhoud nooit mag worden doorgestuurd, zoals wachtwoordbeheerders, gevoelige editors of Apple Berichten. RoamKey controleert de app die op het moment van kopiëren vooraan staat.

Open in het instellingenvenster **Privacy van het klembord → Beheren**. Daar staat een doorzoekbare kiezer met de apps die nu op deze computer draaien, met naam en pictogram, en een lijst met de apps die nu zijn uitgesloten, elk met één klik te verwijderen.

![Het venster “Privacy van het klembord” met twee uitgesloten apps en een keuzelijst om er nog een toe te voegen](/media/window-clipboard-privacy.en.webp)

In `config.toml` heet de lijst `clipboard_suppress_apps`, met één vak per systeem:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Elke computer leest en schrijft alleen het vak van zijn eigen systeem en laat de andere ongemoeid. Eén configuratiebestand kan zo op meerdere computers worden gebruikt, bijvoorbeeld via een dotfiles-repository, zonder dat een computer zijn identificaties in het verkeerde vak schrijft.

## Automatisch uitsluiten op macOS

Naast je lijst laat RoamKey op macOS klembordinhoud weg die het type [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) draagt. Dit is de afspraak in de community die 1Password, Bitwarden, KeePassXC en de meeste moderne wachtwoordbeheerders gebruiken, dus wat zij kopiëren wordt uitgesloten zonder vermelding in de lijst.

## Drie of meer computers

Elke kopie die RoamKey verstuurt, draagt de vingerafdruk van het certificaat van de computer waar ze vandaan komt. RoamKey onthoudt de herkomst en inhoud van elke kopie gedurende 1 seconde en geeft dezelfde kopie niet nog eens door. Bij drie of meer computers komt een kopie dus niet terug bij waar ze begon: van A naar B naar C gaat niet terug naar A.

## Lange tekst

Het kopiëren van lange tekst is nieuw. Tot nu toe is het alleen op macOS getest, nog niet op Windows of Linux.

Korte tekst reist mee met de aankondiging van de kopie. Tekst die langer is dan een paar kilobyte, wordt meteen door de andere computer opgehaald, via dezelfde versleutelde TCP-verbinding die bestanden gebruiken. Dit werkt onder deze voorwaarden:

- **Beide computers hebben een versie nodig die lange tekst ondersteunt.** Een computer met een oudere versie krijgt nog wel korte tekst.
- **De TCP-poort moet bereikbaar zijn.** Hij heeft hetzelfde nummer als de UDP-poort voor invoer, standaard `4252`; zie [Firewall en poorten](/docs/command-line/#firewall-and-ports).
- **Alleen de klembordschakelaars tellen.** Lange tekst volgt `clipboard_send` en `clipboard_receive`, niet de schakelaars voor bestanden.

Een melding laat je weten wanneer een tekst boven de limiet zit, wanneer een verbonden computer een versie heeft die te oud is voor lange tekst, en wanneer een lange tekst niet is aangekomen. Tijdens een trage overdracht zegt één melding dat de tekst wordt ontvangen en de volgende dat je hem nu kunt plakken. Op Windows en Linux moet voor deze meldingen het vensterproces van RoamKey draaien; draait alleen de achtergrondservice, dan worden ze niet getoond en staat in het logboek alleen dat een bericht niet is getoond, zonder de tekst ervan.

Op Linux heeft lange tekst ook enkele eigen beperkingen:

- Zolang er lange tekst op het klembord staat, wordt het klembord twee keer per seconde volledig gelezen, omdat Linux geen goedkope manier biedt om een wijziging op te merken.
- Dezelfde lange tekst nog eens kopiëren verstuurt hem niet opnieuw. Kopieer er iets anders tussendoor.
- De uitsluitingslijst wordt pas gecontroleerd nadat de tekst is gelezen, dus schakel niet weg van een app op de lijst direct nadat je een lange tekst hebt gekopieerd.
- Onder X11 kunnen sommige programma’s heel lange tekst mogelijk niet plakken. Bepalend is de maximale aanvraaggrootte van de X-server, vaak rond de 16 MiB.

## Beperkingen

- **Alleen tekst en bestanden**, en bestanden alleen op macOS en Windows. Afbeeldingen en opgemaakte tekst (RTF, HTML) worden niet gesynchroniseerd, en een klembord met meerdere indelingen tegelijk ook niet.
- **Tekst tot 100 MiB per keer kopiëren.** Langere tekst wordt niet verstuurd, en een melding zegt dat. Het klembord van de computer waarop je hebt gekopieerd, wordt daardoor niet beïnvloed.
- **Alleen UTF-8.** Ongeldige bytereeksen worden geweigerd.
- **Zeer snelle kopieën kunnen als één tellen.** RoamKey merkt een wijziging op door het klembord met tussenpozen te controleren, omdat macOS er geen eigen gebeurtenis voor heeft. Twee kopieën vlak na elkaar, binnen één controle, kunnen samenvallen.
- **Verbindingen uit een eerdere versie.** Een verbinding die de hoofdcomputer automatisch maakte in een versie die bij nieuwe computers nog niets vroeg, krijgt geen klembordtekst totdat de aanwijzer één keer naar die computer is gegaan. Zie [Hoe RoamKey de verbinding versleutelt](/docs/encryption/#connections-from-earlier-versions).
