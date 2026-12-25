---
title: Disposer vos ordinateurs comme ils sont posés sur votre bureau
description: Faites glisser les vignettes dans la zone de disposition de l’ordinateur principal pour choisir quel bord d’écran mène à quel ordinateur. Déplacements, passage du pointeur et limites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur la disposition des ordinateurs, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Sur l’ordinateur principal, la fenêtre principale affiche une zone de disposition avec une vignette par ordinateur. Faites glisser les vignettes jusqu’à ce qu’elles correspondent à la place des ordinateurs sur votre bureau. Deux vignettes qui partagent un bord sont voisines : poussez le pointeur au-delà de ce bord et il passe sur l’autre ordinateur. La disposition est enregistrée automatiquement.

![Glissement de la vignette d’un ordinateur vers un autre côté de la zone de disposition ; un contour en pointillés montre où elle se placera](/media/arrange.en.webp)

## Les vignettes

La vignette de l’ordinateur principal lui-même porte la mention **Ordinateur principal**. Chaque vignette affiche le nom de l’ordinateur sur le fond d’écran de cet ordinateur, net par défaut. Placez le pointeur sur une vignette et le fond d’écran devient du verre dépoli en 0,2 seconde environ ; éloignez-le et il redevient net. La vignette de cet ordinateur sur le premier écran, et dans la fenêtre d’un ordinateur contrôlé, se comporte de la même façon. Une vignette qui n’est pas connectée est grisée et indique « Hors ligne ».

## Où se place un nouvel ordinateur

Les vignettes sont posées sur une grille de cellules égales, une par ordinateur. Le nombre d’ordinateurs que vous pouvez disposer n’est pas limité.

Un ordinateur que vous faites glisser se place là où vous relâchez sa carte. Un ordinateur que vous ajoutez avec **Ajouter** dans le menu de sa carte prend la cellule libre la plus proche de l’ordinateur principal qui touche un ordinateur déjà présent dans la zone de disposition. Les ordinateurs ajoutés de cette façon l’un après l’autre se placent donc dans l’ordre où vous les ajoutez. Les quatre premiers se placent à droite, puis à gauche, puis sous, puis au-dessus de l’ordinateur principal. Les suivants remplissent les coins, puis l’anneau suivant vers l’extérieur.

![Une disposition passe de trois ordinateurs alignés à cinq, puis à neuf autour de l’ordinateur principal, et le pointeur les parcourt en franchissant les bords qu’ils partagent](/media/grid-nine.webp)

## Déplacer une vignette

- Faites glisser une vignette (y compris celle de l’ordinateur principal) et relâchez. Un contour en pointillés montre où elle se placera. Déposez-la au milieu d’une autre vignette et les deux échangent leur place. Déposez-la entre deux vignettes voisines, côte à côte ou l’une au-dessus de l’autre, près du bord qu’elles partagent, et elle s’insère entre elles : les vignettes d’un côté se décalent d’une cellule vers l’extérieur, et tout garde son ordre. Déposez-la dans un espace vide et elle se place à l’endroit le plus proche qui touche un autre ordinateur.
- Ou sélectionnez une vignette et appuyez sur une touche fléchée, ou ouvrez le menu de la vignette et choisissez **Déplacer vers la gauche**, **Déplacer vers la droite**, **Déplacer vers le haut** ou **Déplacer vers le bas**. La vignette avance d’une cellule, ou échange sa place avec l’ordinateur de cette cellule. Si cette cellule ne peut pas être utilisée, la vignette va à l’endroit utilisable le plus proche dans cette direction. S’il n’y en a pas, vous voyez « Il n’y a pas de place de ce côté ».
- Les ordinateurs restent toujours en un seul bloc connexe. Quand un déplacement laisserait un ordinateur isolé, celui-ci est ramené contre les autres. Le contour en pointillés montre l’emplacement final.
- La nouvelle disposition s’applique tout de suite au pointeur et est enregistrée automatiquement. Elle reste la même après un redémarrage, et quand un ordinateur se déconnecte puis revient.

![Une vignette est glissée entre deux ordinateurs, et les vignettes d’un côté lui font de la place](/media/window-insert.en.webp)

## Déplacer le pointeur entre les ordinateurs

