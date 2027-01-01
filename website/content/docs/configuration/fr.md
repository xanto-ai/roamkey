---
title: "Le fichier de configuration de RoamKey : config.toml expliqué"
description: Où se trouve config.toml, un exemple à copier, les quatre interrupteurs de partage, Commande comme Contrôle, le passage avec une touche modificatrice et les adresses de connexion.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur le fichier de configuration, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey lit le fichier `$XDG_CONFIG_HOME/roamkey/config.toml` au démarrage et charge les ordinateurs qui y figurent. `$XDG_CONFIG_HOME` vaut par défaut `~/.config/` ; sous Windows, les réglages sont dans `%LOCALAPPDATA%\RoamKey\`. Pour créer le fichier, copiez l’exemple ci-dessous. Les options d’une connexion peuvent aussi être définies dans la fenêtre des réglages.

## Exemple de configuration

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` peut valoir `left`, `right`, `top` ou `bottom`.

![Dans config.toml, position indique de quel côté de l’ordinateur principal se trouve un ordinateur : avec left au lieu de right, sa vignette est de l’autre côté](/media/config-file.webp)

Les noms des touches dans `release_bind` sont ceux de [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). Ces noms sont susceptibles de changer.

## Clés que RoamKey écrit lui-même

La disposition faite dans la zone de disposition est enregistrée dans une table `[arrangement]` avec un `[[arrangement.cell]]` par ordinateur (`fp`, `x`, `y`, `name`, `os`). L’ordinateur principal est à `x = 0, y = 0`. RoamKey réécrit la table à chaque modification de la disposition, et chaque ordinateur garde sa propre version de la table, que l’ordinateur principal actualise. Ne la modifiez pas pendant que RoamKey tourne : une telle modification ne prend pas effet et est écrasée.

RoamKey écrit aussi quelques clés de lui-même dès que vous utilisez les fonctions d’ordinateur principal et de rattachement :

- au niveau supérieur : `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` et la table `[arrangement]` ;
- sur les connexions qu’il a créées : `fingerprint`, `managed`, `entered` et `cell`.

