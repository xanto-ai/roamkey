---
title: Pourquoi le texte que j’ai copié n’est-il pas arrivé sur l’autre ordinateur ?
description: "Quand le texte copié n’arrive pas sur l’autre ordinateur : un court test, puis les causes une par une, des interrupteurs et applications exclues aux longs textes et au port TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

En général pour l’une de ces raisons : les ordinateurs n’étaient pas connectés quand vous avez copié, un interrupteur du presse-papiers est désactivé sur l’un d’eux, l’application figure dans la liste des applications exclues, ou le texte est long et demande un peu plus. Copiez d’abord de nouveau une seule ligne courte. Selon qu’elle arrive ou non, vous saurez où chercher.

## Commencer par une ligne courte

Ouvrez un éditeur de texte brut, copiez quelques mots, déplacez le pointeur sur l’autre ordinateur et collez-les là.

![Une ligne de texte copiée sur un Mac est collée dans un message sur un ordinateur Windows](/media/clipboard.en.webp)

| Ce qui se passe | Où chercher |
| --- | --- |
| La ligne courte arrive, et votre texte aussi quand vous le copiez de nouveau | La première copie a été faite trop tôt. Voir « La copie a été faite trop tôt » |
| La ligne courte arrive, un long texte n’arrive pas | Voir « Le texte est long » |
| La ligne courte arrive, une copie depuis une application précise n’arrive pas | Voir « L’application est exclue » et « Ce n’était pas du texte brut » |
| Le texte n’arrive que dans un sens | Voir « Un interrupteur est désactivé » |
| Rien n’arrive, dans aucun des deux sens | Voir « Les ordinateurs ne sont pas connectés », puis « Un interrupteur est désactivé » |

## Les ordinateurs ne sont pas connectés

Le texte ne circule qu’entre des ordinateurs connectés. Regardez la fenêtre de l’ordinateur principal : la vignette de l’autre ordinateur doit indiquer « Connecté ». Si elle indique « Connexion en cours… », « Déconnecté » ou « Hors ligne », réglez d’abord ce problème ; [Les ordinateurs ne se trouvent pas ou ne se connectent pas](/guides/computers-cannot-connect/) détaille les étapes.

![La fenêtre de l’ordinateur principal avec quatre ordinateurs autour de lui : l’un est connecté, un autre en cours de connexion, un autre déconnecté et un autre hors ligne](/media/window-offline.en.webp)

Un ordinateur qui attend encore sous forme de carte sous **Ordinateurs en attente d’ajout** ne reçoit pas de texte non plus, et l’ordinateur principal ignore ce qui y est copié. Faites glisser la carte dans la disposition.

Quand vous copiez entre deux ordinateurs contrôlés, le texte passe par l’ordinateur principal. Tous deux doivent y être connectés.

## La copie a été faite trop tôt

RoamKey n’envoie pas après coup ce qu’il a manqué. Il faut copier le texte de nouveau dans ces cas :

- Vous l’avez copié avant d’ajouter l’autre ordinateur.
- Vous l’avez copié pendant que l’autre ordinateur était en veille, hors ligne ou déconnecté. Une telle copie n’est pas conservée pour plus tard, dans aucun des deux sens.
- Vous avez copié deux choses presque au même moment. RoamKey regarde le presse-papiers à intervalles, et deux copies très rapprochées peuvent compter pour une seule.

**Copiez autre chose entre-temps.** RoamKey n’envoie pas deux fois de suite le même texte court, même si la première copie n’est jamais arrivée. Copiez d’abord n’importe quel autre mot, attendez une seconde, puis copiez de nouveau votre texte. Cela vaut pour chaque « copiez de nouveau » de cette page.

Il existe un cas particulier. Si l’ordinateur principal s’est connecté de lui-même à un ordinateur dans une ancienne version, qui ne posait pas encore de question sur les nouveaux ordinateurs, cet ordinateur ne reçoit aucun texte tant que vous n’y avez pas amené le pointeur une fois.

## Un interrupteur est désactivé

Chaque sens a son propre interrupteur, et les deux ordinateurs doivent l’autoriser. Un seul interrupteur désactivé, d’un côté ou de l’autre, bloque ce sens et laisse l’autre fonctionner.

![Deux ordinateurs avec un interrupteur pour chaque sens du presse-papiers : quand l’un est désactivé, la copie s’arrête à une barrière, et l’autre sens reste ouvert](/media/clipboard-direction.webp)

Voici les interrupteurs quand un ordinateur est l’ordinateur principal et contrôle l’autre :

| Sens | Sur l’ordinateur principal | Sur l’ordinateur contrôlé |
| --- | --- | --- |
| De l’ordinateur principal vers l’ordinateur contrôlé | **Partager le presse-papiers avec l’autre ordinateur** | **Accepter le presse-papiers de l’autre ordinateur** |
| De l’ordinateur contrôlé vers l’ordinateur principal | **Accepter le presse-papiers de l’autre ordinateur** | **Renvoyer le presse-papiers à l’autre ordinateur** |

1. Sur l’ordinateur principal, ouvrez le menu de la vignette de l’ordinateur et choisissez **Détails…**. Les Réglages s’ouvrent avec sa ligne développée.
2. Sur l’ordinateur contrôlé, ouvrez les **Réglages** et développez la ligne de l’ordinateur principal sous Connexions entrantes.
3. Activez ce qui manque. Le changement agit aussitôt. Copiez ensuite un autre mot, puis de nouveau votre texte.

