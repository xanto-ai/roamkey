---
title: Dateien zwischen Mac- und Windows-Computern kopieren und ziehen
description: Dateien auf einem Computer kopieren und auf einem anderen einfügen oder über den Bildschirmrand ziehen. Wie die Übertragung abläuft, wo die Dateien landen und welche Grenzen gelten.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Der Titel dieser Seite über das Kopieren von Dateien neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Kopieren Sie Dateien oder Ordner im Finder auf macOS oder im Datei-Explorer auf Windows, wechseln Sie zu einem anderen Computer und fügen Sie sie ein. Die Dateien werden nur gesendet, wenn Sie einfügen. Sie können sie auch über den Bildschirmrand ziehen. Das funktioniert zwischen Macs und Windows-Computern. Unter Windows ist es neu und braucht mehr Tests, und Linux unterstützt es noch nicht.

![Zwei auf einem Mac kopierte Dateien erscheinen nach dem Einfügen in einem Ordner auf einem anderen Mac](/media/files.en.webp)

## Kopieren und einfügen

Dateien und Ordner, einzeln oder viele und von beliebiger Größe, lassen sich auf einem anderen Computer einfügen. Beim Kopieren wird nur die Liste der Dateien angekündigt. Die Bytes wandern, wenn Sie auf dem empfangenden Computer **⌘V** (macOS) oder **Strg+V** (Windows) drücken.

Drücken Sie auf macOS in einem Finder-Fenster oder auf dem Schreibtisch einmal ⌘V und machen Sie mit etwas anderem weiter. RoamKey fragt den Finder, welcher Ordner in diesem Moment geöffnet ist, lädt im Hintergrund und legt die Dateien dort ab, egal wie lange es dauert. Beim ersten Mal fragt macOS, ob RoamKey den Finder steuern darf. Erlauben Sie es nicht, funktioniert das Einfügen im Finder wie in anderen Apps, unten beschrieben, nur dass Sie bei diesem ersten Mal noch einmal ⌘V drücken. Ändern können Sie das später unter Systemeinstellungen → Datenschutz & Sicherheit → Automation. Ein Finder-Fenster, das keinen echten Ordner zeigt, etwa „Zuletzt benutzt“, Suchergebnisse oder einen Tag, kann die Dateien nicht direkt aufnehmen: Auch dort funktioniert das Einfügen wie in anderen Apps.

In jeder anderen App auf macOS:

1. RoamKey hält das ⌘V zurück und lädt die Dateien nach `~/Library/Caches/RoamKey/received/`.
2. Es legt sie als normale Datei-URLs in die Zwischenablage und reicht das ⌘V dann an die App weiter.
3. Dauert der Download länger als 15 Sekunden, fügt RoamKey nicht automatisch ein, weil Sie dann vielleicht schon etwas anderes tun. Es sagt Ihnen, wenn die Dateien bereit sind; drücken Sie ⌘V erneut, um einzufügen.

