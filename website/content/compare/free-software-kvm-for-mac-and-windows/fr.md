---
title: "Les KVM logiciels gratuits entre un Mac et un PC Windows"
description: "Quels programmes gratuits partagent un clavier et une souris entre un Mac et un PC Windows, ce que chacun copie et chiffre, et quels noms ne conviennent pas, avec sources."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] et Lan Mouse[^lmreadme] sont gratuits, libres et fonctionnent à la fois sous macOS et sous Windows. ShareMouse a aussi une édition gratuite pour ce duo, à usage personnel, sans presse-papiers partagé[^smshop]. RoamKey copie le texte brut et les fichiers entre les deux ordinateurs ; son installeur pour Mac exige une puce Apple silicon et macOS 15 ou ultérieur. Deskflow partage aussi le presse-papiers et prend en charge les Mac Intel[^dreadme]. Lan Mouse ne partage pas encore le presse-papiers[^lmreadme].

![RoamKey : Le pointeur passe d’un Mac à un ordinateur Windows, du texte y est saisi avec le même clavier, puis le pointeur revient](/media/mac-windows.webp)

## Les programmes gratuits pour ce duo

Le tableau ne regarde que ce qui compte avec un Mac et un PC Windows sur le même bureau. « Non vérifié » signifie que les pages lues le 2026-12-24 ne répondaient pas à la question.

| Programme | Ce que gratuit veut dire | Sur le Mac | Sur le PC | Copier-coller | Chiffrement |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Tout, sous GPL-3.0-or-later, à la maison et au travail | macOS 15 ou ultérieur sur Apple silicon ; installeur signé et notarié | Windows 10 ou ultérieur en 64 bits ; installeur signé | Texte brut jusqu’à 100 Mio par copie, et fichiers ; pas d’images | Toujours activé[^rk] |
| [Deskflow](/compare/deskflow/) | Tout, sous GPL-2.0 avec une exception OpenSSL[^dreadme] | macOS 13 ou supérieur sur Apple silicon, macOS 12 ou supérieur sur Intel ; l’application n’est pas notariée[^dreadme] | Windows 10 v1809 ou supérieur, plus le Visual C++ Redistributable[^dreadme] | Partage du presse-papiers[^dreadme] ; fichiers : Non vérifié | TLS, activé par défaut[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Tout, sous GNU GPL version 3[^lmlicense] | Paquets pour Intel et ARM ; l’application n’est pas notariée[^lmreadme] ; version minimale de macOS : Non vérifié | Installeur, ou `winget install lan-mouse`[^lmreadme] ; version minimale de Windows : Non vérifié | Pas encore[^lmreadme] | Tout le trafic, avec DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), édition Free | Usage personnel, 2 ordinateurs avec un écran chacun[^smshop] | macOS 14-15 et 26-27[^smdl] | Windows 10 et 11[^smdl] | Pas dans l’édition Free[^smshop] | Pas dans l’édition Free : c’est un mot de passe qui active le chiffrement[^smnet], et seules les éditions payantes ont la protection par mot de passe[^smshop] |

Input Leap et Barrier sont gratuits[^illicense][^blicense] et nomment eux aussi les deux systèmes[^ilreadme][^breadme], mais aucun des deux n’est plus développé : le dépôt d’Input Leap a été archivé le 26 juillet 2026[^ilreadme], et les dernières notes de version de Barrier indiquent qu’il n’est plus maintenu[^b240]. Nous ne commencerions pas une nouvelle installation avec eux. [Leur page](/compare/input-leap-and-barrier/) explique que faire si vous en utilisez déjà un.

## Des noms qui reviennent, mais qui ne conviennent pas

Vous pouvez croiser ces quatre noms dans la même recherche. Chacun a son rôle, mais aucun n’est un programme gratuit qui relie un Mac et un PC Windows avec la souris que vous avez.

