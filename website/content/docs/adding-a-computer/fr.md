---
title: "Ajouter un ordinateur : Autoriser, Rechercher ou son adresse IP"
description: Comment un nouvel ordinateur rejoint l’ordinateur principal. Ce que font Autoriser et Ignorer, quand cliquer sur Rechercher, et comment l’ajouter par son adresse IP.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur l’ajout d’un ordinateur, à côté du logo RoamKey sur fond sombre
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un nouvel ordinateur apparaît sur l’ordinateur principal sous **Nouveaux ordinateurs trouvés**. Cliquez sur **Autoriser** pour le connecter, ou sur **Ignorer** pour l’écarter. Si un ordinateur manque, cliquez sur **Rechercher** pour relancer la recherche. Si la détection ne le trouve pas, ajoutez-le par son adresse IP dans les **Réglages**.

![Clic sur « Devenir l’ordinateur principal », puis sur « Autoriser » pour deux ordinateurs trouvés, qui apparaissent ensuite sous forme de vignettes connectées](/media/setup.en.webp)

## Autoriser ou ignorer un nouvel ordinateur

Un ordinateur qui n’a jamais été autorisé sur cet ordinateur principal et qui annonce « Je vous appartiens » n’est pas connecté. Il figure dans la section **Nouveaux ordinateurs trouvés** de la fenêtre de l’ordinateur principal. La section précise : « Une fois autorisé, le nouvel ordinateur reçoit vos saisies au clavier et à la souris, et partage le presse-papiers et les fichiers avec cet ordinateur. N’autorisez que les ordinateurs que vous reconnaissez. » Chaque ligne indique le nom et l’adresse de l’ordinateur, avec deux boutons.

