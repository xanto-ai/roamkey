---
title: "Ajouter un ordinateur : le faire glisser, Rechercher ou l’adresse IP"
description: Comment faire glisser un nouvel ordinateur dans la disposition de l’ordinateur principal ou l’écarter, quand cliquer sur Rechercher, et comment l’ajouter par son adresse IP.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur l’ajout d’un ordinateur, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un nouvel ordinateur apparaît sur l’ordinateur principal sous forme de carte, sous **Ordinateurs en attente d’ajout**. Faites glisser la carte dans la disposition pour le connecter, ou fermez-la (**Ne pas ajouter**) pour l’écarter. Si un ordinateur manque, cliquez sur **Rechercher** pour relancer la recherche. Si la détection ne le trouve pas, ajoutez-le par son adresse IP dans les **Réglages**.

![Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

## Faire glisser un nouvel ordinateur dans la disposition

Un ordinateur qui n’a jamais été ajouté sur cet ordinateur principal et qui annonce « Je vous appartiens » n’est pas connecté. Il figure sous forme de carte dans la section **Ordinateurs en attente d’ajout** de la fenêtre de l’ordinateur principal, sous la zone de disposition. Une carte ressemble à une vignette : elle montre le fond d’écran de l’ordinateur, flou tant que l’ordinateur n’est pas ajouté, son nom, son système et son adresse, ainsi que l’état « En attente d’ajout ». Tant que vous n’avez pas fait glisser un premier ordinateur, une courte animation montre comment faire.

![La fenêtre de l’ordinateur principal avec un ordinateur connecté dans la zone de disposition et, en dessous, les cartes de deux nouveaux ordinateurs en attente d’ajout](/media/window-allow.en.webp)

Faites glisser la carte dans la disposition et relâchez. Un contour en pointillés montre où l’ordinateur se placera ; ce peut aussi être entre deux ordinateurs. Si vous la déposez sur un ordinateur déjà présent, le nouvel ordinateur va à la place libre la plus proche et ne déplace rien d’autre. Si vous relâchez en dehors de la disposition ou appuyez sur Échap, rien n’est ajouté et la carte reste.

![Une carte est glissée vers une place libre de la zone de disposition ; un contour en pointillés montre où l’ordinateur se placera](/media/window-drag-card.en.webp)

L’ordinateur principal se connecte aussitôt à cet ordinateur, le place là où vous avez relâché et le mémorise. Cette trace est la connexion elle-même, dans la configuration de l’ordinateur principal. Quand cet ordinateur redémarre ou change d’adresse, ou quand vous cessez d’être l’ordinateur principal puis le redevenez, il se reconnecte sans rien demander. Le presse-papiers et les fichiers sont partagés selon les interrupteurs habituels dès la connexion (voir [Réglages de partage par défaut](/docs/configuration/#sharing-defaults)) ; vous n’avez pas besoin d’y amener d’abord le pointeur. Ce que vous avez copié avant de l’ajouter n’est pas envoyé ensuite ; copiez-le de nouveau.

Ajouter un ordinateur signifie qu’il reçoit votre saisie du clavier et de la souris et qu’il partage le presse-papiers et les fichiers avec cet ordinateur. N’ajoutez que des ordinateurs que vous reconnaissez.

## L’ajouter depuis le menu, ou l’écarter

Le menu d’une carte s’ouvre avec un clic droit, ou avec Entrée quand la carte est sélectionnée au clavier.

- **Ajouter** fait la même chose sans glisser. L’ordinateur va à la place automatique décrite dans [Disposer vos ordinateurs](/docs/arranging-computers/#where-a-new-computer-lands).
- **Ne pas ajouter** ne connecte pas l’ordinateur et retire la carte. Le bouton de fermeture qui apparaît dans le coin de la carte quand le pointeur est dessus fait la même chose. Un ordinateur que vous avez écarté reste silencieux, même s’il se déconnecte puis revient ou change d’adresse, jusqu’à ce que vous cliquiez sur **Rechercher** ou que vous refassiez de cet ordinateur l’ordinateur principal. Ce choix est enregistré dans la configuration : il vaut donc aussi après un redémarrage de RoamKey.

![Le menu ouvert d’une carte, avec les entrées « Ajouter » et « Ne pas ajouter »](/media/window-card-menu.en.webp)

Plusieurs ordinateurs peuvent attendre en même temps, et chacun est ajouté ou écarté séparément. Il n’existe pas d’équivalent en ligne de commande pour ajouter ou écarter un ordinateur.

## Avant de l’ajouter

Tant que vous ne l’avez pas ajouté, l’ordinateur principal ne se connecte pas à cet ordinateur et ne lui donne aucune place dans la zone de disposition. Il ne lui envoie ni saisie du clavier ou de la souris, ni texte du presse-papiers, ni avis de fichiers, et il ignore toute modification du presse-papiers que cet ordinateur tenterait de faire.

La carte reste jusqu’à ce que vous agissiez ; elle n’expire pas. Elle disparaît quand l’ordinateur quitte le réseau (environ dix secondes après l’arrêt de ses annonces) et revient si l’ordinateur attend toujours. Une fenêtre d’ordinateur principal qui n’est pas affichée ne surgit pas et n’envoie aucune notification ; la carte est là quand vous ouvrez la fenêtre. Cesser d’être l’ordinateur principal efface toutes les cartes. Les ordinateurs que vous avez écartés le restent jusqu’au prochain **Rechercher**.

Sur l’ordinateur en attente d’ajout, qui a déjà rejoint cet ordinateur principal, la fenêtre indique « En attente de la connexion de l’ordinateur principal ». En dessous figure une ligne avec le nom de l’ordinateur principal entre guillemets : « Sur « … », faites glisser cet ordinateur dans la disposition ». Ce même texte s’affiche aussi quand l’ordinateur principal n’a pas encore appelé : il ne signifie donc pas toujours qu’une carte est en attente.

![La fenêtre d’un ordinateur qui a rejoint un ordinateur principal et attend qu’on le fasse glisser là-bas dans la disposition](/media/window-member-waiting.en.webp)

Un ordinateur qui n’a pas encore accepté de rejoindre cet ordinateur principal, parce que sa propre question à ce sujet est encore ouverte, n’apparaît pas dans la fenêtre de l’ordinateur principal. Sa carte apparaît une fois qu’il a accepté.

## Les ordinateurs pour lesquels rien n’est demandé

Les ordinateurs auxquels cet ordinateur principal s’est connecté dans une version qui ne posait pas encore de question sur les nouveaux ordinateurs, ainsi que ceux que vous avez ajoutés par adresse IP, se connectent sans passer par une telle carte. Voir [Comment RoamKey chiffre la connexion](/docs/encryption/#known-risks).

Devoir ajouter un ordinateur protège contre les ordinateurs auxquels l’ordinateur principal n’a jamais fait confiance. Cela ne retire pas une confiance accordée auparavant par cet ordinateur. Un ordinateur que celui-ci a rejoint autrefois comme son ordinateur principal reste dans sa liste d’ordinateurs autorisés (**Réglages**, Connexions entrantes) jusqu’à ce que vous vous déconnectiez de lui ou rejoigniez un autre ordinateur principal. Devenir l’ordinateur principal ne le retire pas, si bien que cet ancien ordinateur principal peut toujours se connecter sans être ajouté de nouveau. Retirez-le de cette liste s’il ne doit plus pouvoir le faire.

## Annuler l’ajout d’un ordinateur

Choisissez **Supprimer** sur la vignette de l’ordinateur, ou supprimez l’ordinateur dans les **Réglages**, sous Connexions sortantes. La demande revient après le prochain **Rechercher**, ou la prochaine fois que cet ordinateur devient l’ordinateur principal.

## Relancer la recherche avec Rechercher

**Rechercher** relance la recherche et affiche « Recherche d’ordinateurs à proximité… ». La recherche s’arrête après 15 secondes, ou plus tôt quand de nouveaux ordinateurs ont été trouvés et que rien de nouveau n’est apparu depuis 4 secondes. Elle indique ensuite l’un de ces résultats :

- « N ordinateurs trouvés », ou « Aucun nouvel ordinateur à proximité ». Le second n’est pas affiché tant que des ordinateurs sont en attente d’ajout, de sorte qu’il ne figure jamais à côté de leurs cartes.
- « N nouveaux ordinateurs trouvés ; faites-les glisser dans la disposition pour les ajouter » quand tous les nouveaux ordinateurs sont en attente d’ajout, ou « N nouveaux ordinateurs trouvés, dont M en attente d’ajout » quand une partie seulement attend. Une fois que vous les avez tous ajoutés ou écartés, la ligne devient « N ordinateurs trouvés ».

Les ordinateurs déjà présents dans la fenêtre gardent leur place et leur connexion. Un ordinateur que vous avez retiré de la zone de disposition ou supprimé dans les **Réglages** n’est pas recréé tout seul. Il revient la prochaine fois que vous cliquez sur **Rechercher** ou que vous devenez l’ordinateur principal, et il faut l’ajouter de nouveau. Cliquer sur **Rechercher** fait aussi revenir les cartes des ordinateurs que vous aviez écartés.

Une carte devient grise juste après que vous l’avez relâchée. Si l’ordinateur n’a pas été ajouté, la carte redevient utilisable au bout de cinq secondes.

## Si aucun ordinateur n’est trouvé

RoamKey affiche « Aucun autre ordinateur trouvé » avec trois points à vérifier :

- Vérifiez qu’ils sont sur le même réseau que cet ordinateur.
- Vérifiez que RoamKey est ouvert sur ces ordinateurs.
- Vous pouvez aussi en ajouter un par adresse IP.

![La fenêtre de l’ordinateur principal quand la recherche n’a trouvé aucun autre ordinateur, avec des points à vérifier et un lien pour en ajouter un par adresse IP](/media/window-not-found.en.webp)

Vérifiez aussi que **Découverte mDNS** est activée dans les **Réglages** (Découverte du réseau) sur chaque ordinateur, et que rien ne bloque le multicast sur le réseau local. Le pare-feu de chaque ordinateur doit également laisser passer RoamKey ; voir [Pare-feu et ports](/docs/command-line/#firewall-and-ports).

## Ajouter un ordinateur par son adresse IP

C’est la solution de repli quand la détection ne trouve pas un ordinateur. C’est la procédure manuelle des versions précédentes.

1. Sur l’ordinateur principal, ouvrez les **Réglages** et, sous Connexions sortantes, cliquez sur **Ajouter**. Saisissez le nom d’hôte ou l’adresse IP de l’autre ordinateur (et le port et le côté, si on vous les demande).
2. Sur l’autre ordinateur, ouvrez les **Réglages** et, sous Connexions entrantes, cliquez sur **Autoriser**. Saisissez l’empreinte du certificat de l’ordinateur principal, qu’il affiche sous Général.

Une connexion ajoutée de cette façon n’a pas d’empreinte enregistrée : l’ordinateur principal ne vérifie donc pas quel ordinateur répond ; il se comporte comme dans les versions précédentes. L’ordinateur apparaît dans la fenêtre de l’ordinateur principal comme n’importe quel autre.
