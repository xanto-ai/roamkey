---
title: Comment partager un clavier et une souris entre un Mac et un PC Windows
description: Pas à pas, du téléchargement au premier passage. Installez RoamKey sur le Mac et le PC Windows, choisissez l’ordinateur principal, faites glisser l’autre dans la disposition et passez dessus.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t003
product: 0.19.2
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Installez RoamKey sur les deux ordinateurs et ouvrez-le sur les deux. Sur celui qui a le clavier et la souris, cliquez sur **Devenir l’ordinateur principal**. Quand l’autre ordinateur apparaît, faites-le glisser dans la disposition. Poussez ensuite le pointeur au-delà du bord de l’écran : il continue sur l’autre ordinateur, et le clavier suit. RoamKey est gratuit.

![Le pointeur passe d’un Mac à un ordinateur Windows, du texte y est saisi avec le même clavier, puis le pointeur revient](/media/mac-windows.webp)

## Ce qu’il vous faut

- Un Mac avec Apple silicon et macOS 15 ou ultérieur. Sur un Mac Intel, RoamKey doit être compilé depuis les sources ; voir [Compiler depuis les sources](/docs/building-from-source/).
- Un PC avec Windows 10 ou ultérieur en 64 bits.
- Les deux ordinateurs sur le même réseau local, par câble ou en Wi-Fi. Utilisez un réseau de confiance.
- Un écran pour chaque ordinateur. RoamKey partage le clavier et la souris, pas l’image.
- La même version de RoamKey sur les deux.

## Étape 1 : installer RoamKey sur le Mac

1. Récupérez le fichier `.dmg` sur la [page de téléchargement](/download/).
2. Ouvrez-le et faites glisser RoamKey dans Applications.
3. Lancez RoamKey. L’application est signée avec un Developer ID et notarisée par Apple.
4. Une fenêtre **Configurer RoamKey** liste deux autorisations, Accessibilité et Surveillance de l’entrée, chacune avec un bouton **Ouvrir Réglages Système**. Autorisez-les dans les Réglages Système. RoamKey redémarre de lui-même quand elles sont autorisées. Accessibilité seule suffit au fonctionnement de RoamKey.

![La fenêtre de configuration sur un Mac avec les deux autorisations que RoamKey demande, « Accessibilité » et « Surveillance de l’entrée », toutes deux encore non autorisées](/media/window-permissions.en.webp)

RoamKey fonctionne dans la barre des menus et n’a pas d’icône dans le Dock. Utilisez l’élément de la barre des menus pour ouvrir sa fenêtre.

## Étape 2 : installer RoamKey sur le PC Windows

1. Récupérez le fichier `-setup.exe` sur la [page de téléchargement](/download/) et lancez-le. Il s’installe pour l’utilisateur courant et ne demande aucun droit d’administrateur.
2. Lancez RoamKey depuis la dernière page de l’installateur ou depuis le menu Démarrer.
3. Au premier démarrage, RoamKey demande une seule fois une confirmation d’administrateur pour pouvoir ajouter une règle au Pare-feu Windows. Confirmez. Sans la règle, les deux ordinateurs risquent de ne pas pouvoir se joindre.

Fermer la fenêtre ne quitte pas RoamKey. Il reste dans la zone de notification. Windows 11 place les nouvelles icônes dans la zone de débordement derrière la petite flèche ; vous pouvez faire glisser l’icône de RoamKey vers la barre des tâches.

## Étape 3 : choisir l’ordinateur principal

Les deux ordinateurs affichent maintenant la même petite fenêtre : le nom de l’ordinateur, son adresse sur le réseau local et un bouton **Devenir l’ordinateur principal**.

L’ordinateur principal est celui qui a le clavier et la souris. Le Mac comme le PC Windows peut l’être. Cliquez sur **Devenir l’ordinateur principal** sur celui-là. Sa fenêtre s’agrandit et commence à chercher des ordinateurs à proximité.

## Étape 4 : faire glisser l’autre ordinateur dans la disposition

L’autre ordinateur apparaît dans la fenêtre de l’ordinateur principal sous forme de carte, sous **Ordinateurs en attente d’ajout**. Vous ne saisissez aucune adresse. Faites glisser la carte dans la disposition au-dessus et relâchez du côté de l’ordinateur principal où cet ordinateur se trouve sur votre bureau. L’ordinateur principal s’y connecte et place sa vignette à cet endroit. Ensuite, il se connecte tout seul et on ne vous redemande rien.

![Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

N’ajoutez que des ordinateurs que vous reconnaissez. Un ordinateur que vous ajoutez reçoit votre saisie du clavier et de la souris et partage le presse-papiers et les fichiers avec l’ordinateur principal.

## Étape 5 : vérifier le côté

Si la vignette n’est pas du côté où se trouve l’autre ordinateur, faites-la glisser du bon côté de la vignette de l’ordinateur principal et relâchez. Un contour en pointillés montre où elle se placera. Le changement agit aussitôt et est enregistré.

![Glissement de la vignette d’un ordinateur vers un autre côté de la zone de disposition ; un contour en pointillés montre où elle se placera](/media/arrange.en.webp)

## Étape 6 : passer de l’un à l’autre

Poussez le pointeur au-delà du bord d’écran où les deux vignettes se touchent. Il continue sur l’autre ordinateur, et ce que vous tapez va maintenant là-bas. Poussez en sens inverse au même bord pour revenir.

Si le pointeur reste un jour sur l’autre ordinateur, appuyez sur le raccourci de libération. Par défaut, c’est Ctrl + Maj + Alt + Super, et il ramène le clavier et la souris sur l’ordinateur principal.

## Mac et Windows : ce qu’il faut savoir

- **Commande et Contrôle.** Si le Mac est l’ordinateur principal, vous pouvez activer **Utiliser Commande comme Contrôle** pour le PC Windows. Commande+C, V, A et Z arrivent alors sous Windows comme Ctrl+C, V, A et Z. La touche Contrôle continue de fonctionner comme Contrôle. Sur la vignette du PC Windows, ouvrez le menu et choisissez **Détails…** pour trouver l’interrupteur. Il est désactivé par défaut.
- **Un pointeur invisible sous Windows.** Si aucune vraie souris n’est branchée au PC Windows, le pointeur y est invisible tant qu’un autre ordinateur le contrôle. C’est un problème connu.
- **Copier-coller.** Le texte que vous copiez sur un ordinateur peut être collé sur l’autre, jusqu’à 100 Mio par copie. La copie de longs textes est nouvelle et n’a pas encore été testée sous Windows. Voir [Copier-coller entre ordinateurs](/guides/copy-and-paste-between-computers/).
- **Fichiers.** Copiez des fichiers dans le Finder et collez-les dans l’Explorateur de fichiers avec Ctrl+V, ou dans l’autre sens avec Commande+V. Le Mac les reçoit en arrière-plan : vous pouvez donc passer à autre chose. Copier des fichiers depuis et vers Windows est nouveau et demande davantage de tests. Voir [Copier des fichiers](/docs/copying-files/).

## Si l’autre ordinateur n’apparaît pas

Cliquez sur **Rechercher** sur l’ordinateur principal. Si rien n’est trouvé, parcourez [Les ordinateurs ne se trouvent pas ou ne se connectent pas](/guides/computers-cannot-connect/).

## Plus de deux ordinateurs

Les mêmes étapes valent pour un troisième et un quatrième ordinateur. Voir [Trois ordinateurs ou plus](/guides/three-or-more-computers/).
