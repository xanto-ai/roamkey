---
title: "Qu’est-ce qu’un KVM logiciel, et en quoi diffère-t-il d’un commutateur KVM ?"
description: Un KVM logiciel partage un clavier et une souris entre des ordinateurs sur le réseau local. En quoi il diffère d’un commutateur KVM matériel, et ce qu’il ne peut pas faire.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Un KVM logiciel est un programme qui fait fonctionner un clavier et une souris sur plusieurs ordinateurs par le réseau local. Chaque ordinateur garde son propre écran, et le pointeur passe de l’un à l’autre au bord de l’écran. Un commutateur KVM matériel est un boîtier avec des câbles qui bascule ensemble le clavier, la souris et l’écran.

## Ce que signifient les lettres

KVM signifie keyboard, video, mouse : clavier, vidéo, souris. Un commutateur KVM matériel est en général un boîtier posé sur le bureau. Un clavier, une souris et un écran y sont branchés, et des câbles partent du boîtier vers chaque ordinateur. Un bouton du boîtier, ou une combinaison de touches, choisit l’ordinateur auquel les trois sont reliés à cet instant. Les ordinateurs ne se connaissent pas entre eux, et il n’y a en général aucun programme à y installer.

![Avec un commutateur KVM, une pression sur un bouton amène l’autre ordinateur sur l’écran partagé ; avec un KVM logiciel, les deux ordinateurs gardent chacun leur écran et le pointeur franchit le bord qui les sépare](/media/switch-box.webp)

Un KVM logiciel emprunte le nom mais ne gère que deux des trois lettres. Il partage le clavier et la souris. Il ne transporte pas le signal vidéo.

## Comment fonctionne un KVM logiciel

RoamKey est un KVM logiciel ; il sert donc d’exemple ici.

1. RoamKey est installé et ouvert sur chaque ordinateur.
2. Un ordinateur est l’ordinateur principal : celui auquel le clavier et la souris sont branchés.
3. L’ordinateur principal lit ce que vous tapez et la façon dont vous déplacez la souris. Tant que le pointeur est sur un autre ordinateur, l’ordinateur principal envoie cette saisie à cet ordinateur par le réseau local, et RoamKey, là-bas, la rejoue.
4. Vous indiquez à l’ordinateur principal où se trouvent les ordinateurs sur votre bureau en disposant des vignettes dans sa fenêtre. Là où deux vignettes partagent un bord, le pointeur passe d’un écran à l’autre.

![Un pointeur quitte le Mac du milieu, entre dans l’ordinateur Windows à droite où du texte est saisi, puis va jusqu’au MacBook à gauche, le tout avec un seul clavier et une seule souris](/media/hero.en.webp)

Rien n’est basculé. Tous les écrans restent allumés, et le clavier suit le pointeur. Les étapes sont dans [Premiers pas](/docs/getting-started/).

## Les différences côte à côte

| | Commutateur KVM matériel | KVM logiciel comme RoamKey |
| --- | --- | --- |
| Ce qu’il faut | Un boîtier, et un jeu de câbles pour chaque ordinateur | Le programme sur chaque ordinateur, et un réseau local |
| Écrans | En général, un écran montre un ordinateur à la fois | Chaque ordinateur a son propre écran, et tous sont visibles ensemble |
| Changer d’ordinateur | Appuyer sur un bouton ou une combinaison de touches | Déplacer le pointeur au-delà du bord de l’écran |
| Texte et fichiers | En général, non transmis entre les ordinateurs | Le texte du presse-papiers est partagé ; les fichiers peuvent être copiés entre macOS et Windows |
| Avant le démarrage du système | Fonctionne en général, car l’ordinateur voit un clavier ordinaire | Ne fonctionne pas, car le programme ne tourne pas encore |
| Réseau | En général pas nécessaire | Tous les ordinateurs doivent être sur le même réseau local |

## Ce qu’un KVM logiciel ne peut pas faire

- **Il ne bascule pas la vidéo.** Chaque ordinateur a besoin de son propre écran. Si vous voulez un seul écran pour deux ordinateurs, c’est un commutateur matériel, ou le bouton d’entrée de l’écran, qui doit s’en charger.
- **Chaque ordinateur doit être en marche.** RoamKey démarre quand vous ouvrez une session sur l’ordinateur. Pendant le démarrage d’un ordinateur, dans la configuration de son micrologiciel, ou avant que quelqu’un ait ouvert une session après un redémarrage, RoamKey n’y tourne pas. Pour ces moments, il vous faut un clavier branché à cet ordinateur.
- **Il a besoin du réseau.** Les ordinateurs doivent être sur le même réseau local. RoamKey ne fonctionne pas par Internet, et il n’y a aucun serveur intermédiaire. La rapidité ressentie du pointeur dépend de votre réseau.
- **Il dépend de l’ordinateur principal.** Si l’ordinateur principal est quitté ou se met en veille, les autres ordinateurs affichent **L’ordinateur principal est hors ligne** et se rétablissent d’eux-mêmes à son retour. Le clavier et la souris propres à chaque ordinateur continuent de fonctionner sur cet ordinateur.
- **Il prend en charge certains systèmes, pas tous.** RoamKey fonctionne sous macOS, Windows et Linux, avec des limites sous Linux. Le tableau est dans [Prise en charge des systèmes](/docs/os-support/). Un commutateur matériel ne dépend en général pas du système qu’exécute un ordinateur.

## Ce qu’ajoute un KVM logiciel

Comme les ordinateurs se parlent, un KVM logiciel peut faire des choses qu’un boîtier avec des câbles ne fait en général pas.

- Le texte que vous copiez sur un ordinateur peut être collé sur un autre. Dans RoamKey, c’est du texte brut, jusqu’à 100 Mio par copie. Voir [Synchronisation du presse-papiers](/docs/clipboard-sync/).
- Des fichiers et des dossiers peuvent être copiés sur un ordinateur et collés sur un autre. Dans RoamKey, cela fonctionne sous macOS et Windows ; Linux ne le prend pas encore en charge. Voir [Copier des fichiers](/docs/copying-files/).
- La disposition suit votre bureau : autant d’ordinateurs que vous voulez, de n’importe quel côté. Voir [Disposer les ordinateurs](/docs/arranging-computers/).
- RoamKey est libre et gratuit, et la connexion entre les ordinateurs est chiffrée.

## Lequel choisir

Choisissez un commutateur KVM matériel quand les ordinateurs partagent un seul écran, quand vous avez besoin du clavier avant le démarrage du système, ou quand les ordinateurs ne sont pas forcément sur le même réseau ou ne peuvent pas recevoir de programmes supplémentaires.

Choisissez un KVM logiciel quand chaque ordinateur a son propre écran, par exemple un ordinateur de bureau à côté d’un portable, et que vous voulez un seul clavier et une seule souris, un presse-papiers partagé et aucun câble de plus.

## Prochaines étapes

- [Téléchargez RoamKey](/download/) et suivez [Premiers pas](/docs/getting-started/).
- Pour un Mac et un ordinateur Windows, voir [le guide pas à pas](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Il existe plusieurs KVM logiciels. [L’aperçu](/compare/software-kvm-overview/) les place côte à côte, avec une source pour chaque fait.
