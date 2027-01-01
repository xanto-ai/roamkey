---
title: Installer RoamKey sous macOS, Windows et Linux, et le mettre à jour
description: Installez RoamKey avec l’installateur macOS ou Windows, ou sous Linux, réglez les autorisations et le pare-feu, lancez-le à l’ouverture de session et mettez-le à jour depuis d’anciennes versions.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Le titre de cette page sur l’installation et la mise à jour, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Récupérez l’installateur pour macOS ou Windows sur la [page de téléchargement](/download/) et lancez-le. Sous Linux, il n’existe pas encore de paquet : vous compilez RoamKey depuis les sources. RoamKey ne se met pas à jour tout seul : pour mettre à jour, quittez-le et installez la nouvelle version par-dessus l’ancienne, sur chaque ordinateur. Les réglages, les connexions et les autorisations sont conservés.

## macOS

1. Téléchargez le fichier `.dmg`. Il exige Apple silicon et macOS 15 ou ultérieur. Sur un Mac Intel, [compilez depuis les sources](/docs/building-from-source/).
2. Ouvrez le `.dmg` et faites glisser `RoamKey.app` dans `Applications`.
3. Lancez l’application. Les versions publiées sont signées avec un Developer ID et notarisées par Apple : macOS ouvre donc l’application sans l’avertissement qu’il affiche pour les applications de développeurs non identifiés.
4. Accordez les autorisations système dont RoamKey a besoin. Tant que « Accessibilité » n’est pas autorisée, une fenêtre **Configurer RoamKey** s’ouvre. Elle liste Accessibilité et Surveillance de l’entrée avec leur état actuel et un bouton **Ouvrir Réglages Système** pour chacune, qui mène au volet correspondant des Réglages Système. La fenêtre s’actualise d’elle-même, et une fois que tout est autorisé, RoamKey redémarre de lui-même.

![La fenêtre de configuration sur un Mac avec les deux autorisations que RoamKey demande, « Accessibilité » et « Surveillance de l’entrée », toutes deux encore non autorisées](/media/window-permissions.en.webp)

À propos des autorisations :

