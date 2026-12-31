game-title = Strata Mundi
ui-menu-help = <key:MenuConfirm> : choisir    <key:MenuBack> : retour
ui-ok = OK
ui-back = Retour
ui-cancel = Annuler
ui-on = oui
ui-off = non

ui-title-play = Jouer
ui-title-options = Options
ui-title-quit = Quitter

ui-worlds-title = Mondes
ui-worlds-play = Jouer
ui-worlds-create = Nouveau
ui-worlds-delete = Supprimer
ui-worlds-empty = Aucun monde pour l'instant : créez-en un !
ui-world-detail = { $date } - { $mode } - { $time }
ui-world-too-old = Créé par une version plus ancienne du jeu
ui-world-too-new = Créé par une version plus récente du jeu
ui-world-broken = Description du monde illisible
ui-play-time-minutes = { $minutes } min
ui-play-time-hours = { $hours } h { $minutes }
ui-mode-creative = Créatif

ui-new-world-title = Nouveau monde
ui-new-world-default-name = Nouveau monde
ui-new-world-name = Nom du monde
ui-new-world-seed = Graine
ui-new-world-seed-random = (vide : au hasard)
ui-new-world-border = Bordure du monde (blocs depuis le centre)
ui-new-world-mode = Mode de jeu : { $mode }
ui-new-world-fluids = Fluides : { $flow ->
        [on] ils coulent
       *[off] figés
    }
ui-new-world-day-cycle = Jour et nuit : { $cycle ->
        [on] oui
       *[off] figés
    }
ui-new-world-fire = Feu : { $fire ->
        [all] se propage, détruit
        [spread] se propage
        [destroy] détruit
       *[off] contenu
    }
ui-new-world-creature-spawning = Créatures : { $on ->
        [on] apparaissent
       *[off] aucune
    }
ui-new-world-companion-limit = Compagnons : { $limit ->
        [default] { $normal } (normal)
        [0] aucun
       *[other] { $limit }
    }
ui-new-world-companions = Compagnon battu : { $rests ->
        [on] repos
       *[off] mort
    }
ui-new-world-monsters = Monstres : { $monsters ->
        [off] aucun
        [even] partout pareils
        [fierce] nuits terribles
       *[wild] nuits rudes
    }
ui-new-world-monster-doors = Portes cassées : { $doors ->
        [never] jamais
        [always] toujours
       *[hard] nuits terribles
    }
ui-new-world-explosions = Cratères : { $break ->
        [on] oui
       *[off] non
    }
ui-new-world-creature-blocks = L'herbe est broutée : { $allowed ->
        [on] oui
       *[off] non
    }
ui-new-world-structure = Intégrité structurelle : { $on ->
        [on] oui
       *[off] non
    }
ui-new-world-recipes = Recettes : { $discover ->
        [on] à découvrir
       *[off] toutes connues
    }
ui-new-world-durability = Objets usés : { $keep ->
        [on] à réparer
       *[off] se cassent
    }
ui-new-world-gear-mobility = Mobilité (équipement) : { $allowed ->
        [on] oui
       *[off] non
    }
ui-new-world-magnets = Aimants : { $allowed ->
        [on] oui
       *[off] non
    }
ui-new-world-on-death = À la mort : { $mode ->
        [tomb] tombe
        [keep] tout garder
       *[drop] tout lâcher
    }
ui-new-world-hardcore = Hardcore : { $on ->
        [on] oui
       *[off] non
    }
ui-new-world-create = Créer

ui-delete-question = Supprimer « { $name } » ?
ui-delete-warning = Les copies de sécurité sont gardées.
ui-delete-confirm = Supprimer

ui-error-incompatible = Ce monde vient d'une version incompatible.
ui-error-unavailable = Impossible d'ouvrir ce monde (voir le journal).

ui-pause-title = Pause
ui-pause-resume = Reprendre
ui-pause-options = Options
ui-pause-save-quit = Sauvegarder et quitter

ui-options-title = Options
ui-scale-auto = auto

ui-editor-title = Disposition du HUD
ui-editor-help-select = <key:Attack> : choisir
ui-editor-help-move = Flèches, glisser : déplacer
ui-editor-reset = Défaut
ui-editor-done = Fini
ui-editor-sample = Pierre

ui-key-erase = <-
ui-key-shift = Aa
ui-key-space = [ ]
ui-key-done = OK

ui-inventory-title = Inventaire créatif
ui-search = Rechercher…
ui-inventory-help = <key:Attack>, <key:MenuConfirm> ou 1-9 : vers la barre
ui-tab-all = Tout

