# Dutch: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Bestanden van “{ $name }” worden ontvangen…
        [1] “{ $what }” wordt ontvangen van “{ $name }”…
       *[other] { $count } bestanden worden ontvangen van “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Bestanden van een andere computer worden ontvangen…
        [1] “{ $what }” wordt ontvangen van een andere computer…
       *[other] { $count } bestanden worden ontvangen van een andere computer…
    }
notify-receiving-sized =
    { $count ->
        [0] Bestanden van “{ $name }” worden ontvangen ({ $size })…
        [1] “{ $what }” wordt ontvangen van “{ $name }” ({ $size })…
       *[other] { $count } bestanden worden ontvangen van “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Bestanden van een andere computer worden ontvangen ({ $size })…
        [1] “{ $what }” wordt ontvangen van een andere computer ({ $size })…
       *[other] { $count } bestanden worden ontvangen van een andere computer ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] De bestanden zijn klaar. Druk nogmaals op de toetscombinatie voor plakken om ze te plakken
        [1] “{ $what }” is klaar. Druk nogmaals op de toetscombinatie voor plakken om te plakken
       *[other] { $count } bestanden zijn klaar. Druk nogmaals op de toetscombinatie voor plakken om ze te plakken
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Bestanden niet ontvangen: de verbinding met “{ $name }” is verbroken
        [1] “{ $what }” niet ontvangen: de verbinding met “{ $name }” is verbroken
       *[other] { $count } bestanden niet ontvangen: de verbinding met “{ $name }” is verbroken
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Bestanden niet ontvangen: de verbinding met een andere computer is verbroken
        [1] “{ $what }” niet ontvangen: de verbinding met een andere computer is verbroken
       *[other] { $count } bestanden niet ontvangen: de verbinding met een andere computer is verbroken
    }
notify-failed-no-space =
    { $count ->
        [0] Bestanden niet ontvangen: deze computer heeft geen ruimte meer
        [1] “{ $what }” niet ontvangen: deze computer heeft geen ruimte meer
       *[other] { $count } bestanden niet ontvangen: deze computer heeft geen ruimte meer
    }
notify-failed-not-writable = Neerzetten in deze map is niet mogelijk: geen toestemming om er te schrijven
notify-failed-path-too-long =
    { $count ->
        [0] Bestanden niet ontvangen: het bestemmingspad is te lang
        [1] “{ $what }” niet ontvangen: het bestemmingspad is te lang
       *[other] { $count } bestanden niet ontvangen: het bestemmingspad is te lang
    }
notify-failed-contains-link =
    { $count ->
        [0] Bestanden niet overgedragen: ze bevatten symbolische links, die niet via slepen kunnen worden overgedragen. Gebruik in plaats daarvan kopiëren en plakken
        [1] “{ $what }” niet overgedragen: bevat symbolische links, die niet via slepen kunnen worden overgedragen. Gebruik in plaats daarvan kopiëren en plakken
       *[other] { $count } bestanden niet overgedragen: ze bevatten symbolische links, die niet via slepen kunnen worden overgedragen. Gebruik in plaats daarvan kopiëren en plakken
    }
notify-failed-return-lost =
    { $count ->
        [0] Bestanden niet ontvangen bij het terugslepen naar deze computer. Sleep opnieuw of gebruik kopiëren en plakken
        [1] “{ $what }” niet ontvangen bij het terugslepen naar deze computer. Sleep opnieuw of gebruik kopiëren en plakken
       *[other] { $count } bestanden niet ontvangen bij het terugslepen naar deze computer. Sleep opnieuw of gebruik kopiëren en plakken
    }
notify-failed-not-sent =
    { $count ->
        [0] Bestanden niet verzonden naar “{ $name }”: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
        [1] “{ $what }” niet verzonden naar “{ $name }”: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
       *[other] { $count } bestanden niet verzonden naar “{ $name }”: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Bestanden niet verzonden naar een andere computer: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
        [1] “{ $what }” niet verzonden naar een andere computer: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
       *[other] { $count } bestanden niet verzonden naar een andere computer: die computer is niet verbonden of het verzenden van bestanden ernaartoe staat uit
    }
notify-send-failed =
    { $count ->
        [0] Bestanden niet verzonden: een bestand kon niet worden gelezen of is tijdens het verzenden gewijzigd
        [1] “{ $what }” niet verzonden: kon niet worden gelezen of is tijdens het verzenden gewijzigd
       *[other] { $count } bestanden niet verzonden: een bestand kon niet worden gelezen of is tijdens het verzenden gewijzigd
    }