Poussez le pointeur au-delà du bord que deux vignettes ont en commun et il passe sur l’ordinateur voisin, à la même hauteur ou à la même largeur. Les coins ne se touchent pas, et un bord sans voisin arrête le pointeur à l’intérieur de l’écran.

Le pointeur peut traverser plusieurs ordinateurs de suite (l’ordinateur principal, puis B, puis C) et revenir par le même chemin. Ce sont toujours le clavier et la souris de l’ordinateur principal. Un ordinateur à plusieurs écrans compte pour une seule vignette ; le pointeur passe par le bord extérieur de tout son bureau.

Le texte du presse-papiers est aussi partagé avec les ordinateurs qui ne sont pas à côté de l’ordinateur principal, selon les interrupteurs habituels. La copie et le glisser-déposer de fichiers fonctionnent entre Mac et ordinateurs Windows ; voir [Copier et glisser des fichiers](/docs/copying-files/).

Si un ordinateur situé sur le chemin est hors ligne, le pointeur le survole en ligne droite jusqu’à l’ordinateur en ligne suivant. Un ordinateur qu’on ne peut atteindre qu’en contournant l’ordinateur hors ligne est injoignable pour le moment. Sa vignette indique « Un ordinateur intermédiaire est hors ligne : celui-ci est injoignable ».

![Un ordinateur est hors ligne, et la vignette derrière lui indique qu’elle est injoignable pour le moment](/media/window-unreachable.en.webp)

## Le menu d’une vignette

- **Identifier** fait afficher son nom à cet ordinateur sur son propre écran pendant quelques secondes. Cette commande n’est proposée que pour les ordinateurs dont la version a cette fonction.
- **Détails…** ouvre les **Réglages** avec la ligne de cet ordinateur développée.
- **Supprimer** vous demande confirmation, puis retire l’ordinateur de la zone de disposition ; il n’est plus ajouté sur cet ordinateur principal. L’ordinateur retourne à son écran d’accueil, et les autres referment l’espace laissé. Il ne revient pas tout seul : après le prochain **Rechercher**, il réapparaît sous **Ordinateurs en attente d’ajout**, et vous devez l’ajouter de nouveau. Il est alors placé à neuf, et non dans son ancienne cellule. L’ordinateur principal ne peut pas être supprimé, ni un ordinateur que vous avez ajouté par adresse IP (supprimez celui-là dans les **Réglages**).

![Le menu ouvert d’une vignette avec les quatre déplacements, « Identifier », « Détails » et « Supprimer »](/media/window-menu.en.webp)

**Adapter à la fenêtre**, un bouton de la zone de disposition, redimensionne cette zone. Avec beaucoup de vignettes, vous pouvez zoomer et faire défiler.

L’option **Emplacement** d’une connexion (dans les **Réglages** et en ligne de commande) fonctionne toujours. Elle signifie désormais « la cellule juste à côté de l’ordinateur principal de ce côté ». Si un ordinateur s’y trouve déjà, les deux échangent leur place.

## Fond d’écran sur les vignettes

Une vignette peut montrer deux choses, qui ne voyagent pas de la même façon.

- **Le fond d’écran net.** Chaque ordinateur fabrique une version réduite de son fond d’écran, de 640 pixels au plus sur le grand côté. L’ordinateur principal la récupère par la connexion chiffrée, et seulement auprès d’un ordinateur auquel il est connecté à ce moment-là. Elle n’est jamais mise dans l’annonce sur le réseau local ni proposée à un ordinateur encore en attente d’ajout ou à un autre ordinateur. Elle est conservée en mémoire seulement, pas sur le disque et pas dans le journal. Le fichier du fond d’écran lui-même ne quitte jamais l’ordinateur. L’ordinateur principal la récupère quand un ordinateur se connecte et quand ses couleurs changent, et la redemande toutes les 30 secondes ; sans fenêtre ouverte, il ne récupère rien. Les deux ordinateurs ont besoin de cette version : face à une version plus ancienne, la vignette garde les blocs de couleur.
- **Les blocs de couleur.** Chaque ordinateur calcule aussi 40 blocs de couleur (8 en largeur, 5 en hauteur ; chacun est la couleur moyenne de sa partie du fond d’écran) et les met dans son annonce sur le réseau local. Seules ces 40 couleurs sont publiques. Rien dans 40 blocs ne peut se lire comme du texte ou un visage, mais tout autre appareil du même réseau peut les voir.

