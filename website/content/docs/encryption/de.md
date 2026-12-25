---
title: So verschlüsselt RoamKey die Verbindung
description: Was RoamKey verschlüsselt, was der Hauptcomputer vor dem Verbinden prüft, warum Sie jeden neuen Computer selbst hinzufügen und welche Risiken in einem nicht vertrauenswürdigen Netzwerk bleiben.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über die Verschlüsselung neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey verschlüsselt Tastatur- und Mauseingaben mit DTLS und Dateien mit TLS, und jeder Computer hat sein eigenes Zertifikat. Jede Verbindung ist verschlüsselt. Ein neu gefundener Computer erhält nichts, bis Sie ihn auf dem Hauptcomputer hinzufügen. Ankündigungen im lokalen Netzwerk sind nicht authentifiziert; verwenden Sie RoamKey daher nur in einem Netzwerk, dem Sie vertrauen.

## Was verschlüsselt wird

RoamKey verwendet die DTLS-Implementierung von [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Gegen Timing-Seitenkanalangriffe gibt es derzeit keine Gegenmaßnahmen.

Ein Computer, der einem Hauptcomputer automatisch beigetreten ist, ist genauso geschützt wie einer, den Sie von Hand autorisiert haben: dieselbe DTLS-Verschlüsselung für Tastatur, Maus und kurzen Text aus der Zwischenablage und dasselbe TLS für Dateien und längeren Text. Das Beitreten entscheidet nur, welcher Fingerabdruck in die Liste der autorisierten Computer geschrieben wird. Die Verschlüsselungseinstellungen sind dieselben.

![Tastenanschläge und Inhalte der Zwischenablage laufen zwischen dem Hauptcomputer und den anderen Computern über verschlüsselte Verbindungen innerhalb des lokalen Netzwerks; keine Leitung führt zur Cloud außerhalb](/media/local-only.webp)

Verbindet sich der Hauptcomputer mit einem Computer, der ihm beigetreten ist, prüft er, ob der Fingerabdruck des Zertifikats dieses Computers der ist, den der Computer angekündigt hat. Bei einer Abweichung wird die Verbindung geschlossen, die Kachel zeigt Offline, und eine Warnung wird protokolliert. Verbindungen ohne gespeicherten Fingerabdruck, also die per IP-Adresse hinzugefügten, werden nicht geprüft.

## Warum Sie jeden neuen Computer selbst hinzufügen

Der Hauptcomputer verbindet sich nicht von selbst mit einem neuen Computer. Ein Computer, der „Ich gehöre zu dir“ meldet, wird nur als Karte unter **Computer, die aufs Hinzufügen warten** angezeigt, bis Sie ihn in die Anordnung ziehen oder in seinem Menü **Hinzufügen** wählen. Davor verbindet sich der Hauptcomputer nicht mit ihm, weist ihm keine Seite zu, sendet ihm keine Tastatur- und Mauseingaben, keinen Text aus der Zwischenablage und keine Dateihinweise und lässt ihn die Zwischenablage des Hauptcomputers nicht ändern. Das ist der wichtigste Schutz gegen ein Gerät, das nur behauptet, zum Hauptcomputer zu gehören.

Einen Computer hinzuzufügen bedeutet Zustimmung zum Teilen. Ein Computer, den Sie hinzufügen, wird sofort verbunden und teilt Text aus der Zwischenablage und Dateien nach den üblichen Schaltern vom ersten Moment an; der Hauptcomputer wartet nicht, bis der Zeiger auf ihn gewechselt ist. Das wird in der Konfiguration des Hauptcomputers gespeichert (`entered = true`). Das Weiterleiten von Tastatur und Maus und das Ziehen von Dateien zwischen Macs sind davon nicht betroffen.

**Nicht hinzufügen** wird wie **Entfernen** in der Konfiguration gespeichert, sodass die Karte auch nach einem Neustart ausbleibt. **Suchen** oder erneut Hauptcomputer zu werden bringt sie zurück. Das Fenster des Hauptcomputers gibt keine Benachrichtigung, wenn es nicht zu sehen ist; eine wartende Karte kann also unbemerkt bleiben. Die Schritte stehen unter [Computer hinzufügen](/docs/adding-a-computer/).

![Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

## Wie ein Computer entscheidet, beizutreten

- Ein Computer, der bereits zu einem Hauptcomputer gehört, lässt nie einen anderen Hauptcomputer ohne Ihre Antwort auf diesem Computer steuern.
- Ein Computer, der zu keinem Hauptcomputer gehört, tritt nur dann von selbst bei, wenn er seit dem Start von RoamKey genau einen Hauptcomputer gesehen hat. Er merkt sich jeden Hauptcomputer, den er während eines Laufs sieht (bis zu 32; darüber hinaus gilt er als mehrere gesehen habend). Hat er zwei oder mehr gesehen, fragt er stattdessen, auch wenn nur noch einer übrig ist: eine Frage mit **Verbinden** und **Nicht verbinden**, wenn ein Hauptcomputer im Netzwerk ist, eine Liste zur Auswahl, wenn es mehrere sind.
- Dieser Speicher wird beim Neustart von RoamKey gelöscht. Wenn Sie selbst **Verbinden** oder **Erneut verbinden** drücken, wird das nie dadurch blockiert.

Alle Situationen sind unter [Wer einen Computer steuern darf](/docs/who-may-control/) aufgeführt.

## Ankündigungen sind nicht authentifiziert

Ankündigungen im lokalen Netzwerk sind nicht authentifiziert, deshalb vertraut RoamKey ihnen nicht blind. Behaupten mehrere Ankündigungen denselben Zertifikat-Fingerabdruck und widersprechen sich, behandelt der Hauptcomputer diesen Computer als umstritten. Solange sie nicht wieder übereinstimmen, legt er auf Grundlage dieser Ankündigungen keine Verbindung für ihn an, schaltet ihn nicht ab, ändert seine Adresse nicht und übernimmt keine ältere Verbindung. Ein Computer wird erst als offline angezeigt, wenn jede Ankündigung mit seinem Fingerabdruck verschwunden ist.

Das schützt nur vor ungeschickten Störungen. Ein Gerät, das die Ankündigung eines anderen Computers exakt kopiert oder in dessen Namen zurückzieht, kann ihn auf dem Hauptcomputer weiterhin als offline, abgeschaltet oder nicht erreichbar erscheinen lassen. Die Kontrolle über irgendetwas kann es auf diesem Weg nicht übernehmen, weil der Hauptcomputer beim Verbinden weiterhin den Zertifikat-Fingerabdruck prüft.

## Verbindungen aus früheren Versionen

Verbindungen, die der Hauptcomputer in einer Version automatisch angelegt hat, die bei neuen Computern noch nicht nachfragte, gelten als bereits erlaubt und fragen nicht. Für sie gilt die ältere Regel: Ein solcher Computer erhält keinen Text aus der Zwischenablage und keine Dateien, bis Sie den Zeiger einmal auf ihn bewegt haben, bei bestehender Verbindung und abgeschlossenem Versionsabgleich. Der erste Wechsel auf ihn öffnet beide Richtungen, und der Hauptcomputer sendet ihm einmal den Text aus der Zwischenablage, den er zuletzt aufgezeichnet hat.

Computer, die Sie per IP-Adresse hinzugefügt haben, und ältere Verbindungen, die der Hauptcomputer übernommen hat, als sich der Computer ankündigte, werden nicht zurückgehalten. Der Hauptcomputer setzt diese Regel durch; der gesteuerte Computer prüft sie nicht.

## Den Hauptcomputer wechseln

Die Übergabe der Rolle des Hauptcomputers wird vom bisherigen Hauptcomputer über seine verschlüsselte Verbindung angekündigt, und nur an Computer, die zu ihm gehören. Ein gesteuerter Computer folgt nur einem neuen Hauptcomputer, der in der von ihm gespeicherten Anordnung steht, und nicht, nachdem Sie **Trennen** gedrückt haben. Computer, die in der übergebenen Anordnung waren, gelten auf dem neuen Hauptcomputer als erlaubt. Computer, die später erscheinen, müssen weiterhin hinzugefügt werden, ebenso jeder Computer nach einem **Trennen** gefolgt von **Als Hauptcomputer festlegen**. Siehe [Einen anderen Computer zum Hauptcomputer machen](/docs/changing-the-host/).

## Hintergrundbild und die Liste der autorisierten Computer

Das Hintergrundbild eines Computers verlässt ihn in zwei Formen. Die 40 Durchschnittsfarben in seiner Netzwerkankündigung kann jedes Gerät im lokalen Netzwerk lesen. Die scharfe verkleinerte Version (längste Seite 640 Pixel) geht nur über die verschlüsselte Verbindung zum Hauptcomputer, mit dem dieser Computer verbunden ist, und bleibt im Arbeitsspeicher. Einzelheiten stehen unter [Computer anordnen](/docs/arranging-computers/#wallpaper-on-the-tiles).

Wenn Sie einen Computer aus der Liste der autorisierten Computer entfernen, in den **Einstellungen** (Verbindungen von anderen Computern) oder durch Bearbeiten der Konfigurationsdatei, wird die offene Verbindung dieses Computers zu diesem sofort geschlossen und seine laufenden Dateiübertragungen werden gestoppt.

## Bekannte Risiken

Das Beitreten erfolgt auf der gesteuerten Seite automatisch, und die Erkennung stützt sich auf Ankündigungen, die jedes Gerät im lokalen Netzwerk senden kann. RoamKey begrenzt, was ein solches Gerät tun kann, beseitigt das Risiko aber nicht.

- **Auf einem Hauptcomputer.** Ein Hauptcomputer glaubt weiterhin einer Ankündigung, die „Ich gehöre zu dir“ sagt, sodass ein nicht vertrauenswürdiges Gerät im Abschnitt **Computer, die aufs Hinzufügen warten** auftauchen kann. Bis Sie es hinzufügen, bekommt es nichts. Das verbleibende Risiko ist, dass Sie einen Betrüger hinzufügen. Name und Adresse auf der Karte lassen sich fälschen: Ein Betrüger kann denselben Namen wie einer Ihrer Computer verwenden. Der Zertifikat-Fingerabdruck lässt sich nicht fälschen, aber die Karte zeigt ihn nicht. Einmal hinzugefügt, wird das Gerät wie jeder gesteuerte Computer behandelt: Es erhält Ihre Tastatur- und Mauseingaben, teilt Zwischenablage und Dateien sofort und kann Ihren Zeiger auf sich festhalten, bis Sie die Tastenkombination zum Freigeben drücken oder zurückschieben. Fügen Sie nur Computer hinzu, die Sie kennen.
- **Verbindungen, die diesen Schritt überspringen.** Per IP-Adresse in einer früheren Version hinzugefügte Verbindungen warten nicht aufs Hinzufügen. Das gilt auch für eine frühere manuelle Verbindung, die die Erkennung übernimmt, wenn sich der Computer zum ersten Mal ankündigt, und für eine Verbindung, die der Hauptcomputer in einer Version angelegt hat, die bei neuen Computern noch nicht nachfragte. Ein Computer, dem dieser Computer früher als Hauptcomputer beigetreten ist, ist ein eigener Fall; siehe [Computer, bei denen nicht nachgefragt wird](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Auf einem Computer, der zu keinem Hauptcomputer gehört.** Ein Computer, der noch nie einem Hauptcomputer beigetreten ist, tritt dem einzigen Hauptcomputer bei, den er nach dem Start sieht. Erscheint zuerst der Hauptcomputer eines Angreifers oder wird verhindert, dass der echte erscheint, tritt dieser Computer dem Hauptcomputer des Angreifers bei. Sieht er zwei oder mehr Hauptcomputer, fragt er stattdessen, aber das schützt nur, wenn Sie die Frage bemerken. Aktivieren Sie auf diesem Computer **Vor dem Verbinden nachfragen** (**Einstellungen**, Verbindungen von anderen Computern), um diese Lücke zu schließen.
- **In einem nicht vertrauenswürdigen Netzwerk**, etwa einem Gast-WLAN oder einem öffentlichen Netzwerk. Die obigen Prüfungen verringern den Schaden; sie machen diese Netzwerke nicht sicher. Ein Gerät kann die Erkennung weiterhin stören, zum Beispiel indem es einen Computer offline erscheinen lässt oder den Abschnitt **Computer, die aufs Hinzufügen warten** mit Karten überflutet. Das ist ein Dienstausfall, keine Kontrolle. Verwenden Sie RoamKey nur in einem Netzwerk, dem Sie vertrauen. Wo das nicht geht, aktivieren Sie **Vor dem Verbinden nachfragen**, schließen Sie die Karten von Computern, die Sie nicht kennen (**Nicht hinzufügen**), und löschen Sie einen Computer in den **Einstellungen** (Verbindungen zu anderen Computern), wenn er versehentlich hinzugefügt wurde.

Das Löschen ist nicht dauerhaft. Es bedeutet, dass der Computer nicht mehr hinzugefügt ist. Der Hauptcomputer vergisst, dass Sie einen Computer gelöscht haben, wenn Sie **Suchen** drücken oder diesen Computer erneut zum Hauptcomputer machen; ein Neustart bringt ihn nicht zurück. Kündigt dieses Gerät dann immer noch an, dass es zu Ihnen gehört, erscheint es erneut unter **Computer, die aufs Hinzufügen warten** und muss erneut hinzugefügt werden.
