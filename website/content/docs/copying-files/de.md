---
title: Dateien zwischen Mac- und Windows-Computern kopieren und ziehen
description: Dateien auf einem Computer kopieren und auf einem anderen einfügen oder über den Bildschirmrand ziehen. Wie die Übertragung abläuft, wo die Dateien landen und welche Grenzen gelten.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über das Kopieren von Dateien neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Kopieren Sie Dateien oder Ordner im Finder auf macOS oder im Datei-Explorer auf Windows, wechseln Sie zu einem anderen Computer und fügen Sie sie ein. Die Dateien werden nur gesendet, wenn Sie einfügen. Sie können sie auch über den Bildschirmrand ziehen. Das funktioniert zwischen Macs und Windows-Computern. Unter Windows ist es neu und braucht mehr Tests, und Linux unterstützt es noch nicht.

![Zwei auf einem Mac kopierte Dateien erscheinen nach dem Einfügen in einem Ordner auf einem anderen Mac](/media/files.en.webp)

## Kopieren und einfügen

Dateien und Ordner, einzeln oder viele und von beliebiger Größe, lassen sich auf einem anderen Computer einfügen. Beim Kopieren wird nur die Liste der Dateien angekündigt. Die Bytes wandern, wenn Sie auf dem empfangenden Computer **⌘V** (macOS) oder **Strg+V** (Windows) drücken.

Auf macOS:

1. RoamKey hält das ⌘V zurück und lädt die Dateien nach `~/Library/Caches/RoamKey/received/`.
2. Es legt sie als normale Datei-URLs in die Zwischenablage und reicht das ⌘V dann an die App weiter. Der Finder oder jede App, die eingefügte Dateien annimmt, kopiert sie ans Ziel.
3. Dauert der Download länger als 15 Sekunden, fügt RoamKey nicht automatisch ein. Es zeigt eine Mitteilung; drücken Sie ⌘V erneut, um einzufügen.

