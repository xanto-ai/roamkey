# French: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Réception des fichiers depuis « { $name } »…
        [1] Réception de « { $what } » depuis « { $name } »…
       *[other] Réception de { $count } fichiers depuis « { $name } »…
    }
notify-receiving-no-name =
    { $count ->
        [0] Réception des fichiers depuis un autre ordinateur…
        [1] Réception de « { $what } » depuis un autre ordinateur…
       *[other] Réception de { $count } fichiers depuis un autre ordinateur…
    }
notify-receiving-sized =
    { $count ->
        [0] Réception des fichiers depuis « { $name } » ({ $size })…
        [1] Réception de « { $what } » depuis « { $name } » ({ $size })…
       *[other] Réception de { $count } fichiers depuis « { $name } » ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Réception des fichiers depuis un autre ordinateur ({ $size })…
        [1] Réception de « { $what } » depuis un autre ordinateur ({ $size })…
       *[other] Réception de { $count } fichiers depuis un autre ordinateur ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Les fichiers sont prêts. Appuyez de nouveau sur le raccourci de collage pour les coller
        [1] « { $what } » est prêt. Appuyez de nouveau sur le raccourci de collage pour le coller
       *[other] { $count } fichiers sont prêts. Appuyez de nouveau sur le raccourci de collage pour les coller
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Fichiers non reçus : la connexion avec « { $name } » a été perdue
        [1] « { $what } » non reçu : la connexion avec « { $name } » a été perdue
       *[other] { $count } fichiers non reçus : la connexion avec « { $name } » a été perdue
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Fichiers non reçus : la connexion avec un autre ordinateur a été perdue
        [1] « { $what } » non reçu : la connexion avec un autre ordinateur a été perdue
       *[other] { $count } fichiers non reçus : la connexion avec un autre ordinateur a été perdue
    }
notify-failed-no-space =
    { $count ->
        [0] Fichiers non reçus : cet ordinateur n’a plus d’espace disponible
        [1] « { $what } » non reçu : cet ordinateur n’a plus d’espace disponible
       *[other] { $count } fichiers non reçus : cet ordinateur n’a plus d’espace disponible
    }
notify-failed-not-writable = Dépôt impossible dans ce dossier : pas d’autorisation d’y écrire
notify-failed-path-too-long =
    { $count ->
        [0] Fichiers non reçus : le chemin de destination est trop long
        [1] « { $what } » non reçu : le chemin de destination est trop long
       *[other] { $count } fichiers non reçus : le chemin de destination est trop long
    }
notify-failed-contains-link =
    { $count ->
        [0] Fichiers non transférés : ils contiennent des liens symboliques, que le glisser-déposer ne peut pas transmettre. Utilisez plutôt copier-coller
        [1] « { $what } » non transféré : il contient des liens symboliques, que le glisser-déposer ne peut pas transmettre. Utilisez plutôt copier-coller
       *[other] { $count } fichiers non transférés : ils contiennent des liens symboliques, que le glisser-déposer ne peut pas transmettre. Utilisez plutôt copier-coller
    }
notify-failed-return-lost =
    { $count ->
        [0] Les fichiers ramenés par glisser-déposer vers cet ordinateur n’ont pas été reçus. Recommencez, ou utilisez copier-coller
        [1] « { $what } », ramené par glisser-déposer vers cet ordinateur, n’a pas été reçu. Recommencez, ou utilisez copier-coller
       *[other] Les { $count } fichiers ramenés par glisser-déposer vers cet ordinateur n’ont pas été reçus. Recommencez, ou utilisez copier-coller
    }
notify-failed-not-sent =
    { $count ->
        [0] Fichiers non envoyés à « { $name } » : l’autre ordinateur n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
        [1] « { $what } » non envoyé à « { $name } » : l’autre ordinateur n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
       *[other] { $count } fichiers non envoyés à « { $name } » : l’autre ordinateur n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Fichiers non envoyés à un autre ordinateur : il n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
        [1] « { $what } » non envoyé à un autre ordinateur : il n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
       *[other] { $count } fichiers non envoyés à un autre ordinateur : il n’est pas connecté, ou l’envoi de fichiers vers lui est désactivé
    }
notify-send-failed =
    { $count ->
        [0] Fichiers non envoyés : un fichier n’a pas pu être lu, ou il a changé pendant l’envoi
        [1] « { $what } » non envoyé : il n’a pas pu être lu, ou il a changé pendant l’envoi
       *[other] { $count } fichiers non envoyés : l’un d’eux n’a pas pu être lu, ou a changé pendant l’envoi
    }
