---
title: Comment copier-coller entre deux ordinateurs avec RoamKey
description: Ce que fait la synchronisation du presse-papiers de RoamKey, ses limites (texte brut jusqu’à 4 Kio, fichiers sous macOS et Windows) et comment la désactiver pour un ordinateur.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t004
product: 0.19.0
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Copiez du texte sur un ordinateur, passez le pointeur sur un autre et collez : RoamKey transmet le texte. Il gère le texte brut jusqu’à 4 Kio par copie et, sous macOS et Windows, aussi les fichiers et les dossiers. Le partage est activé pour les nouvelles connexions, et chaque sens a son propre interrupteur pour chaque ordinateur : vous pouvez donc le désactiver.

## Copier du texte

1. Sélectionnez du texte sur un ordinateur et copiez-le comme d’habitude.
2. Déplacez le pointeur sur l’autre ordinateur.
3. Collez comme d’habitude.

![Du texte copié sur un Mac est collé dans une fenêtre d’un ordinateur Windows](/media/clipboard.en.webp)

Cela fonctionne dans les deux sens, et entre systèmes différents. Cela fonctionne aussi avec un ordinateur qui n’est pas à côté de l’ordinateur principal. Entre deux ordinateurs contrôlés, le texte passe par l’ordinateur principal.

Le partage commence à la connexion d’un ordinateur. Vous n’avez pas besoin d’y amener d’abord le pointeur. Un détail : le texte que vous avez copié avant de cliquer sur **Autoriser** pour un ordinateur n’est pas envoyé ensuite. Copiez-le de nouveau.

## Copier des fichiers sous macOS et Windows

1. Copiez des fichiers ou des dossiers dans le Finder ou dans l’Explorateur de fichiers.
2. Déplacez le pointeur sur l’autre ordinateur.
3. Appuyez sur Commande+V sous macOS ou sur Ctrl+V sous Windows.

Copier ne fait qu’annoncer la liste des fichiers. Les fichiers eux-mêmes sont envoyés, chiffrés, au moment du collage. Cela signifie que l’ordinateur d’où vous avez copié doit encore être connecté, et avoir encore les fichiers, à ce moment-là.

![Deux fichiers copiés sur un Mac apparaissent dans un dossier d’un autre Mac après le collage](/media/files.en.webp)

- Si un téléchargement dure plus de 15 secondes sous macOS, RoamKey ne colle pas de lui-même. Il affiche une notification, et vous appuyez de nouveau sur Commande+V.
- Un téléchargement de plus de 50 Mo affiche une notification quand il commence.
- Seul le raccourci de collage simple est traité ainsi. Coller depuis un menu se comporte comme d’habitude.

Copier des fichiers depuis et vers Windows est nouveau et demande davantage de tests. Linux ne prend pas encore en charge la copie de fichiers. Les détails sont dans [Copier des fichiers](/docs/copying-files/).

## Les limites

- **Texte brut uniquement.** La mise en forme n’est pas conservée. Les images ne sont pas synchronisées, ni le texte enrichi.
- **Jusqu’à 4 Kio par copie.** La limite compte des octets en UTF-8, non des caractères, et une petite partie est utilisée par RoamKey lui-même. Une lettre anglaise prend un octet et la plupart des caractères chinois en prennent trois : la limite est donc atteinte plus vite dans certaines langues. Un texte plus long n’est pas envoyé. Il reste dans le presse-papiers de l’ordinateur où vous l’avez copié.
- **L’autre ordinateur doit être connecté.** Une copie faite sur un ordinateur contrôlé pendant que l’ordinateur principal n’est pas connecté n’est pas conservée pour plus tard.
- **Copies très rapprochées.** RoamKey regarde le presse-papiers à intervalles courts. Deux copies faites presque au même moment peuvent arriver comme une seule.

## Désactiver pour un ordinateur

Chaque connexion a quatre interrupteurs. Le texte et les fichiers sont séparés, de même que les deux sens.

| Interrupteur dans les Réglages | Ce qu’il autorise |
| --- | --- |
| **Partager le presse-papiers avec l’autre ordinateur** | Le texte que vous copiez sur cet ordinateur va vers l’autre ordinateur |
| **Accepter le presse-papiers de l’autre ordinateur** | Le texte copié sur l’autre ordinateur est placé dans le presse-papiers de cet ordinateur |
| **Envoyer des fichiers** | Les fichiers que vous copiez ou glissez sur cet ordinateur peuvent aller vers l’autre ordinateur |
| **Recevoir des fichiers** | Les fichiers copiés ou glissés sur l’autre ordinateur peuvent arriver sur cet ordinateur |

Pour les modifier sur l’ordinateur principal :

1. Dans la fenêtre de l’ordinateur principal, ouvrez le menu de la vignette de l’ordinateur et choisissez **Détails…**. Les Réglages s’ouvrent avec la ligne de cet ordinateur développée.
2. Désactivez les interrupteurs dont vous ne voulez pas.

![Les quatre interrupteurs de partage d’une connexion dans la fenêtre « Réglages » : deux pour le presse-papiers et deux pour les fichiers, tous activés](/media/window-sharing.en.webp)

Le changement agit aussitôt et est conservé après un redémarrage. Les deux ordinateurs sont vérifiés pour chaque sens : un sens est donc fermé dès que l’un des deux l’a désactivé. Sur un ordinateur contrôlé, les interrupteurs pour l’ordinateur principal sont dans les **Réglages**, sous Connexions entrantes.

Désactiver les interrupteurs du texte laisse la copie de fichiers activée, et inversement. Pour un ordinateur qui ne peut pas recevoir de fichiers, comme un ordinateur Linux, **Envoyer des fichiers** et **Recevoir des fichiers** sont grisés.

## Garder les mots de passe à l’écart

Certaines copies ne doivent jamais quitter l’ordinateur.

- Dans les **Réglages**, sous Confidentialité du presse-papiers, choisissez **Gérer** et sélectionnez les applications dont les copies ne sont jamais partagées, par exemple un gestionnaire de mots de passe. RoamKey regarde quelle application est au premier plan au moment de la copie.
- Sous macOS, les copies qu’une application marque comme masquées sont écartées automatiquement. La plupart des gestionnaires de mots de passe marquent ainsi leurs copies.

![La fenêtre « Confidentialité du presse-papiers » avec deux applications exclues et un sélecteur pour en ajouter une autre](/media/window-clipboard-privacy.en.webp)

La liste est conservée pour chaque ordinateur : définissez-la donc sur chaque ordinateur où vous copiez des mots de passe.

## Pour en savoir plus

- [Synchronisation du presse-papiers](/docs/clipboard-sync/) décrit chaque interrupteur et les clés correspondantes du fichier de configuration.
- [Copier des fichiers](/docs/copying-files/) couvre le glissement de fichiers au-delà du bord de l’écran et les limites sous Windows.
- [Chiffrement](/docs/encryption/) explique comment la connexion entre les ordinateurs est protégée.
