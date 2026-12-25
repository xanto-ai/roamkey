---
title: "Les KVM logiciels comparés : RoamKey et neuf autres"
description: Un seul tableau pour RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control et ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cet aperçu à côté du logo RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Cette page couvre dix façons de faire fonctionner un clavier et une souris sur plusieurs ordinateurs. Elles diffèrent par les systèmes sur lesquels elles fonctionnent, leur prix et leur configuration. Le tableau les place côte à côte, et la section qui suit dit lequel convient à quel bureau. Chaque affirmation sur un programme autre que RoamKey a une source dans les notes, lue le 2026-12-24. Quand la page d’un éditeur ne répondait pas à une question, le tableau indique « Non vérifié ».

![RoamKey : Trois ordinateurs avec trois claviers et trois souris ; deux des ensembles quittent le bureau, et un seul suffit pour les trois ordinateurs](/media/one-desk.webp)

## Tous les programmes dans un tableau

Chaque nom mène à une page avec la comparaison complète.

| Programme | Prix et licence | Systèmes d’exploitation | Compte ou matériel particulier | Presse-papiers et fichiers | Chiffrement | Configuration | Maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Gratuit ; GPL-3.0-or-later | macOS, Windows, Linux (Wayland ; sous X11, contrôlé uniquement) | Aucun compte | Texte jusqu’à 100 Mio par copie ; fichiers sous macOS et Windows ; pas d’images | Toujours activé | Trouvé automatiquement, puis glissé à sa place | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Payant, selon le produit et l’offre ; Synergy 3 de $49 à $69, paiement unique, en dollars américains tel qu’affiché le 2026-12-24 ; le 2026-12-25, un abonnement à $5 par mois était aussi proposé à certains visiteurs[^spurchase] | Windows, macOS, Linux[^sfeatures] | Licence personnelle activée au premier démarrage du programme[^spurchase] ; pas d’activation dans Synergy 4 Dragon pendant l’accès anticipé[^sfeatures] | Texte et images ; transfert de fichiers seulement dans Synergy 4 Dragon Plus et Max[^sfeatures] | TLS selon l’offre ; absent de Synergy 1 Basic et de Synergy 3 Lite[^sfeatures] | Détection automatique dans Synergy 3 et Synergy 4 Dragon ; une adresse IP dans Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Libre et gratuit ; GPL-2.0 avec une exception OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Non vérifié | Partage du presse-papiers[^dreadme] ; fichiers : Non vérifié | TLS, activé par défaut[^dreadme] | Adresse du serveur saisie sur le client[^dconfig] ; pas de détection automatique[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Libre et gratuit ; GNU GPL version 2 avec une exemption OpenSSL[^illicense] | Windows 10 et 11, macOS 10.12 et ultérieur, Linux, FreeBSD, OpenBSD[^ilreadme] | Non vérifié | Partage du presse-papiers, pas sous Linux avec Wayland[^ilreadme] | Non vérifié | Écrans glissés sur une grille ; adresse du serveur sur le client[^ilreadme] | Dépôt archivé le 26 juillet 2026[^ilreadme] ; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Libre et gratuit ; GNU GPL version 2 avec une exception OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 et 11, macOS, Linux, FreeBSD, OpenBSD ; pas de Wayland[^breadme] | Non vérifié | Partage du presse-papiers[^breadme] | La valeur par défaut en ligne de commande depuis la v2.4.0[^b240] | Écrans glissés sur une grille ; adresse du serveur sur le client[^breadme] | N’est plus maintenu, disent les notes de la v2.4.0[^b240] ; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Libre et gratuit ; GNU GPL version 3[^lmlicense] | Linux (GNOME, KDE Plasma, compositeurs basés sur wlroots), Windows, macOS ; X11 seulement côté réception[^lmreadme] | Compte : Non vérifié | Presse-papiers pas encore pris en charge[^lmreadme] | Tout le trafic, avec DTLS[^lmreadme] | Nom d’hôte saisi, empreinte autorisée[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Gratuit, dans Microsoft PowerToys[^pt] ; licence MIT[^ptlicense] | Windows 11, ou Windows 10 version 2004 ou plus récent ; la configuration requise ne liste que Windows[^ptinstall] | Compte : Non vérifié ; jusqu’à 4 ordinateurs[^mwb] | Presse-papiers ; un seul fichier à la fois, jusqu’à 100 Mo[^mwb] | Non vérifié | Nom de l’ordinateur et clé de sécurité saisis à la main[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Prix : Non vérifié ; exige une souris Logitech compatible Flow[^flow] | Windows 10 et supérieur, macOS 14 et supérieur[^flow] ; pas de Linux[^lplus] | Souris Logitech prise en charge par Flow[^flow] ; jusqu’à 3 ordinateurs[^lplus] | Texte, images et fichiers par copier-coller[^flow] | Chiffré, dit un article sur l’ancien logiciel Logitech Options[^lold] ; pour Logi Options+ : Non vérifié | Les ordinateurs appairés avec la même souris sont trouvés automatiquement, dit le même article[^lold] | Version : Non vérifié ; article d’assistance modifié le 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Fait partie de macOS et d’iPadOS ; la page d’assistance ne mentionne pas de prix[^uc] | macOS Monterey 12.4 ou ultérieur, iPadOS 15.4 ou ultérieur ; Mac et iPad uniquement[^uc] | Le même compte Apple sur chaque appareil ; jusqu’à 3 appareils[^uc] | Copie de contenu ; glisser-déposer entre appareils[^uc] | Non vérifié | Pousser le pointeur au-delà du bord de l’écran[^uc] | Une fonction du système ; la page d’assistance ne lui donne pas de numéro de version propre[^uc] |
| [ShareMouse](/compare/sharemouse/) | Édition gratuite à usage personnel[^smhome] ; éditions payantes Standard et Professional[^smshop], prix : Non vérifié | Windows 10/11, macOS 14-15, 26-27[^smdl] ; pas de Linux[^smfaq] | Compte : Non vérifié ; 2 ordinateurs, ou jusqu’à 9 dans Professional[^smshop] | Éditions payantes : texte mis en forme, bitmaps, fichiers et dossiers[^smfeatures] ; édition gratuite : rien[^smshop] | AES 128 une fois un mot de passe défini[^smnet] ; éditions payantes uniquement[^smshop] | Les autres installations du réseau local sont ajoutées automatiquement[^smnet] | 7.0.33, sortie le 12/15/2026[^smdl] |

Les prix ont été lus depuis un réseau aux États-Unis et peuvent différer dans d’autres régions. Synergy existe en trois produits avec des offres[^sfeatures] et ShareMouse en trois éditions[^smshop] : une cellule ne peut donc pas contenir tous les cas ; les pages liées nomment le produit, l’offre ou l’édition pour chaque affirmation.

## Lequel pour qui

- **Uniquement des Mac et des iPad, avec un seul compte Apple, trois appareils ou moins :** Universal Control. Il fait partie de macOS et d’iPadOS et prend en charge les iPad[^uc].
- **Uniquement des PC Windows, quatre ou moins :** Mouse Without Borders, qui fait partie de Microsoft PowerToys[^mwb].
- **Une souris et un clavier Logitech pris en charge par Flow, sous Windows et macOS :** Logitech Flow, une fonction de l’application Logi Options+[^flow].
- **Une entreprise avec assistance clientèle, ou des licences professionnelles avec assistance prioritaire et aide à l’installation sur de nombreux ordinateurs :** Synergy[^sdeskflow].
- **Libre et gratuit sur de nombreux systèmes, dont FreeBSD et les Mac Intel, ou des ordinateurs qui exécutent déjà un programme apparenté :** Deskflow, compatible par le réseau avec Input Leap, Barrier et Synergy 1[^dreadme].
- **Linux avec un paquet de votre distribution, sans besoin d’un presse-papiers partagé :** Lan Mouse[^lmreadme].
- **Windows et macOS avec du texte mis en forme et des images dans le presse-papiers, et une édition payante acceptable :** ShareMouse[^smfeatures].
- **Input Leap ou Barrier est déjà installé et fait ce dont vous avez besoin :** vous pouvez le garder, mais lisez d’abord l’avis d’archivage d’Input Leap[^ilreadme] et la note de maintenance de Barrier[^b240].
- **Des Mac, des PC Windows et des bureaux Linux Wayland ensemble, gratuit, avec un chiffrement toujours activé et sans adresses à saisir :** RoamKey.

![RoamKey : La fenêtre de l’ordinateur principal avec un Mac au milieu et quatre ordinateurs connectés autour : deux sous Windows, un sous Linux et un autre Mac](/media/window-cross.en.webp)

## Là où RoamKey n’est pas le bon choix

RoamKey ne convient pas à tous les bureaux, et mieux vaut le savoir avant de l’installer.

- Il n’existe pas de version pour téléphones ou tablettes.
- Les images et le texte enrichi ne sont pas synchronisés ; le presse-papiers transporte du texte brut et des fichiers.
- Sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas être l’ordinateur principal.
- Il n’existe pas encore de paquet Linux ni d’installateur pour les Mac Intel ; les deux se compilent depuis les sources.
- La copie de fichiers n’est pas encore prise en charge sous Linux, et sous Windows elle est nouvelle et demande davantage de tests.
- RoamKey ne se met pas à jour tout seul.

[Prise en charge des systèmes](/docs/os-support/) donne la liste complète. Si l’idée elle-même est nouvelle pour vous, commencez par [Qu’est-ce qu’un KVM logiciel ?](/guides/what-is-a-software-kvm/). Pour essayer RoamKey, rendez-vous sur la [page de téléchargement](/download/).

[^rk]: README de RoamKey pour la version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md> ; la date de sortie est sur la page de la version, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Site web de Synergy, page d’achat, <https://symless.com/synergy/purchase>.
[^sfeatures]: Site web de Synergy, fonctions par produit et par offre, <https://symless.com/synergy/features>.
[^sdownload]: Site web de Synergy, page de téléchargement, <https://symless.com/synergy/download>.
[^sdeskflow]: Site web de Synergy, page sur Synergy et Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Dépôt Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Dépôt Deskflow, documentation de configuration, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki de Deskflow, « Project Forks », <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Interface GitHub, dernière version de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Dépôt Input Leap, README et avis d’archivage, <https://github.com/input-leap/input-leap>.
[^illicense]: Dépôt Input Leap, fichier de licence, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Interface GitHub, dernière version d’Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Dépôt Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Dépôt Barrier, fichier de licence, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notes de version de la v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interface GitHub, dernière version de Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Dépôt Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Dépôt Lan Mouse, fichier de licence, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Interface GitHub, dernière version de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installation de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Dépôt PowerToys, fichier de licence, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interface GitHub, dernière version de PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, page produit de Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, article sur Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, article « Logitech Flow » sur l’ancien logiciel Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, l’article sur Logi Options+ par l’interface du centre d’aide, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, article 102459 sur Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Site web de ShareMouse, page d’accueil, <https://www.sharemouse.com/>.
[^smshop]: Site web de ShareMouse, page de la boutique avec le tableau des éditions, <https://www.sharemouse.com/shop/>.
[^smdl]: Site web de ShareMouse, page de téléchargement, <https://www.sharemouse.com/download/>.
[^smfaq]: Site web de ShareMouse, questions fréquentes, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Site web de ShareMouse, fonctions, <https://www.sharemouse.com/features/>.
[^smnet]: Documentation de ShareMouse, réglages réseau, <https://www.sharemouse.com/doc/settings/network/>.