Vous ne les écrivez normalement pas à la main. Elles sont décrites dans [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## Réglages de partage par défaut

Chaque connexion a quatre interrupteurs de partage. Le texte du presse-papiers et les fichiers sont séparés : chaque sens a son propre interrupteur, par ordinateur.

| Clé | Où | Signification |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | le texte que vous copiez ici va vers cet ordinateur |
| `clipboard_receive` | `[[clients]]` | le texte copié sur cet ordinateur est appliqué ici |
| `file_send` | `[[clients]]` | les fichiers que vous copiez ou glissez ici peuvent aller vers cet ordinateur |
| `file_receive` | `[[clients]]` | les fichiers copiés ou glissés sur cet ordinateur peuvent arriver ici |

Les mêmes quatre clés existent sur chaque entrée `[authorized_fingerprints."<fingerprint>"]`. Là, `*_send` signifie « vers cet autre ordinateur par sa connexion entrante » et `*_receive` signifie « depuis cet autre ordinateur ». La façon dont les deux extrémités collaborent est décrite dans [Comment fonctionne la synchronisation du presse-papiers](/docs/clipboard-sync/).

- **Nouvelles connexions.** Une connexion que vous ajoutez, et un ordinateur que vous autorisez, démarrent avec les quatre interrupteurs activés. La fenêtre des réglages les affiche sous les noms **Partager le presse-papiers avec l’autre ordinateur**, **Accepter le presse-papiers de l’autre ordinateur**, **Envoyer des fichiers** et **Recevoir des fichiers**. Autoriser un ordinateur déjà autorisé ne met à jour que son nom ; ses interrupteurs gardent leurs valeurs.
- **Entrées existantes.** Une entrée garde les valeurs qu’elle a dans `config.toml`.
- **Fichiers écrits à la main.** Une clé de presse-papiers absente compte comme désactivée. Une clé de fichiers absente suit la clé de presse-papiers de la même entrée : `file_send` suit `clipboard_send`, et `file_receive` suit `clipboard_receive`. La première fois que RoamKey enregistre le fichier, il écrit explicitement les deux clés de fichiers, à true ou à false : à partir de là, les clés de fichiers sont indépendantes. La forme courte `"<fingerprint>" = "name"` de `authorized_fingerprints` a tous les interrupteurs désactivés.

Désactiver un interrupteur prend effet immédiatement et se conserve après un redémarrage.

![Les quatre interrupteurs de partage d’une connexion dans la fenêtre « Réglages » : deux pour le presse-papiers et deux pour les fichiers, tous activés](/media/window-sharing.en.webp)

## Commande comme Contrôle sur un Mac

Sur un Mac, chaque client sortant a un interrupteur facultatif **Utiliser Commande comme Contrôle**. Il est désactivé par défaut. Il est utile quand l’autre ordinateur fonctionne sous Windows ou Linux : Commande+C, V, A et Z y arrivent comme Ctrl+C, V, A et Z.

C’est un alias à sens unique, pas un échange. La touche Contrôle physique continue d’agir comme Contrôle, tandis que Commande n’agit plus comme la touche Super ou Windows de l’autre ordinateur pour ce client. Dans le fichier, définissez `command_as_ctrl = true` sur l’entrée `[[clients]]`. La clé est ignorée quand l’ordinateur émetteur ne fonctionne pas sous macOS.

## Exiger une touche modificatrice pour passer

Chaque client sortant a un interrupteur facultatif **Exiger une touche modificatrice pour passer**. Quand il est activé, pousser le pointeur contre le bord de ce client ne fait rien tant que la touche modificatrice choisie n’est pas maintenue. Avec la touche maintenue, le passage se comporte exactement comme un passage automatique. La touche de gauche comme celle de droite convient.

Choisissez Ctrl, Alt/Option, Maj ou Super/Commande/Windows dans la fenêtre des réglages. Dans le fichier, les réglages de l’entrée `[[clients]]` sont `require_crossing_modifier = true` et `crossing_modifier = "control"`, `"alt"`, `"shift"` ou `"super"`. Par défaut, c’est désactivé : les clients existants gardent donc le passage automatique.

Sur les backends qui indiquent quelles touches modificatrices sont maintenues au bord, RoamKey le vérifie avant de verrouiller ou de masquer le pointeur. Un passage bloqué reste alors au bord de l’écran local sans capture ni libération brève. Cette vérification est entièrement sautée tant que l’interrupteur est désactivé.

## Ordinateurs avec plusieurs adresses

Un autre ordinateur qui a plusieurs adresses, par exemple un portable à la fois filaire et en Wi-Fi, annonce l’adresse de chaque interface par mDNS. RoamKey les découvre toutes sans aucun réglage. Les mettre en concurrence et utiliser la première qui se connecte peut mener à un chemin Wi-Fi lent : vous pouvez donc choisir.

La liste déroulante **Adresse de connexion** de la fenêtre des réglages énumère chaque candidate avec son adresse IP, le type d’interface (Filaire ou Wi-Fi) et sa latence. Le type d’interface est annoncé par l’autre ordinateur ; la latence provient d’une sonde légère en arrière-plan. La liste propose :

- **Automatique** : mettre toutes les candidates en concurrence, avec une préférence pour l’interface principale annoncée par mDNS. Elle ne bascule jamais d’elle-même.
- **Plus rapide** (la valeur par défaut) : préférer la candidate joignable de latence la plus basse et s’y tenir. Elle ne bascule que si le chemin actif meurt ou si un autre est nettement plus rapide pendant un temps soutenu. Basculer signifie se reconnecter, et une reconnexion renvoie le pointeur sur cet ordinateur. RoamKey attend donc une heure après la dernière entrée du pointeur sur cet autre ordinateur (jusqu’à ce que la connexion soit remplacée de toute façon), et bascule au plus une fois toutes les cinq minutes par ordinateur. Ce mode fonctionne sur n’importe quel réseau sans configuration.
- **Une adresse précise** : fixer la connexion sur cette adresse IP, sur le réseau actuel seulement. La fixation reste (il n’y a pas de bascule silencieuse). Elle est liée à une empreinte du réseau (l’adresse MAC de la passerelle par défaut) : une fixation faite à la maison ne casse donc pas la connexion sur un autre réseau. Là, RoamKey revient au `mode` de base.

`mode` est stocké sur l’entrée `[[clients]]`. Les fixations par réseau sont stockées dans une table `network_locks`, indexée par l’empreinte du réseau, avec uniquement des adresses IP numériques. Les adresses découvertes, la latence et les étiquettes d’interface sont un état en direct et ne sont pas stockés.
