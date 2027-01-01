---
title: Warum kommt kopierter Text nicht auf dem anderen Computer an?
description: "Wenn kopierter Text den anderen Computer nicht erreicht: ein kurzer Test, dann die Ursachen der Reihe nach, von Schaltern und ausgeschlossenen Apps bis zu langen Texten und dem TCP-Port."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t010
product: 0.19.5
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Meist hat es einen dieser Gründe: Die Computer waren beim Kopieren nicht verbunden, auf einem von ihnen ist ein Schalter für die Zwischenablage aus, die App steht auf der Ausschlussliste, oder der Text ist lang und braucht etwas mehr. Kopieren Sie zuerst noch einmal eine kurze Zeile. Ob sie ankommt, zeigt Ihnen, wo Sie suchen müssen.

## Mit einer kurzen Zeile beginnen

Öffnen Sie einen einfachen Texteditor, kopieren Sie ein paar Wörter, bewegen Sie den Zeiger zum anderen Computer und fügen Sie dort ein.

![Eine auf einem Mac kopierte Textzeile wird in eine Nachricht auf einem Windows-Computer eingefügt](/media/clipboard.en.webp)

| Was passiert | Wo Sie nachsehen |
| --- | --- |
| Die kurze Zeile kommt an, und Ihr Text auch, wenn Sie ihn erneut kopieren | Das erste Mal wurde zu früh kopiert. Siehe „Es wurde zu früh kopiert“ |
| Die kurze Zeile kommt an, ein langer Text nicht | Siehe „Der Text ist lang“ |
| Die kurze Zeile kommt an, eine Kopie aus einer bestimmten App nicht | Siehe „Die App ist ausgeschlossen“ und „Es war kein reiner Text“ |
| Text kommt nur in einer Richtung an | Siehe „Ein Schalter ist aus“ |
| In keiner Richtung kommt etwas an | Siehe „Die Computer sind nicht verbunden“, danach „Ein Schalter ist aus“ |

## Die Computer sind nicht verbunden

Text gelangt nur zwischen verbundenen Computern hin und her. Sehen Sie im Fenster des Hauptcomputers nach: Auf der Kachel des anderen Computers muss „Verbunden“ stehen. Steht dort „Verbinden…“, „Getrennt“ oder „Offline“, lösen Sie zuerst dieses Problem; [Computer finden sich nicht oder verbinden sich nicht](/guides/computers-cannot-connect/) führt Sie durch die Schritte.

![Das Fenster des Hauptcomputers mit vier Computern um den Hauptcomputer herum: einer ist verbunden, einer verbindet sich gerade, einer ist getrennt und einer ist offline](/media/window-offline.en.webp)

Auch ein Computer, der noch als Karte unter **Computer, die aufs Hinzufügen warten** steht, bekommt keinen Text, und der Hauptcomputer ignoriert, was dort kopiert wird. Ziehen Sie die Karte in die Anordnung.

Wenn Sie zwischen zwei gesteuerten Computern kopieren, läuft der Text über den Hauptcomputer. Beide müssen mit ihm verbunden sein.

## Es wurde zu früh kopiert

RoamKey sendet nicht nach, was es verpasst hat. In diesen Fällen müssen Sie den Text erneut kopieren:

- Sie haben ihn kopiert, bevor Sie den anderen Computer hinzugefügt haben.
- Sie haben ihn kopiert, während der andere Computer im Ruhezustand, offline oder getrennt war. Eine solche Kopie wird nicht für später aufbewahrt, in keiner der beiden Richtungen.
- Sie haben zwei Dinge fast im selben Moment kopiert. RoamKey sieht in Abständen in die Zwischenablage, und zwei sehr schnelle Kopien können als eine zählen.

**Kopieren Sie dazwischen etwas anderes.** RoamKey sendet denselben kurzen Text nicht zweimal hintereinander, auch wenn die erste Kopie nie angekommen ist. Kopieren Sie zuerst irgendein anderes Wort, warten Sie eine Sekunde und kopieren Sie dann Ihren Text erneut. Das gilt für jedes „erneut kopieren“ auf dieser Seite.

