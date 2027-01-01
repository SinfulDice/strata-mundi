command-empty = Tapez une commande (/help pour la liste).
command-usage = Utilisation : { $usage }
command-unknown = Commande inconnue : { $name } (/help pour la liste).
command-needs-world = Cette commande s'utilise dans un monde.
command-cinematic-unknown = Cinématique inconnue.
command-tp-done = Téléporté en { $x } { $y } { $z }.
command-give-done = { $count } × { $item } dans l'inventaire.
command-give-unknown = Objet inconnu : { $item }
command-time-now = Heure : { $ticks } sur { $length } (jour { $day }).
command-daycycle-now = Cycle jour/nuit : { $cycle ->
        [on] l'heure avance
       *[off] l'heure est figée
    }.
command-fire-now = Feu : { $spread ->
        [on] se propage
       *[off] ne se propage pas
    }, { $destroy ->
        [on] détruit ce qui brûle
       *[off] ne détruit rien
    }.
command-seed-is = Graine : { $seed }
command-fluids-now = Fluides : { $flow ->
        [on] ils coulent
       *[off] figés
    }, { $budget } mises à jour par tick au plus.
command-fluids-budget = Budget entre 1 et { $max } mises à jour par tick.
command-help-usage = /help [commande]
command-help-help = Liste les commandes, ou détaille l'une d'elles.
command-tp-usage = /tp <x> <y> <z>  (~ = votre position)
command-tp-help = Téléporte (~5 = 5 blocs plus loin).
command-give-usage = /give <objet> [nombre]
command-give-help = Donne des objets (ce qui ne tient pas tombe au sol).
command-gamemode-usage = /gamemode <survival|creative|adventure|spectator>
command-gamemode-help = Change le mode de jeu.
command-time-usage = /time <set|add|query> [valeur]
command-time-help = Règle l'heure : set va jusqu'au prochain day, noon, night, midnight ou nombre de ticks ; add avance de ce nombre de ticks.
command-seed-usage = /seed
command-seed-help = Affiche la graine du monde.
command-fluids-usage = /fluids [on|off|query|<budget>]
command-fluids-help = Fait couler ou fige l'eau et la lave ; un nombre règle les mises à jour par tick, partagées avec le feu (un pas de feu en compte trois).
command-daycycle-usage = /daycycle [on|off|query]
command-daycycle-help = Fait avancer l'heure ou la fige.
command-fire-usage = /fire [spread|destroy] [on|off] ou /fire query
command-fire-help = Laisse le feu se propager ou non, détruire ce qui brûle ou non.
command-cinematic-usage = /cinematic <id>
command-cinematic-help = Joue une cinématique des packs.
ui-console-placeholder = Tapez une commande…
ui-console-help = <key:Complete> : compléter
command-not-allowed = Les commandes de triche sont désactivées dans ce monde.
command-xp-now = Niveau { $level } ({ $points } points d'expérience).
command-xp-usage = /xp add|set <n> [levels|points] ou /xp query
command-xp-help = Donne, retire ou fixe l'expérience (en points, ou en niveaux).
command-kit-done = Équipement « { $names } » donné.
loadout-strata-start = Début
loadout-strata-iron = Fer
loadout-strata-diamond = Diamant
command-kit-unknown = Palier inconnu : { $kit }. Paliers : { $kits }
command-kit-usage = /kit <palier>
command-kit-help = Donne l'équipement d'un palier du jeu (ce qui ne tient pas tombe au sol).
command-know-all = Tout est connu : { $recipes } recettes et { $items } objets de plus.
command-know-usage = /know all
command-know-help = Révèle toutes les recettes et toutes les statistiques.
command-summon-done = { $names } : invocation réussie.
command-summon-unknown = Créature inconnue : { $species }
command-summon-refused = Impossible ici : hors du monde, ou trop de créatures.
command-summon-usage = /summon <créature> [x y z]
command-summon-help = Fait apparaître une créature, à vos pieds ou à l'endroit donné.
command-goto-done = Créatures qui obéissent : { $count }.
command-goto-outside = Impossible : cet endroit est hors du monde.
command-goto-usage = /goto me | away | stop | <x y z>
command-goto-help = Envoie les créatures proches vers vous, loin de vous ou à un endroit, pour voir comment elles trouvent leur chemin.
command-effect-given = Effet donné : { $effect }.
command-effect-cleared = Aucun effet ne reste.
command-effect-ended = { $effect } : terminé.
command-effect-absent = Cet effet n'est pas là.
command-effect-unknown = Effet inconnu : { $effect }
command-effect-refused = Sans prise ici : mode créatif, espèce insensible, ou effet plus fort déjà présent.
command-effect-nobody = Aucune créature à moins de 16 blocs.
command-effect-usage = /effect <give|clear> <me|near> [effet] [secondes] [force]
command-effect-help = Donne ou retire un effet, à vous ou à la créature la plus proche.
