---
title: RoamKey 0.19.2
description: "Glisser un nouvel ordinateur à sa place, copier jusqu’à 100 Mio de texte, recevoir des fichiers en arrière-plan sur Mac et taper sans perdre de touches."
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Les mots RoamKey 0.19.2 à côté du logo RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 est sorti le 2026-12-25. Il améliore quatre choses : l’ajout d’un ordinateur, la copie de longs textes, la réception de fichiers sur un Mac et la frappe avec une mauvaise connexion. La version publique précédente était la 0.19.0.

Le [journal des modifications du code source](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) mentionne aussi une version entre les deux, avec deux corrections pour les ordinateurs qui changent de réseau. Elle n’a jamais été publiée séparément. Ses corrections arrivent avec cette version, et tout ce qui suit est nouveau depuis la 0.19.0.

## Glisser un nouvel ordinateur à sa place

Faites glisser la carte d’un nouvel ordinateur depuis **Ordinateurs en attente d’ajout** dans la disposition et relâchez. L’ordinateur se connecte et se place là où vous relâchez, y compris entre deux autres. Cela remplace les boutons **Autoriser** et **Ignorer**.

![Une carte est glissée vers une place libre de la zone de disposition ; un contour en pointillés montre où l’ordinateur se placera](/media/window-drag-card.en.webp)

Pour laisser un ordinateur de côté, fermez sa carte (**Ne pas ajouter**). Pour l’ajouter sans glisser, choisissez **Ajouter** dans le menu de la carte. Pour en savoir plus, voir [Ajouter un ordinateur](/docs/adding-a-computer/).

## Copier jusqu’à 100 Mio de texte

Un texte de 100 Mio au plus peut maintenant être copié sur un autre ordinateur. Dans la version 0.19.0, un texte de plus de 4 Ko environ se perdait sans aucun avertissement. Les longs textes passent par la même connexion chiffrée que les fichiers.

- Une notification vous prévient quand un texte est trop long, quand l’autre ordinateur a une version trop ancienne et quand un texte n’est pas arrivé. Pendant un transfert lent, une première notification indique que le texte est en cours de réception, et la suivante que vous pouvez maintenant le coller.
- Les deux ordinateurs ont besoin de la version 0.19.2. Un ordinateur avec une version plus ancienne reçoit toujours les textes courts.
- La copie de longs textes n’a été testée jusqu’ici que sous macOS, pas encore sous Windows ni sous Linux.

Les conditions et les limites sont dans [Comment fonctionne la synchronisation du presse-papiers](/docs/clipboard-sync/#long-text).

## Les fichiers arrivent en arrière-plan sur un Mac

Déposez des fichiers dans une fenêtre du Finder ou sur le bureau d’un Mac, ou appuyez-y une fois sur ⌘V, et passez à autre chose. Les fichiers apparaissent dans ce dossier une fois complets. La première fois que vous collez ainsi, macOS demande si RoamKey peut contrôler le Finder.

![Des fichiers sont déposés dans un dossier, le travail continue ailleurs, et les fichiers apparaissent dans le dossier une fois complets](/media/files-background.webp)

Une petite fenêtre dans le coin de l’écran montre ce qui arrive, de quel ordinateur et la quantité déjà reçue, avec un bouton pour annuler. Ensuite, elle indique où sont allés les fichiers, ou pourquoi ils ne sont pas arrivés. Elle appartient à RoamKey lui-même : elle ne dépend donc pas des réglages de notifications du Mac. Pour en savoir plus, voir [Copier et glisser des fichiers](/docs/copying-files/#the-transfer-window-on-a-mac).

![La petite fenêtre dans le coin d’un Mac : un transfert en cours avec sa barre de progression, et un autre terminé](/media/window-transfer.en.webp)

## Taper avec une mauvaise connexion

Pendant que vous contrôlez un autre ordinateur, chaque frappe et chaque clic est répété jusqu’à ce que cet ordinateur le confirme. Une courte coupure du réseau ne fait donc plus ni perdre ni doubler une touche : ce que vous avez tapé est exécuté dans l’ordre.

- Si la connexion reste coupée plus de 5 secondes, la souris et le clavier reviennent à l’ordinateur principal. Une notification indique combien de frappes ne sont pas arrivées et sur quel ordinateur. Elles ne sont pas tapées d’elles-mêmes plus tard.
- Le raccourci qui ramène la souris fonctionne toujours, même pendant que la connexion est coupée.
- Les deux ordinateurs ont besoin de la version 0.19.2. Avec une version plus ancienne d’un côté ou de l’autre, les touches se comportent comme avant.
- Cela a été testé entre des Mac, pas encore sur un vrai ordinateur Windows ou Linux.

Les détails sont dans [Taper avec une mauvaise connexion](/docs/arranging-computers/#typing-over-a-poor-connection).

## Autres changements et corrections

- **Changement de réseau.** Les ordinateurs se reconnectent tout seuls après être passés sur un autre réseau ou en être revenus. Dans la version 0.19.0, il fallait parfois redémarrer RoamKey pour cela.
- **Connexions antérieures à la recherche automatique.** Elles retrouvent leur ordinateur quand son nom d’hôte change avec le réseau, et ne le confondent plus avec un autre ordinateur du même nom.
- **Placer un ordinateur entre deux autres.** Une vignette déposée entre deux autres s’insère désormais entre elles en un seul glissement. Si vous la déposez au milieu d’une vignette, les deux échangent toujours leur place.
- **Le pointeur sur un Mac contrôlé.** Il n’y reste plus bloqué quand le relâchement d’un bouton droit, central ou latéral de la souris s’est perdu en route.
- **Fichiers déposés dans une fenêtre du Finder.** Avec les versions récentes de macOS, ils étaient perdus si vous touchiez la souris ou le clavier pendant le transfert. Cela n’arrive plus.
- **Fichiers déposés dans une autre application sur un Mac.** Si un clic, une frappe ou un défilement annule la remise, les fichiers sont désormais conservés un jour au lieu d’être supprimés.
- **Disques exFAT.** Sur un Mac, on peut maintenant placer des fichiers dans un dossier d’un disque exFAT.
- **Ordinateurs qui n’ont pas encore accepté de rejoindre l’ordinateur principal.** Ils n’apparaissent plus dans la fenêtre de celui-ci. Leur carte apparaît une fois qu’ils ont accepté.

## Limites connues

- La copie de fichiers depuis et vers Windows est encore nouvelle. Elle n’a pas encore été testée du début à la fin sur un vrai bureau Windows.
- Sous Windows, une commande envoyée avec `roamkey cli` peut se perdre.

## Mise à jour

Mettez à jour tous vos ordinateurs ensemble. La copie de longs textes et la répétition des frappes perdues ne fonctionnent que si les deux ordinateurs ont la version 0.19.2.

RoamKey ne vérifie pas s’il existe une nouvelle version et ne se met pas à jour tout seul. Téléchargez l’installateur depuis la [page de téléchargement](/download/), quittez RoamKey, installez cette version par-dessus l’ancienne et faites de même sur vos autres ordinateurs. Les réglages et les connexions sont conservés. Sous Linux et sur les Mac Intel, compilez-le depuis les sources ; voir [Compiler depuis les sources](/docs/building-from-source/).
