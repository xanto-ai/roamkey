---
title: Lancer RoamKey en ligne de commande ou comme service en arrière-plan
description: Les commandes roamkey pour la fenêtre, l’interface en ligne de commande et le mode démon, les ports du pare-feu, le service systemd et l’emplacement des journaux.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur la ligne de commande, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Lancer `roamkey` ouvre la fenêtre. `roamkey cli` donne accès aux commandes de l’interface en ligne de commande, et `roamkey daemon` laisse RoamKey tourner en arrière-plan sans fenêtre, par exemple comme service systemd. RoamKey écrit toujours son journal dans un fichier : il en reste donc une trace même s’il a été lancé sans terminal.

## Ouvrir la fenêtre

Par défaut, l’interface GTK s’ouvre quand vous lancez `roamkey`. La suite est décrite dans [Comment configurer RoamKey](/docs/getting-started/) : ouvrez RoamKey sur chaque ordinateur, cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris, puis faites glisser chaque ordinateur que vous reconnaissez de la section **Ordinateurs en attente d’ajout** vers la disposition.

Si la détection ne trouve pas un ordinateur, ajoutez-le par son adresse IP dans les **Réglages** ; voir [Ajouter un ordinateur](/docs/adding-a-computer/#add-a-computer-by-ip-address). Les empreintes autorisées peuvent être conservées dans le fichier de configuration ; voir [Le fichier de configuration](/docs/configuration/).

Pour démarrer sans la fenêtre principale, lancez `roamkey --hidden` ; voir [Lancer à l’ouverture de session](/docs/installation/#launch-at-login).

## Interface en ligne de commande

Passez `cli` comme argument pour accéder à l’interface en ligne de commande. Pour lister les commandes disponibles :

```sh
roamkey cli help
```

![Trois commandes saisies dans un terminal : roamkey cli help, roamkey firewall et roamkey daemon](/media/terminal-commands.webp)

Pour savoir comment utiliser une commande précise :

```sh
roamkey cli <cmd> help
```

Il n’existe pas d’équivalent en ligne de commande pour ajouter ou écarter un nouvel ordinateur ; cela se fait dans la fenêtre de l’ordinateur principal.

Limite connue : sous Windows, une commande envoyée avec `roamkey cli` peut se perdre.

## Mode démon

RoamKey peut être lancé en mode démon pour rester actif en arrière-plan, par exemple dans un service systemd. Utilisez la sous-commande `daemon` :

```sh
roamkey daemon
```

## Sous Windows

`roamkey.exe` est une application graphique : elle n’écrit donc dans le terminal que lorsqu’on lui donne quelque chose à faire : `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Un simple `roamkey.exe` tapé à l’invite reste silencieux et détaché, si bien que fermer ce terminal n’emporte pas l’application. Définissez `ROAMKEY_LOG_LEVEL` (par exemple à `debug`) pour qu’un lancement graphique écrive quand même dans le terminal.

Comme pour tout programme graphique Windows, l’invite revient immédiatement et n’attend pas la fin de la commande.

Quand seul `roamkey daemon` tourne, les notifications Windows ne s’affichent pas, car ce sont des bulles de la zone de notification de l’application RoamKey.

## Pare-feu et ports

Si un ordinateur n’apparaît toujours pas, vérifiez que le port UDP `4252` (ou celui que vous avez choisi) est ouvert dans votre pare-feu. La copie de fichiers et de longs textes entre ordinateurs exige aussi que le même numéro de port soit ouvert en TCP. La détection automatique a en outre besoin que le multicast (mDNS) passe sur le réseau local.

Sous Windows, RoamKey ajoute lui-même la règle de pare-feu ; voir [Installer RoamKey](/docs/installation/#windows). Sous Linux, exécutez `sudo roamkey firewall`. Avec ufw ou firewalld, la commande ajoute la règle elle-même ; avec nftables ou iptables, elle affiche seulement la commande à exécuter, et vous la lancez vous-même. Elle n’ouvre que l’UDP. Pour les longs textes, autorisez aussi vous-même le même numéro de port en TCP.

## Service systemd

Pour démarrer RoamKey automatiquement avec une session graphique, utilisez le [fichier de service systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) des sources. Copiez le fichier dans `~/.config/systemd/user/` et activez le service :

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Vérifiez que `ExecStart=/usr/bin/roamkey daemon` dans le fichier pointe vers le binaire `roamkey` réel. Modifiez-le si le binaire n’est pas sous `/usr/bin`, par exemple si vous l’avez installé à la main.

Choisir **Quitter RoamKey** dans la zone de notification Linux arrête le service utilisateur en cours d’exécution sans le désactiver. Un service activé redémarre donc automatiquement à la prochaine session graphique.

## Journaux

RoamKey écrit toujours son journal dans un fichier en plus de stderr. Il y a donc une trace à consulter même quand l’application a été lancée depuis le Dock, le Finder, un élément d’ouverture de session ou le menu Démarrer, où stderr est perdu.

| Système | Répertoire |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (par défaut `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Le service en arrière-plan écrit `roamkey.log` et la fenêtre écrit `roamkey-gui.log`. Chaque fichier fait une rotation à 20 Mio et garde trois générations plus anciennes (`roamkey.log.1` est la plus récente) : les journaux n’occupent donc jamais plus de 160 Mio environ au total. Les plantages vont dans `panic.log` dans le même répertoire ; sous Windows, c’est `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Deux variables d’environnement modifient ce comportement :

- `ROAMKEY_LOG_LEVEL` définit le filtre, avec la syntaxe de `env_logger`. La valeur par défaut est `info`, plus `debug` pour le code qui gère le passage d’un bord et le transfert du rôle (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` désactive le fichier et n’écrit que sur stderr.
