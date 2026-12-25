---
title: Comment utiliser un clavier et une souris avec trois ordinateurs ou plus
description: Comment disposer trois ordinateurs ou plus dans RoamKey, en ligne ou en grille, ce qui se passe à un bord sans voisin, et comment changer d’ordinateur principal plus tard.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t006
product: 0.19.2
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Désignez un ordinateur comme ordinateur principal et faites glisser chacun des autres dans la disposition. Chaque ordinateur devient une vignette sur une grille, et vous placez les vignettes de façon qu’elles correspondent à votre bureau. Le pointeur passe partout où deux vignettes partagent un bord, et il peut traverser plusieurs ordinateurs de suite. Le nombre n’est pas limité.

## Ajouter les ordinateurs

1. Ouvrez RoamKey sur chaque ordinateur.
2. Sur l’ordinateur qui a le clavier et la souris, cliquez sur **Devenir l’ordinateur principal**.
3. Les autres apparaissent sous forme de cartes sous **Ordinateurs en attente d’ajout**. Faites glisser dans la disposition chacun de ceux que vous reconnaissez et relâchez à la place qu’il occupe sur votre bureau. Un contour en pointillés montre où il se placera ; ce peut aussi être entre deux ordinateurs.

Si vous choisissez **Ajouter** dans le menu d’une carte, l’ordinateur reçoit la cellule libre la plus proche de l’ordinateur principal. Le premier ajouté de cette façon se place à droite de l’ordinateur principal, le deuxième à gauche, le troisième dessous et le quatrième au-dessus. Les suivants remplissent les coins, puis l’anneau suivant. Vous pouvez modifier la disposition à tout moment.

![Une disposition passe de trois ordinateurs alignés à cinq, puis à neuf autour de l’ordinateur principal, et le pointeur les parcourt en franchissant les bords qu’ils partagent](/media/grid-nine.webp)

## Comment fonctionne la grille

- La zone de disposition est une grille de cellules égales, et chaque ordinateur occupe une cellule.
- Un ordinateur à plusieurs écrans est une seule vignette. Le pointeur passe par le bord extérieur de tout son bureau.
- Deux vignettes qui partagent un bord sont voisines. Le pointeur franchit ce bord à la même hauteur ou à la même largeur.
- Les coins ne se touchent pas. Le pointeur n’atteint une vignette placée en diagonale d’une autre qu’en passant par des vignettes qui partagent un bord.
- Les ordinateurs restent toujours en un seul bloc connexe. Si un déplacement laissait un ordinateur isolé, celui-ci est ramené contre les autres.

## Une ligne

Trois écrans côte à côte en sont l’exemple le plus simple : l’ordinateur principal au milieu, un ordinateur à gauche, un à droite.

L’ordinateur principal n’a pas besoin d’être au milieu. Avec l’ordinateur principal à gauche, puis l’ordinateur B, puis l’ordinateur C, vous atteignez C en traversant B : poussez le pointeur au-delà du bord droit de l’ordinateur principal, puis au-delà du bord droit de B. Il revient par le même chemin. Où que se trouve le pointeur, ce sont toujours le clavier et la souris de l’ordinateur principal.

![Glissement de la vignette d’un ordinateur vers un autre côté de la zone de disposition ; un contour en pointillés montre où elle se placera](/media/arrange.en.webp)

## Une grille

Les ordinateurs peuvent aussi être au-dessus et en dessous. Un portable posé sous un écran reçoit la cellule située sous la vignette de cet ordinateur.

![Neuf ordinateurs en grille dans la zone de disposition : l’ordinateur principal au milieu et huit ordinateurs connectés autour](/media/window-nine.en.webp)

## Déplacer une vignette