Es gibt einen Sonderfall. Hat sich der Hauptcomputer in einer alten Version, die bei neuen Computern noch nicht nachfragte, von selbst mit einem Computer verbunden, bekommt dieser Computer keinen Text, bis Sie den Zeiger einmal auf ihn bewegt haben.

## Ein Schalter ist aus

Jede Richtung hat einen eigenen Schalter, und beide Computer müssen sie erlauben. Ein einziger ausgeschalteter Schalter, egal auf welcher Seite, stoppt diese Richtung; die andere funktioniert weiter.

![Zwei Computer mit einem Schalter für jede Richtung der Zwischenablage: Wird einer ausgeschaltet, bleibt die Kopie an einer Schranke stehen, und die andere Richtung bleibt offen](/media/clipboard-direction.webp)

Das sind die Schalter, wenn ein Computer der Hauptcomputer ist und den anderen steuert:

| Richtung | Auf dem Hauptcomputer | Auf dem gesteuerten Computer |
| --- | --- | --- |
| Vom Hauptcomputer zum gesteuerten Computer | **Zwischenablage mit dem anderen Computer teilen** | **Zwischenablage vom anderen Computer annehmen** |
| Vom gesteuerten Computer zum Hauptcomputer | **Zwischenablage vom anderen Computer annehmen** | **Zwischenablage an den anderen Computer zurücksenden** |

1. Öffnen Sie auf dem Hauptcomputer das Menü auf der Kachel des Computers und wählen Sie **Einzelheiten…**. Die Einstellungen öffnen sich mit aufgeklappter Zeile dieses Computers.
2. Öffnen Sie auf dem gesteuerten Computer die **Einstellungen** und klappen Sie unter Verbindungen von anderen Computern die Zeile des Hauptcomputers auf.
3. Schalten Sie ein, was fehlt. Es wirkt sofort. Kopieren Sie dann ein anderes Wort und danach Ihren Text erneut.

