---
title: Comment fonctionne la synchronisation du presse-papiers entre vos ordinateurs
description: Ce qu’envoie la synchronisation du presse-papiers de RoamKey, l’interrupteur de chaque sens et de chaque ordinateur, comment écarter les gestionnaires de mots de passe, et ses limites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur la synchronisation du presse-papiers, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Copiez du texte sur un ordinateur et collez-le sur un autre : RoamKey synchronise le presse-papiers dans les deux sens entre les ordinateurs connectés. Elle couvre le texte brut jusqu’à 100 Mio par copie et, sous macOS et Windows, aussi les fichiers et les dossiers. Les nouvelles connexions l’ont activée, et chaque sens peut être désactivé pour chaque paire d’ordinateurs.

![Du texte copié sur un Mac est collé dans une fenêtre d’un ordinateur Windows](/media/clipboard.en.webp)

## Ce qui est synchronisé

- **Le texte** sous macOS, Windows et Linux. Il est envoyé dès que vous le copiez.
- **Les fichiers et les dossiers** sous macOS et Windows. Ils ne sont envoyés qu’au moment du collage ; voir [Copier et glisser des fichiers](/docs/copying-files/).

Le texte du presse-papiers parvient aussi aux ordinateurs qui ne sont pas à côté de l’ordinateur principal dans la disposition. Un ordinateur encore en attente d’ajout ne reçoit rien ; voir [Ajouter un ordinateur](/docs/adding-a-computer/).

## Un interrupteur pour chaque sens

Chaque sens est contrôlé séparément, et les deux extrémités doivent l’autoriser pour que le texte du presse-papiers circule dans ce sens.

| Sens | Clé dans `config.toml` | Où | Dans la fenêtre des réglages |
| --- | --- | --- | --- |
| Sortant | `clipboard_send` | chaque entrée `[[clients]]` | **Partager le presse-papiers avec l’autre ordinateur** |
| Entrant | `clipboard_receive` | chaque entrée `[authorized_fingerprints]` | **Accepter le presse-papiers de l’autre ordinateur** |

Avec `clipboard_send` activée, ce que vous copiez sur cet ordinateur va vers cet autre ordinateur. Avec `clipboard_receive` activée, le texte du presse-papiers de cet autre ordinateur est appliqué au presse-papiers de cet ordinateur.

![Chaque sens du presse-papiers a son propre interrupteur : si l’un d’eux est désactivé, les copies s’arrêtent dans ce sens et continuent d’arriver dans l’autre](/media/clipboard-direction.webp)

Les fichiers ont leur propre paire d’interrupteurs, `file_send` et `file_receive`, aux mêmes deux endroits. Le texte est jugé d’après les clés `clipboard_*` et les fichiers d’après les clés `file_*` : désactiver les fichiers laisse donc la synchronisation du texte active, et inversement. Les deux extrémités sont vérifiées dans chaque sens.

