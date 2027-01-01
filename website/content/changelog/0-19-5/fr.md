---
title: RoamKey 0.19.5
description: Reprenez le contrôle d’un Mac après le redémarrage du service d’affichage et gardez le pointeur sur les écrans réels plutôt que sur les écrans virtuels invisibles.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Les mots RoamKey 0.19.5 à côté du logo RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 est sorti le 2026-12-30. Cette version corrige deux problèmes de macOS qui pouvaient rendre un Mac contrôlé inaccessible ou envoyer le pointeur vers un écran que vous ne pouviez pas voir. La version publique précédente était la 0.19.2.

![La fenêtre d’un Mac contrôlé montre Studio Mac connecté à MacBook, avec les boutons Disconnect et Make This the Host Instead](/media/window-member.en.webp)

## Un Mac peut de nouveau être contrôlé après le redémarrage de son service d’affichage

Si l’écran d’un Mac devenait noir et que macOS demandait le mot de passe sans que le Mac soit redémarré, RoamKey pouvait continuer à fonctionner sans connexion utilisable à l’écran de ce Mac. Le pointeur refusait alors d’y entrer, et quitter RoamKey ou installer une version plus récente ne remplaçait pas le processus en arrière-plan resté en place.

Avec la 0.19.5, le processus en arrière-plan se termine avec l’application qui l’a lancé, et RoamKey remplace au démarrage celui qui serait resté. Installez cette version sur le Mac vers lequel vous déplacez le pointeur, surtout si ce Mac a rencontré ce problème.

## Le pointeur reste sur les écrans visibles

Certains programmes de contrôle à distance ajoutent un écran virtuel à côté d’un moniteur. Les versions précédentes de RoamKey pouvaient y envoyer le pointeur, avec des clics qui fonctionnaient alors que rien n’était visible. RoamKey 0.19.5 utilise plutôt les écrans réels et les écrans AirPlay. Un Mac sans moniteur continue d’utiliser son écran virtuel et peut donc être contrôlé.

## Mettez chaque ordinateur à niveau

Installez la 0.19.5 sur tous vos ordinateurs pour qu’ils utilisent la même version. Cette version ne change rien au comportement de Windows. Garder une seule version évite toutefois des différences entre l’hôte et les ordinateurs qu’il contrôle.

L’installateur macOS est notarié par Apple. L’installateur Windows, le programme principal et le désinstallateur sont signés et horodatés. Téléchargez les installateurs depuis la [page de téléchargement](/download/) ou consultez la [version sur GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Vos réglages et vos connexions sont conservés si vous installez cette version par-dessus la précédente.

[^release]: Notes de version et fichiers de RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
