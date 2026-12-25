---
title: "RoamKey stellt sich vor: eine Tastatur und Maus für alle Ihre Computer"
description: RoamKey 0.19.0 ist die erste öffentliche Version. Was das Programm tut, woher es kommt, was diese Version enthält und was noch fehlt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Beitrags neben dem RoamKey-Logo
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 wurde am 2026-12-22 veröffentlicht. Es ist die erste öffentliche Version. Dieser Beitrag sagt, was es ist, woher es kommt, was die Version enthält und was noch fehlt.

## Was RoamKey ist

RoamKey ist eine Software-KVM. Es teilt eine Tastatur und Maus zwischen den Computern auf Ihrem Schreibtisch über das lokale Netzwerk. Sie schieben den Zeiger über den Rand eines Bildschirms, und er setzt sich auf dem nächsten Computer fort. Die Tastatur folgt, ebenso Text aus der Zwischenablage und Dateien.

Es ist für Menschen gedacht, die an einem Schreibtisch mit zwei oder mehr Computern arbeiten, zum Beispiel einem Mac und einem Windows-PC. Ist Ihnen der Begriff neu, lesen Sie [Was ist eine Software-KVM?](/guides/what-is-a-software-kvm/).

![Ein Zeiger verlässt den mittleren Mac, betritt rechts den Windows-Computer, wo Text getippt wird, und wandert dann weiter bis zum MacBook links, alles mit einer Tastatur und Maus](/media/hero.en.webp)

## Kostenlos, und zwar alles

RoamKey ist freie Software unter der GNU General Public License, Version 3 oder später (GPL-3.0-or-later). Es gibt eine Edition. Sie hat keine kostenpflichtige Stufe, keine Begrenzung der Computeranzahl, kein Konto und keinen Lizenzschlüssel. Verschlüsselung, Zwischenablage-Synchronisierung und das Kopieren von Dateien sind enthalten.

## Woher es kommt

RoamKey ist eine veränderte Version von [Mousehop](https://github.com/jondkinney/mousehop) von Jon Kinney und Mitwirkenden, einem Fork von [lan-mouse](https://github.com/feschber/lan-mouse) von Ferdinand Schober und Mitwirkenden. RoamKey gibt es dank ihrer Arbeit. Es wird seit Dezember 2026 verändert, und der Commit-Verlauf bewahrt jeden ursprünglichen Commit und Autor. RoamKey steht mit keinem der beiden Projekte in Verbindung und wird von keinem unterstützt, und es kann sich nicht mit ihnen verbinden.

Haben Sie vorher Mousehop verwendet, kopiert RoamKey beim ersten Start dessen Einstellungen und Zertifikat, sodass Ihre Verbindungen weiter funktionieren.

## Was 0.19.0 enthält

- **Eine Einrichtung ohne Adressen.** Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**. Er findet die anderen im lokalen Netzwerk, und Sie klicken bei jedem, den Sie kennen, auf **Erlauben**. Siehe [Erste Schritte](/docs/getting-started/).
- **Eine Anordnung wie Ihr Schreibtisch.** Jeder Computer ist eine Kachel auf einer Anordnungsfläche. Ziehen Sie die Kacheln auf jede Seite; der Zeiger kann mehrere Computer hintereinander durchqueren. Jede Kachel zeigt das echte Hintergrundbild ihres Computers.
- **Ein Hauptcomputer, den Sie wechseln können.** Klicken Sie auf einem anderen Computer auf **Selbst Hauptcomputer werden**, und er übernimmt mit derselben Anordnung.
- **Text aus der Zwischenablage.** Auf einem Computer kopieren und auf einem anderen einfügen, als reiner Text bis 4 KiB pro Kopiervorgang.
- **Dateien auf macOS und Windows.** Dateien oder Ordner kopieren, hinüberwechseln und einfügen. Sie werden gesendet, wenn Sie einfügen.
- **Verschlüsselung.** Tastatur- und Mauseingaben laufen über DTLS, Dateien über TLS. Siehe [Verschlüsselung als Standard](/blog/encryption-by-default/).
- **18 Sprachen.** Die gesamte Oberfläche. Siehe [RoamKey in 18 Sprachen](/blog/eighteen-languages/).
- **Signierte Installer.** Für macOS auf Apple Silicon, macOS 15 oder neuer, und für 64-Bit-Windows 10 oder neuer. Die macOS-App ist von Apple notarisiert. Unter Linux wird RoamKey aus dem Quellcode gebaut.

![Klick auf „Als Hauptcomputer festlegen“, dann auf „Erlauben“ bei zwei gefundenen Computern, die danach als verbundene Kacheln erscheinen](/media/setup.en.webp)

Die vollständige Liste für diese Version steht auf der [Änderungsprotokoll-Seite](/changelog/0-19-0/).

## Was noch nicht da ist

- **Linux-Pakete.** Es gibt kein Linux-Paket und keinen Installer für Intel-Macs. Beide werden aus dem Quellcode gebaut.
- **Dateien unter Linux.** Das Kopieren und Ziehen von Dateien wird unter Linux noch nicht unterstützt, und das Kopieren von Dateien von und zu Windows ist neu und braucht mehr Tests.
- **Ein Linux-Hauptcomputer unter X11.** Unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. Das Anordnen mehrerer Computer wurde unter Linux nicht getestet.
- **Mehr als reiner Text in der Zwischenablage.** Bilder und formatierter Text werden nicht synchronisiert, und Text über 4 KiB wird nicht gesendet.
- **Automatische Updates.** RoamKey aktualisiert sich nicht selbst. Neue Versionen werden von Hand installiert.
- **Smartphones und Tablets.** Es gibt keine Version für Smartphones oder Tablets.
- **Einsatz außerhalb des lokalen Netzwerks.** RoamKey funktioniert nur im lokalen Netzwerk.

Ein bekanntes Problem dieser Version: Unter Windows kann ein mit `roamkey cli` gesendeter Befehl verloren gehen.

## Probieren Sie es aus

[Laden Sie RoamKey herunter](/download/), installieren Sie es auf zwei Computern und schieben Sie den Zeiger hinüber. Verwenden Sie es nur in einem Netzwerk, dem Sie vertrauen, und erlauben Sie nur Computer, die Sie kennen. Funktioniert etwas nicht, [öffnen Sie ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues). Berichte von Windows- und Linux-Desktops helfen derzeit am meisten.
