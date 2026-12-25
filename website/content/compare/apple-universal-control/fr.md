---
title: Comparaison de RoamKey et d’Apple Universal Control
description: Universal Control relie un Mac à d’autres Mac et iPad avec un même compte Apple. RoamKey relie des Mac à des ordinateurs Windows et Linux. Une comparaison avec sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control est un réglage intégré à macOS et à iPadOS. Avec lui, le clavier, la souris ou le trackpad d’un Mac contrôle jusqu’à deux autres Mac ou iPad à proximité connectés avec le même compte Apple[^uc]. RoamKey est un programme distinct qui relie des Mac à des ordinateurs Windows et Linux et n’exige aucun compte. Universal Control s’adresse à ceux qui n’ont que des Mac et des iPad. RoamKey s’adresse aux bureaux où un Mac côtoie un PC Windows ou un ordinateur Linux, ou dont les Mac dépendent de comptes différents.

![RoamKey : Le pointeur passe d’un Mac à un ordinateur Windows, du texte y est saisi avec le même clavier, puis le pointeur revient](/media/mac-windows.webp)

## Côte à côte

| | RoamKey | Universal Control |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. | Fait partie du système : il s’active dans System Settings > Displays, et les étapes de la page d’assistance ne comportent aucune installation. La page d’assistance ne mentionne pas de prix[^uc]. Conditions de licence : Non vérifié. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources, pour les bureaux Wayland ; sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. Pas de version pour téléphones ou tablettes. | macOS Monterey 12.4 ou ultérieur et iPadOS 15.4 ou ultérieur. Mac : iMac et iMac Pro de 2017 ou ultérieurs, et l’iMac (Retina 5K, 27-inch, Late 2015) ; autres Mac de 2016 ou ultérieurs, sauf le MacBook Air (13-inch, 2017). iPad : tout iPad Pro, iPad (6th generation) ou ultérieur, iPad Air (3rd generation) ou ultérieur, iPad mini (5th generation) ou ultérieur. La page ne liste que des Mac et des iPad, pas Windows ni Linux[^uc]. |
| Compte ou matériel particulier | Aucun compte. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. Les ordinateurs sont sur le même réseau local, filaire ou Wi-Fi. Pas de limite du nombre d’ordinateurs. | Chaque appareil est connecté avec le même compte Apple, avec l’authentification à deux facteurs. Les appareils sont à moins de 10 mètres (30 pieds) les uns des autres, avec Bluetooth, Wi-Fi et Handoff activés. L’iPad ne doit pas partager sa connexion cellulaire, et le Mac ne doit pas partager sa connexion Internet. Un Mac et jusqu’à deux autres Mac ou iPad, soit trois appareils en tout[^uc]. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 4 Kio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le contenu peut être copié entre les appareils. Le glisser-déposer entre appareils est pris en charge, par exemple des fichiers entre Mac, ou un fichier dans l’app Fichiers d’un iPad ; là où le glissement ne fonctionne pas, Command-C et Command-V peuvent être utilisés[^uc]. Ce que le presse-papiers transporte exactement, comme les images et les fichiers : Non vérifié. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | Non vérifié. La page d’assistance ne mentionne pas le chiffrement[^uc]. |
| Configuration | Installez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; cliquez sur **Autoriser** pour chacun, puis faites glisser les vignettes pour qu’elles correspondent à votre bureau. | Poussez le pointeur au-delà du bord de l’écran pour vous connecter à un appareil proche ; il peut ensuite se reconnecter automatiquement. Dans les réglages Displays, faites glisser les images des appareils pour les disposer ; un iPad ou un autre Mac peut se placer à gauche, à droite ou en dessous, et l’écran d’un Mac peut aussi se placer au-dessus[^uc]. |
| Maintenance | La version 0.19.0, sortie le 2026-12-22, est la première version publique. RoamKey ne se met pas à jour tout seul. | Une fonction de macOS et d’iPadOS ; la page d’assistance ne lui donne pas de numéro de version propre et indique la date de publication du 15 juillet 2026[^uc]. |

## Quand Universal Control est le meilleur choix

