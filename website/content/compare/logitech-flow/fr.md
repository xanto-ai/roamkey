---
title: Comparaison de RoamKey et de Logitech Flow
description: Logitech Flow fonctionne avec des souris Logitech compatibles Flow sous Windows et macOS. Comparaison avec RoamKey, qui partage le clavier et la souris d’un seul ordinateur.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow est une fonction de l’application Logi Options+. Il fait passer une souris Logitech prise en charge par Flow, et avec elle un clavier Logitech pris en charge par Flow, entre des ordinateurs sous Windows ou macOS[^flow]. RoamKey est un programme gratuit qui partage le clavier et la souris branchés à un seul ordinateur, l’ordinateur principal, et fonctionne aussi sous Linux. Logitech Flow s’adresse à ceux qui possèdent déjà des appareils Logitech compatibles et deux ou trois ordinateurs[^lplus]. RoamKey s’adresse à ceux qui n’ont pas d’appareils pris en charge par Flow, qui ont un ordinateur Linux, ou qui ont plus d’ordinateurs.

![RoamKey : Une souris ordinaire, une souris verticale et un pavé tactile se relaient, et avec chacun d’eux le pointeur passe sur l’autre ordinateur](/media/any-mouse.webp)

## Côte à côte

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. | Prix : Non vérifié. La page du produit propose le téléchargement et n’indique aucun prix. Une souris Logitech compatible Flow est nécessaire[^flow]. Conditions de licence : Non vérifié. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources, pour les bureaux Wayland ; sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | La page Flow liste Windows 10 et supérieur et macOS 14 et supérieur[^flow]. Logi Options+ n’a pas de version Linux : "There is currently no native Linux build."[^lplus] |
| Compte ou matériel particulier | Aucun compte. RoamKey partage le clavier et la souris branchés à l’ordinateur principal. Pas de limite du nombre d’ordinateurs. | Une souris Logitech prise en charge par Flow, appairée à chaque ordinateur sur un canal propre ; pour que le clavier suive, un clavier Logitech pris en charge par Flow ; Logi Options+ sur chaque ordinateur, tous sur le même réseau[^flow]. Jusqu’à trois ordinateurs[^lplus] : deux ou trois, selon le nombre d’appareils Easy-Switch que la souris prend en charge[^lold], et la page du produit parle de deux[^flow]. Se connecter avec un Logi ID est recommandé pour sauvegarder les réglages, et l’installateur hors ligne ne contient pas Flow, que Logitech range parmi les fonctions qui dépendent du cloud[^lplus]. Si Flow exige une connexion : Non vérifié. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Du texte, des images et des fichiers peuvent être transférés entre les ordinateurs par copier-coller[^flow]. Le glissement de fichiers d’un ordinateur à l’autre n’est pas pris en charge, d’après un article sur l’ancien logiciel Logitech Options, modifié pour la dernière fois en octobre 2022[^lold]. Si cela vaut encore pour Logi Options+ : Non vérifié. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | L’article sur l’ancien logiciel Logitech Options dit que les ordinateurs établissent un réseau pair à pair sécurisé sur le port TCP 59866 et que tout le trafic qui y circule est chiffré[^lold]. Si cette affirmation couvre aussi Logi Options+ : Non vérifié. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition, à la place qu’il occupe sur votre bureau. | D’après l’article sur l’ancien logiciel Logitech Options : les ordinateurs appairés avec la même souris sont trouvés automatiquement, un service cloud de Logitech aide à découvrir les ordinateurs derrière un routeur ou un pare-feu, la première connexion exige un accès à Internet, et les ordinateurs sont placés par glisser-déposer dans l’interface[^lold]. L’article de Logi Options+ demande exactement le même sous-réseau Wi-Fi ou filaire, et dit que Flow se met en pause pendant qu’un ordinateur est en veille ou affiche l’écran de verrouillage[^lplus]. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. | L’article d’assistance sur Logi Options+ a été modifié pour la dernière fois le 2026-11-26[^lplusapi]. Version actuelle et date de sortie de Logi Options+ : Non vérifié. |

## Quand Logitech Flow est le meilleur choix

- **Vous utilisez déjà des appareils Logitech compatibles Flow.** Avec une souris prise en charge par Flow, comme les souris MX que met en avant la page du produit, Logitech Flow se configure en trois étapes : installer Logi Options+ sur chaque ordinateur, appairer la souris avec chacun, et les connecter au même réseau[^flow].
- **Vous copiez des images entre ordinateurs.** Logitech Flow transfère du texte, des images et des fichiers par copier-coller[^flow]. RoamKey synchronise le texte brut et les fichiers, pas les images.
- **Vos ordinateurs ne fonctionnent que sous Windows et macOS, et vous en avez deux ou trois.** Logitech décrit Flow comme contrôlant jusqu’à trois ordinateurs Windows et macOS sur le même réseau local[^lplus].
- **Votre Mac fonctionne sous macOS 14.** La page de Logitech Flow liste macOS 14 et supérieur[^flow]. L’installateur de RoamKey exige macOS 15 ou ultérieur sur Apple silicon.

## Quand RoamKey est le meilleur choix

- **Vous n’avez pas d’appareils pris en charge par Flow.** RoamKey partage le clavier et la souris branchés à l’ordinateur principal, et ils restent connectés à cet ordinateur.
- **Il y a un ordinateur Linux sur le bureau.** RoamKey se compile depuis les sources sous Linux et prend en charge les bureaux Wayland. Logi Options+ n’a pas de version Linux[^lplus].
- **Vous avez plus de trois ordinateurs.** RoamKey ne limite pas le nombre d’ordinateurs. Vous les placez dans une zone de disposition, de n’importe quel côté, et le pointeur peut en traverser plusieurs de suite.
- **Vous voulez que tout reste sur le réseau local.** RoamKey n’a pas de compte et ne fonctionne que sur le réseau local, sans serveur intermédiaire.
- **Vous voulez lire le code source.** RoamKey est un logiciel libre sous licence GPL-3.0-or-later, et son code est public.

RoamKey a ses propres limites : les images et le texte mis en forme ne sont pas synchronisés, et la copie de fichiers depuis et vers Windows est nouvelle.

## Comment passer de l’un à l’autre

Avec RoamKey, le clavier et la souris restent connectés à un seul ordinateur, l’ordinateur principal, et RoamKey transporte leur saisie vers les autres par le réseau local.

1. Installez RoamKey sur chaque ordinateur depuis la [page de téléchargement](/download/).
2. Laissez le clavier et la souris connectés à l’ordinateur devant lequel vous êtes le plus souvent. Cliquez-y sur **Devenir l’ordinateur principal**.
3. Faites glisser chacun des autres ordinateurs dans la disposition, à la place qu’il occupe sur votre bureau.

![La fenêtre de RoamKey avant toute connexion : le nom et l’adresse de l’ordinateur et le bouton « Devenir l’ordinateur principal »](/media/window-home.en.webp)

[Premiers pas](/docs/getting-started/) décrit chaque étape, et [Changer d’ordinateur principal](/docs/changing-the-host/) montre comment un autre ordinateur reprend le rôle. Les autres programmes sont dans [l’aperçu](/compare/software-kvm-overview/).

[^flow]: Logitech, page produit de Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, article sur Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, article « Logitech Flow » sur l’ancien logiciel Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow> ; la date de sa dernière modification figure dans l’interface du centre d’aide, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, le même article sur Logi Options+ par l’interface du centre d’aide, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
