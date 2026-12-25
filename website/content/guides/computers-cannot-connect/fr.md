---
title: "Les ordinateurs ne se trouvent pas ou ne se connectent pas : que vérifier"
description: "Que vérifier, dans l’ordre, quand RoamKey ne trouve pas un ordinateur ou ne s’y connecte pas : la demande Autoriser, le réseau, le pare-feu, l’ajout par adresse IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t002
product: 0.19.0
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Vérifiez ces points dans l’ordre : RoamKey est ouvert sur chaque ordinateur et un seul d’entre eux est l’ordinateur principal ; vous avez cliqué sur **Autoriser** sur l’ordinateur principal ; tous les ordinateurs sont sur le même réseau local ; le pare-feu laisse passer RoamKey sur le port 4252. Si le réseau empêche les appareils de se voir, ajoutez l’ordinateur par son adresse IP.

![Quatre points à vérifier tour à tour : RoamKey est ouvert, l’ordinateur est autorisé, les deux sont sur le même réseau et le pare-feu laisse passer RoamKey](/media/check-connection.webp)

## Lire ce que dit la fenêtre

Le texte de la fenêtre de RoamKey indique en général quelle étape manque.

| Ce que vous voyez | Ce que cela signifie |
| --- | --- |
| « En attente d’un ordinateur principal… » | Aucun ordinateur principal ne s’est encore connecté à cet ordinateur. Souvent, aucun ordinateur n’est l’ordinateur principal, ou celui-ci ne le voit pas. Étapes 1 et 3. |
| « Aucun autre ordinateur trouvé », sur l’ordinateur principal | La détection n’a rien trouvé. Étapes 1 et 3. |
| « Attend votre autorisation », sur l’ordinateur principal | L’ordinateur a été trouvé. Étape 2. |
| « En attente de la connexion de l’ordinateur principal » | Souvent, une demande attend sur l’ordinateur principal. Étape 2. |
| Une vignette grise qui indique « Hors ligne » | L’ordinateur est connu mais injoignable pour le moment. Étapes 3 et 4. |
| « L’ordinateur principal est hors ligne » | L’ordinateur principal a été quitté, mis en veille ou a quitté le réseau. Voir la dernière section. |

## Étape 1 : RoamKey est ouvert, et un ordinateur est l’ordinateur principal

1. Ouvrez RoamKey sur chaque ordinateur. Fermer sa fenêtre ne le quitte pas : sous macOS il reste dans la barre des menus, et sous Windows dans la zone de notification.
2. Sur l’ordinateur auquel le clavier et la souris sont branchés, cliquez sur **Devenir l’ordinateur principal**.
3. Vérifiez qu’aucun autre ordinateur n’est un ordinateur principal, car un ordinateur principal ne rejoint jamais un autre ordinateur principal. Sur un ordinateur devenu ordinateur principal par erreur, cliquez sur **Ne plus être l’ordinateur principal**.
4. Sur l’ordinateur principal, cliquez sur **Rechercher**. La recherche se termine au plus tard après 15 secondes, puis indique ce qu’elle a trouvé.
5. Utilisez la même version de RoamKey sur tous les ordinateurs.

![La fenêtre de RoamKey avant toute connexion : le nom et l’adresse de l’ordinateur et le bouton « Devenir l’ordinateur principal »](/media/window-home.en.webp)

## Étape 2 : cliquer sur Autoriser sur l’ordinateur principal

L’ordinateur principal ne se connecte pas de lui-même à un nouvel ordinateur. L’ordinateur est listé sous **Nouveaux ordinateurs trouvés**, avec un bouton **Autoriser** et un bouton **Ignorer**. Tant que vous n’avez pas cliqué sur **Autoriser**, il n’est pas connecté.

![La fenêtre de l’ordinateur principal avec un ordinateur connecté et deux nouveaux dans la liste en dessous, chacun avec un bouton « Ignorer » et un bouton « Autoriser »](/media/window-allow.en.webp)

- La demande n’émet aucune notification. Si la fenêtre de l’ordinateur principal est fermée, ouvrez-la et regardez.
- Si vous avez cliqué sur **Ignorer**, ou choisi **Supprimer** sur une vignette, l’ordinateur ne revient pas tout seul. Cliquez sur **Rechercher** ; la demande revient, et vous pouvez l’autoriser.

