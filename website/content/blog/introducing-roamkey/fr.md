---
title: "Présentation de RoamKey : un clavier et une souris pour tous vos ordinateurs"
description: Ce que fait RoamKey, d’où il vient, ce qu’il contient aujourd’hui et ce qui n’y est pas encore. La première version publique, la 0.19.0, est sortie en décembre 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cet article à côté du logo RoamKey
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 est sorti le 2026-12-22. C’est la première version publique. Cet article dit ce qu’est RoamKey, d’où il vient, ce qu’il contient et ce qui manque encore. Les listes sont tenues à jour : elles décrivent RoamKey tel qu’il est aujourd’hui, pas seulement la première version.

## Ce qu’est RoamKey

RoamKey est un KVM logiciel. Il partage un clavier et une souris entre les ordinateurs de votre bureau par le réseau local. Vous poussez le pointeur au-delà du bord d’un écran, et il continue sur l’ordinateur suivant. Le clavier suit, de même que le texte du presse-papiers et les fichiers.

Il s’adresse aux personnes qui travaillent à un même bureau avec deux ordinateurs ou plus, par exemple un Mac et un PC Windows. Si le terme est nouveau pour vous, lisez [Qu’est-ce qu’un KVM logiciel ?](/guides/what-is-a-software-kvm/).

![Un pointeur quitte le Mac du milieu, entre dans l’ordinateur Windows à droite où du texte est saisi, puis va jusqu’au MacBook à gauche, le tout avec un seul clavier et une seule souris](/media/hero.en.webp)

## Gratuit, et complet

RoamKey est un logiciel libre sous licence publique générale GNU, version 3 ou ultérieure (GPL-3.0-or-later). Il n’y a qu’une seule édition. Elle n’a ni offre payante, ni limite du nombre d’ordinateurs, ni compte, ni clé de licence. Le chiffrement, la synchronisation du presse-papiers et la copie de fichiers en font partie.

## D’où il vient

RoamKey est une version modifiée de [Mousehop](https://github.com/jondkinney/mousehop) de Jon Kinney et des contributeurs, lui-même un fork de [lan-mouse](https://github.com/feschber/lan-mouse) de Ferdinand Schober et des contributeurs. RoamKey existe grâce à leur travail. Il est modifié depuis décembre 2026, et l’historique des commits conserve chaque commit et chaque auteur d’origine. RoamKey n’est affilié à aucun de ces deux projets ni approuvé par eux, et il ne peut pas se connecter à eux.

Si vous utilisiez Mousehop auparavant, RoamKey copie ses réglages et son certificat au premier lancement : vos connexions continuent donc de fonctionner.

## Ce que contient RoamKey

- **Une configuration sans adresses.** Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris. Il trouve les autres sur le réseau local, et vous faites glisser dans la disposition chacun de ceux que vous reconnaissez. Voir [Premiers pas](/docs/getting-started/).
- **Une disposition comme votre bureau.** Chaque ordinateur est une vignette dans une zone de disposition. Faites glisser les vignettes de n’importe quel côté, ou entre deux autres ; le pointeur peut traverser plusieurs ordinateurs de suite. Chaque vignette montre le vrai fond d’écran de son ordinateur.
- **Un ordinateur principal modifiable.** Cliquez sur **Prendre le rôle d’ordinateur principal** sur un autre ordinateur, et il prend le relais avec la même disposition.
- **Texte du presse-papiers.** Copiez sur un ordinateur et collez sur un autre, en texte brut jusqu’à 100 Mio par copie. La copie de longs textes est nouvelle et n’a été testée jusqu’ici que sous macOS.
- **Fichiers sous macOS et Windows.** Copiez des fichiers ou des dossiers, passez de l’autre côté et collez. Ils sont envoyés au moment du collage. Un Mac les reçoit en arrière-plan, et une petite fenêtre montre où en est le transfert.
- **Chiffrement.** La saisie du clavier et de la souris passe par DTLS et les fichiers par TLS. Voir [Chiffrement par défaut](/blog/encryption-by-default/).
- **18 langues.** Toute l’interface. Voir [RoamKey en 18 langues](/blog/eighteen-languages/).
- **Installateurs signés.** Pour macOS sur Apple silicon, macOS 15 ou ultérieur, et pour Windows 10 ou ultérieur en 64 bits. L’application macOS est notarisée par Apple. Sous Linux, RoamKey se compile depuis les sources.

![Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

Ce qui a changé dans la version 0.19.0 est sur sa [page du journal des modifications](/changelog/0-19-0/).

## Ce qui n’y est pas encore

- **Paquets Linux.** Il n’existe ni paquet Linux ni installateur pour les Mac Intel. Les deux se compilent depuis les sources.
- **Fichiers sous Linux.** La copie et le glissement de fichiers ne sont pas encore pris en charge sous Linux, et la copie de fichiers depuis et vers Windows est nouvelle et demande davantage de tests.
- **Un ordinateur principal Linux sous X11.** Sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. La disposition de plusieurs ordinateurs n’a pas été testée sous Linux.
- **Plus que du texte brut dans le presse-papiers.** Les images et le texte enrichi ne sont pas synchronisés.
- **Mises à jour automatiques.** RoamKey ne se met pas à jour tout seul. Les nouvelles versions s’installent à la main.
- **Téléphones et tablettes.** Il n’existe pas de version pour téléphones ou tablettes.
- **Utilisation hors du réseau local.** RoamKey ne fonctionne que sur le réseau local.

Un problème connu : sous Windows, une commande envoyée avec `roamkey cli` peut se perdre.

## Essayez-le

[Téléchargez RoamKey](/download/), installez-le sur deux ordinateurs et poussez le pointeur de l’un à l’autre. Utilisez-le uniquement sur un réseau de confiance, et n’ajoutez que des ordinateurs que vous reconnaissez. Si quelque chose ne fonctionne pas, [ouvrez un ticket sur GitHub](https://github.com/xanto-ai/roamkey/issues). Les retours des bureaux Windows et Linux sont ce qui aide le plus en ce moment.
