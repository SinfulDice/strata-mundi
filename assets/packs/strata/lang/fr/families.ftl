# Noms composés des familles de blocs (block_families/). Un bloc de base donne `.of`
# (« Dalle de grès ») et `.gender` (masculine, feminine, feminine-plural) pour les accords.
block-strata-bricks = Briques
    .of = de briques
    .gender = feminine-plural
block-strata-mud_bricks = Briques de boue séchée
    .of = de briques de boue séchée
    .gender = feminine-plural
block-strata-red_sandstone = Grès rouge
    .of = de grès rouge
    .gender = masculine
block-form-strata-slab = Dalle { $of }
block-form-strata-stairs = Escalier { $of }
block-form-strata-wall = Muret { $of }
block-form-strata-pillar = Pilier { $of }
block-form-strata-beam = Poutre { $of }
block-form-strata-bricks = Briques { $of }
    .of = de briques { $of }
    .gender = feminine-plural
block-form-strata-polished = { $gender ->
        [feminine] { $name } polie
        [feminine-plural] { $name } polies
       *[masculine] { $name } poli
    }
    .of = { $gender ->
        [feminine] { $of } polie
        [feminine-plural] { $of } polies
       *[masculine] { $of } poli
    }
block-form-strata-cut = { $gender ->
        [feminine] { $name } taillée
        [feminine-plural] { $name } taillées
       *[masculine] { $name } taillé
    }
    .of = { $gender ->
        [feminine] { $of } taillée
        [feminine-plural] { $of } taillées
       *[masculine] { $of } taillé
    }
block-form-strata-chiseled = { $gender ->
        [feminine] { $name } sculptée
        [feminine-plural] { $name } sculptées
       *[masculine] { $name } sculpté
    }
    .of = { $gender ->
        [feminine] { $of } sculptée
        [feminine-plural] { $of } sculptées
       *[masculine] { $of } sculpté
    }
block-form-strata-cracked = { $gender ->
        [feminine] { $name } fissurée
        [feminine-plural] { $name } fissurées
       *[masculine] { $name } fissuré
    }
    .of = { $gender ->
        [feminine] { $of } fissurée
        [feminine-plural] { $of } fissurées
       *[masculine] { $of } fissuré
    }
block-form-strata-mossy = { $gender ->
        [feminine] { $name } moussue
        [feminine-plural] { $name } moussues
       *[masculine] { $name } moussu
    }
    .of = { $gender ->
        [feminine] { $of } moussue
        [feminine-plural] { $of } moussues
       *[masculine] { $of } moussu
    }
category-strata-shapes = Dalles, escaliers et murets
tag-strata-slabs = n'importe quelle dalle
tag-strata-stairs = n'importe quel escalier
tag-strata-walls = n'importe quel muret
tag-strata-wooden_slabs = n'importe quelle dalle en bois
tag-strata-wooden_shapes = escaliers et poutres en bois
block-form-strata-door = Porte { $of }
block-form-strata-trapdoor = Trappe { $of }
block-form-strata-fence = Barrière { $of }
block-form-strata-fence_gate = Portillon { $of }
block-form-strata-ladder = Échelle { $of }
block-form-strata-sign = Panneau { $of }
block-form-strata-chair = Chaise { $of }
block-form-strata-table = Table { $of }
block-form-strata-shelf = Étagère { $of }
block-form-strata-bookshelf = Bibliothèque { $of }
block-form-strata-carpet = { $dyed ->
        [yes] Tapis { $color }
       *[no] Tapis { $of }
    }
    .gender = masculine
block-strata-flower_pot = Pot de fleurs
block-strata-chain = Chaîne
category-strata-joinery = Menuiserie
category-strata-furniture = Mobilier
tag-strata-doors = n'importe quelle porte
tag-strata-trapdoors = n'importe quelle trappe
tag-strata-fences = n'importe quelle barrière
tag-strata-fence_gates = n'importe quel portillon
tag-strata-ladders = n'importe quelle échelle
tag-strata-signs = n'importe quel panneau
tag-strata-chairs = n'importe quelle chaise
tag-strata-tables = n'importe quelle table
tag-strata-shelves = n'importe quelle étagère
tag-strata-bookshelves = n'importe quelle bibliothèque
tag-strata-carpets = n'importe quel tapis
tag-strata-wooden_furniture = menuiserie et meubles en bois
tag-strata-potted_plants = fleurs et petites plantes