- **Vous n’avez que des Mac et des iPad.** Universal Control fait partie de macOS et d’iPadOS et s’active dans les réglages de chaque appareil[^uc].
- **L’un des appareils est un iPad.** Universal Control prend en charge les iPad[^uc]. RoamKey est un logiciel de bureau et n’a pas de version pour tablettes ou téléphones.
- **Vous faites glisser des fichiers et des photos entre appareils.** Universal Control prend en charge le glisser-déposer entre appareils avec la souris ou le trackpad, par exemple un fichier dans l’app Fichiers d’un iPad[^uc]. RoamKey ne fait glisser des fichiers qu’entre ordinateurs sous macOS ou Windows, et pas d’un ordinateur contrôlé à un autre.
- **Votre Mac est ancien.** Universal Control fonctionne à partir de macOS Monterey 12.4 sur les Mac qu’Apple liste[^uc]. L’installateur de RoamKey exige Apple silicon et macOS 15 ou ultérieur.
- **Vous voulez utiliser n’importe lequel des claviers.** Une fois les appareils connectés, le clavier, la souris ou le trackpad de n’importe lequel d’entre eux fonctionne sur tous[^uc]. Avec RoamKey, seuls le clavier et la souris de l’ordinateur principal passent sur les autres ordinateurs.
- **Vous avez trois appareils ou moins.** Universal Control couvre un Mac et jusqu’à deux autres appareils[^uc].

## Quand RoamKey est le meilleur choix

- **Il y a un PC Windows ou un ordinateur Linux sur le bureau.** RoamKey a des installateurs pour macOS et Windows et se compile depuis les sources sous Linux : un seul clavier et une seule souris fonctionnent donc sur ces systèmes. Le guide [Partager un clavier et une souris entre Mac et Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) montre la configuration.
- **Vos Mac sont connectés à des comptes différents.** Par exemple un Mac du travail et un Mac à vous. RoamKey n’a pas de compte : les ordinateurs n’ont besoin que d’être sur le même réseau local.
- **Vous avez plus de trois ordinateurs.** RoamKey ne limite pas le nombre d’ordinateurs. Vous les placez dans une zone de disposition, de n’importe quel côté, et le pointeur peut en traverser plusieurs de suite.
- **Vous ne voulez pas dépendre du Bluetooth.** Universal Control exige Bluetooth, Wi-Fi et Handoff activés, avec les appareils à moins de 10 mètres les uns des autres[^uc]. RoamKey fonctionne sur n’importe quel réseau local, filaire ou Wi-Fi.
- **Vous utilisez un clavier de Mac avec Windows.** Avec **Utiliser Commande comme Contrôle** activé pour un ordinateur Windows ou Linux, Commande+C, V, A et Z y arrivent comme Ctrl+C, V, A et Z.

![RoamKey : La fenêtre de l’ordinateur principal avec un Mac au milieu et quatre ordinateurs connectés autour : deux sous Windows, un sous Linux et un autre Mac](/media/window-cross.en.webp)

RoamKey a ses propres limites : le texte du presse-papiers s’arrête à 4 Kio par copie, les images ne sont pas synchronisées, et l’application doit être installée sur chaque ordinateur.

## Comment passer de l’un à l’autre

Universal Control est un réglage du système, qu’on trouve dans System Settings > Displays[^uc].

1. Installez RoamKey sur chaque ordinateur depuis la [page de téléchargement](/download/). Sur chaque Mac, macOS vous demande d’autoriser Accessibilité et Surveillance de l’entrée au premier démarrage, et une fenêtre **Configurer RoamKey** vous y guide.
2. Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris.
3. Cliquez sur **Autoriser** pour chaque ordinateur que vous reconnaissez, puis faites glisser les vignettes pour qu’elles correspondent à votre bureau.

[Premiers pas](/docs/getting-started/) donne les détails, et [Prise en charge des systèmes](/docs/os-support/) liste ce qui fonctionne sur chaque système. Les autres programmes sont dans [l’aperçu](/compare/software-kvm-overview/).

[^uc]: Apple Support, article 102459 sur Universal Control, <https://support.apple.com/en-us/102459>.
