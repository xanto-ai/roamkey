# French: settings window, release shortcut and language setting.

language-save-failed = Impossible d’enregistrer le réglage de langue
language-title = Langue
language-follow-system = Identique au système

## Settings window, warnings at the top

settings-capture-status-title = État de la lecture et de l’exécution des saisies
settings-capture-disabled-title = Lecture des saisies désactivée
settings-capture-disabled-hint = Nécessaire pour les connexions sortantes et entrantes.
settings-emulation-disabled-title = Exécution des saisies désactivée
settings-emulation-disabled-hint = Nécessaire pour les connexions entrantes.
settings-reenable = Réactiver
settings-relaunch-required-title = Relance requise
settings-relaunch-required-hint = « Accessibilité » accordée — relancez pour activer la lecture et l’exécution des saisies.
settings-relaunch = Relancer
settings-grant-hint = Accordez l’autorisation « Accessibilité » pour activer.
settings-grant = Accorder
settings-relaunch-manually = Quittez RoamKey et rouvrez-le.

## Settings window, "General" group

settings-general-title = Général
settings-hostname-port-title = Nom d’hôte et port
settings-hostname-unknown = Nom d’hôte introuvable
settings-fingerprint-title = Empreinte du certificat
settings-launch-at-login = Lancer à l’ouverture de session
settings-launch-at-login-hint = Démarrer RoamKey en arrière-plan à l’ouverture de session
settings-port-failed = Le port n’a pas été modifié : { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Libération automatique (connexions sortantes)
settings-auto-release-hint = Libération de secours quand l’autre ordinateur ne peut pas nous signaler que le curseur a atteint son bord, en général parce que son écran est verrouillé. Sans effet sur les ordinateurs qui libèrent eux-mêmes le curseur ; le raccourci de libération du curseur fonctionne dans tous les cas.
settings-release-threshold-title = Seuil de libération
settings-release-threshold-hint = Nombre de pixels à pousser contre le bord d’entrée avant la libération automatique.
settings-threshold-disabled = Désactivé
settings-threshold-px = { $n } px
settings-threshold-off = Désactivé

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Connexions sortantes
settings-add = Ajouter
settings-no-connections-title = Aucune connexion
settings-no-connections-hint = Ajoutez un nouvel ordinateur avec le bouton +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Connexions entrantes
settings-authorize = Autoriser
settings-no-devices-title = Aucun ordinateur enregistré
settings-no-devices-hint = Autorisez un nouvel ordinateur avec le bouton « Autoriser ».

## Settings window, "Network Discovery" group

settings-discovery-title = Découverte du réseau
settings-discovery-hint = Annoncer (et utiliser) les enregistrements Bonjour pour que les autres ordinateurs choisissent l’interface préférée du système sur les ordinateurs ayant plusieurs connexions réseau. Désactivez sur les réseaux où le multicast mDNS est bloqué par un pare-feu.
settings-mdns-title = Découverte mDNS
settings-mdns-hint = Utiliser _roamkey._udp.local. pour les indications d’ordre des services.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Confidentialité du presse-papiers
settings-clipboard-privacy-hint = Les applications de cette liste ne partagent jamais leur presse-papiers avec les autres ordinateurs — utile pour les gestionnaires de mots de passe et autres outils dont vous ne voulez pas synchroniser le presse-papiers.
settings-suppressed-apps = Applications exclues
settings-apps-count =
    { $n ->
        [one] { $n } application
       *[other] { $n } applications
    }
settings-manage = Gérer

## Settings window, "Release Shortcut" group

shortcut-title = Raccourci de libération
shortcut-hint = Maintenez ce raccourci pour libérer le curseur au profit de cet ordinateur lorsqu’un autre ordinateur l’a capturé. Cliquez sur le bouton du raccourci et appuyez sur une nouvelle combinaison pour la changer.
shortcut-release-title = Libérer la souris
shortcut-release-hint = Par défaut : Ctrl + Maj + Alt + Super.
shortcut-button-tooltip = Cliquez et appuyez sur une combinaison de touches pour définir le raccourci de libération. Échap annule.
shortcut-click-to-set = Cliquer pour définir
shortcut-press = Appuyez sur un raccourci…

## Settings window, "About" group

settings-about-title = À propos
settings-version-title = Version
settings-version-value = { $version } · révision { $commit }
settings-copy-version-tooltip = Copier les détails complets de la version
settings-built-title = Date de compilation
settings-source-title = Code source

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac déverrouillé. Passez le bord d’écran configuré pour reprendre la transmission.
settings-local-unsupported = { $name } a copié des fichiers, mais cet ordinateur ne prend pas encore en charge le transfert de fichiers.
settings-local-unsupported-no-name = Un autre ordinateur a copié des fichiers, mais cet ordinateur ne prend pas encore en charge le transfert de fichiers.