Unter Windows läuft es genauso mit Strg+V. Die Dateien werden nach `%LOCALAPPDATA%\RoamKey\Cache\received\` geladen, als Dateiliste in die Zwischenablage gelegt, und dann wird Strg+V an das Programm weitergereicht.

Bei einem Download über 50 MB erscheint beim Start eine Mitteilung. Auch Fehler zeigen eine Mitteilung und werden ins Protokoll geschrieben.

## Die Schalter für Dateien

Das Kopieren von Dateien und das Ziehen über den Bildschirmrand werden für jedes Paar von Computern durch zwei Schalter gesteuert: **Dateien senden** (`file_send`) und **Dateien empfangen** (`file_receive`). Sie sind unabhängig von den Schaltern für Text aus der Zwischenablage; siehe [Ein Schalter für jede Richtung](/docs/clipboard-sync/#one-switch-for-each-direction).

![Die vier Freigabe-Schalter einer Verbindung im Fenster „Einstellungen“: zwei für die Zwischenablage und zwei für Dateien, alle eingeschaltet](/media/window-sharing.en.webp)

Dateien nehmen denselben Weg wie Text. Das gilt auch für einen Hauptcomputer, der zwischen zwei gesteuerten Computern vermittelt.

## Wie die Übertragung funktioniert

- **Tastenkürzel.** Zurückgehalten wird nur ein einfaches ⌘V (macOS) oder Strg+V (Windows). ⌘⇧V, Strg+Umschalt+V und Bearbeiten → Einfügen in einem Menü verhalten sich wie gewohnt.
- **Transport.** Dateien laufen über TLS auf TCP, auf derselben Portnummer wie der UDP-Verkehr der Eingaben (standardmäßig `4252`). Der Computer, der die Eingabeverbindung aufbaut, öffnet auch die TCP-Verbindung, sodass keine zusätzliche Kopplung nötig ist. Die Verbindung wird mit denselben Zertifikaten authentifiziert; das Serverzertifikat muss dem entsprechen, das in der laufenden Eingabesitzung zu sehen war.
- **Weiterleitung.** Ein Computer in der Mitte leitet die Dateien direkt durch und schreibt sie nicht auf seinen Datenträger.
- **Größe.** Dateien werden in Blöcken gestreamt, ihre Größe wirkt sich also nicht auf den Speicherbedarf aus. Übertragungen laufen in eigenen Threads, sodass die Eingabe bei einer großen Kopie reaktionsfähig bleibt.
- **Empfangene Dateien.** Die letzten zwei Downloads bleiben bis zu einem Neustart im Cache, sodass ein erneutes Einfügen derselben Dateien ohne zweiten Download funktioniert.
- **Verfügbarkeit.** Der Quellcomputer muss beim Einfügen noch verbunden sein und die kopierten Dateien noch halten.

## Welche Computer teilnehmen können

macOS und Windows haben die Dateiübertragung, in jeder Kombination. Eine Gegenstelle meldet das beim Verbinden. Linux nimmt an Dateiangeboten und am Ziehen nicht teil, ebenso wenig ein Windows-Computer mit einer Version aus der Zeit vor dieser Funktion. Tastatur, Maus und Text-Zwischenablage funktionieren mit ihnen wie gewohnt.

Für eine solche Gegenstelle graut das Einstellungsfenster **Dateien senden** und **Dateien empfangen** aus und zeigt „Der andere Computer unterstützt die Dateiübertragung noch nicht“, oder „Dieser Computer unterstützt die Dateiübertragung noch nicht“, wenn dieser Computer der ist, der es nicht kann. Die Werte der Schalter werden nicht geändert.

Ziehen Sie Dateien zu einer Gegenstelle, die sie nicht annehmen kann, erhalten Sie eine Mitteilung (eine macOS-Mitteilung oder unter Windows einen Tray-Ballon). Kündigt eine Gegenstelle einem Computer, der keine Dateien annehmen kann, eine Dateikopie an, erscheint im Einstellungsfenster ein Hinweis.

## Dateien über den Bildschirmrand ziehen

Das Kopieren und Ziehen von Dateien unter Windows ist neu und braucht mehr Tests. Rechnen Sie mit Ecken und Kanten und [melden Sie bitte, was Ihnen auffällt](https://github.com/xanto-ai/roamkey/issues).

Wählen Sie unter Windows Dateien oder Ordner im Datei-Explorer oder auf dem Desktop aus, halten Sie die linke Taste gedrückt und überqueren Sie den eingestellten Bildschirmrand. Ein kleines Symbol mit Name und Anzahl folgt dem Zeiger auf dem anderen Computer. Lassen Sie über einem Datei-Explorer-Fenster oder dem Desktop los, und die Dateien werden dorthin kopiert. Drücken Sie vor dem Loslassen Esc, um abzubrechen. Die Quelldateien bleiben, wo sie sind, und die Zwischenablage wird nicht angetastet.

![Zwischen zwei Macs: Eine Datei wird aus einem Ordner über die Bildschirmkante gezogen und in einem Ordner auf dem anderen Computer abgelegt; das Original bleibt, wo es ist](/media/drag-file.webp)

Das Ziehen funktioniert in beide Richtungen, zwischen Windows und macOS und zwischen zwei Windows-Computern.

## In ein Programmfenster unter Windows ablegen

Das Ablegen in ein Programmfenster, etwa einen Upload-Bereich im Browser oder ein Chatfenster, ist **experimentell**. RoamKey übergibt die Dateien, sobald alle angekommen sind. Lassen Sie Fenster und Zeiger dort, wo Sie losgelassen haben, innerhalb weniger Pixel. Ein neuer Klick, ein Tastendruck oder Scrollen, ein anderes Fenster im Vordergrund oder ein weggewanderter Zeiger bricht die Übergabe ab. Unter macOS darf der Zeiger nach dem Loslassen weggeführt werden; unter Windows nicht.

Nach einer abgebrochenen Übergabe bleiben die Dateien in `%LOCALAPPDATA%\RoamKey\Cache\drops\` und werden im Datei-Explorer angezeigt. Ordner dort werden nach einem Tag bereinigt. Dasselbe passiert, wenn Sie über der Taskleiste oder einer anderen Stelle loslassen, die keine Dateien annehmen kann. Auch in Programme, die als Administrator laufen, lässt sich nicht ablegen.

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