notify-failed-other =
    { $count ->
        [0] Bestanden niet ontvangen: zie het RoamKey-logboek voor details
        [1] “{ $what }” niet ontvangen: zie het RoamKey-logboek voor details
       *[other] { $count } bestanden niet ontvangen: zie het RoamKey-logboek voor details
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Bestanden kunnen hier niet worden neergezet. De bestanden zijn bewaard in de ontvangstmap
notify-failed-moved-away = De aanwijzer had de neerzetpositie verlaten, dus er is niets in de app geplaatst. De bestanden zijn bewaard in de ontvangstmap
notify-failed-input-changed = Tijdens de overdracht was er een klik, toetsaanslag of vensterwissel, dus er is niets in de app geplaatst. De bestanden zijn bewaard in de ontvangstmap
notify-failed-not-accepted = De app heeft de ontvangst van de bestanden niet bevestigd. Ze zijn bewaard in de ontvangstmap. Controleer de app en sleep ze zo nodig opnieuw erin
notify-failed-elevated = Dit venster draait als beheerder en kan niets accepteren dat wordt neergezet. De bestanden zijn bewaard in de ontvangstmap
notify-failed-folder-gone = De oorspronkelijke map bestaat niet meer, dus er is niets in geplaatst. De bestanden zijn bewaard in de ontvangstmap
notify-failed-not-placed = De bestanden konden niet in de oorspronkelijke map worden geplaatst. Ze zijn bewaard in de ontvangstmap
notify-failed-no-room = Er is niet genoeg ruimte op de schijf van die map, dus de bestanden konden er niet in worden geplaatst. Ze zijn bewaard in de ontvangstmap

## The transfer window (macOS)

notify-window-waiting = Wachten tot de andere computer verstuurt…
notify-window-received = Ontvangen: { $done }
notify-window-received-of = Ontvangen: { $done } van { $total }
notify-window-placing = Plaatsen in “{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] De bestanden zijn in “{ $folder }” geplaatst
        [1] “{ $what }” is in “{ $folder }” geplaatst
       *[other] { $count } bestanden zijn in “{ $folder }” geplaatst
    }
notify-window-done-app =
    { $count ->
        [0] De bestanden zijn in de app geplaatst
        [1] “{ $what }” is in de app geplaatst
       *[other] { $count } bestanden zijn in de app geplaatst
    }
notify-window-pasted =
    { $count ->
        [0] De bestanden zijn ontvangen en geplakt
        [1] “{ $what }” is ontvangen en geplakt
       *[other] { $count } bestanden zijn ontvangen en geplakt
    }
notify-window-cancelled =
    { $count ->
        [0] Ontvangst van de bestanden geannuleerd
        [1] Ontvangst van “{ $what }” geannuleerd
       *[other] Ontvangst van { $count } bestanden geannuleerd
    }
notify-window-cancel = Annuleer
notify-window-reveal = Toon in Finder
notify-window-close = Sluit

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } link is niet overgedragen (symbolische links kunnen niet naar Windows worden gestuurd)
       *[other] { $count } links zijn niet overgedragen (symbolische links kunnen niet naar Windows worden gestuurd)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } link is niet overgedragen (symbolische links kunnen niet naar Windows worden gestuurd); de overige bestanden zijn ontvangen
       *[other] { $count } links zijn niet overgedragen (symbolische links kunnen niet naar Windows worden gestuurd); de overige bestanden zijn ontvangen
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } link is niet verzonden (symbolische links en junctions kunnen niet naar andere computers worden gestuurd)
       *[other] { $count } links zijn niet verzonden (symbolische links en junctions kunnen niet naar andere computers worden gestuurd)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } link is niet verzonden (symbolische links en junctions kunnen niet naar andere computers worden gestuurd); de overige bestanden zijn verzonden
       *[other] { $count } links zijn niet verzonden (symbolische links en junctions kunnen niet naar andere computers worden gestuurd); de overige bestanden zijn verzonden
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } naam is op deze computer niet bruikbaar en hernoemd:
       *[other] { $count } namen zijn op deze computer niet bruikbaar en hernoemd:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] en { $count } meer; lijst in het RoamKey-logboek
       *[other] en { $count } meer; lijst in het RoamKey-logboek
    }
notify-renamed-more-short =
    { $count ->
        [one] en { $count } meer
       *[other] en { $count } meer
    }

## Long text

notify-text-too-long = Deze tekst is te lang om naar je andere computers te kopiëren ({ $size }, limiet { $limit }). Sla hem op als bestand en kopieer het bestand.
notify-text-peer-outdated = “{ $name }” heeft een nieuwere versie van RoamKey nodig om lange tekst te ontvangen. Korte tekst blijft gewoon werken.
notify-text-peer-outdated-no-name = De andere computer heeft een nieuwere versie van RoamKey nodig om lange tekst te ontvangen. Korte tekst blijft gewoon werken.
notify-text-failed = De lange tekst die je op “{ $name }” hebt gekopieerd, is niet aangekomen. Kopieer hem opnieuw.
notify-text-failed-no-name = De lange tekst die je op een andere computer hebt gekopieerd, is niet aangekomen. Kopieer hem opnieuw.
notify-text-receiving = Lange tekst van “{ $name }” wordt ontvangen ({ $size })…
notify-text-receiving-no-name = Lange tekst van een andere computer wordt ontvangen ({ $size })…
notify-text-ready = De lange tekst is aangekomen. Je kunt hem nu plakken.

## Other

notify-peer-unsupported = “{ $name }” ondersteunt bestandsoverdracht nog niet. Toetsenbord, muis en het klembord voor tekst blijven werken.
notify-peer-unsupported-no-name = De andere computer ondersteunt bestandsoverdracht nog niet. Toetsenbord, muis en het klembord voor tekst blijven werken.
notify-unnamed-files = Bestanden

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } toetsaanslag is niet aangekomen op “{ $name }”. Controleer wat je daar hebt getypt.
       *[other] { $count } toetsaanslagen zijn niet aangekomen op “{ $name }”. Controleer wat je daar hebt getypt.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } toetsaanslag is niet aangekomen op de andere computer. Controleer wat je daar hebt getypt.
       *[other] { $count } toetsaanslagen zijn niet aangekomen op de andere computer. Controleer wat je daar hebt getypt.
    }