- Si Accessibilité est activée mais que Surveillance de l’entrée indique encore « Non autorisée » au bout d’une dizaine de secondes, la fenêtre propose un bouton **Redémarrer RoamKey**. Accessibilité seule suffit au fonctionnement de RoamKey.
- Fermer la fenêtre trop tôt n’est pas grave. Le lancement suivant vérifie de nouveau et affiche de nouveau la fenêtre tant que Accessibilité manque.
- La première fois que vous collez dans le Finder des fichiers copiés sur un autre ordinateur, macOS demande aussi si RoamKey peut contrôler le Finder ; voir [Copier et glisser des fichiers](/docs/copying-files/#copy-and-paste).
- Une version de développement, qui ne s’exécute pas depuis un paquet `.app`, vous demande de la quitter et de la rouvrir au lieu de redémarrer d’elle-même.

L’application installée fonctionne comme une application de la barre des menus et ne garde pas d’icône visible dans le Dock. Utilisez l’élément de la barre des menus pour ouvrir la fenêtre de RoamKey ou pour quitter RoamKey.

### Économiseur d’écran et Mac verrouillé

Tant que ce Mac contrôle un autre ordinateur, RoamKey empêche macOS de lancer l’économiseur d’écran d’inactivité ou d’éteindre l’écran. Cela prend fin dès que le curseur revient sur ce Mac.

Si le Mac se verrouille malgré tout après la mise en veille ou la déconnexion d’un ordinateur contrôlé, RoamKey libère la capture et affiche sur cet ordinateur l’état de récupération confirmé. Utilisez le clavier physiquement branché au Mac : Maj est une touche de réveil sans danger. Attendez ensuite l’état, et tapez le mot de passe du Mac seulement tant que l’autre ordinateur indique encore **Mac verrouillé**. La boîte de dialogue n’a pas de champ de mot de passe, et RoamKey ne lit ni ne transporte jamais le mot de passe. Si l’état devient **État du Mac indisponible**, basculez l’écran sur le Mac, ou utilisez plutôt Touch ID, l’Apple Watch ou votre commutateur matériel de saisie.

## Windows

1. Téléchargez le fichier `-setup.exe` et lancez-le. Il exige Windows 10 ou ultérieur en 64 bits, s’installe pour l’utilisateur courant dans `%LOCALAPPDATA%\Programs\RoamKey` et ne demande aucun droit d’administrateur.
2. Lancez RoamKey depuis la dernière page de l’installateur ou depuis le menu Démarrer.

Lancer un installateur plus récent remplace la version installée et ferme d’abord RoamKey. La désinstallation conserve vos réglages.

**Zone de notification.** Fermer la fenêtre de RoamKey ne quitte pas RoamKey. Elle se masque dans la zone de notification (la « barre d’état système ») et continue de partager la saisie.

- Un clic gauche sur l’icône affiche ou masque la fenêtre de RoamKey.
- Un clic droit propose **Ouvrir RoamKey** et **Quitter RoamKey**. Quitter depuis ce menu est la seule chose qui arrête le partage de la saisie.
- Windows 11 place par défaut les nouvelles icônes dans le menu de débordement (le chevron `^`). Faites glisser l’icône de RoamKey hors de ce menu vers la barre des tâches pour la garder visible, ou trouvez-la sous Paramètres → Personnalisation → Barre des tâches → Autres icônes de la barre d’état système.

**Pare-feu Windows.** Quand RoamKey démarre et que le pare-feu n’a pas encore de règle pour ce programme, il demande une seule fois une confirmation d’administrateur et ajoute une règle entrante qui autorise `roamkey.exe` en TCP et en UDP. Si vous refusez, RoamKey ne le redemande pas. Exécutez `roamkey firewall` depuis une invite avec élévation pour ajouter la règle plus tard ; `roamkey firewall --remove` la supprime, et `--dry-run` affiche les commandes.

**Démarrage avec Windows.** RoamKey s’enregistre pour démarrer à l’ouverture de session ; il n’y a rien à configurer à la main. Voir [Lancer à l’ouverture de session](#launch-at-login).

## Linux

RoamKey n’est pas encore empaqueté dans les dépôts des distributions (Arch, Fedora, nixpkgs). Compilez-le depuis les sources, ou utilisez le flake Nix, décrit dans le [README du flake](https://github.com/xanto-ai/roamkey/blob/v0.19.5/nix/README.md). Les étapes sont dans [Compiler RoamKey depuis les sources](/docs/building-from-source/).

Après la compilation, les commandes facultatives ci-dessous installent le programme, l’icône de l’application, l’entrée de bureau et une règle pour firewalld. La règle ne couvre que l’UDP ; pour les longs textes, autorisez aussi vous-même le même numéro de port en TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Lancer à l’ouverture de session

RoamKey démarre en arrière-plan à l’ouverture de session : une machine qui est seulement contrôlée est donc prête après un redémarrage sans que personne n’ouvre l’application. Il démarre avec `--hidden` : pas de fenêtre principale, seulement l’icône de la barre des menus ou de la zone de notification. Sous macOS, la fenêtre **Configurer RoamKey** apparaît quand même si une autorisation système manque.

C’est activé par défaut. Désactivez-le avec **Lancer à l’ouverture de session** dans la section Général de la fenêtre des réglages, ou avec `launch_at_login = false` dans `config.toml`. À chaque démarrage, le service en arrière-plan compare l’élément d’ouverture de session avec le réglage et le chemin actuel du programme, et corrige l’élément si l’application a été déplacée.

![Le groupe « Général » de la fenêtre « Réglages » : langue, nom d’hôte et port, empreinte du certificat et « Lancer à l’ouverture de session »](/media/window-general.en.webp)

| Système | Où se trouve l’élément d’ouverture de session |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, qui ouvre le paquet `.app` avec `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Valeur `RoamKey` sous `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, qui exécute `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (par défaut `~/.config/autostart/`), qui exécute `roamkey --hidden` |

Limites :

- La version Flatpak ne s’enregistre pas pour démarrer à l’ouverture de session, car le bac à sable cache à l’environnement de bureau son répertoire de configuration et le chemin du programme. Utilisez les réglages de démarrage automatique de votre environnement de bureau si vous le souhaitez.
- Si vous définissez `launch_at_login` à `false` dans `config.toml` à la main, l’élément d’ouverture de session n’est retiré qu’au prochain démarrage de RoamKey. L’interrupteur de la fenêtre des réglages prend effet immédiatement.
- Sous Windows, quand le chemin du programme contient des caractères non ASCII (par exemple un nom d’utilisateur chinois), RoamKey ne peut pas lire de façon fiable la sortie de `reg` et de `netsh`. Il réécrit alors l’élément d’ouverture de session à chaque démarrage, et la demande unique du pare-feu peut réapparaître alors que la règle existe. Tout continue de fonctionner.
- Une version lancée depuis une copie des sources (un chemin de programme sous un répertoire `target`, ou, sous macOS, n’importe où hors d’un paquet `.app`) n’est jamais enregistrée.

`--hidden` fonctionne à tout lancement (`roamkey --hidden`), et la variable d’environnement `ROAMKEY_HIDDEN` a le même effet. Sous Windows, si l’icône de la zone de notification ne peut pas être créée, la fenêtre principale s’affiche malgré tout, afin que l’application reste accessible. Le service en arrière-plan ignore l’option.

## Mise à jour vers une nouvelle version

RoamKey ne se met pas à jour tout seul. Quittez-le, installez la nouvelle version par-dessus l’ancienne et faites de même sur vos autres ordinateurs. Utilisez la même version sur tous les ordinateurs.

### Depuis une version avec des connexions configurées à la main

Les connexions et les autorisations que vous avez déjà continuent de fonctionner, et rien n’est à reconfigurer. RoamKey choisit l’écran d’après le contenu de la configuration :

- Un ordinateur avec des connexions sortantes s’ouvre comme **ordinateur principal**, même s’il a aussi des ordinateurs entrants autorisés.
- Un ordinateur avec seulement des autorisations entrantes s’ouvre comme **contrôlé**.
- Un ordinateur sans l’un ni l’autre s’ouvre sur l’écran d’accueil.

Un ordinateur autorisé compte comme un ordinateur principal auquel cet ordinateur appartient déjà : il se reconnecte sans rien demander, et tout autre ordinateur principal doit d’abord vous demander. Quand un tel ordinateur principal apparaît, se connecte et s’annonce comme ordinateur principal, RoamKey l’enregistre comme l’ordinateur principal de cet ordinateur.

Un ordinateur principal maintient désormais activement une connexion avec chaque connexion activée, y compris celles que vous avez ajoutées à la main. Auparavant, la connexion s’établissait quand le pointeur passait pour la première fois de ce côté. Chaque vignette affiche donc un état connecté ou hors ligne exact. Un ordinateur qui n’est pas l’ordinateur principal se comporte comme avant.

Revenir à une version plus ancienne est possible. La version plus ancienne ignore les nouvelles clés de configuration et lit le fichier comme d’habitude, mais dès qu’elle enregistre la configuration, elle les abandonne. Si vous mettez ensuite de nouveau à jour, le rôle est recalculé d’après le contenu, et les empreintes enregistrées sur les connexions sont réapprises. Les clés sont décrites dans [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md).

### Depuis une version sans zone de disposition

Rien n’est à reconfigurer. La première fois qu’un ordinateur principal démarre, RoamKey construit la disposition à partir de l’existant : l’ordinateur principal est au milieu, et chaque connexion va dans la cellule du côté qu’elle avait (`position`). Si deux connexions avaient le même côté, la seconde est placée automatiquement. La disposition est enregistrée aussitôt.

Les connexions qui existent déjà comptent comme ajoutées : elles se connectent donc sans que vous ayez à les faire glisser. Les ordinateurs que vous aviez écartés sans les ajouter font de nouveau l’objet d’une question, une seule fois, car ce choix n’était conservé que pendant l’exécution de RoamKey.

RoamKey continue d’écrire `position` comme le côté voisin de l’ordinateur principal, et la laisse inchangée pour un ordinateur qui n’est pas à côté de l’ordinateur principal. Une version sans la zone de disposition retrouve donc encore les ordinateurs qui touchent l’ordinateur principal sur les côtés où ils étaient. Revenir à une telle version a ces conséquences :

- Les ordinateurs qui ne touchent pas l’ordinateur principal ne peuvent pas y être placés. Chacun apparaît du côté où il touchait l’ordinateur principal pour la dernière fois, éventuellement par-dessus un autre ordinateur, et un seul de deux ordinateurs du même côté est activé.
- La table `[arrangement]` et les autres nouvelles clés sont ignorées, et perdues dès que la version plus ancienne enregistre la configuration. Quand vous mettez de nouveau à jour, la disposition est reconstruite d’après `position` comme ci-dessus : les ordinateurs plus éloignés doivent donc être déplacés de nouveau.
- Si vous revenez à une version qui posait la question des nouveaux ordinateurs avec **Autoriser** et **Ignorer** mais n’avait pas la zone de disposition, les ordinateurs que vous aviez écartés font de nouveau l’objet d’une question après un redémarrage. Les ordinateurs arrivés lors d’un changement d’ordinateur principal et qui ne s’étaient pas encore connectés y affichent « Attend votre autorisation ».

## Mise à jour depuis Mousehop

RoamKey et Mousehop utilisent des identifiants de protocole différents et ne peuvent pas se connecter l’un à l’autre. Remplacez Mousehop par RoamKey sur tous vos ordinateurs en même temps.

RoamKey conserve ses réglages dans `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` sous Windows). Mousehop, la version précédente, utilisait le répertoire `mousehop`. Au démarrage, RoamKey importe les réglages de Mousehop si deux conditions sont réunies :

- RoamKey n’a pas encore de configuration à lui : il n’y a pas de `roamkey.pem`, et `config.toml` est absent ou vide.
- Le répertoire de Mousehop existe.

RoamKey copie alors le `config.toml` de Mousehop et son certificat, renommé en `roamkey.pem`. Le répertoire de Mousehop reste intact. Si la copie échoue, les fichiers partiels sont supprimés et l’import est retenté au démarrage suivant. Rien n’est importé quand vous passez `--config`, ou quand RoamKey a déjà un certificat ou un `config.toml` non vide.

Comme le certificat est repris, l’empreinte reste la même, et les connexions et les autorisations gardent les réglages qu’elles avaient. Voir [Réglages de partage par défaut](/docs/configuration/#sharing-defaults).
