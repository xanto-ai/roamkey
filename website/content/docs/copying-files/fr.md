---
title: Copier et glisser des fichiers entre ordinateurs Mac et Windows
description: Copiez des fichiers sur un ordinateur et collez-les sur un autre, ou glissez-les au-delà du bord de l’écran. Comment se fait le transfert, où arrivent les fichiers et les limites.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Le titre de cette page sur la copie de fichiers, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copiez des fichiers ou des dossiers dans le Finder sous macOS ou dans l’Explorateur de fichiers sous Windows, passez sur un autre ordinateur et collez. Les fichiers ne sont envoyés qu’au moment du collage. Vous pouvez aussi les glisser au-delà du bord de l’écran. Cela fonctionne entre Mac et ordinateurs Windows. C’est nouveau sous Windows et cela demande davantage de tests, et Linux ne le prend pas encore en charge.

![Deux fichiers copiés sur un Mac apparaissent dans un dossier d’un autre Mac après le collage](/media/files.en.webp)

## Copier et coller

Des fichiers et des dossiers, un ou plusieurs et de n’importe quelle taille, peuvent être collés sur un autre ordinateur. Copier ne fait qu’annoncer la liste des fichiers. Les octets circulent quand vous appuyez sur **⌘V** (macOS) ou **Ctrl+V** (Windows) sur l’ordinateur qui reçoit.

Sous macOS, appuyez une fois sur ⌘V dans une fenêtre du Finder ou sur le bureau et passez à autre chose. RoamKey demande au Finder quel dossier est ouvert à ce moment-là, télécharge en arrière-plan et y place les fichiers, quel que soit le temps nécessaire. La première fois, macOS demande si RoamKey peut contrôler le Finder. Si vous ne l’autorisez pas, le collage dans le Finder fonctionne comme dans les autres applications, décrit ci-dessous, sauf que cette première fois vous appuyez une fois de plus sur ⌘V. Vous pouvez le changer plus tard dans Réglages Système → Confidentialité et sécurité → Automatisation. Une fenêtre du Finder qui ne montre pas un vrai dossier, comme Récents, des résultats de recherche ou un tag, ne peut pas recevoir directement les fichiers : le collage y fonctionne aussi comme dans les autres applications.

Dans toute autre application sous macOS :

1. RoamKey retient le ⌘V et télécharge les fichiers dans `~/Library/Caches/RoamKey/received/`.
2. Il les place dans le presse-papiers sous forme d’URL de fichiers ordinaires, puis transmet le ⌘V à l’application.
3. Si le téléchargement dure plus de 15 secondes, RoamKey ne colle pas automatiquement, car vous faites peut-être déjà autre chose. Il vous prévient quand les fichiers sont prêts ; appuyez de nouveau sur ⌘V pour coller.

