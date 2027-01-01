---
title: RoamKey 0.19.5
description: Nach einem Neustart des Anzeigedienstes lässt sich ein Mac wieder steuern, und der Zeiger bleibt auf sichtbaren statt unsichtbaren virtuellen Bildschirmen.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Die Worte RoamKey 0.19.5 neben dem RoamKey-Logo
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 wurde am 2026-12-30 veröffentlicht. Die Version behebt zwei macOS-Probleme, durch die ein gesteuerter Mac unerreichbar werden konnte oder der Zeiger auf einen nicht sichtbaren Bildschirm gelangte. Die vorherige öffentliche Version war 0.19.2.

![Ein Fenster eines gesteuerten Mac zeigt Studio Mac, verbunden mit MacBook, mit den Schaltflächen Disconnect und Make This the Host Instead](/media/window-member.en.webp)

## Ein Mac lässt sich nach einem Neustart des Anzeigedienstes wieder steuern

Wenn der Bildschirm eines Mac schwarz wurde und macOS nach dem Passwort fragte, ohne dass der Mac neu gestartet wurde, konnte RoamKey weiterlaufen, ohne eine funktionierende Verbindung zum Bildschirm dieses Mac zu haben. Der Zeiger weigerte sich dann, ihn zu betreten. RoamKey zu beenden oder eine neuere Version zu installieren ersetzte den übrig gebliebenen Hintergrundprozess nicht.

In 0.19.5 endet der Hintergrundprozess zusammen mit der App, die ihn gestartet hat. Beim Start ersetzt RoamKey außerdem einen zurückgebliebenen Prozess. Installieren Sie diese Version auf dem Mac, zu dem Sie den Zeiger bewegen, besonders wenn dieser Mac das Problem gezeigt hat.

## Der Zeiger bleibt auf sichtbaren Bildschirmen

Einige Fernsteuerungsprogramme fügen neben einem Monitor einen virtuellen Bildschirm hinzu. Frühere RoamKey-Versionen konnten den Zeiger dorthin senden, wo Klicks funktionierten, aber nichts sichtbar war. RoamKey 0.19.5 verwendet stattdessen echte Bildschirme und AirPlay-Bildschirme. Ein Mac ohne Monitor verwendet weiterhin seinen virtuellen Bildschirm und kann daher gesteuert werden.

## Jeden Computer aktualisieren

Installieren Sie 0.19.5 auf allen Computern, damit sie dieselbe Version verwenden. Dieses Release ändert das Verhalten von Windows nicht. Wenn alle Computer dieselbe Version haben, gibt es weniger Unterschiede zwischen dem Host und den von ihm gesteuerten Computern.

Das macOS-Installationsprogramm ist von Apple notariell beglaubigt. Das Windows-Installationsprogramm, das Hauptprogramm und das Deinstallationsprogramm sind signiert und mit einem Zeitstempel versehen. Laden Sie die Installationsprogramme von der [Download-Seite](/download/) herunter oder lesen Sie das [Release auf GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Beim Installieren über die vorherige Version bleiben Ihre Einstellungen und Verbindungen erhalten.

[^release]: RoamKey 0.19.5, Versionshinweise und Dateien, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