- **Mouse Without Borders** est gratuit[^ptlicense], mais sa configuration requise ne liste que Windows[^ptinstall]. Pour deux PC Windows, c’est [un bon candidat](/compare/mouse-without-borders/).
- **Universal Control** relie des Mac et des iPad[^uc]. Un PC Windows ne peut pas y participer.
- **Synergy** fonctionne sous les deux systèmes et peut être essayé gratuitement pendant 30 jours ; ensuite, c’est un produit payant. Synergy 3 Lite, par exemple, coûte $49, en paiement unique[^spurchase].
- **Logitech Flow** fonctionne entre Windows et macOS, mais il faut une souris compatible avec Flow[^flow]. Si vous en avez déjà une, regardez-le en premier.

## Lequel pour vos deux ordinateurs

- **Un Mac Apple silicon, et vous copiez des fichiers entre les deux :** RoamKey. Il copie fichiers et dossiers dans les deux sens avec le copier-coller habituel. C’est nouveau sous Windows et cela demande davantage de tests.
- **Un Mac Intel, ou macOS plus ancien que 15 :** Deskflow, à partir de macOS 12 sur Intel et de macOS 13 sur Apple silicon[^dreadme]. RoamKey n’a pas d’installeur pour ces Mac. Lan Mouse a aussi un paquet pour les Mac Intel[^lmreadme].
- **Vous copiez souvent de longs passages de texte :** Deskflow. Sa limite du presse-papiers est un réglage compté en mégaoctets[^dconfig]. RoamKey accepte le texte brut jusqu’à 100 Mio par copie, mais la copie de longs textes y est nouvelle et n’a pas encore été testée sous Windows.
- **Seuls le pointeur et les touches comptent :** Lan Mouse le fait sans presse-papiers[^lmreadme], tout comme l’édition Free de ShareMouse, à usage personnel[^smshop].
- **Un ordinateur de travail :** RoamKey, Deskflow ou Lan Mouse. ShareMouse gratuit n’est pas prévu pour un usage en entreprise ni pour un travail qui vous rapporte de l’argent[^smfreeware].

## À quoi s’attendre avec RoamKey ici

RoamKey est notre propre programme. C’est une version modifiée de Mousehop, lui-même un fork de lan-mouse[^rk]. Voici ses limites pour ce duo. Les images et le texte enrichi ne sont pas synchronisés. Il ne se met pas à jour tout seul : vous téléchargez chaque nouvelle version. La version 0.19.0 du 2026-12-22 est sa première version publique ; son historique est donc bien plus court que celui de Deskflow, qui remonte à 2001[^dreadme].

En contrepartie, il y a peu à configurer. Vous l’ouvrez sur les deux ordinateurs, vous choisissez comme hôte celui qui a le clavier et la souris, et vous faites glisser l’autre dans la disposition. Normalement, il n’y a pas d’adresse à saisir, pas de compte et pas d’offre payante.

![RoamKey : Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

[Partager un clavier et une souris entre un Mac et un PC Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) détaille les étapes, y compris les autorisations que demande macOS. Les installeurs sont sur la [page de téléchargement](/download/).

[^rk]: README de RoamKey pour la version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md> ; le chiffrement est décrit dans le guide, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Dépôt de Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Dépôt de Deskflow, documentation de configuration, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Dépôt de Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Dépôt de Lan Mouse, fichier de licence, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Site web de ShareMouse, page de la boutique avec le tableau des éditions, <https://www.sharemouse.com/shop/>.
[^smdl]: Site web de ShareMouse, page de téléchargement, <https://www.sharemouse.com/download/>.
[^smnet]: Documentation de ShareMouse, paramètres réseau, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Site web de ShareMouse, conditions de l’édition gratuite, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Dépôt d’Input Leap, README et avis d’archivage, <https://github.com/input-leap/input-leap>.
[^illicense]: Dépôt d’Input Leap, fichier de licence, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Dépôt de Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Dépôt de Barrier, fichier de licence, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notes de version de la v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, installation de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Dépôt de PowerToys, fichier de licence, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Assistance Apple, article 102459 sur Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Site web de Synergy, page d’achat, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, page produit de Flow, <https://www.logitech.com/en-us/software/flow.html>.