Windows fonctionne de la même façon avec Ctrl+V. Les fichiers sont téléchargés dans `%LOCALAPPDATA%\RoamKey\Cache\received\`, placés dans le presse-papiers comme liste de fichiers, puis Ctrl+V est transmis au programme.

Sous Windows, un téléchargement de plus de 50 Mo affiche un avis quand il commence, et un échec aussi. Sous macOS, une petite fenêtre montre les deux ; elle est décrite dans la section suivante. Les échecs sont aussi écrits dans le journal.

## La fenêtre de transfert sur un Mac

Un transfert qui dure plus d’une seconde s’affiche dans une petite fenêtre en haut à droite de l’écran du Mac qui reçoit : ce qui arrive, de quel ordinateur, la quantité déjà reçue et un bouton pour annuler. Plusieurs transferts peuvent se dérouler en même temps, chacun sur sa propre ligne ; cinq lignes au plus sont affichées, les transferts en cours d’abord. La fenêtre indique où sont allés les fichiers et disparaît au bout de quelques secondes ; un échec reste affiché jusqu’à ce que vous le fermiez. Elle appartient à RoamKey lui-même : elle ne dépend donc pas des réglages de notifications du Mac.

![La petite fenêtre dans le coin d’un Mac : un transfert en cours avec sa barre de progression, et un autre terminé](/media/window-transfer.en.webp)

Il n’y a jamais une moitié de fichier dans le dossier. Les fichiers sont d’abord rassemblés dans le cache de RoamKey, puis seulement déplacés dans le dossier : un transfert annulé ou interrompu n’y laisse donc rien. Si le dossier est supprimé ou renommé entre-temps, ou si son disque est plein ou débranché, les fichiers sont conservés un jour dans `~/Library/Caches/RoamKey/drops/`, et la fenêtre l’indique. Pour un dossier situé sur un autre disque, le disque de démarrage doit lui aussi avoir assez d’espace libre, et les fichiers sont copiés une fois de plus à la fin.

## Les interrupteurs pour les fichiers

La copie de fichiers et leur glissement au-delà du bord de l’écran dépendent de deux interrupteurs pour chaque paire d’ordinateurs : **Envoyer des fichiers** (`file_send`) et **Recevoir des fichiers** (`file_receive`). Ils sont indépendants des interrupteurs du texte du presse-papiers ; voir [Un interrupteur pour chaque sens](/docs/clipboard-sync/#one-switch-for-each-direction).

![Les quatre interrupteurs de partage d’une connexion dans la fenêtre « Réglages » : deux pour le presse-papiers et deux pour les fichiers, tous activés](/media/window-sharing.en.webp)

Les fichiers suivent le même chemin que le texte. Cela inclut un ordinateur principal qui relaie entre deux ordinateurs contrôlés.

## Comment fonctionne le transfert

- **Raccourci.** Seul le simple ⌘V (macOS) ou Ctrl+V (Windows) est retenu. ⌘⇧V, Ctrl+Maj+V et Édition → Coller dans un menu se comportent comme d’habitude.
- **Transport.** Les fichiers passent par TLS sur TCP, sur le même numéro de port que le trafic de saisie UDP (`4252` par défaut). L’ordinateur qui établit la connexion de saisie ouvre aussi la connexion TCP : aucun appairage supplémentaire n’est nécessaire. La connexion est authentifiée avec les mêmes certificats ; le certificat du serveur doit correspondre à celui vu sur la session de saisie en cours.
- **Relais.** Un ordinateur au milieu fait passer les fichiers en flux continu et ne les écrit pas sur son disque.
- **Taille.** Les fichiers sont transmis par morceaux : leur taille n’influe donc pas sur l’utilisation de la mémoire. Les transferts s’exécutent dans leurs propres threads, de sorte que la saisie reste réactive pendant une grosse copie.
- **Fichiers reçus.** Les deux derniers téléchargements restent dans le cache jusqu’à un redémarrage : coller de nouveau les mêmes fichiers fonctionne donc sans second téléchargement. Coller dans le Finder sous macOS ne laisse rien dans le cache et télécharge de nouveau la fois suivante.
- **Disponibilité.** L’ordinateur source doit toujours être connecté et détenir toujours les fichiers copiés au moment du collage.

## Quels ordinateurs peuvent participer

macOS et Windows prennent en charge le transfert de fichiers, dans toutes les combinaisons. L’autre ordinateur l’annonce à sa connexion. Linux ne participe ni aux propositions de fichiers ni aux glissements, pas plus qu’un ordinateur Windows dont la version est antérieure à cette fonction. Le clavier, la souris et le presse-papiers de texte fonctionnent comme d’habitude avec eux.

Pour un tel ordinateur, la fenêtre des réglages grise **Envoyer des fichiers** et **Recevoir des fichiers** et indique « L’autre ordinateur ne prend pas encore en charge le transfert de fichiers », ou « Cet ordinateur ne prend pas encore en charge le transfert de fichiers » quand c’est cet ordinateur qui ne le peut pas. Les valeurs des interrupteurs ne changent pas.

Si vous glissez des fichiers vers un ordinateur qui ne peut pas les recevoir, vous obtenez une notification (une notification macOS, ou une bulle de la zone de notification sous Windows). Si un autre ordinateur annonce une copie de fichiers à un ordinateur qui ne peut pas en recevoir, une note apparaît dans la fenêtre des réglages.

## Glisser des fichiers au-delà du bord de l’écran

La copie et le glissement de fichiers sous Windows sont nouveaux. Le transfert lui-même a été testé entre un Mac et un ordinateur Windows, mais la copie, le glissement et le collage n’ont pas encore été testés du début à la fin sur un vrai bureau Windows. Attendez-vous à des aspérités, et [signalez ce que vous trouvez](https://github.com/xanto-ai/roamkey/issues).

Sous Windows, sélectionnez des fichiers ou des dossiers dans l’Explorateur de fichiers ou sur le bureau, maintenez le bouton gauche et franchissez le bord d’écran configuré. Une petite icône avec le nom et le nombre suit le pointeur sur l’autre ordinateur. Relâchez au-dessus d’une fenêtre de l’Explorateur de fichiers ou du bureau et les fichiers y sont copiés. Appuyez sur Échap avant de relâcher pour annuler. Les fichiers sources restent où ils sont, et le presse-papiers n’est pas touché.

Sur un Mac, le glissement fonctionne de la même façon. Relâchez au-dessus d’une fenêtre du Finder, d’une icône de dossier ou du bureau et passez à autre chose. Cliquer, taper, faire défiler, changer d’application ou fermer la fenêtre n’a pas d’importance : les fichiers y apparaissent une fois complets. Un nom qui existe déjà reçoit un numéro. Une fenêtre du Finder qui ne montre pas un vrai dossier, comme Récents, des résultats de recherche ou un tag, ne peut pas recevoir de dépôt : les fichiers restent alors un jour dans le dossier de réception (`~/Library/Caches/RoamKey/drops/`).

![Des fichiers sont déposés dans un dossier, le travail continue ailleurs, et les fichiers apparaissent dans le dossier une fois complets](/media/files-background.webp)

Le glissement fonctionne dans les deux sens, entre Windows et macOS et entre deux ordinateurs Windows.

![Entre deux Mac : un fichier est glissé depuis un dossier au-delà du bord de l’écran et déposé dans un dossier de l’autre ordinateur ; l’original reste en place](/media/drag-file.webp)

## Déposer dans la fenêtre d’un programme

Déposer dans la fenêtre d’un programme, comme une zone de téléversement d’un navigateur ou une fenêtre de conversation, est **expérimental**, sous macOS comme sous Windows. Le programme a besoin des fichiers complets : RoamKey les remet donc une fois qu’ils sont tous arrivés. Un nouveau clic, une touche pressée ou un défilement avant ce moment annule la remise. Sous Windows, une autre fenêtre au premier plan ou un pointeur éloigné de plus de quelques pixels l’annule aussi : gardez donc la fenêtre et le pointeur là où vous avez relâché. Sous macOS, le pointeur peut être éloigné après le relâchement, mais l’endroit où vous avez relâché doit rester visible : si une autre fenêtre le recouvre au moment où les fichiers sont arrivés, la remise est annulée aussi.

Après une remise annulée, les fichiers sont conservés un jour. Sous macOS, ils sont dans `~/Library/Caches/RoamKey/drops/`, et la fenêtre de transfert propose de les afficher dans le Finder. Sous Windows, ils sont dans `%LOCALAPPDATA%\RoamKey\Cache\drops\` et affichés dans l’Explorateur de fichiers. Sous Windows, il en va de même quand vous relâchez au-dessus de la barre des tâches ou d’un autre endroit qui ne peut pas recevoir de fichiers. On ne peut pas non plus déposer dans les programmes exécutés en administrateur.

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
