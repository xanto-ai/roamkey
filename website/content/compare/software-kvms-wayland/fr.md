---
title: Quels KVM logiciels fonctionnent sous Wayland ?
description: Comparaison actuelle de RoamKey, Deskflow, Lan Mouse, Input Leap et Barrier sous Wayland, avec les exigences des compositeurs et les limites connues.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey avec des ordinateurs Linux, macOS et Windows disposés autour d’un hôte
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland est une famille de sessions de compositeur. « Compatible Wayland » ne promet donc pas le même résultat sur chaque bureau. Le guide public de RoamKey 0.19.2 cite GNOME 45 ou plus récent, KDE Plasma 6.1 ou plus récent et la plupart des compositeurs wlroots, notamment Sway 1.8 ou plus récent, Hyprland et Wayfire. Il décrit aussi des limites pour X11, Sway et Wayfire[^rk].

![RoamKey affiche Linux Desk au-dessus de l’hôte Studio Mac, des ordinateurs Windows à gauche et à droite, et un Mac mini en dessous](/media/window-cross.en.webp)

## Comparaison actuelle

Le tableau reprend ce que disent les pages officielles de chaque projet au 2027-01-01. « Non vérifié » signifie que la page consultée ne formule pas de réponse claire pour cette colonne. Cela ne signifie pas que la fonction est impossible.

| Programme | Entrée Wayland | Conditions ou limites | Presse-papiers sous Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Oui | GNOME 45+, KDE Plasma 6.1+ et la plupart des compositeurs wlroots, dont Sway 1.8+, Hyprland et Wayfire. X11 reçoit uniquement les entrées. Sway et certaines sessions wlroots peuvent perdre les modificateurs ; Wayfire demande une version récente et `shortcuts-inhibit`. | Non vérifié |
| Deskflow[^deskflow] | Oui | Sa README indique que `libei` et `libportal` activent Wayland. Les paquets Linux exigent `libei` 1.3+ et `libportal` 0.8+ ; certaines fonctions peuvent manquer ou être défectueuses. | Non vérifié |
| Lan Mouse[^lan] | Oui | Sa matrice liste les backends wlroots, KDE et GNOME. X11 reçoit uniquement les entrées. Wayfire demande une version récente et `shortcuts-inhibit` ; les sessions wlroots sans le backend requis peuvent perdre les modificateurs. | Non vérifié |
| Input Leap[^input] | Ajouté dans v3.0.0 | La note de version annonce Wayland et avertit que XWayland ne fonctionnera pas correctement. Le dépôt est archivé[^inputarchive]. | Non vérifié |
| Barrier[^barrier] | Non vérifié | Sa README présente Wayland comme un objectif futur et indique qu’à la fin de 2021 aucune date de fin n’était prévue. | Non vérifié |

## Ce que signifie la prise en charge de Wayland par RoamKey

RoamKey peut recevoir des entrées sous X11, mais le guide public ne décrit pas X11 comme une session émettrice. Pour un bureau Wayland, le guide liste GNOME 45+, KDE Plasma 6.1+ et la plupart des compositeurs wlroots comme pris en charge. Une session Sway ou wlroots sans la prise en charge `libei` requise côté réception peut perdre les événements Control, Shift, Alt ou Super lorsque l’appareil émetteur n’utilise pas le backend `layer-shell`. Wayfire demande une version récente et le plugin `shortcuts-inhibit` dans sa configuration[^rk].

Le même guide indique que le canevas, le passage par plusieurs ordinateurs et les tuiles de fond d’écran n’ont pas encore été testés sous Linux. Vérifie ces éléments sur ton bureau, même si le transfert du clavier et de la souris fonctionne. Le comportement du presse-papiers sous Wayland est aussi **non vérifié** dans cette comparaison.

![Un ordinateur portable Mac, un écran Windows et un terminal Linux sont contrôlés par un seul clavier et une seule souris](/media/three-systems.webp)

## Différences entre les autres options

- **Deskflow** documente Wayland via `libei` et `libportal` et précise les versions de bibliothèques Linux nécessaires. Sa README avertit aussi que certaines fonctions Wayland peuvent manquer ou être défectueuses[^deskflow].
- **Lan Mouse** publie une matrice de backends. Elle liste la capture wlroots, `libei` pour GNOME et KDE et un portail de bureau à distance pour l’émulation d’entrée. Son backend X11 est indiqué comme récepteur uniquement et ses instructions Wayfire mentionnent `shortcuts-inhibit`[^lan].
- **Input Leap** a annoncé Wayland dans v3.0.0, avec un avertissement pour XWayland. Le dépôt est maintenant archivé : vérifie la version prévue et ne suppose pas de nouvelles corrections[^input][^inputarchive].
- **Barrier** décrit encore Wayland comme un travail futur dans sa README. La page ne fournit pas de liste actuelle de compositeurs pris en charge ; cette comparaison marque donc son entrée Wayland comme **non vérifiée**[^barrier].

## Lequel essayer en premier ?

- Si ton bureau est GNOME 45+, KDE Plasma 6.1+ ou un compositeur wlroots listé, compare les limites de RoamKey à la matrice de Lan Mouse. Les deux projets documentent des chemins Wayland et des conditions propres aux compositeurs[^rk][^lan].
- Si tu veux une configuration fondée sur `libei` et `libportal`, Deskflow documente ces dépendances et ses problèmes Wayland connus[^deskflow].
- Si tu as déjà un build Input Leap v3.0.0, ses notes de version couvrent Wayland et avertissent pour XWayland. Le dépôt archivé invite à vérifier le build exact plutôt qu’à supposer une maintenance continue[^input][^inputarchive].
- Si Wayland est obligatoire, la README de Barrier ne fournit pas aujourd’hui de chemin pris en charge sur lequel compter[^barrier].

Aucun programme de ce tableau ne transmet l’écran de l’autre ordinateur. Ils partagent les entrées sur le réseau : le compositeur et les autorisations de capture de chaque ordinateur décident donc toujours du résultat. Pour RoamKey, installe la même version publique sur tous les ordinateurs et commence par le [guide Linux](/guides/roamkey-on-linux/). La [comparaison Mac et Windows](/compare/free-software-kvm-for-mac-and-windows/) traite d’une autre paire de systèmes.

[^rk]: Guide public de RoamKey pour la version 0.19.2, prise en charge des systèmes et limites, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>.
[^deskflow]: README de Deskflow, FAQ Wayland et exigences Linux, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: README de Lan Mouse, prise en charge des systèmes et matrice des backends, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Notes de version d’Input Leap v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Avis d’archivage du dépôt Input Leap, <https://github.com/input-leap/input-leap>.
[^barrier]: README de Barrier, FAQ Wayland, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
