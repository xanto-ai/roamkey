---
title: "RoamKey en 18 langues : l’interface et le site web"
description: Les 18 langues de RoamKey et de son site, comment la langue est choisie, comment les traductions ont été faites et comment signaler une erreur dans l’une d’elles.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cet article à côté du logo RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

L’interface de RoamKey existe en 18 langues, et ce site aussi. Cet article les liste, explique comment la langue est choisie dans l’application et sur le site, et dit clairement comment les traductions ont été faites : par une IA, sans relecture par des locuteurs natifs. Si vous trouvez une erreur, dites-le-nous ; la dernière section explique comment.

## Les langues

English, 简体中文 (chinois simplifié), 繁體中文 (chinois traditionnel), Español (espagnol), العربية (arabe), Bahasa Indonesia (indonésien), Português (Brasil) (portugais brésilien), Français (français), 日本語 (japonais), Русский (russe), Deutsch (allemand), Italiano (italien), Nederlands (néerlandais), Polski (polonais), Türkçe (turc), Tiếng Việt (vietnamien), 한국어 (coréen) et हिन्दी (hindi).

![La fenêtre de l’ordinateur principal qui passe d’une langue à l’autre, puis au mode sombre](/media/languages.webp)

## Comment l’application choisit

Par défaut, l’application suit le système. Le réglage s’appelle **Identique au système**. RoamKey parcourt la liste des langues préférées du système et utilise la première qu’il prend en charge. S’il n’en prend aucune en charge, il utilise l’anglais.

Chaque langue n’a qu’une traduction : les variantes régionales la partagent.

- Le portugais du Portugal affiche le portugais brésilien. L’espagnol de n’importe quelle région affiche l’unique traduction espagnole.
- Le chinois en écriture traditionnelle, ou de Taïwan, de Hong Kong ou de Macao, affiche le chinois traditionnel. Tout autre chinois affiche le chinois simplifié.
- Si le système liste le suédois en premier et l’allemand en second, l’interface est en allemand.

Pour choisir vous-même, ouvrez les **Réglages**, allez à Général et changez **Langue**. L’interface change aussitôt, sans redémarrage, et le choix est mémorisé. Les notifications de RoamKey utilisent la même langue. La sortie de la ligne de commande et le journal restent en anglais.

![Le groupe « Général » de la fenêtre « Réglages » : langue, nom d’hôte et port, empreinte du certificat et « Lancer à l’ouverture de session »](/media/window-general.en.webp)

L’arabe s’affiche de droite à gauche. La zone de disposition n’est pas inversée : un ordinateur situé à droite de votre bureau reste dessiné à droite.

## Comment le site choisit

Les pages de ce site existent dans les 18 langues, chacune à sa propre adresse. Le site ne vous envoie pas de lui-même vers une autre langue. Si vous ouvrez une page en anglais et que votre navigateur préfère l’une des autres langues, un petit avis indique que la page est disponible dans votre langue et renvoie vers elle. Vous pouvez fermer l’avis, et votre navigateur s’en souvient. Le menu des langues en haut de chaque page permet de changer à tout moment.

Les articles traduits sont conçus pour employer les mêmes mots que l’interface. Un bouton qui s’appelle **Discover** dans l’application en anglais doit avoir, dans un article en allemand, le nom qu’il a dans l’application en allemand.

## Comment les traductions ont été faites

Les traductions de l’interface et du site ont été produites par une IA. Elles n’ont pas été relues par des locuteurs natifs. Pour l’application, des vérifications automatiques s’assurent qu’aucun texte ne manque, que les termes sont employés de façon cohérente et qu’aucun texte n’est coupé. Elles ne peuvent pas dire si une phrase est naturelle.

Une phrase peut donc sembler raide, ou employer un mot qu’un locuteur natif ne choisirait pas. Quand une page traduite de ce site diffère de la page anglaise, c’est la page anglaise qui fait foi.

## Ce qui reste non traduit

- Quelques textes de l’application viennent de la boîte à outils d’interface, non de RoamKey, et ne suivent pas la langue choisie dans RoamKey : par exemple le menu des champs de texte avec Couper, Copier et Coller, et les noms de boutons que lisent les lecteurs d’écran.
- Les demandes d’autorisation de macOS suivent la langue du système.
- Une langue n’est proposée que si l’ordinateur possède des polices capables de l’afficher. Cela est vérifié pour le chinois, le japonais, le coréen, le russe, l’arabe et l’hindi.
- Sous Linux, l’entrée de bureau n’existe qu’en anglais, en allemand et en chinois simplifié.

## Signaler une erreur

Les corrections sont les bienvenues.

- Sur ce site, chaque page traduite a un lien en bas : « Une erreur dans la traduction ? Dites-le-nous ». Les articles ont un lien semblable sous le texte.
- Pour l’application, [ouvrez un ticket sur GitHub](https://github.com/xanto-ai/roamkey/issues).

Les deux mènent au suivi des tickets sur GitHub. Indiquez de quelle langue il s’agit, où le texte apparaît et ce qu’il devrait dire à la place.

Le réglage de la langue et le reste de la fenêtre Réglages sont décrits dans [Réglages et langue](/docs/settings-and-language/).