key-escape = Échap
key-space = Espace
key-enter = Entrée
key-backspace = Retour arr.
key-tab = Tab
key-shift = Maj
key-ctrl = Ctrl
key-alt = Alt
key-up = Haut
key-down = Bas
key-left = Gauche
key-right = Droite
key-other = ?
key-mouse-left = Clic
key-mouse-right = Clic droit
key-mouse-middle = Clic molette
key-mouse-other = Souris
pad-south = B
pad-east = A
pad-north = X
pad-west = Y
pad-l1 = L
pad-r1 = R
pad-l2 = ZL
pad-r2 = ZR
pad-select = Select
pad-start = Start
pad-left-stick = L3
pad-right-stick = R3
pad-up = Haut
pad-down = Bas
pad-left = Gauche
pad-right = Droite
ui-error-broken = La description de ce monde est illisible.
ui-version = v{ $version }
ui-scale-times = ×{ $scale }
ui-crash-message = Le jeu s'est arrêté brutalement la dernière fois.
ui-crash-detail = Le rapport est dans le dossier crash-reports.
ui-crash-report = Signaler ce plantage
ui-crash-ignore = Ne pas signaler
ui-update-available = Nouvelle version { $version } disponible sur GitHub
ui-settings-unreadable = Réglages illisibles en partie : valeurs par défaut reprises, original gardé à côté (settings.toml.bad).
ui-reload-failed = Ressources non rechargées : voir le journal.
ui-reload-blocks-changed = Blocs ou objets modifiés : relancez le jeu.
hud-dismount = <key:Sneak> : descendre

# Monter une créature
mount-wild = Pas encore apprivoisé : il ne porte personne
mount-no-room = Pas la place de monter ici
mount-bare = Rien pour s'asseoir : il lui faut { $place }
mount-knows-speed = Tu sais maintenant à quelle vitesse il va
mount-knows-jump = Tu sais maintenant à quelle hauteur il saute
ui-mount-harness = Harnais
ui-mount-unknown = ?
ui-mount-speed = Vitesse : { $value } blocs/s
ui-mount-jump = Saut : { $value } blocs
ui-mount-health = Vie : { $value }
harness-place-strata-saddle = Place de la selle
harness-place-strata-barding = Place du caparaçon
harness-place-strata-saddlebags = Place des sacoches
harness-need-strata-saddle = une selle
harness-need-strata-barding = un caparaçon
harness-need-strata-saddlebags = des sacoches

world-type-strata-normal = Normal
world-type-strata-flat = Plat
world-type-strata-amplified = Amplifié
world-type-strata-single_biome = Biome unique
world-type-strata-archipelago = Archipel
world-code-malformed = Ce code est abîmé ou n'est pas un code de monde.
world-code-future = Ce code vient d'une version plus récente du jeu.
world-settings-unknown-type = Type de monde inconnu : { $id } (pack de contenu manquant ?).
world-settings-unknown-biome = Biome inconnu : { $id }.
world-settings-unknown-block = Bloc inconnu : { $id }.
world-settings-no-layers = Un monde plat a besoin d'au moins une couche.

ui-new-world-customize = Personnaliser la génération…
ui-gen-title = Génération du monde
ui-gen-type = Type : { $type }
ui-gen-tab-general = Réglages
ui-gen-tab-layers = Couches
ui-gen-tab-biome = Biome
ui-gen-tab-code = Code
ui-gen-biome-size = Biomes : { $value }
ui-gen-sea-level = Niveau de la mer : { $value }
ui-gen-caves = Grottes : { $value }
ui-gen-ores = Minerais : { $value }
ui-gen-percent = { $value } %
ui-gen-default = { $value } (normal)
ui-gen-general-help = <key:MenuLeft> <key:MenuRight> : régler
ui-gen-thickness = × { $count }
ui-gen-block = Bloc : { $block }
ui-gen-layer-thickness = Épaisseur : { $count }
ui-gen-layer-add = Ajouter
ui-gen-layer-remove = Retirer
ui-gen-layer-up = Monter
ui-gen-layer-down = Baisser
ui-gen-code-current = Code de ces réglages :
ui-gen-copy = Copier
ui-gen-code-paste = Coller ou taper un code :
ui-gen-code-placeholder = S1-…
ui-gen-paste = Coller
ui-gen-apply = Appliquer
ui-gen-code-applied = Code appliqué.
ui-gen-preview-off = Aperçu désactivé
ui-gen-preview-busy = Calcul…
ui-gen-preview-legend = 2 km de côté
ui-gen-help = <key:HotbarPrevious> <key:HotbarNext> : onglets
ui-gen-done = Terminé
ui-gen-preview-failed = Carte impossible (voir le journal)
ui-gen-copied = Code copié.
ui-gen-no-clipboard = Presse-papiers indisponible : recopiez le code.
decimal-separator = ,
hud-hammer-area = Zone du marteau : { $width }×{ $height } (<key:HammerArea>)
hud-reach = Portée : { $left } / { $span }
hud-reach-falls = Tomberait !
hud-reach-rests = Tiendra, sans rien porter