- **Autoriser** connecte l’ordinateur aussitôt, le place dans la zone de disposition et le mémorise. Cette trace est la connexion elle-même, dans la configuration de l’ordinateur principal. Quand cet ordinateur redémarre ou change d’adresse, ou quand vous cessez d’être l’ordinateur principal puis le redevenez, il se reconnecte sans rien demander. Le presse-papiers et les fichiers sont partagés selon les interrupteurs habituels dès la connexion (voir [Réglages de partage par défaut](/docs/configuration/#sharing-defaults)) ; vous n’avez pas besoin d’y amener d’abord le pointeur. Ce que vous avez copié avant de cliquer sur **Autoriser** n’est pas envoyé ensuite ; copiez-le de nouveau. L’endroit où la vignette se place est décrit dans [Disposer vos ordinateurs](/docs/arranging-computers/).
- **Ignorer** ne connecte pas l’ordinateur et fait disparaître la demande. Un ordinateur ignoré reste silencieux, même s’il se déconnecte puis revient ou change d’adresse, jusqu’à ce que vous cliquiez sur **Rechercher** ou que vous redeveniez l’ordinateur principal. Ce choix est enregistré dans la configuration : il vaut donc aussi après un redémarrage de RoamKey.

Plusieurs ordinateurs peuvent attendre en même temps, et chacun est autorisé ou ignoré séparément. Il n’existe pas d’équivalent en ligne de commande de **Autoriser** et **Ignorer**.

![La fenêtre de l’ordinateur principal avec un ordinateur connecté et deux nouveaux dans la liste en dessous, chacun avec un bouton « Ignorer » et un bouton « Autoriser »](/media/window-allow.en.webp)

## Avant de cliquer sur Autoriser

Tant que vous n’avez pas cliqué sur **Autoriser**, l’ordinateur principal ne se connecte pas à cet ordinateur et ne lui donne aucune place dans la zone de disposition. Il ne lui envoie ni saisie du clavier ou de la souris, ni texte du presse-papiers, ni avis de fichiers, et il ignore toute modification du presse-papiers que cet ordinateur tenterait de faire.

La demande reste jusqu’à ce que vous agissiez ; elle n’expire pas. Elle disparaît quand l’ordinateur quitte le réseau (environ dix secondes après l’arrêt de ses annonces) et revient si l’ordinateur attend toujours. Une fenêtre d’ordinateur principal qui n’est pas affichée ne surgit pas et n’envoie aucune notification ; la demande est là quand vous ouvrez la fenêtre. Cesser d’être l’ordinateur principal efface toutes les demandes. Les ordinateurs que vous avez ignorés le restent jusqu’au prochain **Rechercher**.

Sur l’ordinateur en cours d’autorisation, qui a déjà rejoint cet ordinateur principal, la fenêtre indique « En attente de la connexion de l’ordinateur principal ». En dessous figure une ligne avec le nom de l’ordinateur principal entre guillemets : « Si « … » affiche une invite, cliquez sur « Autoriser » sur cet ordinateur-là ». Ce même texte s’affiche aussi quand l’ordinateur principal n’a pas encore appelé : il ne signifie donc pas toujours qu’une demande est en attente.

![La fenêtre d’un ordinateur qui a rejoint un ordinateur principal et attend qu’on clique sur « Autoriser » là-bas](/media/window-member-waiting.en.webp)

## Les ordinateurs pour lesquels rien n’est demandé

Les ordinateurs auxquels cet ordinateur principal s’est connecté dans une version antérieure à **Autoriser**, ainsi que ceux que vous avez ajoutés par adresse IP, ne font pas l’objet d’une demande. Voir [Comment RoamKey chiffre la connexion](/docs/encryption/#known-risks).

**Autoriser** protège contre les ordinateurs auxquels l’ordinateur principal n’a jamais fait confiance. Cela ne retire pas une confiance accordée auparavant par cet ordinateur. Un ordinateur que celui-ci a rejoint autrefois comme son ordinateur principal reste dans sa liste d’ordinateurs autorisés (**Réglages**, Connexions entrantes) jusqu’à ce que vous vous déconnectiez de lui ou rejoigniez un autre ordinateur principal. Devenir l’ordinateur principal ne le retire pas, si bien que cet ancien ordinateur principal peut toujours se connecter sans **Autoriser**. Retirez-le de cette liste s’il ne doit plus pouvoir le faire.

## Retirer une autorisation

Choisissez **Supprimer** sur la vignette de l’ordinateur, ou supprimez l’ordinateur dans les **Réglages**, sous Connexions sortantes. La demande revient après le prochain **Rechercher**, ou la prochaine fois que cet ordinateur devient l’ordinateur principal.

## Relancer la recherche avec Rechercher

**Rechercher** relance la recherche et affiche « Recherche d’ordinateurs à proximité… ». La recherche s’arrête après 15 secondes, ou plus tôt quand de nouveaux ordinateurs ont été trouvés et que rien de nouveau n’est apparu depuis 4 secondes. Elle indique ensuite l’un de ces résultats :

- « N ordinateurs trouvés », ou « Aucun nouvel ordinateur à proximité ». Le second n’est pas affiché tant que des ordinateurs attendent votre **Autoriser**, de sorte qu’il ne figure jamais à côté de leurs demandes.
- « N nouveaux ordinateurs trouvés, en attente de votre autorisation » quand les nouveaux ordinateurs attendent votre **Autoriser**, ou « N nouveaux ordinateurs trouvés, dont M en attente de votre autorisation » quand une partie seulement attend. Une fois que vous les avez tous autorisés ou ignorés, la ligne devient « N ordinateurs trouvés ».

Les ordinateurs déjà présents dans la fenêtre gardent leur place et leur connexion. Un ordinateur que vous avez retiré de la zone de disposition ou supprimé dans les **Réglages** n’est pas recréé tout seul. Il revient la prochaine fois que vous cliquez sur **Rechercher** ou que vous devenez l’ordinateur principal, et il faut l’autoriser de nouveau. Cliquer sur **Rechercher** fait aussi revenir les demandes des ordinateurs que vous aviez ignorés.

Si vous cliquez sur un bouton et que rien ne se passe en cinq secondes, les boutons redeviennent cliquables pour que vous puissiez refaire votre choix.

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
