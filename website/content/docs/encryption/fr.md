---
title: Comment RoamKey chiffre la connexion
description: Ce que RoamKey chiffre, ce que l’ordinateur principal vérifie avant de se connecter, pourquoi vous ajoutez vous-même chaque nouvel ordinateur et les risques qui restent sur un réseau non fiable.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur le chiffrement, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey chiffre la saisie du clavier et de la souris avec DTLS et les fichiers avec TLS, et chaque ordinateur a son propre certificat. Toute connexion est chiffrée. Un ordinateur nouvellement trouvé ne reçoit rien tant que vous ne l’avez pas ajouté sur l’ordinateur principal. Les annonces sur le réseau local ne sont pas authentifiées : n’utilisez donc RoamKey que sur un réseau de confiance.

## Ce qui est chiffré

RoamKey utilise l’implémentation DTLS de [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Il n’existe actuellement aucune parade contre les attaques par canal auxiliaire temporel.

Un ordinateur qui a rejoint un ordinateur principal automatiquement est protégé exactement comme un ordinateur que vous avez autorisé à la main : le même chiffrement DTLS pour le clavier, la souris et les textes courts du presse-papiers, et le même TLS pour les fichiers et les textes plus longs. Rejoindre ne décide que de l’empreinte écrite dans la liste des ordinateurs autorisés. Les réglages de chiffrement sont les mêmes.

![Les frappes et le contenu du presse-papiers circulent entre l’ordinateur principal et les autres ordinateurs par des connexions chiffrées à l’intérieur du réseau local ; aucune ligne ne mène au cloud à l’extérieur](/media/local-only.webp)

Quand l’ordinateur principal se connecte à un ordinateur qui l’a rejoint, il vérifie que l’empreinte du certificat de cet ordinateur est bien celle qu’il a annoncée. Une différence ferme la connexion, la vignette affiche Hors ligne et un avertissement est écrit dans le journal. Les connexions sans empreinte enregistrée, c’est-à-dire celles ajoutées par adresse IP, ne sont pas vérifiées.

## Pourquoi vous ajoutez vous-même chaque nouvel ordinateur

L’ordinateur principal ne se connecte pas de lui-même à un nouvel ordinateur. Un ordinateur qui annonce « Je vous appartiens » est seulement affiché sous forme de carte sous **Ordinateurs en attente d’ajout** jusqu’à ce que vous le fassiez glisser dans la disposition ou que vous choisissiez **Ajouter** dans son menu. Avant cela, l’ordinateur principal ne s’y connecte pas, ne lui attribue aucun côté, ne lui envoie ni saisie du clavier ou de la souris, ni texte du presse-papiers, ni avis de fichiers, et ne le laisse pas modifier le presse-papiers de l’ordinateur principal. C’est la principale protection contre un appareil qui prétend seulement appartenir à l’ordinateur principal.

Ajouter un ordinateur vaut consentement au partage. Un ordinateur que vous ajoutez est connecté aussitôt et partage le texte du presse-papiers et les fichiers selon les interrupteurs habituels dès le premier instant ; l’ordinateur principal n’attend pas que le pointeur y entre. Cela est mémorisé dans la configuration de l’ordinateur principal (`entered = true`). Le transfert du clavier et de la souris, et le glissement de fichiers entre Mac, ne sont pas concernés.

**Ne pas ajouter**, comme **Supprimer**, est enregistré dans la configuration : la carte reste donc absente aussi après un redémarrage. **Rechercher**, ou redevenir l’ordinateur principal, la fait revenir. La fenêtre de l’ordinateur principal n’émet aucune notification quand elle n’est pas affichée : une carte en attente peut donc passer inaperçue. Les étapes sont dans [Ajouter un ordinateur](/docs/adding-a-computer/).

![La fenêtre de l’ordinateur principal avec un ordinateur connecté dans la zone de disposition et, en dessous, les cartes de deux nouveaux ordinateurs en attente d’ajout](/media/window-allow.en.webp)

## Comment un ordinateur décide de se rattacher

- Un ordinateur qui appartient déjà à un ordinateur principal ne laisse jamais un autre ordinateur principal le contrôler sans votre réponse sur cet ordinateur.
- Un ordinateur qui n’appartient à aucun ordinateur principal ne rejoint de lui-même que s’il a vu exactement un ordinateur principal depuis le démarrage de RoamKey. Il mémorise chaque ordinateur principal vu pendant une exécution (jusqu’à 32 ; au-delà, cela compte comme en avoir vu plusieurs). Dès qu’il en a vu deux ou plus, il demande à la place, même s’il n’en reste qu’un : une question avec **Rejoindre** et **Ne pas rejoindre** quand un seul ordinateur principal est sur le réseau, une liste où choisir quand il y en a plusieurs.
- Cette mémoire est effacée au redémarrage de RoamKey. Cliquer vous-même sur **Rejoindre** ou **Se reconnecter** n’est jamais bloqué par elle.

Toutes les situations sont listées dans [Qui peut contrôler un ordinateur](/docs/who-may-control/).

## Les annonces ne sont pas authentifiées

Les annonces sur le réseau local ne sont pas authentifiées : RoamKey ne leur fait donc pas une confiance aveugle. Si plusieurs annonces revendiquent la même empreinte de certificat et se contredisent, l’ordinateur principal traite cet ordinateur comme contesté. Tant qu’elles ne s’accordent pas de nouveau, il ne crée pas de connexion pour lui, ne le désactive pas, ne change pas son adresse et ne reprend pas une connexion plus ancienne sur la foi de ces annonces. Un ordinateur n’est affiché comme hors ligne qu’une fois que toutes les annonces revendiquant son empreinte ont disparu.

Cela ne protège que contre des interférences maladroites. Un appareil qui copie exactement l’annonce d’un autre ordinateur, ou la retire au nom de cet ordinateur, peut quand même le faire apparaître hors ligne, désactivé ou injoignable sur l’ordinateur principal. Il ne peut ainsi prendre le contrôle de rien, parce que l’ordinateur principal vérifie toujours l’empreinte du certificat à la connexion.

## Connexions d’une version antérieure

Les connexions que l’ordinateur principal a créées automatiquement dans une version qui ne posait pas encore de question sur les nouveaux ordinateurs sont traitées comme déjà autorisées et ne demandent rien. Elles gardent l’ancienne règle : un tel ordinateur ne reçoit ni texte du presse-papiers ni fichiers tant que vous n’avez pas déplacé le pointeur sur lui une fois, la connexion étant établie et l’échange de versions terminé. Le premier passage sur lui ouvre les deux sens, et l’ordinateur principal lui envoie une fois le dernier texte du presse-papiers qu’il avait enregistré.

Les ordinateurs que vous avez ajoutés par adresse IP, et les anciennes connexions que l’ordinateur principal a reprises quand l’ordinateur s’est annoncé, ne sont pas retenus. C’est l’ordinateur principal qui applique cette règle ; l’ordinateur contrôlé ne la vérifie pas.

## Changer d’ordinateur principal

Le transfert du rôle d’ordinateur principal est annoncé par l’ancien ordinateur principal sur sa connexion chiffrée, et seulement aux ordinateurs qui lui appartiennent. Un ordinateur contrôlé ne suit qu’un nouvel ordinateur principal figurant dans la disposition qu’il a enregistrée, et pas après que vous avez cliqué sur **Déconnecter**. Les ordinateurs qui figuraient dans la disposition transférée comptent comme autorisés sur le nouvel ordinateur principal. Les ordinateurs qui apparaissent plus tard doivent toujours être ajoutés, et il en va de même pour tout ordinateur après un **Déconnecter** suivi de **Devenir l’ordinateur principal**. Voir [Faire d’un autre ordinateur l’ordinateur principal](/docs/changing-the-host/).

## Fond d’écran et liste des ordinateurs autorisés

Le fond d’écran d’un ordinateur le quitte sous deux formes. Les 40 couleurs moyennes de son annonce réseau peuvent être lues par n’importe quel appareil du réseau local. La version réduite nette (grand côté de 640 pixels) ne passe que par la connexion chiffrée vers l’ordinateur principal auquel cet ordinateur est connecté, et reste en mémoire. Les détails sont dans [Disposer vos ordinateurs](/docs/arranging-computers/#wallpaper-on-the-tiles).

Retirer un ordinateur de la liste des ordinateurs autorisés, dans les **Réglages** (Connexions entrantes) ou en modifiant le fichier de configuration, ferme aussitôt la connexion ouverte de cet ordinateur vers celui-ci et arrête ses transferts de fichiers en cours.

## Risques connus

Le rattachement est automatique côté contrôlé, et la détection repose sur des annonces que tout appareil du réseau local peut envoyer. RoamKey limite ce qu’un tel appareil peut faire, mais ne supprime pas le risque.

- **Sur un ordinateur principal.** Un ordinateur principal croit encore une annonce qui dit « Je vous appartiens » : un appareil douteux peut donc apparaître dans la section **Ordinateurs en attente d’ajout**. Tant que vous ne l’ajoutez pas, il ne reçoit rien. Le risque restant est que vous ajoutiez un imposteur. Le nom et l’adresse affichés sur la carte peuvent être falsifiés : un imposteur peut reprendre le nom d’un de vos ordinateurs. L’empreinte du certificat ne peut pas être falsifiée, mais la carte ne l’affiche pas. Une fois ajouté, l’appareil est traité comme n’importe quel ordinateur contrôlé : il reçoit votre saisie du clavier et de la souris et partage le presse-papiers et les fichiers aussitôt, et il peut laisser votre pointeur bloqué sur lui jusqu’à ce que vous appuyiez sur la combinaison de touches de libération ou que vous poussiez en sens inverse. N’ajoutez que des ordinateurs que vous reconnaissez.
- **Connexions qui sautent cette étape.** Les connexions ajoutées par adresse IP dans une version antérieure n’attendent pas d’être ajoutées. Il en va de même pour une ancienne connexion manuelle que la détection reprend la première fois que l’ordinateur s’annonce, et pour une connexion que l’ordinateur principal a créée dans une version qui ne posait pas encore de question sur les nouveaux ordinateurs. Un ordinateur que celui-ci a rejoint plus tôt comme son ordinateur principal est un cas à part ; voir [Les ordinateurs pour lesquels rien n’est demandé](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Sur un ordinateur qui n’appartient à aucun ordinateur principal.** Un ordinateur qui n’a jamais rejoint d’ordinateur principal rejoint le seul qu’il voit après son démarrage. Si l’ordinateur principal d’un attaquant apparaît en premier, ou si le vrai est empêché d’apparaître, cet ordinateur rejoint celui de l’attaquant. Voir deux ordinateurs principaux ou plus le fait demander à la place, mais cela ne protège que si vous remarquez la question. Activez **Demander avant de rejoindre un ordinateur principal** (**Réglages**, Connexions entrantes) sur cet ordinateur pour combler cette faille.
- **Sur un réseau auquel on ne fait pas confiance**, comme un Wi-Fi invité ou un réseau public. Les vérifications ci-dessus réduisent les dégâts ; elles ne rendent pas ces réseaux sûrs. Un appareil peut encore perturber la détection, par exemple en faisant paraître un ordinateur hors ligne ou en inondant la section **Ordinateurs en attente d’ajout** de cartes. C’est un déni de service, pas une prise de contrôle. N’utilisez RoamKey que sur un réseau de confiance. Là où ce n’est pas possible, activez **Demander avant de rejoindre un ordinateur principal**, fermez les cartes des ordinateurs que vous ne reconnaissez pas (**Ne pas ajouter**), et supprimez dans les **Réglages** (Connexions sortantes) un ordinateur ajouté par erreur.

La suppression n’est pas définitive. Elle signifie que l’ordinateur n’est plus ajouté. L’ordinateur principal oublie que vous avez supprimé un ordinateur quand vous cliquez sur **Rechercher** ou refaites de cet ordinateur l’ordinateur principal ; un redémarrage ne le fait pas revenir. Si cet appareil continue alors d’annoncer qu’il vous appartient, il réapparaît sous **Ordinateurs en attente d’ajout** et doit être ajouté de nouveau.
