# Dutch: new versions of RoamKey.

## Card in the main window: titles
update-available = RoamKey { $version } is beschikbaar
update-behind = Sommige computers hebben een oudere versie
update-preparing = RoamKey { $version } wordt voorbereid…
update-waiting-files = Er zijn nog bestanden onderweg
update-blocked-one = “{ $name }” is niet gereed
update-blocked-here = Deze computer is niet gereed
update-blocked-some =
    { $n ->
        [one] { $n } computer is niet gereed
       *[other] { $n } computers zijn niet gereed
    }
update-countdown =
    { $n ->
        [one] Installatie over { $n } seconde
       *[other] Installatie over { $n } seconden
    }
update-installing = RoamKey { $version } wordt geïnstalleerd…
update-done = Bijgewerkt naar RoamKey { $version }
update-one-more-step = Bijgewerkt, nog één stap te gaan
update-not-all = Sommige computers zijn niet bijgewerkt
update-not-done = De update is niet gelukt

## Card in the main window: explanations below the title
update-this-has = Deze computer heeft versie { $version }
update-this-is-new = Deze computer heeft versie { $version } al
update-count =
    { $n ->
        [one] { $n } van de { $m } computers wordt bijgewerkt
       *[other] { $n } van de { $m } computers worden bijgewerkt
    }
update-on-host = Start de update op de hoofdcomputer “{ $name }”
update-by-hand = Voor computers die je handmatig bijwerkt, vind je het installatieprogramma via “Downloadpagina”
update-keep-working = Je kunt gewoon doorwerken. De installatie begint zodra alles gereed is
update-keep-working-all = Je kunt gewoon doorwerken. De installatie begint pas als alle computers gereed zijn
update-files-moving = De update gaat verder zodra alle bestanden zijn aangekomen
update-nothing-installed = Er is nog niets geïnstalleerd
update-will-reopen = RoamKey sluit en opent vanzelf weer; het toetsenbord en de muis werken even niet
update-started-by = Gestart op de hoofdcomputer “{ $name }”
update-all-done =
    { $n ->
        [2] Beide computers zijn bijgewerkt
        [one] { $n } computer is bijgewerkt
       *[other] Alle { $n } computers zijn bijgewerkt
    }

## Card in the main window: list of computers
update-this-computer = Deze computer
update-plan-update = Wordt bijgewerkt
update-plan-current = Heeft de nieuwste versie
update-plan-offline = Offline, wordt deze keer niet bijgewerkt
update-plan-too-old = Versie te oud om zichzelf bij te werken; werk handmatig bij
update-plan-platform = Werk op dit systeem handmatig bij; via “Downloadpagina” lees je hoe
update-plan-disk-image = Verplaats RoamKey eerst naar de map “Apps” en open het daarna vanuit die map
update-plan-not-writable = RoamKey kan op de huidige plek niet worden vervangen; werk handmatig bij
update-plan-not-installed = Niet geïnstalleerd met het installatieprogramma; werk handmatig bij
update-plan-there = Werk RoamKey bij op die computer
update-stage-idle = Wacht
update-stage-downloading = Downloaden, { $n }%
update-stage-checking = Download controleren
update-stage-ready = Gereed
update-stage-installing = Installeren
update-stage-done = Bijgewerkt
update-rolled-back = Niet bijgewerkt; de oude versie is terug
update-needs-permission = Bijgewerkt, maar het toetsenbord en de muis werken nog niet. Volg op die computer de stappen die RoamKey toont om dit opnieuw toe te staan
update-needs-permission-here = Bijgewerkt, maar het toetsenbord en de muis werken nog niet. Volg de stappen die RoamKey toont om dit opnieuw toe te staan

## Why something did not work
update-error-no-info = Geen antwoord van GitHub, Gitee of roamkey.ai. Controleer de internetverbinding
update-error-bad-info = De ontvangen informatie over nieuwe versies is niet te vertrouwen en is niet gebruikt. Probeer het later opnieuw
update-error-not-offered = Deze versie is teruggetrokken en kan niet meer worden geïnstalleerd
update-error-download = De download is niet voltooid. Controleer de internetverbinding
update-error-corrupt = Het gedownloade bestand is niet het juiste en is daarom niet geïnstalleerd
update-error-publisher = De gedownloade app komt niet van de makers van RoamKey en is daarom niet geïnstalleerd
update-error-no-space = Niet genoeg vrije ruimte
update-error-not-writable = Geen toestemming om RoamKey te vervangen; werk handmatig bij
update-error-system-too-old = Het besturingssysteem is te oud voor deze versie
update-error-install = Installeren is niet gelukt; de oude versie wordt nog gebruikt
update-error-did-not-start = De nieuwe versie ging niet open, dus de oude is terug
update-error-busy = Er is al een andere update bezig
update-error-interrupted = RoamKey is halverwege gesloten of de computer is uitgezet
update-error-offline = De computer is offline gegaan
update-error-missing = Sinds de update niet meer verbonden. Controleer of de computer aanstaat en RoamKey is geopend
update-error-other = Er ging onverwacht iets mis. Probeer het opnieuw

## Card in the main window: buttons
update-start = Bijwerken
update-start-all = Alle bijwerken
update-skip = Deze versie overslaan
update-whats-new = Wat is er nieuw?
update-details = Details tonen
update-less = Minder tonen
update-page = Downloadpagina
update-retry = Opnieuw proberen
update-without-failed = Eerst de andere bijwerken
update-cancel = Annuleren
update-dismiss = Begrepen

## Settings window, "About" group
update-auto-title = Automatisch zoeken naar nieuwe versies
update-auto-hint = Bezoekt één keer per dag GitHub, Gitee en roamkey.ai. Er wordt niets over jou verstuurd.
update-check-title = Nieuwe versie
update-check-button = Nu zoeken
update-view = Bekijken
update-check-never = Nog niet gezocht
update-checking = Zoeken…
update-up-to-date = Je hebt de nieuwste versie
update-check-failed = Zoeken naar een nieuwe versie is niet gelukt

## System notifications, once per version while the window is closed
update-notify-available = RoamKey { $version } is beschikbaar. Open RoamKey om het bij te werken.
update-notify-on-host = RoamKey { $version } is beschikbaar. Start de update op de hoofdcomputer “{ $name }”.
