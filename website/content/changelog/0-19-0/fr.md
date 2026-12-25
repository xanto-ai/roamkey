---
title: RoamKey 0.19.0
description: "La première version publique de RoamKey : le vrai fond d’écran de chaque ordinateur sur les vignettes, une nouvelle icône et les licences dans les installateurs. Avec des limites connues."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Les mots RoamKey 0.19.0 à côté du logo RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 est sorti le 2026-12-22. C’est la première version publique de RoamKey : un clavier et une souris pour chaque ordinateur de votre bureau. La liste ci-dessous indique ce qui a changé depuis la version 0.18.1.

![La fenêtre de l’ordinateur principal avec un Mac au milieu et quatre ordinateurs connectés autour : deux sous Windows, un sous Linux et un autre Mac](/media/window-cross.en.webp)

## Nouveautés

- **Le vrai fond d’écran sur les vignettes.** Une vignette montre désormais le vrai fond d’écran de son ordinateur, net par défaut. Tant que le pointeur est sur une vignette, le fond d’écran devient du verre dépoli. Le premier écran et la fenêtre d’un ordinateur contrôlé font de même. Tant que le fond d’écran n’est pas arrivé, ou quand on ne peut pas l’obtenir, la vignette garde les blocs de couleur ou le dégradé.
- **Comment le fond d’écran voyage.** L’ordinateur principal récupère une copie réduite du fond d’écran, de 640 pixels au plus sur le grand côté, auprès de chaque ordinateur connecté par la connexion chiffrée. La copie reste en mémoire et ne fait pas partie de l’annonce sur le réseau local. Les deux ordinateurs ont besoin de cette version.
- **Clair et sombre.** Un fond d’écran qui existe en version claire et sombre est affiché dans celle qu’utilise le bureau, et suit le passage du mode clair au mode sombre.
- **Une nouvelle icône** pour l’application, la zone de notification et la barre des menus : une touche de clavier partagée entre deux ordinateurs, avec le pointeur qui traverse la jonction.
- **Les licences dans les installateurs.** Les installateurs contiennent la licence de RoamKey et celles des bibliothèques qu’ils incluent.

## Corrigé

- Un événement envoyé à la fenêtre et plus grand que le tampon du socket n’est plus tronqué.
- Une fenêtre qui cesse de lire est déconnectée au lieu de retenir les autres.

## Limites connues

- Un texte de plus de 4 Ko environ n’est pas copié sur l’autre ordinateur.
- La copie de fichiers depuis et vers Windows est nouvelle et demande davantage de tests.
- Sous Windows, une commande envoyée avec `roamkey cli` peut se perdre.

## Mise à jour

RoamKey ne se met pas encore à jour tout seul. Quittez RoamKey, installez cette version par-dessus l’ancienne et faites de même sur vos autres ordinateurs. Les réglages et les connexions sont conservés.

## Téléchargement

Les installateurs sont sur la [page de téléchargement](/download/).

| Système | Exigences |
| --- | --- |
| macOS | Apple silicon, macOS 15 ou ultérieur |
| Windows | Windows 10 ou ultérieur en 64 bits, sans droits d’administrateur |
| Linux et Mac Intel | Compilation depuis les sources ; voir [Compiler depuis les sources](/docs/building-from-source/) |

Les deux installateurs sont signés, et celui de macOS est notarisé par Apple. Leurs sommes de contrôle SHA-256 se trouvent dans le fichier `SHA256SUMS.txt` de la version. Ils sont compilés à partir du code source de cette version, qui est sous GPL-3.0-or-later. RoamKey est une version modifiée de [Mousehop](https://github.com/jondkinney/mousehop).
