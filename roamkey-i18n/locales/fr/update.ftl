# French: new versions of RoamKey.

## Card in the main window: titles
update-available = RoamKey { $version } est disponible
update-behind = Certains ordinateurs ont une version plus ancienne
update-preparing = Préparation de RoamKey { $version }…
update-waiting-files = En attente de la fin du transfert des fichiers
update-blocked-one = « { $name } » n’est pas prêt
update-blocked-here = Cet ordinateur n’est pas prêt
update-blocked-some =
    { $n ->
        [one] { $n } ordinateur n’est pas prêt
       *[other] { $n } ordinateurs ne sont pas prêts
    }
update-countdown =
    { $n ->
        [one] Installation dans { $n } seconde
       *[other] Installation dans { $n } secondes
    }
update-installing = Installation de RoamKey { $version }…
update-done = Mise à jour vers RoamKey { $version } terminée
update-one-more-step = Mise à jour faite, il reste une étape
update-not-all = Certains ordinateurs n’ont pas été mis à jour
update-not-done = La mise à jour n’a pas abouti

## Card in the main window: explanations below the title
update-this-has = Cet ordinateur a la version { $version }
update-this-is-new = Cet ordinateur a déjà la version { $version }
update-count =
    { $n ->
        [one] { $n } ordinateur sur { $m } sera mis à jour
       *[other] { $n } ordinateurs sur { $m } seront mis à jour
    }
update-on-host = Lancez la mise à jour depuis l’ordinateur principal « { $name } »
update-by-hand = Pour les ordinateurs à mettre à jour manuellement, récupérez le programme d’installation via « Page de téléchargement »
update-keep-working = Vous pouvez continuer à travailler. L’installation se fera dès que tout sera prêt
update-keep-working-all = Vous pouvez continuer à travailler. Rien ne sera installé avant que tous les ordinateurs soient prêts
update-files-moving = La mise à jour reprendra quand tous les fichiers seront arrivés
update-nothing-installed = Rien n’a encore été installé
update-will-reopen = RoamKey se ferme et se rouvre tout seul ; le clavier et la souris s’interrompent un instant
update-started-by = Lancée sur l’ordinateur principal « { $name } »
update-all-done =
    { $n ->
        [2] Les deux ordinateurs sont à jour
        [one] { $n } ordinateur est à jour
       *[other] Les { $n } ordinateurs sont à jour
    }

## Card in the main window: list of computers
update-this-computer = Cet ordinateur
update-plan-update = Sera mis à jour
update-plan-current = À jour
update-plan-offline = Hors ligne, ne sera pas mis à jour cette fois
update-plan-too-old = Version trop ancienne pour se mettre à jour toute seule ; mettez-la à jour manuellement
update-plan-platform = Sur ce système, la mise à jour est manuelle ; la marche à suivre est dans « Page de téléchargement »
update-plan-disk-image = Placez d’abord RoamKey dans le dossier « Applications », puis ouvrez-le depuis ce dossier
update-plan-not-writable = RoamKey ne peut pas être remplacé là où il se trouve ; mettez-le à jour manuellement
update-plan-not-installed = Installé sans le programme d’installation ; mettez-le à jour manuellement
update-plan-there = Faites la mise à jour sur cet ordinateur-là
update-stage-idle = En attente
update-stage-downloading = Téléchargement, { $n } %
update-stage-checking = Vérification du téléchargement
update-stage-ready = Prêt
update-stage-installing = Installation
update-stage-done = Mis à jour
update-rolled-back = Pas mis à jour ; l’ancienne version est de retour
update-needs-permission = Mis à jour, mais le clavier et la souris ne fonctionnent pas encore. Sur l’ordinateur concerné, suivez les étapes affichées par RoamKey pour les autoriser de nouveau
update-needs-permission-here = Mis à jour, mais le clavier et la souris ne fonctionnent pas encore. Suivez les étapes affichées par RoamKey pour les autoriser de nouveau

## Why something did not work
update-error-no-info = GitHub, Gitee et roamkey.ai ne répondent pas. Vérifiez la connexion à Internet
update-error-bad-info = Les informations reçues sur les nouvelles versions ne sont pas fiables et n’ont pas été utilisées. Réessayez plus tard
update-error-not-offered = Cette version a été retirée et ne peut plus être installée
update-error-download = Le téléchargement ne s’est pas terminé. Vérifiez la connexion à Internet
update-error-corrupt = Le fichier téléchargé n’est pas le bon ; il n’a pas été installé
update-error-publisher = L’application téléchargée ne vient pas des créateurs de RoamKey ; elle n’a pas été installée
update-error-no-space = Espace libre insuffisant
update-error-not-writable = Pas d’autorisation pour remplacer RoamKey ; mettez-le à jour manuellement
update-error-system-too-old = Le système d’exploitation est trop ancien pour cette version
update-error-install = Installation impossible ; l’ancienne version reste utilisée
update-error-did-not-start = La nouvelle version ne s’est pas ouverte ; l’ancienne est de retour
update-error-busy = Une autre mise à jour est déjà en cours
update-error-interrupted = RoamKey a été fermé ou l’ordinateur a été éteint pendant la mise à jour
update-error-offline = L’ordinateur est passé hors ligne
update-error-missing = Pas reconnecté depuis la mise à jour. Vérifiez que l’ordinateur est allumé et que RoamKey est ouvert
update-error-other = Un problème inattendu est survenu. Réessayez

## Card in the main window: buttons
update-start = Mettre à jour
update-start-all = Tout mettre à jour
update-skip = Ignorer cette version
update-whats-new = Nouveautés
update-details = Détails
update-less = Afficher moins
update-page = Page de téléchargement
update-retry = Réessayer
update-without-failed = Mettre à jour les autres d’abord
update-cancel = Annuler
update-dismiss = Compris

## Settings window, "About" group
update-auto-title = Rechercher automatiquement les nouvelles versions
update-auto-hint = Consulte GitHub, Gitee et roamkey.ai une fois par jour. Rien n’est envoyé à votre sujet.
update-check-title = Nouvelle version
update-check-button = Rechercher maintenant
update-view = Voir
update-check-never = Aucune recherche effectuée
update-checking = Recherche…
update-up-to-date = Vous avez la dernière version
update-check-failed = Impossible de rechercher une nouvelle version

## System notifications, once per version while the window is closed
update-notify-available = RoamKey { $version } est disponible. Ouvrez RoamKey pour le mettre à jour.
update-notify-on-host = RoamKey { $version } est disponible. Lancez la mise à jour depuis l’ordinateur principal « { $name } ».
