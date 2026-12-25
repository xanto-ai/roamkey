---
title: Comparaison de RoamKey et de Synergy
description: En quoi RoamKey et Synergy diffèrent par le prix, la licence, les systèmes, le presse-papiers, les fichiers, le chiffrement et la configuration, avec une source pour chaque affirmation sur Synergy.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy est un programme commercial qui partage un clavier et une souris entre des ordinateurs. Il est vendu en trois produits, Synergy 1, Synergy 3 et Synergy 4 Dragon, et chacun a des offres qui fixent le nombre d’ordinateurs et certaines fonctions[^features]. RoamKey est un logiciel libre avec un seul téléchargement et aucune offre. Synergy s’adresse à ceux qui veulent une entreprise qui teste chaque version et offre une assistance clientèle, ou qui utilisent une distribution Linux à support à long terme[^sdeskflow]. RoamKey s’adresse à ceux qui veulent un programme libre et gratuit pour des Mac, des PC Windows et des bureaux Linux Wayland, avec un chiffrement toujours activé.

Une remarque sur les noms : l’entreprise s’est appelée Symless pendant quelques années et a repris le nom de Synergy en juillet 2026[^about]. Le site est toujours à l’adresse symless.com, et son pied de page nomme Synergy App Ltd[^shome]. La page de téléchargement qualifie le troisième produit de "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey : Trois ordinateurs avec trois claviers et trois souris ; deux des ensembles quittent le bureau, et un seul suffit pour les trois ordinateurs](/media/one-desk.webp)

## Côte à côte

| | RoamKey | Synergy |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. Aucune offre payante et pas de limite du nombre d’ordinateurs. | Payant. Une licence personnelle est un paiement unique[^purchase]. Prix tels qu’affichés le 2026-12-24 à un visiteur des États-Unis, en dollars américains : Synergy 3 Lite $49, Plus $59, Max $69 ; Synergy 1 Basic $29, Pro $39[^purchase]. Le 2026-12-25, la page proposait aussi à certains visiteurs un abonnement à $5 par mois qui couvre tous les produits Synergy[^purchase]. Prix de Synergy 4 Dragon : Non vérifié. La page choisit la devise selon le pays du visiteur : les prix diffèrent donc selon les régions[^purchase]. L’offre fixe le nombre d’ordinateurs : Synergy 1 Basic 3, Pro 15 ; Synergy 3 Lite 3, Plus 5, Max 15 ; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licence : Synergy indique que Synergy 1, et le Core à l’intérieur de Synergy 3 et de Synergy 4, sont sous GPL 2.0[^sdeskflow] ; le wiki de Deskflow, dans une liste marquée comme exacte en octobre 2024, donne Synergy 3 comme propriétaire[^forks]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources : GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur et la plupart des compositeurs basés sur wlroots. Sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | Windows 10 et ultérieur : x64 et Arm pour Synergy 1, x64 pour Synergy 3 et Synergy 4 Dragon. macOS 12 et ultérieur sur Apple silicon et Intel pour les trois. Linux : Synergy 1 liste la gamme la plus large, dont Rocky 8 et Ubuntu 22.04, sur x64 et Arm ; Synergy 3 liste deb, rpm, Arch et Flatpak, sur x64 et Arm ; Synergy 4 Dragon liste Debian 13, Fedora 43 et ultérieur, Ubuntu 26.04 et Arch, sur x64[^features]. Les trois fonctionnent sous Wayland et sous X11[^sdeskflow]. La page d’achat nomme aussi Raspberry Pi OS[^purchase]. |
| Compte ou matériel particulier | Aucun compte et aucune clé de licence. L’ordinateur principal est celui auquel le clavier et la souris sont branchés, et les ordinateurs sont sur le même réseau local. | La configuration requise sur la page d’achat : les ordinateurs sont sur le même réseau, et chacun a son propre écran. Une connexion Internet n’est pas nécessaire à l’utilisation. Une licence personnelle est activée la première fois que le programme démarre comme serveur ou comme client ; pour les réseaux hors ligne, le compte offre une clé de série hors ligne[^purchase]. Synergy 4 Dragon est en accès anticipé et n’a pas d’activation pendant cette période[^features]. La page de téléchargement a un formulaire de connexion pour savoir quel produit vous possédez[^sdownload]. Si une connexion est exigée pour exécuter le programme : Non vérifié. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le texte et les images sont copiés et collés dans toutes les offres des trois produits. Transfert de fichiers : aucun dans Synergy 1 et Synergy 3 ; dans Synergy 4 Dragon, seulement dans les offres Plus et Max[^features]. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. Chaque ordinateur a son propre certificat. | Dépend du produit et de l’offre. TLS est dans Synergy 1 Pro, dans Synergy 3 Plus et Max, et dans toutes les offres de Synergy 4 Dragon, où il est activé par défaut. Synergy 1 Basic et Synergy 3 Lite ne l’incluent pas[^features]. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition, à la place qu’il occupe sur votre bureau. | Synergy 1 n’a pas de détection automatique : vous saisissez une adresse IP. Synergy 3 et Synergy 4 Dragon trouvent les ordinateurs automatiquement[^features]. Si les ordinateurs se disposent par glisser-déposer dans l’interface : Non vérifié. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. RoamKey ne se met pas à jour tout seul : les nouvelles versions s’installent à la main. | La page de téléchargement montrait le 2026-12-24 : Synergy 1 v1.22.5 (16 décembre 2026), Synergy 3 v3.9.1 (29 octobre 2026), Synergy 4 Dragon Beta v4.2.0 (21 décembre 2026)[^sdownload]. Synergy indique que les trois sont développés et reçoivent des nouveautés et des correctifs[^sdeskflow]. |

