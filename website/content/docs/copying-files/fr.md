---
title: Copier et glisser des fichiers entre ordinateurs Mac et Windows
description: Copiez des fichiers sur un ordinateur et collez-les sur un autre, ou glissez-les au-delà du bord de l’écran. Comment se fait le transfert, où arrivent les fichiers et les limites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur la copie de fichiers, à côté du logo RoamKey sur fond sombre
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copiez des fichiers ou des dossiers dans le Finder sous macOS ou dans l’Explorateur de fichiers sous Windows, passez sur un autre ordinateur et collez. Les fichiers ne sont envoyés qu’au moment du collage. Vous pouvez aussi les glisser au-delà du bord de l’écran. Cela fonctionne entre Mac et ordinateurs Windows. C’est nouveau sous Windows et cela demande davantage de tests, et Linux ne le prend pas encore en charge.

![Deux fichiers copiés sur un Mac apparaissent dans un dossier d’un autre Mac après le collage](/media/files.en.webp)

## Copier et coller

Des fichiers et des dossiers, un ou plusieurs et de n’importe quelle taille, peuvent être collés sur un autre ordinateur. Copier ne fait qu’annoncer la liste des fichiers. Les octets circulent quand vous appuyez sur **⌘V** (macOS) ou **Ctrl+V** (Windows) sur l’ordinateur qui reçoit.

Sous macOS :

1. RoamKey retient le ⌘V et télécharge les fichiers dans `~/Library/Caches/RoamKey/received/`.
2. Il les place dans le presse-papiers sous forme d’URL de fichiers ordinaires, puis transmet le ⌘V à l’application. Le Finder, ou toute application qui accepte les fichiers collés, les copie vers la destination.
3. Si le téléchargement dure plus de 15 secondes, RoamKey ne colle pas automatiquement. Il affiche une notification ; appuyez de nouveau sur ⌘V pour coller.