notify-failed-other =
    { $count ->
        [0] Fichiers non reçus : consultez le journal de RoamKey pour plus de détails
        [1] « { $what } » non reçu : consultez le journal de RoamKey pour plus de détails
       *[other] { $count } fichiers non reçus : consultez le journal de RoamKey pour plus de détails
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Impossible de déposer des fichiers ici. Les fichiers ont été enregistrés dans le dossier de réception
notify-failed-moved-away = Le curseur a quitté la zone de dépôt, donc rien n’a été placé dans l’application. Les fichiers ont été enregistrés dans le dossier de réception
notify-failed-input-changed = Un clic, une touche ou un changement de fenêtre est survenu pendant le transfert, donc rien n’a été placé dans l’application. Les fichiers ont été enregistrés dans le dossier de réception
notify-failed-not-accepted = L’application n’a pas confirmé la réception des fichiers. Ils ont été enregistrés dans le dossier de réception. Vérifiez l’application, puis glissez-les de nouveau si nécessaire
notify-failed-elevated = Cette fenêtre s’exécute en administrateur et ne peut pas recevoir de dépôt. Les fichiers ont été enregistrés dans le dossier de réception
notify-failed-folder-gone = Le dossier d’origine n’existe plus, donc rien n’y a été placé. Les fichiers ont été enregistrés dans le dossier de réception
notify-failed-not-placed = Impossible de placer les fichiers dans le dossier d’origine. Ils ont été enregistrés dans le dossier de réception
notify-failed-no-room = Il n’y a pas assez d’espace sur le disque de ce dossier, donc les fichiers n’ont pas pu y être placés. Ils ont été enregistrés dans le dossier de réception

## The transfer window (macOS)

notify-window-waiting = En attente de l’envoi par l’autre ordinateur…
notify-window-received = Reçu : { $done }
notify-window-received-of = Reçu : { $done } sur { $total }
notify-window-placing = Placement dans « { $folder } »…
notify-window-done-folder =
    { $count ->
        [0] Les fichiers ont été placés dans « { $folder } »
        [1] « { $what } » a été placé dans « { $folder } »
       *[other] { $count } fichiers ont été placés dans « { $folder } »
    }
notify-window-done-app =
    { $count ->
        [0] Les fichiers ont été placés dans l’application
        [1] « { $what } » a été placé dans l’application
       *[other] { $count } fichiers ont été placés dans l’application
    }
notify-window-pasted =
    { $count ->
        [0] Les fichiers ont été reçus et collés
        [1] « { $what } » a été reçu et collé
       *[other] { $count } fichiers ont été reçus et collés
    }
notify-window-cancelled =
    { $count ->
        [0] Réception des fichiers annulée
        [1] Réception de « { $what } » annulée
       *[other] Réception de { $count } fichiers annulée
    }
notify-window-cancel = Annuler
notify-window-reveal = Afficher dans le Finder
notify-window-close = Fermer

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } lien n’a pas été transféré (les liens symboliques ne peuvent pas être envoyés vers Windows)
       *[other] { $count } liens n’ont pas été transférés (les liens symboliques ne peuvent pas être envoyés vers Windows)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } lien n’a pas été transféré (les liens symboliques ne peuvent pas être envoyés vers Windows) ; les autres fichiers ont été reçus
       *[other] { $count } liens n’ont pas été transférés (les liens symboliques ne peuvent pas être envoyés vers Windows) ; les autres fichiers ont été reçus
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } lien n’a pas été envoyé (les liens symboliques et les jonctions ne peuvent pas être envoyés vers d’autres ordinateurs)
       *[other] { $count } liens n’ont pas été envoyés (les liens symboliques et les jonctions ne peuvent pas être envoyés vers d’autres ordinateurs)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } lien n’a pas été envoyé (les liens symboliques et les jonctions ne peuvent pas être envoyés vers d’autres ordinateurs) ; les autres fichiers ont été envoyés
       *[other] { $count } liens n’ont pas été envoyés (les liens symboliques et les jonctions ne peuvent pas être envoyés vers d’autres ordinateurs) ; les autres fichiers ont été envoyés
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } nom inutilisable sur cet ordinateur, renommé :
       *[other] { $count } noms inutilisables sur cet ordinateur, renommés :
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] et { $count } autre ; voir le journal de RoamKey
       *[other] et { $count } autres ; voir le journal de RoamKey
    }
notify-renamed-more-short =
    { $count ->
        [one] et { $count } autre
       *[other] et { $count } autres
    }

## Long text

notify-text-too-long = Ce texte est trop long pour être copié sur vos autres ordinateurs ({ $size }, maximum { $limit }). Enregistrez-le dans un fichier et copiez ce fichier.
notify-text-peer-outdated = « { $name } » a besoin d’une version plus récente de RoamKey pour recevoir les textes longs. Les textes courts continuent de fonctionner.
notify-text-peer-outdated-no-name = L’autre ordinateur a besoin d’une version plus récente de RoamKey pour recevoir les textes longs. Les textes courts continuent de fonctionner.
notify-text-failed = Le texte long copié sur « { $name } » n’est pas arrivé. Copiez-le de nouveau.
notify-text-failed-no-name = Le texte long copié sur un autre ordinateur n’est pas arrivé. Copiez-le de nouveau.
notify-text-receiving = Réception d’un texte long de « { $name } » ({ $size })…
notify-text-receiving-no-name = Réception d’un texte long d’un autre ordinateur ({ $size })…
notify-text-ready = Le texte long est arrivé. Vous pouvez le coller maintenant.

## Other

notify-peer-unsupported = « { $name } » ne prend pas encore en charge le transfert de fichiers. Le clavier, la souris et le presse-papiers de texte continuent de fonctionner.
notify-peer-unsupported-no-name = L’autre ordinateur ne gère pas encore le transfert de fichiers. Clavier, souris et presse-papiers de texte continuent de fonctionner.
notify-unnamed-files = Fichier

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } frappe n’est pas arrivée sur « { $name } ». Vérifiez ce que vous y avez saisi.
       *[other] { $count } frappes ne sont pas arrivées sur « { $name } ». Vérifiez ce que vous y avez saisi.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } frappe n’est pas arrivée sur l’autre ordinateur. Vérifiez ce que vous y avez saisi.
       *[other] { $count } frappes ne sont pas arrivées sur l’autre ordinateur. Vérifiez ce que vous y avez saisi.
    }