L’autre côté peut aussi poser une question. Un ordinateur qui appartient déjà à un autre ordinateur principal, ou pour lequel **Demander avant de rejoindre un ordinateur principal** est activé, affiche une question avec **Rejoindre** et **Ne pas rejoindre**. Répondez-y sur cet ordinateur. Un ordinateur sur lequel vous avez cliqué sur **Déconnecter** attend que vous cliquiez sur « Se reconnecter à » suivi du nom de l’ordinateur principal sur son écran d’accueil. Les règles sont dans [Qui peut contrôler un ordinateur](/docs/who-may-control/).

## Étape 3 : tous les ordinateurs sont sur le même réseau

La détection automatique fonctionne à l’intérieur d’un seul réseau local.

- Vérifiez que tous les ordinateurs sont sur le même réseau.
- Certains réseaux empêchent les appareils de se voir, par exemple certains Wi-Fi invités. La détection n’y peut pas fonctionner. Passez à l’étape 5.
- La détection utilise mDNS, une forme de multicast. Dans les **Réglages**, sous Découverte du réseau, **Découverte mDNS** doit être activée, sur chaque ordinateur. Si quelque chose sur le réseau bloque le multicast, passez à l’étape 5.

![La fenêtre de l’ordinateur principal quand la recherche n’a trouvé aucun autre ordinateur, avec des points à vérifier et un lien pour en ajouter un par adresse IP](/media/window-not-found.en.webp)

## Étape 4 : le pare-feu laisse passer RoamKey

RoamKey utilise le port UDP 4252 pour le clavier et la souris, sauf si vous avez choisi un autre port dans les Réglages. La copie de fichiers utilise le même numéro de port en TCP.

- **Windows.** Quand RoamKey démarre et que le Pare-feu Windows n’a pas encore de règle pour lui, RoamKey demande une seule fois une confirmation d’administrateur et ajoute la règle. Si vous avez refusé, il ne le redemande pas. Ouvrez une invite de commandes en tant qu’administrateur et exécutez `roamkey firewall`.
- **Linux.** Exécutez `roamkey firewall`. Il ajoute une règle pour le pare-feu qu’il détecte.
- **Tout autre pare-feu.** Vérifiez que le port UDP 4252, ou celui que vous avez choisi, y est ouvert, ainsi que le même numéro de port en TCP pour la copie de fichiers.

## Étape 5 : ajouter l’ordinateur par son adresse IP

Quand la détection ne trouve pas un ordinateur, vous pouvez le désigner vous-même. Chaque ordinateur affiche son nom et son adresse sur le réseau local dans la première fenêtre de RoamKey.

1. Sur l’ordinateur principal, ouvrez les **Réglages**. Sous Connexions sortantes, cliquez sur **Ajouter**. Saisissez le nom d’hôte ou l’adresse IP de l’autre ordinateur, par exemple `192.168.1.20` ou `office-pc.local`, et le port et le côté si on vous les demande.
2. Sur l’autre ordinateur, ouvrez les **Réglages**. Sous Connexions entrantes, cliquez sur **Autoriser**. Saisissez l’empreinte du certificat de l’ordinateur principal, qu’il affiche dans les Réglages sous Général.

Un ordinateur ajouté de cette façon apparaît dans la fenêtre de l’ordinateur principal comme les autres. Deux choses diffèrent : l’ordinateur principal ne vous demande pas de l'**Autoriser**, et il ne vérifie pas quel ordinateur répond à cette adresse. N’utilisez cela que sur un réseau de confiance. Plus de détails dans [Ajouter un ordinateur](/docs/adding-a-computer/).

## Après une veille, un redémarrage ou un changement de réseau

- Un ordinateur que vous avez autorisé se reconnecte tout seul après un redémarrage ou un réveil. RoamKey démarre en arrière-plan à l’ouverture de session, sauf si vous avez désactivé **Lancer à l’ouverture de session**.
- Quand l’ordinateur principal se met en veille ou est quitté, les autres ordinateurs affichent « L’ordinateur principal est hors ligne » et se rétablissent d’eux-mêmes à son retour.
- Une exception dans la version actuelle : après qu’un ordinateur est passé sur un autre réseau, ou en est revenu, il peut ne pas se reconnecter tout seul. Quittez RoamKey sur cet ordinateur et rouvrez-le.

## Si cela ne fonctionne toujours pas

RoamKey écrit un journal sur chaque ordinateur ; [Ligne de commande](/docs/command-line/) indique où. [Ouvrez un ticket sur GitHub](https://github.com/xanto-ai/roamkey/issues) en précisant quels systèmes vous utilisez et ce que chaque fenêtre affiche.
