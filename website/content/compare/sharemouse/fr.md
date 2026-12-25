---
title: Comparaison de RoamKey et de ShareMouse
description: ShareMouse est un logiciel commercial pour Windows et macOS avec une édition gratuite à usage personnel. Comparaison de ses éditions avec RoamKey, avec sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse est un logiciel commercial pour Windows et macOS, décliné en éditions Free, Standard et Professional[^shop][^dl]. RoamKey est un logiciel libre et gratuit pour macOS, Windows et Linux, avec une seule édition. ShareMouse s’adresse à ceux qui utilisent Windows et macOS, veulent un presse-papiers plus riche, des fonctions pour les écrans et une configuration sans ordinateur principal, et acceptent de payer une édition pour cela. RoamKey s’adresse à ceux qui veulent un seul programme gratuit avec un chiffrement toujours activé, aussi au travail et sous Linux.

![RoamKey : Trois ordinateurs avec trois claviers et trois souris ; deux des ensembles quittent le bureau, et un seul suffit pour les trois ordinateurs](/media/one-desk.webp)

## Côte à côte

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. Aucune offre payante et pas de limite du nombre d’ordinateurs. | Logiciel commercial en trois éditions : Free, Standard et Professional. Les éditions payantes sont un paiement unique pour une licence valable à vie qui comprend 12 mois de maintenance ; il n’y a pas de politique de remboursement[^shop]. Prix de Standard et de Professional : Non vérifié. L’édition Free est destinée à un usage personnel[^home]. Nombre d’ordinateurs : Free 2, Standard 2, Professional jusqu’à 9[^shop]. Le téléchargement permet d’essayer toutes les fonctions pendant 30 minutes, et encore 30 après un redémarrage[^dl]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources, pour les bureaux Wayland ; sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Non compatible avec Linux, sans projet pour l’instant ; ni iPhone, ni iPad, ni Android[^faq]. |
| Compte ou matériel particulier | Aucun compte et aucune clé de licence. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. | Si un compte est nécessaire : Non vérifié ; les pages que nous avons lues n’en mentionnent pas. Les éditions payantes exigent une courte connexion Internet à l’activation de la licence. ShareMouse est conçu pour le réseau local et ne peut pas être utilisé par Internet[^faq]. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Dans les éditions payantes, le presse-papiers transporte "formatted text, bitmaps, files and folders containing multiple files"[^features]. Les fichiers et les dossiers peuvent être glissés-déposés[^drag], aussi entre Mac et Windows[^shop]. Le presse-papiers est transféré quand vous appuyez sur un raccourci de collage dédié sur l’ordinateur cible, et non au moment de la copie[^clip]. L’édition Free n’a ni partage du presse-papiers ni glisser-déposer de fichiers[^shop]. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | Le chiffrement vient avec la protection facultative par mot de passe[^features]. Définir un mot de passe active le chiffrement AES 128 (mode CBC) des données réseau : saisie du clavier, coordonnées de la souris, transfert du presse-papiers et transmission de fichiers[^net]. La protection par mot de passe n’existe que dans Standard et Professional[^shop]. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition, à la place qu’il occupe sur votre bureau. | Par défaut, ShareMouse ajoute automatiquement à la configuration chaque autre installation de ShareMouse du réseau local[^net]. Il se décrit comme "Zero configuration" et détermine lui-même la position des écrans. Il n’y a pas d’ordinateur principal fixe : n’importe quel ordinateur peut contrôler les autres[^features]. Disposer les écrans à la main : Non vérifié. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. RoamKey ne se met pas à jour tout seul. | La page de téléchargement affiche la version 7.0.33 pour Windows et pour Mac, toutes deux sorties le 12/15/2026[^dl]. |

## Quand ShareMouse est le meilleur choix

