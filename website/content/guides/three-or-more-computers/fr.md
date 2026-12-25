---
title: Comment utiliser un clavier et une souris avec trois ordinateurs ou plus
description: Comment disposer trois ordinateurs ou plus dans RoamKey, en ligne ou en grille, ce qui se passe à un bord sans voisin, et comment changer d’ordinateur principal plus tard.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t006
product: 0.19.0
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Désignez un ordinateur comme ordinateur principal et cliquez sur **Autoriser** pour chacun des autres. Chaque ordinateur devient une vignette sur une grille dans la fenêtre de l’ordinateur principal, et vous faites glisser les vignettes jusqu’à ce qu’elles correspondent à votre bureau. Le pointeur passe partout où deux vignettes partagent un bord, et il peut traverser plusieurs ordinateurs de suite. Le nombre n’est pas limité.

## Ajouter les ordinateurs

1. Ouvrez RoamKey sur chaque ordinateur.
2. Sur l’ordinateur qui a le clavier et la souris, cliquez sur **Devenir l’ordinateur principal**.
3. Les autres apparaissent sous **Nouveaux ordinateurs trouvés**. Cliquez sur **Autoriser** pour chacun de ceux que vous reconnaissez.

Chaque ordinateur que vous autorisez reçoit la cellule libre la plus proche de l’ordinateur principal. Le premier se place à droite de l’ordinateur principal, le deuxième à gauche, le troisième dessous et le quatrième au-dessus. Les suivants remplissent les coins, puis l’anneau suivant. L’ordre dans lequel vous cliquez sur **Autoriser** décide donc de la première disposition, et vous pouvez la modifier ensuite.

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
- Déposez une vignette sur une autre vignette, et les deux échangent leur place.
- Ou sélectionnez une vignette et appuyez sur une touche fléchée, ou ouvrez le menu de la vignette et choisissez **Déplacer vers la gauche**, **Déplacer vers la droite**, **Déplacer vers le haut** ou **Déplacer vers le bas**. Quand aucune place n’est libre dans cette direction, RoamKey indique « Il n’y a pas de place de ce côté ».
- Avec beaucoup de vignettes, **Adapter à la fenêtre** redimensionne la zone de disposition.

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
- Les autres ordinateurs suivent d’eux-mêmes le nouvel ordinateur principal, et vous ne cliquez pas de nouveau sur **Autoriser** pour eux. Un ordinateur pour lequel **Demander avant de rejoindre un ordinateur principal** est activé demande d’abord, et un ordinateur sur lequel vous avez cliqué sur **Déconnecter** ne suit pas.
- Si l’ancien ordinateur principal est hors ligne, le bouton est désactivé. Cliquez sur **Déconnecter**, puis sur **Devenir l’ordinateur principal**. C’est un nouveau départ, et les autres ordinateurs doivent être autorisés de nouveau.

Les détails et les messages que vous pouvez voir sont dans [Changer d’ordinateur principal](/docs/changing-the-host/).
