# French: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Configurer RoamKey
perm-accessibility-title = Accessibilité
perm-accessibility-hint = Permet à RoamKey de déplacer le pointeur et de saisir du texte sur ce Mac pendant que vous le contrôlez depuis un autre ordinateur.
perm-open-settings = Ouvrir Réglages Système
perm-input-monitoring-title = Surveillance de l’entrée
perm-input-monitoring-hint = Permet à RoamKey de suivre le clavier et la souris de ce Mac pour qu’ils puissent passer à vos autres ordinateurs.
perm-restart-explain = « Accessibilité » est activée, ce qui suffit à RoamKey pour fonctionner. Redémarrez RoamKey pour commencer à l’utiliser ; vous pourrez activer « Surveillance de l’entrée » plus tard.
perm-restart = Redémarrer RoamKey
perm-headline-missing =
    { $n ->
        [one] RoamKey a besoin de { $n } autorisation de plus
       *[other] RoamKey a besoin de { $n } autorisations de plus
    }
perm-summary-waiting = Vous seul pouvez activer ces autorisations dans macOS. Pour chaque élément qui n’est pas encore autorisé, cliquez sur « Ouvrir Réglages Système » et activez RoamKey.
perm-footer-waiting = Cette fenêtre se met à jour toute seule. Quand tout est autorisé, RoamKey redémarre de lui-même.
perm-headline-all-allowed = Tout est autorisé
perm-summary-checking = Nouvelle vérification…
perm-headline-all-set = Tout est prêt
perm-summary-relaunching = Toutes les autorisations sont accordées. RoamKey redémarre pour qu’elles prennent effet…
perm-headline-restarting = Redémarrage de RoamKey
perm-summary-relaunching-ax = « Accessibilité » est activée. RoamKey redémarre pour que cela prenne effet…
perm-summary-reopen-all = Toutes les autorisations sont accordées. Quittez RoamKey et rouvrez-le pour qu’elles prennent effet.
perm-footer-cannot-restart = Cette copie de RoamKey ne peut pas redémarrer toute seule.
perm-headline-almost-done = Presque terminé
perm-summary-reopen-ax = « Accessibilité » est activée. Quittez RoamKey et rouvrez-le pour que cela prenne effet.
perm-allowed = Autorisée
perm-not-allowed = Non autorisée

## Lock recovery window (macOS only)

lock-hide = Masquer
lock-hide-tooltip = Masquer ces indications ; l’état de verrouillage du Mac ne change pas
lock-locked-title = Mac verrouillé
lock-locked-instructions = RoamKey a suspendu la transmission et rendu le clavier au Mac. Utilisez le clavier branché physiquement sur le Mac : appuyez une fois sur Maj pour le réveiller sans saisir de caractère, puis patientez. Si cette fenêtre indique toujours « verrouillé », saisissez le mot de passe de votre Mac, uniquement sur ce clavier, et appuyez sur Retour.
lock-locked-assurance = Rien n’est saisi ici. RoamKey ne lit, ne stocke et n’envoie jamais votre mot de passe.
lock-locked-status = En attente de la confirmation du déverrouillage…
lock-unavailable-title = État du Mac indisponible
lock-unavailable-instructions = RoamKey ne peut plus confirmer l’état de verrouillage du Mac. Ne saisissez pas votre mot de passe tant que ce message s’affiche. Basculez l’écran sur le Mac, utilisez Touch ID ou Apple Watch, ou utilisez votre commutateur d’entrée matériel.
lock-unavailable-assurance = RoamKey ne demandera ni ne transmettra jamais le mot de passe de votre Mac.
lock-unavailable-status = En attente de la reconnexion du Mac…
lock-unlocked-title = Mac déverrouillé
lock-unlocked-instructions = Faites passer le pointeur par le bord d’écran configuré pour démarrer une nouvelle session de transmission.
lock-unlocked-assurance = La capture précédente n’a pas été reprise automatiquement.
lock-unlocked-status = Déverrouillage confirmé
lock-peer-source = État authentifié reçu de { $addr }

## Windows for adding and confirming a computer

authorize-title = Ordinateur non autorisé
authorize-explain = Un ordinateur non autorisé essaie de se connecter. Voulez-vous autoriser cet ordinateur ?
fingerprint-sha256 = Empreinte SHA-256
fingerprint-title = Ajouter l’empreinte d’un certificat
fingerprint-explain = L’empreinte du certificat est l’identifiant unique d’un ordinateur.
fingerprint-where = Vous la trouverez dans la section `Général` de l’ordinateur à connecter.
fingerprint-description = Libellé
fingerprint-confirm = Confirmer

## Clipboard privacy window

privacy-suppressed-hint = Quand l’application au premier plan sur cet ordinateur correspond à une entrée ci-dessous, le contenu de son presse-papiers n’est pas diffusé aux autres ordinateurs.
privacy-empty = Aucune application exclue pour l’instant — ajoutez-en une ci-dessous.
privacy-add-title = Ajouter une application
privacy-add-button = Ajouter à la liste d’exclusion
privacy-app-picker-title = Application
privacy-pick-hint = Choisissez une application ouverte à exclure.
privacy-remove-tooltip = Retirer de la liste d’exclusion