Bei neuen Verbindungen sind alle diese Schalter eingeschaltet. Drei Dinge können trotzdem dazu führen, dass sie aus sind: Jemand hat sie ausgeschaltet, die Verbindung stammt aus einer Version vor 0.18.0, oder der Eintrag in `config.toml` wurde von Hand geschrieben. In einem solchen Eintrag gilt ein fehlender Zwischenablage-Schlüssel als ausgeschaltet. Die Schlüssel stehen unter [Voreinstellungen zum Teilen](/docs/configuration/#sharing-defaults).

Die Schalter **Dateien senden** und **Dateien empfangen** haben keinen Einfluss auf Text.

## Die App ist ausgeschlossen

RoamKey kann die Kopien ausgewählter Apps auf dem Computer behalten, auf dem sie entstehen. Es prüft, welche App im Moment des Kopierens im Vordergrund ist.

1. Öffnen Sie auf dem Computer, auf dem Sie kopiert haben, die **Einstellungen**.
2. Wählen Sie unter Datenschutz der Zwischenablage **Verwalten**.
3. Steht die App in der Liste und gehört dort nicht hin, entfernen Sie sie. Kopieren Sie dann ein anderes Wort und danach Ihren Text erneut. Die Liste gilt nur für diesen Computer; der andere hat seine eigene.

Auf einem Mac gibt es einen zweiten Grund. Viele Passwortmanager kennzeichnen ihre Kopien als verborgen, und solche Kopien sendet RoamKey nie, auch wenn die App nicht in der Liste steht. Das ist so gewollt, und es gibt nichts zu reparieren. Die Kennzeichnung ist eine [Konvention unter Mac-Apps](https://nspasteboard.org/).

## Der Text ist lang

Text, der länger als ein paar Kilobyte ist, nimmt einen anderen Weg: Der andere Computer holt ihn sich über die verschlüsselte TCP-Verbindung, die auch Dateien nutzen. Kurzer Text braucht nichts davon; deshalb kann eine kurze Zeile ankommen und ein langes Dokument nicht. Prüfen Sie drei Dinge.

- **Die Version.** Beide Computer brauchen RoamKey 0.19.2 oder neuer. Davor ging langer Text ohne Meldung verloren.
- **Der TCP-Port.** TCP verwendet dieselbe Nummer wie der UDP-Port für Tastatur und Maus, also 4252, sofern Sie sie nicht geändert haben. Ist in einer Firewall nur UDP offen, funktionieren der Zeiger und kurzer Text, langer Text aber nicht. Der Port muss auf dem gesteuerten Computer offen sein, und zwar für beide Richtungen. Unter Windows deckt die Regel, die RoamKey hinzufügt, auch TCP ab. Unter Linux öffnet `sudo roamkey firewall` nur UDP; geben Sie den TCP-Port also selbst frei. Siehe [Firewall und Ports](/docs/command-line/#firewall-and-ports).
- **Die Größe.** Eine Kopie kann bis zu 100 MiB Text enthalten. Alles, was länger ist, wird nicht gesendet. Speichern Sie es als Datei; zwischen Macs und Windows-Computern können Sie stattdessen [die Datei kopieren](/docs/copying-files/).

Mitteilungen helfen, diese Fälle zu unterscheiden. Keine davon nennt den TCP-Port, und wenn der Computer, auf dem Sie kopiert haben, die alte Version hat, erscheint gar nichts.

| Mitteilung | Wo sie erscheint | Was zu tun ist |
| --- | --- | --- |
| „Dieser Text ist zu lang, um ihn auf Ihre anderen Computer zu kopieren“ | Wo Sie kopiert haben | Speichern Sie den Text als Datei |
| „braucht eine neuere RoamKey-Version, um lange Texte zu empfangen“ | Wo Sie kopiert haben | Aktualisieren Sie RoamKey auf dem genannten Computer |
| „ist nicht angekommen. Kopieren Sie ihn erneut.“ | Wo Sie einfügen möchten | Kopieren Sie erneut; erscheint sie wieder, prüfen Sie den TCP-Port |
| „Langer Text von“ | Wo Sie einfügen möchten | Warten Sie. Danach folgt entweder „Der lange Text ist angekommen. Sie können ihn jetzt einfügen.“ oder die Mitteilung, dass er nicht angekommen ist |

Zwischen zwei gesteuerten Computern können alle außer der ersten Mitteilung stattdessen auf dem Hauptcomputer erscheinen. Unter Windows und Linux erscheinen diese Mitteilungen nur, solange der Fensterprozess von RoamKey läuft, nicht wenn nur der Hintergrunddienst läuft.

Lange Texte sind neu und wurden bisher nur auf macOS getestet, noch nicht auf einem echten Windows- oder Linux-Computer. Linux hat einige eigene Grenzen: Dort wird auch derselbe lange Text nicht zweimal hintereinander gesendet, und unter X11 können manche Programme einen sehr langen Text möglicherweise nicht einfügen. Siehe [Lange Texte](/docs/clipboard-sync/#long-text).

## Es war kein reiner Text

RoamKey synchronisiert reinen Text und, zwischen Macs und Windows-Computern, Dateien. Bilder, Bildschirmfotos und Formatierungen werden nicht synchronisiert. Um ein Bild zwischen Macs und Windows-Computern zu senden, speichern Sie es zuerst und kopieren Sie dann die gespeicherte Datei im Finder oder im Datei-Explorer.

## Wenn der Text trotzdem nicht ankommt

Notieren Sie, welche Systeme Sie verwenden, welche Version auf jedem läuft, welche Richtung nicht funktioniert und ob eine kurze Zeile durchkommt. RoamKey führt auf jedem Computer ein Protokoll; wo es liegt, steht unter [Befehlszeile](/docs/command-line/). [Öffnen Sie mit diesen Angaben ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues). Fügen Sie den kopierten Text nicht bei, wenn er privat ist.
