---
title: "Chiffrement par défaut : ce que RoamKey protège et ce qu’il ne protège pas"
description: RoamKey chiffre chaque connexion entre vos ordinateurs. Ce que cela couvre, ce que le rattachement automatique permet ou non, et les risques qui restent.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cet article à côté du logo RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Un programme qui partage un clavier transporte tout ce que vous tapez d’un ordinateur à l’autre, mots de passe compris. RoamKey chiffre tout ce trafic. Le chiffrement fait partie de l’unique édition gratuite ; ce n’est pas une option et il ne coûte rien. Cet article décrit ce qui est protégé, comment les ordinateurs se rejoignent et quels risques subsistent.

## Ce qui est chiffré

- **La saisie du clavier et de la souris** passe par DTLS. RoamKey utilise l’implémentation DTLS de [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Les fichiers** passent par TLS. Le texte du presse-papiers utilise la même connexion que le clavier et la souris ou, quand il est long, la même que les fichiers.
- **Le fond d’écran d’une vignette.** L’ordinateur principal récupère une copie réduite du fond d’écran de chaque ordinateur par la connexion chiffrée, et seulement auprès d’un ordinateur auquel il est connecté.

Chaque ordinateur a son propre certificat, et l’empreinte du certificat est la façon dont les ordinateurs se reconnaissent.

Un ordinateur qui a rejoint un ordinateur principal automatiquement est protégé exactement comme un ordinateur que vous avez configuré à la main. Rejoindre ne décide que de l’empreinte écrite dans la liste des ordinateurs autorisés. Le chiffrement est le même.

![Les frappes et le contenu du presse-papiers circulent entre l’ordinateur principal et les autres ordinateurs par des connexions chiffrées à l’intérieur du réseau local ; aucune ligne ne mène au cloud à l’extérieur](/media/local-only.webp)

## Ce qui est public sur votre réseau

Avant que deux ordinateurs se connectent, ils doivent se trouver. Chaque ordinateur s’annonce sur le réseau local, et ces annonces sont publiques et non authentifiées. Tout appareil du même réseau peut les voir, et tout appareil peut en envoyer une.

Une annonce contient le nom et les adresses de l’ordinateur, son système et son rôle, l’empreinte de son certificat et 40 couleurs moyennes de son fond d’écran, que l’ordinateur principal utilise pour une vignette floue. Rien dans 40 blocs de couleur ne peut se lire comme du texte ou un visage, mais les autres appareils du réseau peuvent les voir.

## Ce que permet le rattachement automatique

RoamKey se configure sans adresses à saisir. Deux règles limitent ce que cela permet.

**L’ordinateur principal ne se connecte pas de lui-même à un nouvel ordinateur.** Un ordinateur qui annonce qu’il appartient à votre ordinateur principal est seulement affiché sous forme de carte sous **Ordinateurs en attente d’ajout**. Tant que vous ne l’avez pas fait glisser dans la disposition, l’ordinateur principal ne s’y connecte pas, ne lui envoie ni saisie du clavier ou de la souris, ni texte du presse-papiers, ni avis de fichiers, et ne le laisse pas modifier le presse-papiers de l’ordinateur principal.

![La fenêtre de l’ordinateur principal avec un ordinateur connecté dans la zone de disposition et, en dessous, les cartes de deux nouveaux ordinateurs en attente d’ajout](/media/window-allow.en.webp)

**Un ordinateur contrôlé ne se rattache de lui-même que dans un seul cas.** Il n’a jamais rejoint d’ordinateur principal, et il a vu exactement un ordinateur principal depuis le démarrage de RoamKey. Dans tous les autres cas, il vous demande, ou ne fait rien. Un ordinateur qui appartient déjà à un ordinateur principal ne laisse jamais un autre ordinateur principal le contrôler sans votre réponse sur cet ordinateur. Un changement d’ordinateur principal est traité à part : l’ancien ordinateur principal l’annonce par sa connexion chiffrée, seulement aux ordinateurs qui lui appartiennent, et un ordinateur contrôlé ne suit qu’un nouvel ordinateur principal figurant dans la disposition qu’il a enregistrée.

Quand l’ordinateur principal se connecte à un ordinateur qui l’a rejoint, il vérifie que l’empreinte du certificat est celle que cet ordinateur a annoncée. Si ce n’est pas le cas, l’ordinateur principal ferme la connexion, la vignette affiche Hors ligne, et un avertissement est écrit dans le journal.

## Ce contre quoi il ne protège pas

- **Ajouter le mauvais ordinateur.** Le nom et l’adresse affichés sur la carte peuvent être falsifiés. L’empreinte ne peut pas l’être, mais la carte ne l’affiche pas. Une fois que vous l’avez ajouté, cet ordinateur reçoit votre saisie du clavier et de la souris et partage aussitôt le presse-papiers et les fichiers, et il peut laisser votre pointeur bloqué sur lui jusqu’à ce que vous appuyiez sur le raccourci de libération ou que vous poussiez en sens inverse.
- **Un faux ordinateur principal qui apparaît en premier.** Un ordinateur qui n’a jamais rejoint d’ordinateur principal rejoint le seul qu’il voit. Si l’ordinateur principal d’un attaquant apparaît avant le vôtre, ou si le vôtre est empêché d’apparaître, l’ordinateur rejoint celui de l’attaquant. Voir deux ordinateurs principaux ou plus le fait demander à la place, mais cela ne protège que si vous remarquez la question.
- **Les perturbations sur un réseau auquel on ne fait pas confiance.** Un appareil peut faire paraître un ordinateur hors ligne, ou remplir la section **Ordinateurs en attente d’ajout** de cartes. C’est un déni de service, pas une prise de contrôle. Les vérifications de RoamKey réduisent les dégâts ; elles ne rendent pas un tel réseau sûr.
- **Les ordinateurs ajoutés par adresse IP.** Une telle connexion n’a pas d’empreinte enregistrée : l’ordinateur principal ne vérifie donc pas quel ordinateur répond, et elle s’établit sans attendre que vous l’ajoutiez.
- **Les attaques temporelles.** Il n’existe actuellement aucune parade contre les attaques par canal auxiliaire temporel.

## Ce que vous pouvez faire

- N’utilisez RoamKey que sur un réseau de confiance.
- N’ajoutez que des ordinateurs que vous reconnaissez. En cas de doute, fermez la carte (**Ne pas ajouter**).
- Sur un ordinateur qui ne doit jamais rejoindre un ordinateur principal de lui-même, activez **Demander avant de rejoindre un ordinateur principal** dans les Réglages, sous Connexions entrantes. Chaque nouvel ordinateur principal fait alors d’abord l’objet d’une demande.
- Si vous avez ajouté un ordinateur par erreur, supprimez-le dans les Réglages, sous Connexions sortantes. La suppression n’est pas définitive : si cet appareil continue d’annoncer qu’il vous appartient, il réapparaît sous **Ordinateurs en attente d’ajout** quand vous cliquez sur **Rechercher** ou que vous refaites de cet ordinateur l’ordinateur principal, et doit être ajouté de nouveau. Un redémarrage ne le fait pas revenir. Sur un ordinateur contrôlé, retirer un ordinateur principal de la liste des ordinateurs autorisés ferme aussitôt sa connexion.

Les règles complètes sont dans la documentation : [Chiffrement](/docs/encryption/) et [Qui peut contrôler un ordinateur](/docs/who-may-control/). Des réponses courtes aux questions courantes figurent dans la [FAQ](/faq/).