Dans un `config.toml` écrit à la main, une clé de presse-papiers absente compte comme désactivée, et une clé de fichiers absente suit la clé de presse-papiers. Les valeurs par défaut des nouvelles connexions sont dans [Réglages de partage par défaut](/docs/configuration/#sharing-defaults).

## Presse-papiers depuis un ordinateur contrôlé

Un ordinateur qui est seulement contrôlé n’a pas d’entrée `[[clients]]` pour l’ordinateur qui le contrôle. Il peut malgré tout envoyer son presse-papiers : ses copies reviennent par la connexion entrante existante du contrôleur. Un ordinateur au milieu peut donc piloter les autres, et vous n’avez pas à configurer chaque ordinateur comme client de tous les autres. Les deux extrémités l’autorisent :

- **Ordinateur contrôlé** : `clipboard_send = true` sur l’entrée `[authorized_fingerprints]` du contrôleur (dans la fenêtre des réglages : **Renvoyer le presse-papiers à l’autre ordinateur**).
- **Contrôleur** : `clipboard_receive = true` sur l’entrée `[[clients]]` de cet ordinateur (dans la fenêtre des réglages : **Accepter le presse-papiers de l’autre ordinateur**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Le contrôleur applique le texte et le transmet à ses autres ordinateurs de presse-papiers, de sorte que tous les ordinateurs finissent avec le même presse-papiers. Les copies faites sur l’ordinateur contrôlé ne sont envoyées que tant que le contrôleur est connecté. Une copie faite pendant une déconnexion n’est pas mise en file d’attente.

## Écarter des applications du presse-papiers

Une liste d’exclusion désigne les applications dont le contenu du presse-papiers ne doit jamais être transmis, comme les gestionnaires de mots de passe, les éditeurs sensibles ou Messages d’Apple. RoamKey vérifie l’application qui est au premier plan au moment de la copie.

Dans la fenêtre des réglages, ouvrez **Confidentialité du presse-papiers → Gérer**. Vous y trouvez un sélecteur avec recherche des applications ouvertes sur cet ordinateur, avec nom et icône, et la liste des applications actuellement exclues, chacune retirable d’un clic.

![La fenêtre « Confidentialité du presse-papiers » avec deux applications exclues et un sélecteur pour en ajouter une autre](/media/window-clipboard-privacy.en.webp)

Dans `config.toml`, la liste est `clipboard_suppress_apps`, avec un emplacement par système :

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Chaque ordinateur ne lit et n’écrit que l’emplacement de son propre système et laisse les autres intacts. Un même fichier de configuration peut donc servir sur plusieurs ordinateurs, par exemple via un dépôt de dotfiles, sans qu’un ordinateur écrive ses identifiants dans le mauvais emplacement.

## Exclusion automatique sous macOS

En plus de votre liste, RoamKey sous macOS écarte les contenus du presse-papiers qui portent le type [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). C’est la convention communautaire utilisée par 1Password, Bitwarden, KeePassXC et la plupart des gestionnaires de mots de passe récents : leurs copies sont donc exclues sans entrée dans la liste.

## Trois ordinateurs ou plus

Chaque copie envoyée par RoamKey porte l’empreinte du certificat de l’ordinateur d’où elle vient. RoamKey mémorise l’origine et le contenu de chaque copie pendant 1 seconde et ne retransmet pas la même. Avec trois ordinateurs ou plus, une copie ne revient donc pas à son point de départ : de A vers B puis C, elle ne revient pas à A.

## Longs textes

La copie de longs textes est nouvelle. Jusqu’ici, elle n’a été testée que sous macOS, pas encore sous Windows ni sous Linux.

Un texte court voyage avec l’annonce de la copie. Un texte de plus de quelques kilo-octets est récupéré aussitôt par l’autre ordinateur, par la même connexion TCP chiffrée que celle des fichiers. Cela fonctionne aux conditions suivantes :

- **Les deux ordinateurs ont besoin d’une version qui prend en charge les longs textes.** Un ordinateur avec une version plus ancienne reçoit toujours les textes courts.
- **Le port TCP doit être joignable.** Il a le même numéro que le port UDP de la saisie, `4252` par défaut ; voir [Pare-feu et ports](/docs/command-line/#firewall-and-ports).
- **Seuls les interrupteurs du presse-papiers comptent.** Les longs textes suivent `clipboard_send` et `clipboard_receive`, pas les interrupteurs pour les fichiers.

Une notification vous prévient quand un texte dépasse la limite, quand un ordinateur connecté a une version trop ancienne pour les longs textes et quand un long texte n’est pas arrivé. Pendant un transfert lent, une première notification indique que le texte est en cours de réception, et la suivante que vous pouvez maintenant le coller. Sous Windows et Linux, ces notifications exigent que le processus de la fenêtre de RoamKey soit en cours d’exécution ; quand seul le service en arrière-plan tourne, elles ne s’affichent pas, et le journal indique seulement qu’un avis n’a pas été affiché, sans son texte.

Sous Linux, les longs textes ont aussi quelques limites propres :

- Le presse-papiers est lu en entier deux fois par seconde tant qu’il contient un long texte, car Linux n’offre aucun moyen peu coûteux de remarquer un changement.
- Copier de nouveau le même long texte ne l’envoie pas une seconde fois. Copiez autre chose entre-temps.
- La liste d’exclusion est vérifiée après la lecture du texte : ne quittez donc pas une application de la liste juste après y avoir copié un long texte.
- Sous X11, certains programmes peuvent être incapables de coller un très long texte. Ce qui compte est la taille maximale des requêtes du serveur X, souvent d’environ 16 Mio.

## Limites

- **Texte et fichiers uniquement**, et les fichiers seulement sous macOS et Windows. Les images et le texte enrichi (RTF, HTML) ne sont pas synchronisés, ni un presse-papiers qui contient plusieurs formats à la fois.
- **Texte jusqu’à 100 Mio par copie.** Un texte plus long n’est pas envoyé, et une notification l’indique. Le presse-papiers de l’ordinateur où vous avez copié n’est pas affecté.
- **UTF-8 uniquement.** Les séquences d’octets invalides sont rejetées.
- **Des copies très rapprochées peuvent compter pour une seule.** RoamKey détecte un changement en vérifiant le presse-papiers à intervalles réguliers, parce que macOS n’a pas d’événement natif pour cela. Deux copies faites en succession très rapide, dans une même vérification, peuvent être fusionnées.
- **Connexions d’une version antérieure.** Une connexion que l’ordinateur principal a créée automatiquement dans une version qui ne posait pas encore de question sur les nouveaux ordinateurs ne reçoit aucun texte du presse-papiers tant que le pointeur n’est pas passé une fois sur cet ordinateur. Voir [Comment RoamKey chiffre la connexion](/docs/encryption/#connections-from-earlier-versions).