## Quand Synergy est le meilleur choix

- **Vous voulez une entreprise derrière le programme.** Synergy se décrit comme le produit commercial construit sur Deskflow, le projet libre. L’entreprise teste les versions avant leur publication et offre une assistance clientèle, et ses licences professionnelles ajoutent une assistance prioritaire, des réglages verrouillés et une aide à l’installation sur de nombreux ordinateurs[^sdeskflow]. Pour RoamKey, les bogues et les questions vont dans la liste des tickets sur GitHub.
- **Vous utilisez une distribution Linux à support à long terme.** Synergy 1 prend en charge de telles distributions, par exemple Ubuntu 22.04 et Rocky Linux 8[^sdeskflow]. RoamKey n’a pas encore de paquet Linux et se compile depuis les sources.
- **Vos ordinateurs Linux utilisent X11.** Synergy indique que les trois produits fonctionnent sous X11 comme sous Wayland[^sdeskflow]. Avec RoamKey, un ordinateur Linux sous X11 ne peut être que contrôlé.
- **Vous avez un Mac Intel ou un macOS plus ancien.** Synergy liste macOS 12 et ultérieur, sur Apple silicon et sur Intel[^features]. L’installateur de RoamKey exige Apple silicon et macOS 15 ou ultérieur ; sur un Mac Intel, RoamKey se compile depuis les sources.
- **Vous copiez des images entre ordinateurs.** Chaque offre de Synergy copie et colle du texte et des images[^features]. RoamKey synchronise le texte brut et les fichiers, pas les images.
- **Vous voulez d’abord essayer et payer une seule fois.** Les licences personnelles sont un paiement unique, avec un essai gratuit de 30 jours qui ne demande pas de carte et un remboursement sous 30 jours[^purchase].
- **Vous appréciez une longue histoire.** Synergy est sorti pour la première fois en 2001, et l’entreprise l’a repris en 2008[^about].

## Quand RoamKey est le meilleur choix

- **Vous ne voulez ni payer ni choisir une offre.** RoamKey est gratuit, et toutes les fonctions sont dans l’unique téléchargement : chiffrement, synchronisation du presse-papiers, copie de fichiers et autant d’ordinateurs que vous voulez. Dans Synergy, l’offre décide du nombre d’ordinateurs et, dans Synergy 1 et Synergy 3, de l’inclusion de TLS[^features].
- **Vous copiez des fichiers entre un Mac et un PC Windows.** RoamKey copie des fichiers et des dossiers entre macOS et Windows par copier-coller ; sous Windows, c’est nouveau et cela demande davantage de tests. Synergy 1 et Synergy 3 ne listent aucun transfert de fichiers[^features]. Voir [Copier des fichiers](/docs/copying-files/).
- **Vous ne voulez ni compte ni activation.** RoamKey n’a rien à connecter ni à activer. Une licence personnelle de Synergy 1 ou de Synergy 3 est activée au premier démarrage du programme[^purchase] ; Synergy 4 Dragon n’a pas d’activation pendant l’accès anticipé[^features].
- **Votre entreprise paie le logiciel.** RoamKey a une seule licence pour tout le monde et aucune édition professionnelle distincte. Pour Synergy, la page d’achat dit qu’une licence Business est nécessaire quand une entreprise paie Synergy, le rembourse, le déploie ou le gère, et qu’une licence personnelle convient quand vous payez de votre poche, même si vous utilisez Synergy pour le travail[^purchase].

RoamKey a aussi des limites qui comptent ici. La version 0.19.0 est sa première version publique, les images et le texte enrichi ne sont pas synchronisés, et sous Linux il n’y a ni paquet ni copie de fichiers pour l’instant. La liste complète est dans [Prise en charge des systèmes](/docs/os-support/).

## Comment passer de l’un à l’autre

1. Installez RoamKey sur chaque ordinateur qui partage le clavier et la souris. Les installateurs sont sur la [page de téléchargement](/download/) ; [Installer RoamKey](/docs/installation/) donne les détails.
2. Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Faites glisser chaque ordinateur que vous reconnaissez dans la disposition. [Premiers pas](/docs/getting-started/) montre chaque étape.
3. Faites glisser les vignettes jusqu’à ce qu’elles correspondent à votre bureau.

![RoamKey : Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

RoamKey n’a besoin d’aucune clé de licence ni d’aucun compte : il n’y a donc rien d’autre à configurer. Pour comparer avec d’autres programmes, voir l'[aperçu des KVM logiciels](/compare/software-kvm-overview/).

[^features]: Site web de Synergy, fonctions par produit et par offre, <https://symless.com/synergy/features>.
[^purchase]: Site web de Synergy, page d’achat, <https://symless.com/synergy/purchase>.
[^sdownload]: Site web de Synergy, page de téléchargement, <https://symless.com/synergy/download>.
[^sdeskflow]: Site web de Synergy, page sur Synergy et Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Site web de Synergy, page À propos, <https://symless.com/synergy/about>.
[^shome]: Site web de Synergy, page d’accueil, <https://symless.com/synergy>.
[^forks]: Wiki de Deskflow, « Project Forks », <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