Windows fonctionne de la même façon avec Ctrl+V. Les fichiers sont téléchargés dans `%LOCALAPPDATA%\RoamKey\Cache\received\`, placés dans le presse-papiers comme liste de fichiers, puis Ctrl+V est transmis au programme.

Un téléchargement de plus de 50 Mo affiche une notification quand il commence. Les échecs affichent aussi une notification et sont écrits dans le journal.

## Les interrupteurs pour les fichiers

La copie de fichiers et leur glissement au-delà du bord de l’écran dépendent de deux interrupteurs pour chaque paire d’ordinateurs : **Envoyer des fichiers** (`file_send`) et **Recevoir des fichiers** (`file_receive`). Ils sont indépendants des interrupteurs du texte du presse-papiers ; voir [Un interrupteur pour chaque sens](/docs/clipboard-sync/#one-switch-for-each-direction).

![Les quatre interrupteurs de partage d’une connexion dans la fenêtre « Réglages » : deux pour le presse-papiers et deux pour les fichiers, tous activés](/media/window-sharing.en.webp)

Les fichiers suivent le même chemin que le texte. Cela inclut un ordinateur principal qui relaie entre deux ordinateurs contrôlés.

## Comment fonctionne le transfert

- **Raccourci.** Seul le simple ⌘V (macOS) ou Ctrl+V (Windows) est retenu. ⌘⇧V, Ctrl+Maj+V et Édition → Coller dans un menu se comportent comme d’habitude.
- **Transport.** Les fichiers passent par TLS sur TCP, sur le même numéro de port que le trafic de saisie UDP (`4252` par défaut). L’ordinateur qui établit la connexion de saisie ouvre aussi la connexion TCP : aucun appairage supplémentaire n’est nécessaire. La connexion est authentifiée avec les mêmes certificats ; le certificat du serveur doit correspondre à celui vu sur la session de saisie en cours.
- **Relais.** Un ordinateur au milieu fait passer les fichiers en flux continu et ne les écrit pas sur son disque.
- **Taille.** Les fichiers sont transmis par morceaux : leur taille n’influe donc pas sur l’utilisation de la mémoire. Les transferts s’exécutent dans leurs propres threads, de sorte que la saisie reste réactive pendant une grosse copie.
- **Fichiers reçus.** Les deux derniers téléchargements restent dans le cache jusqu’à un redémarrage : coller de nouveau les mêmes fichiers fonctionne donc sans second téléchargement.
- **Disponibilité.** L’ordinateur source doit toujours être connecté et détenir toujours les fichiers copiés au moment du collage.

## Quels ordinateurs peuvent participer

macOS et Windows prennent en charge le transfert de fichiers, dans toutes les combinaisons. L’autre ordinateur l’annonce à sa connexion. Linux ne participe ni aux propositions de fichiers ni aux glissements, pas plus qu’un ordinateur Windows dont la version est antérieure à cette fonction. Le clavier, la souris et le presse-papiers de texte fonctionnent comme d’habitude avec eux.

Pour un tel ordinateur, la fenêtre des réglages grise **Envoyer des fichiers** et **Recevoir des fichiers** et indique « L’autre ordinateur ne prend pas encore en charge le transfert de fichiers », ou « Cet ordinateur ne prend pas encore en charge le transfert de fichiers » quand c’est cet ordinateur qui ne le peut pas. Les valeurs des interrupteurs ne changent pas.

Si vous glissez des fichiers vers un ordinateur qui ne peut pas les recevoir, vous obtenez une notification (une notification macOS, ou une bulle de la zone de notification sous Windows). Si un autre ordinateur annonce une copie de fichiers à un ordinateur qui ne peut pas en recevoir, une note apparaît dans la fenêtre des réglages.

## Glisser des fichiers au-delà du bord de l’écran

La copie et le glissement de fichiers sous Windows sont nouveaux et demandent davantage de tests. Attendez-vous à des aspérités, et [signalez ce que vous trouvez](https://github.com/xanto-ai/roamkey/issues).

Sous Windows, sélectionnez des fichiers ou des dossiers dans l’Explorateur de fichiers ou sur le bureau, maintenez le bouton gauche et franchissez le bord d’écran configuré. Une petite icône avec le nom et le nombre suit le pointeur sur l’autre ordinateur. Relâchez au-dessus d’une fenêtre de l’Explorateur de fichiers ou du bureau et les fichiers y sont copiés. Appuyez sur Échap avant de relâcher pour annuler. Les fichiers sources restent où ils sont, et le presse-papiers n’est pas touché.

![Entre deux Mac : un fichier est glissé depuis un dossier au-delà du bord de l’écran et déposé dans un dossier de l’autre ordinateur ; l’original reste en place](/media/drag-file.webp)

Le glissement fonctionne dans les deux sens, entre Windows et macOS et entre deux ordinateurs Windows.

## Déposer dans la fenêtre d’un programme sous Windows

Déposer dans la fenêtre d’un programme, comme une zone de téléversement d’un navigateur ou une fenêtre de conversation, est **expérimental**. RoamKey remet les fichiers une fois qu’ils sont tous arrivés. Gardez la fenêtre et le pointeur là où vous avez relâché, à quelques pixels près. Un nouveau clic, une touche pressée, un défilement, une autre fenêtre au premier plan ou un pointeur éloigné annulent la remise. Sous macOS, le pointeur peut être éloigné après le relâchement ; sous Windows, non.

Après une remise annulée, les fichiers sont conservés dans `%LOCALAPPDATA%\RoamKey\Cache\drops\` et affichés dans l’Explorateur de fichiers. Les dossiers qui s’y trouvent sont nettoyés au bout d’un jour. Il en va de même quand vous relâchez au-dessus de la barre des tâches ou d’un autre endroit qui ne peut pas recevoir de fichiers. On ne peut pas non plus déposer dans les programmes exécutés en administrateur.

## Noms de fichiers et liens sous Windows

- **Noms de fichiers.** Les noms que Windows n’autorise pas sont modifiés à l’arrivée : les caractères interdits deviennent `_`, les noms réservés comme `CON` reçoivent un `_`, les espaces et points en fin de nom sont retirés, et les noms trop longs sont raccourcis. Un nom qui existe déjà reçoit un numéro (`report (1).txt`). Un avis liste ce qui a été renommé. Si le chemin final dépasse 259 caractères, le transfert échoue et le dit.
- **Les liens symboliques** et les jonctions ne sont pas transférés. Un dossier glissé qui contient un lien n’est pas transféré du tout, et un avis en donne la raison. Au collage, les liens sont laissés de côté et le reste arrive avec un avis.

## Limites sous Windows

- **Les avis ont besoin de la fenêtre ou de l’icône de la zone de notification.** Les avis Windows sont des bulles de la zone de notification affichées par l’application RoamKey. Quand seul le service en arrière-plan tourne (`roamkey daemon`), ils ne s’affichent pas ; le journal indique seulement qu’un avis n’a pas été affiché, sans son texte.
- **Accès contrôlé aux dossiers.** Si *l’accès contrôlé aux dossiers* de Sécurité Windows est activé (il est désactivé par défaut), Windows peut empêcher RoamKey d’écrire sur le Bureau ou dans Documents et afficher sa propre demande. Cela n’a pas été testé.
- **Onglets de l’Explorateur de fichiers et lieux spéciaux.** Déposer dans une fenêtre de l’Explorateur de fichiers à onglets (Windows 11) ne fonctionne que lorsque RoamKey peut déterminer quel onglet est sous le pointeur. S’il ne le peut pas, ou si la fenêtre affiche Accueil, Ce PC, une bibliothèque, la Corbeille, des résultats de recherche ou l’intérieur d’un zip, les fichiers vont dans le dossier de réception (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) et sont affichés dans l’Explorateur de fichiers. Relâchez au-dessus de l’icône d’un sous-dossier et les fichiers vont dans le dossier affiché par la fenêtre, non dans le sous-dossier. Les icônes déposées sur le bureau sont placées par Windows, non à l’endroit du pointeur.
- **Les gros dépôts** affichent l’avis de « réception » une fois 50 Mo arrivés, sans la taille totale.

## Limites sur tous les systèmes

- **Pas à côté de l’ordinateur principal.** Faire glisser des fichiers d’un ordinateur contrôlé qui n’est pas à côté de l’ordinateur principal vers l’ordinateur principal n’est pas pris en charge, car le pointeur devrait passer par un autre ordinateur contrôlé. Copiez et collez plutôt. Deux autres limites du glissement sont dans [Disposer vos ordinateurs](/docs/arranging-computers/#limits).
- **Premières données lentes.** Un transfert qui ne reçoit rien pendant 30 secondes est considéré comme une connexion perdue ; cela vaut aussi entre Mac. Les premières données d’un transfert peuvent prendre jusqu’à 2 minutes, pour laisser au système le temps de demander l’accès. Les fichiers qui n’existent que dans le cloud (OneDrive, iCloud) et que le système met plus longtemps que cela à télécharger peuvent être signalés comme une connexion perdue.
- **Texte.** Les limites du texte du presse-papiers sont dans [Comment fonctionne la synchronisation du presse-papiers](/docs/clipboard-sync/#limits).
