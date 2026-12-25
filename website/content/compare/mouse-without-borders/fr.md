---
title: "Mouse Without Borders et un Mac : comment RoamKey se compare"
description: Mouse Without Borders fait partie de PowerToys, dont la configuration requise ne liste que Windows. Comparaison avec RoamKey sous macOS, Windows et Linux, avec sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders est un outil de Microsoft PowerToys, un ensemble d’utilitaires libres et gratuits de Microsoft[^pt]. Il contrôle jusqu’à quatre ordinateurs avec un seul clavier et une seule souris[^mwb], et la configuration requise de PowerToys ne liste que Windows[^ptinstall]. RoamKey fonctionne sous macOS, Windows et Linux. Si tous les ordinateurs du bureau fonctionnent sous Windows et qu’il y en a quatre ou moins, Mouse Without Borders convient bien[^mwb]. RoamKey s’adresse aux bureaux qui ont aussi un Mac ou un ordinateur Linux, ou plus de quatre ordinateurs.

![RoamKey : Le pointeur passe d’un Mac à un ordinateur Windows, du texte y est saisi avec le même clavier, puis le pointeur revient](/media/mac-windows.webp)

## Côte à côte

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. | Libre et gratuit, dans le cadre de Microsoft PowerToys[^pt]. PowerToys est sous licence MIT[^ptlicense]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources, pour les bureaux Wayland ; sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | Windows 11, ou Windows 10 version 2004 (20H1, build 19041) ou plus récent, sur un processeur x64 ou ARM64. La configuration requise ne liste que Windows ; la page ne mentionne ni macOS ni Linux[^ptinstall]. |
| Compte ou matériel particulier | Aucun compte. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. Pas de limite du nombre d’ordinateurs. | Si un compte est nécessaire : Non vérifié ; la page n’en mentionne pas. Deux ordinateurs sont reliés par une clé de sécurité : elle est générée sur un ordinateur et saisie sur l’autre, avec le nom du premier ordinateur. Jusqu’à quatre ordinateurs[^mwb]. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers de toute taille sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le presse-papiers est partagé et des fichiers sont transférés entre les machines. Les fichiers sont copiés par le presse-papiers, avec une limite de 100 Mo. Le copier-coller fonctionne avec un seul fichier, de même que le glisser-déposer, qui ne fonctionne pas avec les fichiers réseau. Les dossiers et plusieurs fichiers doivent d’abord être placés dans un fichier zip[^mwb]. Images par le presse-papiers : Non vérifié. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | Non vérifié. La documentation décrit une clé de sécurité et ne dit pas si la connexion est chiffrée[^mwb]. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition, à la place qu’il occupe sur votre bureau. | Dans les réglages de PowerToys. Vous saisissez à la main le nom de l’autre ordinateur et la clé de sécurité, puis faites glisser les icônes des appareils dans l’ordre ; la disposition est une ligne ou une grille de 2 par 2. Il peut être installé comme service pour contrôler aussi l’écran de verrouillage et les programmes exécutés avec des droits élevés ; Microsoft avertit que cela apporte un risque de sécurité supplémentaire[^mwb]. Détection automatique : Non vérifié. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. RoamKey ne se met pas à jour tout seul. | La dernière version de PowerToys est "Release v0.103.3551", publiée le 2026-12-22[^ptlatest]. Le dépôt n’est pas archivé, et son dernier push date du 2026-12-24[^ptrepo]. La page de documentation a été mise à jour pour la dernière fois le 2026-06-13[^mwb]. |

## Quand Mouse Without Borders est le meilleur choix

- **Tous les ordinateurs fonctionnent sous Windows.** Mouse Without Borders vient de Microsoft, ne coûte rien et fait partie de PowerToys[^pt].
- **Vous voulez taper sur tous les ordinateurs à la fois.** Un raccourci envoie la même saisie à tous les ordinateurs, et un autre raccourci les verrouille tous[^mwb].
- **Vous avez besoin de l’écran de verrouillage ou de programmes à droits élevés.** Installé comme service, Mouse Without Borders contrôle l’écran de verrouillage et les programmes exécutés avec des droits élevés[^mwb].
- **Vous avez un PC Windows avec un processeur ARM64.** PowerToys liste x64 et ARM64[^ptinstall]. L’installateur de RoamKey pour Windows est une version x64.
- **Vous restez à quatre ordinateurs et à un fichier à la fois.** Dans ces limites, le presse-papiers et les fichiers uniques jusqu’à 100 Mo sont couverts[^mwb].

## Quand RoamKey est le meilleur choix

- **Il y a un Mac ou un ordinateur Linux sur le bureau.** RoamKey a des installateurs pour macOS et Windows et se compile depuis les sources sous Linux. Un seul clavier et une seule souris fonctionnent alors sur les trois systèmes. Le guide [Partager un clavier et une souris entre Mac et Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) montre la configuration.
- **Vous avez plus de quatre ordinateurs.** RoamKey ne limite pas le nombre d’ordinateurs. Vous les placez dans une zone de disposition, de n’importe quel côté, et le pointeur peut en traverser plusieurs de suite.
- **Vous copiez des dossiers ou de nombreux fichiers.** Entre macOS et Windows, RoamKey copie un fichier ou plusieurs, et des dossiers entiers, de toute taille ; ils sont envoyés au moment du collage. Sous Windows, c’est nouveau et cela demande davantage de tests. Voir [Copier des fichiers](/docs/copying-files/).
- **Vous voulez savoir que la connexion est chiffrée.** RoamKey chiffre toujours la saisie du clavier et de la souris avec DTLS et les fichiers avec TLS, et chaque ordinateur a son propre certificat.
- **Vous ne voulez pas saisir de noms ni de clés.** L’ordinateur principal trouve lui-même les autres ordinateurs sur le réseau local, et un nouvel ordinateur ne reçoit rien tant que vous ne l’avez pas fait glisser dans la disposition.

RoamKey a ses propres limites : les images et le texte mis en forme ne sont pas synchronisés, et la copie de fichiers depuis et vers Windows est nouvelle.

## Comment passer de l’un à l’autre

Si tous les ordinateurs fonctionnent sous Windows et que la configuration actuelle vous suffit, il n’y a pas lieu de changer. Quand un Mac rejoint le bureau, RoamKey va sur chaque ordinateur, PC Windows compris.

1. Téléchargez les installateurs depuis la [page de téléchargement](/download/). L’installateur Windows ne demande aucun droit d’administrateur. Au premier démarrage, si le Pare-feu Windows n’a pas encore de règle pour RoamKey, RoamKey demande une seule fois une confirmation d’administrateur et en ajoute une.
2. Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris, puis faites glisser chacun des autres dans la disposition. Sur un Mac, macOS vous demande d’abord d’autoriser Accessibilité et Surveillance de l’entrée.

![RoamKey : La fenêtre de l’ordinateur principal avec un ordinateur connecté dans la zone de disposition et, en dessous, les cartes de deux nouveaux ordinateurs en attente d’ajout](/media/window-allow.en.webp)

[Premiers pas](/docs/getting-started/) donne toutes les étapes, et [l’aperçu](/compare/software-kvm-overview/) liste les autres programmes.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installation de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Dépôt PowerToys, fichier de licence, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interface GitHub, dernière version de PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Interface GitHub, dépôt PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