Les nouvelles connexions commencent avec tous ces interrupteurs activés. Trois choses peuvent malgré tout les laisser désactivés : quelqu’un les a désactivés, la connexion date d’une version antérieure à la 0.18.0, ou l’entrée dans `config.toml` a été écrite à la main. Dans une telle entrée, une clé de presse-papiers absente compte comme désactivée. Les clés sont listées dans [Réglages de partage par défaut](/docs/configuration/#sharing-defaults).

Les interrupteurs **Envoyer des fichiers** et **Recevoir des fichiers** n’ont aucune influence sur le texte.

## L’application est exclue

RoamKey peut garder les copies de certaines applications de votre choix sur l’ordinateur où elles sont faites. Il vérifie quelle application est au premier plan au moment où vous copiez.

1. Sur l’ordinateur où vous avez copié, ouvrez les **Réglages**.
2. Sous Confidentialité du presse-papiers, choisissez **Gérer**.
3. Si l’application est dans la liste et ne devrait pas y être, retirez-la. Copiez ensuite un autre mot, puis de nouveau votre texte. La liste ne concerne que cet ordinateur ; l’autre a la sienne.

Sur un Mac, il existe une deuxième raison. De nombreux gestionnaires de mots de passe marquent leurs copies comme masquées, et RoamKey n’envoie jamais celles-ci, même quand l’application n’est pas dans la liste. C’est voulu, et il n’y a rien à réparer. Cette marque est une [convention entre applications Mac](https://nspasteboard.org/).

## Le texte est long

Un texte de plus de quelques kilo-octets suit un autre chemin : l’autre ordinateur le récupère par la connexion TCP chiffrée qui sert aussi aux fichiers. Un texte court n’a pas besoin de tout cela ; c’est pourquoi une ligne courte peut arriver alors qu’un long document n’arrive pas. Vérifiez trois choses.

- **La version.** Les deux ordinateurs ont besoin de RoamKey 0.19.2 ou d’une version ultérieure. Avant cela, les longs textes se perdaient sans aucun message.
- **Le port TCP.** TCP utilise le même numéro que le port UDP du clavier et de la souris, 4252 sauf si vous l’avez changé. Si seul l’UDP est ouvert dans un pare-feu, le pointeur et les textes courts fonctionnent, mais pas les longs textes. Le port doit être ouvert sur l’ordinateur contrôlé, pour les deux sens. Sous Windows, la règle que RoamKey ajoute couvre aussi le TCP. Sous Linux, `sudo roamkey firewall` n’ouvre que l’UDP : autorisez donc vous-même le port TCP. Voir [Pare-feu et ports](/docs/command-line/#firewall-and-ports).
- **La taille.** Une copie peut contenir jusqu’à 100 Mio de texte. Au-delà, rien n’est envoyé. Enregistrez le texte dans un fichier ; entre des Mac et des ordinateurs Windows, vous pouvez [copier le fichier](/docs/copying-files/) à la place.

Les notifications aident à distinguer ces cas. Aucune ne mentionne le port TCP, et si c’est l’ordinateur où vous avez copié qui a l’ancienne version, rien ne s’affiche.

| Notification | Où elle s’affiche | Que faire |
| --- | --- | --- |
| « Ce texte est trop long pour être copié sur vos autres ordinateurs » | Là où vous avez copié | Enregistrez le texte dans un fichier |
| « a besoin d’une version plus récente de RoamKey pour recevoir les textes longs » | Là où vous avez copié | Mettez à jour RoamKey sur l’ordinateur qu’elle nomme |
| « n’est pas arrivé. Copiez-le de nouveau. » | Là où vous voulez coller | Copiez de nouveau ; si elle revient, vérifiez le port TCP |
| « Réception d’un texte long de » | Là où vous voulez coller | Attendez. Vient ensuite soit « Le texte long est arrivé. Vous pouvez le coller maintenant. », soit le message indiquant qu’il n’est pas arrivé |

Entre deux ordinateurs contrôlés, tous ces messages sauf le premier peuvent s’afficher sur l’ordinateur principal à la place. Sous Windows et Linux, ces notifications ne s’affichent que lorsque le processus de la fenêtre de RoamKey est en cours d’exécution, pas quand seul le service en arrière-plan tourne.

La prise en charge des longs textes est nouvelle et n’a jusqu’ici été testée que sous macOS, pas encore sur un véritable ordinateur Windows ou Linux. Linux a quelques limites propres : là, le même long texte n’est pas non plus envoyé deux fois de suite, et sous X11 certains programmes peuvent être incapables de coller un très long texte. Voir [Longs textes](/docs/clipboard-sync/#long-text).

## Ce n’était pas du texte brut

RoamKey synchronise le texte brut, ainsi que les fichiers entre des Mac et des ordinateurs Windows. Les images, les captures d’écran et la mise en forme ne sont pas synchronisées. Pour envoyer une image entre des Mac et des ordinateurs Windows, enregistrez-la d’abord, puis copiez le fichier enregistré dans le Finder ou dans l’Explorateur de fichiers.

## Si le texte n’arrive toujours pas

Notez quels systèmes vous utilisez, la version sur chacun, le sens qui ne fonctionne pas et si une ligne courte passe. RoamKey tient un journal sur chaque ordinateur ; [Ligne de commande](/docs/command-line/) indique où. Avec ces précisions, [ouvrez un ticket sur GitHub](https://github.com/xanto-ai/roamkey/issues). N’y joignez pas le texte que vous avez copié s’il est privé.