Tant que la version nette n’est pas arrivée, la vignette montre une version floue faite des 40 blocs de couleur. Quand aucun fond d’écran n’est disponible, la vignette reçoit une couleur propre, qui ne change jamais pour cet ordinateur.

Quand un fond d’écran existe en version claire et en version sombre, la vignette montre celle qui est sur le bureau de cet ordinateur : la version que vous avez fixée dans les réglages du système, ou sinon celle qui correspond au mode clair ou sombre. Un changement de fond d’écran, ou de mode clair ou sombre, parvient à l’ordinateur principal en 20 secondes environ, ou jusqu’à 50 secondes environ pour la version nette si une annonce est perdue.

Un fond d’écran est illisible quand c’est une couleur unie, un fond vidéo ou l’un de quelques formats de fichier. Il n’est pas lu non plus quand le fichier se trouve à un endroit qui ferait demander une autorisation à macOS : disques externes ou réseau, dossiers Bureau, Documents ou Téléchargements, et iCloud. RoamKey n’y lit rien, pour qu’aucune demande d’autorisation n’apparaisse. La vignette affiche sa couleur propre jusqu’à ce que vous déplaciez le fichier ailleurs.

Il n’existe pas d’interrupteur pour cela dans l’interface. La variable d’environnement `ROAMKEY_NO_WALLPAPER`, destinée aux tests, fait se comporter un ordinateur comme s’il n’avait aucun fond d’écran lisible : il n’envoie aucune des deux formes.

## Taper avec une mauvaise connexion

Pendant que vous contrôlez un autre ordinateur, chaque frappe et chaque clic est numéroté et répété jusqu’à ce que cet ordinateur le confirme. Une courte coupure du réseau ne fait donc ni perdre ni doubler une touche : ce que vous avez tapé est exécuté dans l’ordre, dès que la liaison est rétablie.

- Si la connexion reste coupée plus de 5 secondes, la souris et le clavier reviennent à l’ordinateur principal. Une notification indique combien de frappes ne sont pas arrivées et sur quel ordinateur, jamais quelles touches. Elles ne sont pas tapées d’elles-mêmes plus tard, car vous travaillez peut-être déjà ailleurs à ce moment-là. Regardez ce qui se trouve sur cet ordinateur et tapez de nouveau ce qui manque.
- Le raccourci qui ramène la souris fonctionne toujours, même pendant que la connexion est coupée.
- Les deux ordinateurs ont besoin d’une version qui a cette fonction. Avec une version plus ancienne d’un côté ou de l’autre, les touches se comportent comme avant.
- Cela a été testé entre des Mac, pas encore sur un vrai ordinateur Windows ou Linux.

## Limites

- Faire glisser des fichiers d’un ordinateur contrôlé vers un autre ordinateur contrôlé n’est pas pris en charge ; copiez et collez plutôt. Faire glisser des fichiers de l’ordinateur principal, à travers un ordinateur, vers un ordinateur plus éloigné n’a pas été vérifié.
- Tant qu’un bouton de la souris est maintenu, par exemple pendant qu’on sélectionne du texte ou qu’on déplace une fenêtre, le pointeur ne passe pas d’un ordinateur contrôlé au suivant. Il reste à l’intérieur du bord d’écran du premier. Relâchez le bouton et poussez de nouveau. Un glisser de fichiers qui commence sur l’ordinateur principal fait exception.
- Un ordinateur qui exécute une version antérieure à la zone de disposition fonctionne comme avant. On ne peut y entrer que s’il est juste à côté de l’ordinateur principal, et il ne peut pas servir de passage vers un autre ordinateur. Il n’a pas **Identifier** et ne peut ni prendre ni céder le rôle d’ordinateur principal.
- La disposition de plusieurs ordinateurs n’a pas encore été testée sous Linux. La zone de disposition, le passage par plusieurs ordinateurs et les vignettes avec fond d’écran peuvent ne pas y fonctionner comme décrit.
- Ne modifiez la table `[arrangement]` du fichier de configuration à la main que lorsque RoamKey n’est pas en cours d’exécution. Une modification faite pendant son exécution ne prend pas effet et est écrasée la prochaine fois que RoamKey enregistre la disposition. Voir [Le fichier de configuration](/docs/configuration/).