Unter Windows läuft es genauso mit Strg+V. Die Dateien werden nach `%LOCALAPPDATA%\RoamKey\Cache\received\` geladen, als Dateiliste in die Zwischenablage gelegt, und dann wird Strg+V an das Programm weitergereicht.

Unter Windows erscheint bei einem Download über 50 MB beim Start ein Hinweis, ebenso bei einem Fehler. Auf macOS zeigt beides ein kleines Fenster, das im nächsten Abschnitt beschrieben ist. Fehler werden außerdem ins Protokoll geschrieben.

## Das Übertragungsfenster auf einem Mac

Eine Übertragung, die länger als eine Sekunde dauert, erscheint auf dem empfangenden Mac in einem kleinen Fenster in der oberen rechten Ecke des Bildschirms: was kommt, von welchem Computer, wie viel schon da ist, und eine Schaltfläche zum Abbrechen. Mehrere Übertragungen können gleichzeitig laufen, jede mit eigener Zeile; bis zu fünf Zeilen werden angezeigt, die laufenden zuerst. Das Fenster sagt, wohin die Dateien gelegt wurden, und verschwindet nach ein paar Sekunden; ein Fehler bleibt stehen, bis Sie ihn schließen. Es gehört zu RoamKey selbst und hängt daher nicht von den Mitteilungseinstellungen des Mac ab.

![Das kleine Fenster in der Ecke eines Mac: eine laufende Übertragung mit Fortschrittsbalken und eine abgeschlossene](/media/window-transfer.en.webp)

Im Ordner liegt nie eine halbe Datei. Dateien werden zuerst im eigenen Cache von RoamKey gesammelt und erst dann in den Ordner verschoben, sodass eine abgebrochene oder gescheiterte Übertragung dort nichts hinterlässt. Wird der Ordner in der Zwischenzeit gelöscht oder umbenannt oder ist sein Datenträger voll oder nicht mehr angeschlossen, bleiben die Dateien einen Tag lang in `~/Library/Caches/RoamKey/drops/`, und das Fenster sagt das. Bei einem Ordner auf einem anderen Datenträger braucht auch das Startvolume genug freien Platz, und die Dateien werden am Ende noch einmal kopiert.

## Die Schalter für Dateien

Das Kopieren von Dateien und das Ziehen über den Bildschirmrand werden für jedes Paar von Computern durch zwei Schalter gesteuert: **Dateien senden** (`file_send`) und **Dateien empfangen** (`file_receive`). Sie sind unabhängig von den Schaltern für Text aus der Zwischenablage; siehe [Ein Schalter für jede Richtung](/docs/clipboard-sync/#one-switch-for-each-direction).

![Die vier Freigabe-Schalter einer Verbindung im Fenster „Einstellungen“: zwei für die Zwischenablage und zwei für Dateien, alle eingeschaltet](/media/window-sharing.en.webp)

Dateien nehmen denselben Weg wie Text. Das gilt auch für einen Hauptcomputer, der zwischen zwei gesteuerten Computern vermittelt.

## Wie die Übertragung funktioniert

- **Tastenkürzel.** Zurückgehalten wird nur ein einfaches ⌘V (macOS) oder Strg+V (Windows). ⌘⇧V, Strg+Umschalt+V und Bearbeiten → Einfügen in einem Menü verhalten sich wie gewohnt.
- **Transport.** Dateien laufen über TLS auf TCP, auf derselben Portnummer wie der UDP-Verkehr der Eingaben (standardmäßig `4252`). Der Computer, der die Eingabeverbindung aufbaut, öffnet auch die TCP-Verbindung, sodass keine zusätzliche Kopplung nötig ist. Die Verbindung wird mit denselben Zertifikaten authentifiziert; das Serverzertifikat muss dem entsprechen, das in der laufenden Eingabesitzung zu sehen war.
- **Weiterleitung.** Ein Computer in der Mitte leitet die Dateien direkt durch und schreibt sie nicht auf seinen Datenträger.
- **Größe.** Dateien werden in Blöcken gestreamt, ihre Größe wirkt sich also nicht auf den Speicherbedarf aus. Übertragungen laufen in eigenen Threads, sodass die Eingabe bei einer großen Kopie reaktionsfähig bleibt.
- **Empfangene Dateien.** Die letzten zwei Downloads bleiben bis zu einem Neustart im Cache, sodass ein erneutes Einfügen derselben Dateien ohne zweiten Download funktioniert. Das Einfügen im Finder auf macOS hinterlässt nichts im Cache und lädt beim nächsten Mal erneut.
- **Verfügbarkeit.** Der Quellcomputer muss beim Einfügen noch verbunden sein und die kopierten Dateien noch halten.

## Welche Computer teilnehmen können

macOS und Windows haben die Dateiübertragung, in jeder Kombination. Eine Gegenstelle meldet das beim Verbinden. Linux nimmt an Dateiangeboten und am Ziehen nicht teil, ebenso wenig ein Windows-Computer mit einer Version aus der Zeit vor dieser Funktion. Tastatur, Maus und Text-Zwischenablage funktionieren mit ihnen wie gewohnt.

Für eine solche Gegenstelle graut das Einstellungsfenster **Dateien senden** und **Dateien empfangen** aus und zeigt „Der andere Computer unterstützt die Dateiübertragung noch nicht“, oder „Dieser Computer unterstützt die Dateiübertragung noch nicht“, wenn dieser Computer der ist, der es nicht kann. Die Werte der Schalter werden nicht geändert.

Ziehen Sie Dateien zu einer Gegenstelle, die sie nicht annehmen kann, erhalten Sie eine Mitteilung (eine macOS-Mitteilung oder unter Windows einen Tray-Ballon). Kündigt eine Gegenstelle einem Computer, der keine Dateien annehmen kann, eine Dateikopie an, erscheint im Einstellungsfenster ein Hinweis.

## Dateien über den Bildschirmrand ziehen

Das Kopieren und Ziehen von Dateien unter Windows ist neu. Die Übertragung selbst wurde zwischen einem Mac und einem Windows-Computer getestet, aber Kopieren, Ziehen und Einfügen wurden noch nicht von Anfang bis Ende auf einem echten Windows-Desktop durchgespielt. Rechnen Sie mit Ecken und Kanten und [melden Sie bitte, was Ihnen auffällt](https://github.com/xanto-ai/roamkey/issues).

Wählen Sie unter Windows Dateien oder Ordner im Datei-Explorer oder auf dem Desktop aus, halten Sie die linke Taste gedrückt und überqueren Sie den eingestellten Bildschirmrand. Ein kleines Symbol mit Name und Anzahl folgt dem Zeiger auf dem anderen Computer. Lassen Sie über einem Datei-Explorer-Fenster oder dem Desktop los, und die Dateien werden dorthin kopiert. Drücken Sie vor dem Loslassen Esc, um abzubrechen. Die Quelldateien bleiben, wo sie sind, und die Zwischenablage wird nicht angetastet.

Auf einem Mac funktioniert das Ziehen genauso. Lassen Sie über einem Finder-Fenster, einem Ordnersymbol oder dem Schreibtisch los und machen Sie weiter. Klicken, Tippen, Scrollen, ein App-Wechsel oder das Schließen des Fensters spielen keine Rolle: Die Dateien erscheinen dort, sobald sie vollständig sind. Gibt es einen Namen schon, wird eine Nummer angehängt. Ein Finder-Fenster, das keinen echten Ordner zeigt, etwa „Zuletzt benutzt“, Suchergebnisse oder einen Tag, kann nichts aufnehmen: Die Dateien bleiben dann einen Tag lang im Empfangsordner (`~/Library/Caches/RoamKey/drops/`).

![Dateien werden in einem Ordner abgelegt, die Arbeit geht woanders weiter, und die Dateien erscheinen im Ordner, sobald sie vollständig sind](/media/files-background.webp)

Das Ziehen funktioniert in beide Richtungen, zwischen Windows und macOS und zwischen zwei Windows-Computern.

![Zwischen zwei Macs: Eine Datei wird aus einem Ordner über die Bildschirmkante gezogen und in einem Ordner auf dem anderen Computer abgelegt; das Original bleibt, wo es ist](/media/drag-file.webp)

## In ein Programmfenster ablegen

Das Ablegen in ein Programmfenster, etwa einen Upload-Bereich im Browser oder ein Chatfenster, ist **experimentell**, auf macOS und unter Windows. Das Programm braucht die vollständigen Dateien, deshalb übergibt RoamKey sie, sobald alle angekommen sind. Ein neuer Klick, ein Tastendruck oder Scrollen davor bricht die Übergabe ab. Unter Windows brechen auch ein anderes Fenster im Vordergrund oder ein Zeiger, der sich um mehr als ein paar Pixel entfernt hat, die Übergabe ab; lassen Sie Fenster und Zeiger also dort, wo Sie losgelassen haben. Auf macOS darf der Zeiger nach dem Loslassen weggeführt werden, aber die Stelle, an der Sie losgelassen haben, muss sichtbar bleiben: Verdeckt sie ein anderes Fenster, wenn die Dateien angekommen sind, wird die Übergabe ebenfalls abgebrochen.

Nach einer abgebrochenen Übergabe werden die Dateien einen Tag lang aufbewahrt. Auf macOS liegen sie in `~/Library/Caches/RoamKey/drops/`, und das Übertragungsfenster bietet an, sie im Finder zu zeigen. Unter Windows liegen sie in `%LOCALAPPDATA%\RoamKey\Cache\drops\` und werden im Datei-Explorer angezeigt. Unter Windows passiert dasselbe, wenn Sie über der Taskleiste oder einer anderen Stelle loslassen, die keine Dateien annehmen kann. Auch in Programme, die als Administrator laufen, lässt sich nicht ablegen.

## Dateinamen und Verknüpfungen unter Windows

- **Dateinamen.** Namen, die Windows nicht erlaubt, werden beim Eintreffen geändert: Verbotene Zeichen werden zu `_`, reservierte Namen wie `CON` erhalten ein `_`, Leerzeichen und Punkte am Ende werden entfernt, und zu lange Namen werden gekürzt. Ein Name, der schon existiert, bekommt eine Nummer (`report (1).txt`). Ein Hinweis listet auf, was umbenannt wurde. Wäre der endgültige Pfad länger als 259 Zeichen, schlägt die Übertragung fehl und meldet das.
- **Symbolische Links** und Junctions werden nicht übertragen. Ein gezogener Ordner, der einen Link enthält, wird gar nicht übertragen, und ein Hinweis nennt den Grund. Beim Einfügen werden die Links weggelassen, und der Rest kommt mit einem Hinweis an.

## Grenzen unter Windows

- **Mitteilungen brauchen das Fenster oder das Tray-Symbol.** Windows-Mitteilungen sind Tray-Ballons, die von der RoamKey-App angezeigt werden. Läuft nur der Hintergrunddienst (`roamkey daemon`), werden sie nicht angezeigt; das Protokoll vermerkt nur, dass eine Mitteilung nicht angezeigt wurde, ohne ihren Text.
- **Überwachter Ordnerzugriff.** Ist *Überwachter Ordnerzugriff* in der Windows-Sicherheit eingeschaltet (standardmäßig ist er aus), kann Windows RoamKey am Schreiben auf den Desktop oder in Dokumente hindern und eine eigene Abfrage zeigen. Das wurde nicht getestet.
- **Datei-Explorer-Tabs und besondere Orte.** Das Ablegen in ein Datei-Explorer-Fenster mit Tabs (Windows 11) funktioniert nur, wenn RoamKey erkennen kann, welcher Tab unter dem Zeiger liegt. Kann es das nicht, oder zeigt das Fenster Start, Dieser PC, eine Bibliothek, den Papierkorb, Suchergebnisse oder das Innere einer ZIP-Datei, gehen die Dateien in den Empfangsordner (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) und werden im Datei-Explorer angezeigt. Lassen Sie über einem Unterordner-Symbol los, gehen die Dateien in den Ordner, den das Fenster zeigt, nicht in den Unterordner. Auf dem Desktop abgelegte Symbole werden von Windows platziert, nicht am Zeiger.
- **Große Ablagen** zeigen die Mitteilung „Wird empfangen“, sobald 50 MB angekommen sind, ohne die Gesamtgröße.

## Grenzen auf jedem System

- **Nicht neben dem Hauptcomputer.** Das Ziehen von Dateien von einem gesteuerten Computer, der nicht neben dem Hauptcomputer liegt, zum Hauptcomputer wird nicht unterstützt, weil der Zeiger an einem anderen gesteuerten Computer vorbei müsste. Kopieren und fügen Sie stattdessen ein. Zwei weitere Grenzen des Ziehens stehen unter [Computer anordnen](/docs/arranging-computers/#limits).
- **Langsame erste Daten.** Eine Übertragung, die 30 Sekunden lang nichts empfängt, gilt als verlorene Verbindung; das gilt auch zwischen Macs. Die ersten Daten einer Übertragung können bis zu 2 Minuten dauern, damit das System Zeit hat, um Zugriff zu fragen. Dateien, die nur in der Cloud liegen (OneDrive, iCloud) und vom System länger als das zum Herunterladen brauchen, werden möglicherweise als verlorene Verbindung gemeldet.
- **Text.** Die Grenzen für Text aus der Zwischenablage stehen unter [So funktioniert die Zwischenablage-Synchronisierung](/docs/clipboard-sync/#limits).
