---
title: Qui peut contrôler un ordinateur, et quand il demande d’abord
description: Quand un ordinateur rejoint un ordinateur principal de lui-même, quand il vous demande d’abord, ce que fait Déconnecter, et ce qui se passe si l’ordinateur principal passe hors ligne ou change.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur le rattachement à un ordinateur principal, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Un ordinateur rejoint un ordinateur principal de lui-même dans un seul cas : il n’a jamais rejoint d’ordinateur principal, il en voit exactement un, et il n’en a vu aucun autre depuis le démarrage de RoamKey. Dans tous les autres cas, il vous demande, ou ne fait rien. Un ordinateur qui a déjà rejoint un ordinateur principal n’accepte que celui-là.

![La fenêtre d’un ordinateur contrôlé : connecté à son ordinateur principal, avec les boutons « Déconnecter » et « Prendre le rôle d’ordinateur principal »](/media/window-member.en.webp)

## Ce qui se passe dans chaque situation

Le tableau décrit l’ordinateur qui serait contrôlé. Dans les messages, NOM représente le nom de l’ordinateur principal.

| Situation | Ce qui se passe |
| --- | --- |
| Il n’a jamais rejoint d’ordinateur principal, en voit exactement un, et n’en a vu aucun autre depuis le démarrage de RoamKey | Il rejoint cet ordinateur principal automatiquement, après avoir observé pendant environ 3 secondes au cas où un autre apparaîtrait au même moment. |
| Il n’a jamais rejoint d’ordinateur principal, en voit exactement un, mais en a vu deux ou plus depuis le démarrage de RoamKey | Il ne rejoint pas de lui-même. Il demande, comme pour un nouvel ordinateur principal quand **Demander avant de rejoindre un ordinateur principal** est activé : « NOM veut contrôler cet ordinateur. Le rejoindre à la place ? » avec **Rejoindre** et **Ne pas rejoindre**. |
| Il n’a jamais rejoint d’ordinateur principal et en voit plusieurs | Il les liste (« Plusieurs ordinateurs principaux sont à proximité. Choisissez-en un ») et attend que vous en choisissiez un avec **Rejoindre**. Si vous en refusez un, les autres ne sont toujours pas rejoints automatiquement. |
| Il a déjà rejoint un ordinateur principal | Il n’accepte que celui-là. Quand l’ordinateur principal revient, la connexion reprend d’elle-même. |
| Un autre ordinateur principal apparaît | Il ne le rejoint pas. Il demande : « NOM veut contrôler cet ordinateur. Le rejoindre à la place ? » avec **Rejoindre** et **Ne pas rejoindre**. Si vous le rejoignez, l’ordinateur principal précédent perd l’accès aussitôt. **Ne pas rejoindre** est mémorisé jusqu’au redémarrage de RoamKey. |
| **Demander avant de rejoindre un ordinateur principal** est activé | Tout nouvel ordinateur principal fait d’abord l’objet d’une demande. Les ordinateurs principaux auxquels il appartient déjà se reconnectent sans rien demander. |
| Vous avez cliqué sur **Déconnecter** | L’ordinateur principal perd l’accès immédiatement et l’ordinateur revient à l’écran d’accueil. Il ne se reconnecte jamais de lui-même : quand cet ordinateur principal est sur le réseau, l’écran d’accueil propose « Se reconnecter à NOM », et seul un clic dessus rétablit la connexion. Cliquer sur **Devenir l’ordinateur principal** sur cet ordinateur met aussi fin à l’état déconnecté. |

![La question posée par un ordinateur avant de rejoindre un ordinateur principal auquel il n’appartient pas, avec les boutons « Ne pas rejoindre » et « Rejoindre »](/media/window-stranger-host.en.webp)

## Demander avant de rejoindre un ordinateur principal

L’interrupteur **Demander avant de rejoindre un ordinateur principal** se trouve dans les **Réglages**, dans le groupe Connexions entrantes. Activez-le si un ordinateur ne doit jamais rejoindre un nouvel ordinateur principal sans votre réponse. Tant que vous n’avez pas répondu, l’ordinateur n’apparaît pas dans la fenêtre de cet ordinateur principal.

![L’interrupteur « Demander avant de rejoindre un ordinateur principal » dans la fenêtre « Réglages », activé](/media/window-ask-before.en.webp)

La liste des ordinateurs principaux qu’un ordinateur a vus n’est conservée que pendant l’exécution de RoamKey. La raison est expliquée dans [Comment RoamKey chiffre la connexion](/docs/encryption/#how-a-computer-decides-to-join).

## Quand l’ordinateur principal passe hors ligne ou cesse de l’être

Si l’ordinateur principal disparaît du réseau parce qu’il a été quitté ou mis en veille, l’ordinateur contrôlé reste sur son écran et affiche « L’ordinateur principal est hors ligne ». Il se rétablit de lui-même quand l’ordinateur principal revient.

Si l’ordinateur principal cesse de l’être, l’ordinateur revient à l’écran d’accueil mais s’en souvient, et le rejoint de nouveau quand il redevient ordinateur principal.

## Deux ordinateurs principaux en même temps

Un ordinateur qui est lui-même un ordinateur principal ne rejoint jamais un autre ordinateur principal. Si deux ordinateurs deviennent ordinateurs principaux à peu près en même temps, les deux le restent et les autres vous demandent de choisir.

![La fenêtre d’un ordinateur qui voit deux ordinateurs principaux à proximité et demande lequel rejoindre](/media/window-choose-host.en.webp)

Pour transférer volontairement le rôle d’ordinateur principal d’un ordinateur à un autre, voir [Faire d’un autre ordinateur l’ordinateur principal](/docs/changing-the-host/). La façon dont l’ordinateur principal traite un ordinateur qui s’annonce est décrite dans [Ajouter un ordinateur](/docs/adding-a-computer/).
