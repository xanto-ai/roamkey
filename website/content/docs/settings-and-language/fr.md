---
title: Les réglages de RoamKey et comment changer la langue
description: Où se trouve chaque réglage dans la fenêtre Réglages, comment faire passer l’interface d’une de ses 18 langues à une autre, et ce que les traductions ne couvrent pas.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur les réglages et la langue, à côté du logo RoamKey sur fond sombre
product: 0.19.0
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Ouvrez les **Réglages** avec le bouton Réglages de la barre d’en-tête de la fenêtre de RoamKey. Les réglages sont classés en neuf groupes, de l’état et de Général jusqu’à À propos. Pour changer la langue, choisissez-en une sous **Réglages › Général › Langue** : l’interface change aussitôt, sans redémarrage, et le choix est mémorisé.

## Les groupes dans les Réglages

![Le groupe « Général » de la fenêtre « Réglages » : langue, nom d’hôte et port, empreinte du certificat et « Lancer à l’ouverture de session »](/media/window-general.en.webp)

La longue page de réglages des versions précédentes est désormais la fenêtre **Réglages**. Tout y est encore, dans ces groupes :

| Groupe | Contenu |
| --- | --- |
| État de la lecture et de l’exécution des saisies | Si la lecture et l’exécution des saisies sont activées, avec **Réactiver** |
| Général | **Langue**, nom d’hôte et port, empreinte du certificat, **Lancer à l’ouverture de session** |
| Libération automatique (connexions sortantes) | Seuil de libération |
| Connexions sortantes | **Ajouter** (par adresse IP), et une ligne par connexion avec ses propres options : partage du presse-papiers et des fichiers, Commande comme Contrôle, touche modificatrice de passage exigée, adresse de connexion |
| Connexions entrantes | **Autoriser**, la liste des ordinateurs autorisés, **Demander avant de rejoindre un ordinateur principal** |
| Découverte du réseau | Découverte mDNS |
| Confidentialité du presse-papiers | Applications exclues |
| Raccourci de libération | La combinaison de touches qui libère la souris |
| À propos | Version, date de compilation, code source |

Choisir **Détails…** sur une vignette de la zone de disposition ouvre les **Réglages** avec la ligne de cet ordinateur développée.

Ces pages expliquent les options : [Ajouter un ordinateur](/docs/adding-a-computer/) pour **Ajouter** et **Autoriser**, [Qui peut contrôler un ordinateur](/docs/who-may-control/) pour **Demander avant de rejoindre un ordinateur principal**, [Comment fonctionne la synchronisation du presse-papiers](/docs/clipboard-sync/) pour le partage et les applications exclues, et [Le fichier de configuration](/docs/configuration/) pour les options d’une connexion.

## Changer la langue

![La fenêtre de l’ordinateur principal qui passe d’une langue à l’autre, puis au mode sombre](/media/languages.webp)

L’interface est disponible en 18 langues. Chacune figure dans le sélecteur de langue sous son propre nom :

English, 简体中文 (chinois simplifié), 繁體中文 (chinois traditionnel), Español (espagnol), العربية (arabe), Bahasa Indonesia (indonésien), Português (Brasil) (portugais, Brésil), Français (français), 日本語 (japonais), Русский (russe), Deutsch (allemand), Italiano (italien), Nederlands (néerlandais), Polski (polonais), Türkçe (turc), Tiếng Việt (vietnamien), 한국어 (coréen) et हिन्दी (hindi).

La première entrée du sélecteur, **Identique au système**, est la valeur par défaut.

Le choix est enregistré sous la clé `ui_language` dans `config.toml`, et les notifications envoyées par RoamKey utilisent la même langue. La sortie en ligne de commande et le journal restent en anglais.

L’arabe s’affiche de droite à gauche. La zone de disposition n’est pas inversée : un ordinateur situé à droite reste dessiné à droite, de sorte que les vraies directions restent correctes.

## Comment Identique au système choisit

RoamKey parcourt la liste des langues préférées du système et utilise la première qu’il possède. S’il n’en a aucune, il utilise l’anglais. Les variantes régionales renvoient à la langue dont elles dépendent, et chaque langue n’a qu’une seule traduction :

- Le portugais du Portugal affiche le portugais brésilien. L’espagnol de n’importe quelle région affiche l’unique traduction espagnole.
- Le chinois en écriture traditionnelle, ou de Taïwan, de Hong Kong ou de Macao, affiche le chinois traditionnel. Tout autre chinois affiche le chinois simplifié.
- Avec les langues du système suédois, puis allemand, l’interface est en allemand.

## Limites connues

- Quelques textes viennent de GTK et de libadwaita et ne suivent pas la langue choisie dans RoamKey : le menu contextuel des champs de texte (Couper, Copier, Coller, Tout sélectionner, Insérer un émoji), l’indication « Rechercher » dans la liste des applications, l’infobulle du bouton de fermeture des avis, et les noms de boutons lus par les lecteurs d’écran.
- Une langue n’est proposée que si l’ordinateur possède des polices capables de l’afficher. Cela est vérifié pour le chinois, le japonais, le coréen, le russe, l’arabe et l’hindi. Si la langue du système en manque, RoamKey utilise l’anglais.
- Le texte des demandes d’autorisation de macOS suit la langue du système, non la langue choisie dans RoamKey.
- L’entrée de bureau Linux et les informations des centres de logiciels gardent leurs langues actuelles (anglais, allemand et chinois simplifié).
- Les traductions ont été produites par une IA et n’ont pas été relues par des locuteurs natifs. Les vérifications automatiques couvrent les traductions manquantes, la cohérence des termes et les textes coupés, non le naturel d’une phrase. Les corrections sont les bienvenues.