- **Vous voulez du texte mis en forme, des images et des dossiers dans le presse-papiers.** Les éditions payantes de ShareMouse transportent du texte mis en forme, des bitmaps, des fichiers et des dossiers[^features]. RoamKey synchronise le texte brut et les fichiers, pas les images ni le texte enrichi.
- **Vous voulez contrôler depuis n’importe quel clavier.** ShareMouse n’a pas d’ordinateur principal fixe : n’importe quel ordinateur peut contrôler les autres[^features]. Dans RoamKey, seuls le clavier et la souris de l’ordinateur principal passent sur les autres ordinateurs ; un autre ordinateur prend le relais avec **Prendre le rôle d’ordinateur principal**.
- **Vous voulez qu’il se configure tout seul.** ShareMouse ajoute lui-même les autres installations du réseau local[^net] et détermine la position des écrans[^features].
- **Vous avez besoin de ses fonctions pour les écrans.** Le tableau des éditions liste, dans l’édition Professional, le partage d’un écran entre plusieurs ordinateurs, le verrouillage des ordinateurs et le lancement simultané de leurs économiseurs d’écran, et l’envoi de CTRL-ALT-DEL à un ordinateur Windows distant[^shop].
- **Votre Mac fonctionne sous macOS 14.** ShareMouse liste macOS 14-15 et 26-27[^dl]. L’installateur de RoamKey exige macOS 15 ou ultérieur sur Apple silicon.
- **Vous voulez une édition portable.** La page de téléchargement de ShareMouse propose une Portable Edition pour Windows et pour Mac[^dl].

## Quand RoamKey est le meilleur choix

- **Vous l’utilisez au travail.** RoamKey a une seule licence pour tout le monde. L’édition Free de ShareMouse est destinée aux particuliers[^home] ; une édition payante est nécessaire avec plus de deux écrans au total, dans une entreprise ou une organisation, quand une fonction payante est utilisée, ou quand le travail vous procure un revenu[^freeware].
- **Vous voulez un chiffrement dans tous les cas.** RoamKey chiffre toujours la saisie du clavier et de la souris avec DTLS et les fichiers avec TLS. Dans ShareMouse, le chiffrement commence quand un mot de passe est défini[^net], et la protection par mot de passe appartient aux éditions payantes[^shop].
- **Il y a un ordinateur Linux sur le bureau.** RoamKey se compile depuis les sources sous Linux et prend en charge les bureaux Wayland. ShareMouse n’est pas compatible avec Linux[^faq].
- **Vous avez beaucoup d’ordinateurs.** RoamKey ne limite pas le nombre d’ordinateurs. ShareMouse Professional en autorise jusqu’à 9, et les deux autres éditions 2[^shop].
- **Vous voulez lire le code source.** RoamKey est un logiciel libre sous licence GPL-3.0-or-later, et son code est public.

RoamKey a ses propres limites : les images et le texte mis en forme ne sont pas synchronisés, et la copie de fichiers depuis et vers Windows est nouvelle.

## Comment passer de l’un à l’autre

RoamKey a un ordinateur principal : décidez donc d’abord quel ordinateur a le clavier et la souris.

1. Installez RoamKey sur chaque ordinateur depuis la [page de téléchargement](/download/).
2. Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris.
3. Faites glisser la carte de chaque ordinateur que vous reconnaissez dans la disposition. Un nouvel ordinateur ne reçoit rien avant cela.
4. Faites glisser les vignettes jusqu’à ce qu’elles correspondent à votre bureau.

Pour travailler plus tard depuis un autre clavier, cliquez-y sur **Prendre le rôle d’ordinateur principal** ; la disposition reste la même. Voir [Changer d’ordinateur principal](/docs/changing-the-host/) et [Synchronisation du presse-papiers](/docs/clipboard-sync/). Les autres programmes sont dans [l’aperçu](/compare/software-kvm-overview/).

![RoamKey : La fenêtre d’un ordinateur contrôlé : connecté à son ordinateur principal, avec les boutons « Déconnecter » et « Prendre le rôle d’ordinateur principal »](/media/window-member.en.webp)

[^home]: Site web de ShareMouse, page d’accueil, <https://www.sharemouse.com/>.
[^shop]: Site web de ShareMouse, page de la boutique avec le tableau des éditions, <https://www.sharemouse.com/shop/>.
[^freeware]: Site web de ShareMouse, conditions de l’édition Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Site web de ShareMouse, page de téléchargement, <https://www.sharemouse.com/download/>.
[^faq]: Site web de ShareMouse, questions fréquentes, <https://www.sharemouse.com/faq/>.
[^features]: Site web de ShareMouse, fonctions, <https://www.sharemouse.com/features/>.
[^clip]: Site web de ShareMouse, partage du presse-papiers, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Documentation de ShareMouse, glisser-déposer, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Documentation de ShareMouse, réglages réseau, <https://www.sharemouse.com/doc/settings/network/>.
