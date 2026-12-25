---
title: Faire d’un autre ordinateur l’ordinateur principal sans perdre la disposition
description: Cliquez sur Prendre le rôle d’ordinateur principal sur un ordinateur contrôlé pour lui transférer ce rôle. Ce que font les autres ordinateurs, et que faire si l’ordinateur principal est hors ligne.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur le changement d’ordinateur principal, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Sur un ordinateur contrôlé, cliquez sur **Prendre le rôle d’ordinateur principal**. Cet ordinateur devient l’ordinateur principal et l’ancien devient un ordinateur contrôlé. La disposition reste la même : tous les ordinateurs gardent leurs positions relatives. Les autres ordinateurs suivent d’eux-mêmes le nouvel ordinateur principal.

![Un ordinateur contrôlé devient l’ordinateur principal d’un clic et affiche la même disposition](/media/handover.en.webp)

## Ce que font les autres ordinateurs

L’ancien ordinateur principal prévient les autres ordinateurs par ses connexions chiffrées, et seuls les ordinateurs qui lui appartiennent sont prévenus. Ils rejoignent le nouvel ordinateur principal sans rien demander, à deux conditions : le nouvel ordinateur principal figure dans la disposition qu’ils ont enregistrée, et vous n’avez pas cliqué sur **Déconnecter** sur eux.

- Un ordinateur pour lequel **Demander avant de rejoindre un ordinateur principal** est activé pose la question à la place : « L’ordinateur principal a passé la main à « … ». Le rejoindre ? », avec le nom du nouvel ordinateur principal entre guillemets.
- Un ordinateur qui était hors ligne à ce moment-là suit quand il revient.

![La question affichée sur un ordinateur contrôlé après que son ordinateur principal a passé la main à un autre, avec les boutons « Ne pas rejoindre » et « Rejoindre »](/media/window-handed-over.en.webp)

## Quels ordinateurs comptent comme autorisés

Les ordinateurs qui figuraient déjà dans la disposition sont traités comme ajoutés sur le nouvel ordinateur principal. Ils n’affichent pas « En attente d’ajout », se connectent aussitôt et reprennent leurs anciennes cellules.

Les ordinateurs qui apparaissent après le transfert attendent d’être ajoutés, comme d’habitude, et vous les faites glisser dans la disposition. Voir [Ajouter un ordinateur](/docs/adding-a-computer/).

## Quand l’ancien ordinateur principal est hors ligne

Quand l’ancien ordinateur principal est hors ligne, le bouton est désactivé et indique « L’ordinateur principal est hors ligne. Déconnectez-vous d’abord, puis faites de cet ordinateur le principal ».

1. Cliquez sur **Déconnecter**.
2. Cliquez sur **Devenir l’ordinateur principal**.

![La fenêtre d’un ordinateur contrôlé dont l’ordinateur principal est hors ligne](/media/window-host-offline.en.webp)

Ce n’est pas un transfert : les autres ordinateurs doivent donc être ajoutés de nouveau sur le nouvel ordinateur principal.

## Autres messages

- « Impossible de prendre le relais : l’ordinateur principal n’a pas répondu »
- « Impossible de prendre le relais : l’ordinateur principal a refusé »
- « RoamKey est trop ancien sur l’ordinateur principal pour céder son rôle »
- « L’ordinateur principal passe la main à un autre ordinateur »

## Limites

Un ordinateur qui exécute une version antérieure à la zone de disposition ne peut ni prendre ni céder le rôle d’ordinateur principal. Les autres limites de la disposition sont listées dans [Disposer vos ordinateurs](/docs/arranging-computers/#limits).

Ce que fait un ordinateur contrôlé quand un autre ordinateur principal apparaît sans transfert est décrit dans [Qui peut contrôler un ordinateur](/docs/who-may-control/).