- Faites glisser une vignette et relâchez. Un contour en pointillés montre où elle se placera. Cela fonctionne aussi pour la vignette de l’ordinateur principal.
- Déposez une vignette au milieu d’une autre vignette, et les deux échangent leur place.
- Déposez une vignette entre deux autres, près du bord qu’elles partagent, et elle s’insère entre elles. Les vignettes d’un côté font de la place.
- Ou sélectionnez une vignette et appuyez sur une touche fléchée, ou ouvrez le menu de la vignette et choisissez **Déplacer vers la gauche**, **Déplacer vers la droite**, **Déplacer vers le haut** ou **Déplacer vers le bas**. Quand aucune place n’est libre dans cette direction, RoamKey indique « Il n’y a pas de place de ce côté ».
- Avec beaucoup de vignettes, **Adapter à la fenêtre** redimensionne la zone de disposition.

![Une vignette est glissée entre deux ordinateurs, et les vignettes d’un côté lui font de la place](/media/window-insert.en.webp)

La nouvelle disposition agit aussitôt et est enregistrée. Elle est toujours là après un redémarrage, et après qu’un ordinateur s’est déconnecté puis est revenu.

Chaque vignette montre le fond d’écran de son ordinateur. Si vous avez encore un doute sur laquelle est laquelle, **Identifier** dans le menu d’une vignette fait afficher son nom à cet ordinateur sur son propre écran pendant quelques secondes.

## Bords sans voisin

Un bord sans vignette à côté se comporte comme le bord d’un écran ordinaire : le pointeur s’y arrête.

Quand un ordinateur au milieu est hors ligne, le pointeur le survole en ligne droite jusqu’à l’ordinateur en ligne suivant. Un ordinateur qu’on ne peut atteindre qu’en contournant l’ordinateur hors ligne est injoignable pour le moment. Sa vignette le dit.

![Un ordinateur est hors ligne, et la vignette derrière lui indique qu’elle est injoignable pour le moment](/media/window-unreachable.en.webp)

## Presse-papiers et fichiers avec plusieurs ordinateurs

Le texte du presse-papiers est partagé avec chaque ordinateur connecté, y compris ceux qui ne sont pas à côté de l’ordinateur principal. Entre deux ordinateurs contrôlés, il passe par l’ordinateur principal.

Les fichiers peuvent être copiés et collés de la même façon entre Mac et ordinateurs Windows. Le glissement de fichiers a des limites :

- Faire glisser des fichiers d’un ordinateur contrôlé vers un autre ordinateur contrôlé n’est pas pris en charge. Copiez-les et collez-les.
- Faire glisser des fichiers de l’ordinateur principal, à travers un ordinateur, vers un ordinateur plus éloigné n’a pas été vérifié.

## Autres limites à connaître

- Tant qu’un bouton de la souris est maintenu, le pointeur ne passe pas d’un ordinateur contrôlé au suivant. Relâchez le bouton et poussez de nouveau. Un glisser de fichiers qui commence sur l’ordinateur principal fait exception.
- La disposition de plusieurs ordinateurs n’a pas encore été testée sous Linux.

## Changer d’ordinateur principal

Pour travailler avec le clavier et la souris d’un autre ordinateur, cliquez sur **Prendre le rôle d’ordinateur principal** dans sa fenêtre RoamKey.

- La disposition reste. Tous les ordinateurs gardent leurs positions les uns par rapport aux autres.
- Les autres ordinateurs suivent d’eux-mêmes le nouvel ordinateur principal, et vous n’avez pas à les ajouter de nouveau. Un ordinateur pour lequel **Demander avant de rejoindre un ordinateur principal** est activé demande d’abord, et un ordinateur sur lequel vous avez cliqué sur **Déconnecter** ne suit pas.
- Si l’ancien ordinateur principal est hors ligne, le bouton est désactivé. Cliquez sur **Déconnecter**, puis sur **Devenir l’ordinateur principal**. C’est un nouveau départ, et les autres ordinateurs doivent être ajoutés de nouveau.

Les détails et les messages que vous pouvez voir sont dans [Changer d’ordinateur principal](/docs/changing-the-host/).
