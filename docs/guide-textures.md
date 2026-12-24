# Guide des textures et des packs de ressources

Toutes les images du jeu peuvent être remplacées, sans toucher au code, par un **pack de ressources**.

## Comment le jeu fabrique ses textures

Chaque texture a un **identifiant** égal à celui du bloc ou de l'objet qui l'utilise, par exemple `strata:stone`. Le jeu la cherche dans les packs, du moins prioritaire au plus prioritaire ; la dernière trouvée gagne :

1. le contenu du jeu : `assets/packs/<namespace>/textures/` ;
2. les packs de ressources activés : `resourcepacks/<nom>/textures/`.

Une texture peut être :
- une **image PNG** `stone.png` de **16×16, 32×32 ou 64×64** pixels (carrée) ;
- une **recette** `stone.ron`, dessinée par le jeu à partir de la **palette globale** (`palette.ron`).

Si un même dossier contient les deux, le PNG gagne. Les tailles peuvent être mélangées : le jeu agrandit toutes les textures à la plus grande taille présente (pixels nets, sans flou).

## Arborescence d'un pack de ressources

```
resourcepacks/
  mon-pack/
    pack.ron                  # (namespace: "mon_pack", description: "Mes textures")
    palette.ron               # facultatif : recolore tout le jeu
    textures/
      strata/                 # remplace des textures du jeu de base (namespace strata)
        stone.png
        oak_planks.png
```

- `namespace` : nom court en minuscules, chiffres et `_`.
- Les fichiers posés directement dans `textures/` appartiennent au namespace du pack ; pour **remplacer** une texture du jeu, place-la dans `textures/strata/`.
- Noms de fichiers : l'identifiant sans le namespace (`strata:oak_planks` → `oak_planks.png`), en minuscules.

## Pas à pas : remplacer la texture de la pierre

1. Crée le dossier `resourcepacks/ma-pierre/` à côté du jeu.
2. Crée `resourcepacks/ma-pierre/pack.ron` :
   ```ron
   (namespace: "ma_pierre", description: "Ma pierre à moi")
   ```
3. Dessine une image carrée de 16×16 (ou 32×32, 64×64) pixels dans ton logiciel préféré (Aseprite, LibreSprite, GIMP, Piskel…) et enregistre-la en PNG sous `resourcepacks/ma-pierre/textures/strata/stone.png`.
4. Lance le jeu avec le pack activé :
   ```sh
   strata --resource-pack ma-pierre
   ```
   (le menu d'activation et d'ordre des packs arrive avec les menus du jeu, jalon 7).
5. Pour vérifier d'un coup d'œil : `strata --resource-pack ma-pierre --texture-sheet planche.png` produit une planche de toutes les textures.

Si l'image a une mauvaise taille ou n'est pas un PNG valide, le jeu l'indique dans ses messages (fichier et raison) et affiche à la place un damier magenta et noir.

## Recolorer tout le jeu avec une palette

Toutes les textures dessinées par le jeu prennent leurs couleurs dans des **rampes** nommées (du plus sombre au plus clair) de `palette.ron`. Un pack de ressources peut en remplacer quelques-unes :

```ron
// resourcepacks/automne/palette.ron
{
    "grass": ["#6b5a1e", "#8a7426", "#a88e30", "#c4a83c"],
    "oak_leaves": ["#7a3a12", "#9a4a18", "#b85e20", "#d4782c"],
}
```

Les rampes existantes sont listées dans `assets/packs/strata/palette.ron`. Couleurs en `#rrggbb` ou `#rrggbbaa` (transparence).

## Recettes de textures (pour aller plus loin)

Un fichier `textures/<nom>.ron` décrit comment dessiner la texture :

| Recette | Effet | Exemple |
|---|---|---|
| `Material(ramp, pattern)` | Une matière entière | `Material(ramp: "stone", pattern: Noise(cells: (4, 4), octaves: 3))` |
| `Overlay(base, ramp, pattern)` | Un motif peint sur une autre texture | côté du bloc d'herbe : `Overlay(base: "strata:dirt", ramp: "grass", pattern: TopFringe(depth: 4))` |
| `Ore(base, ramp, clusters)` | Petits amas de minerai éclairés en haut à gauche | `Ore(base: "strata:stone", ramp: "gold", clusters: 4)` |
| `Sprite(colors, rows)` | Pixel art écrit en texte : 16 lignes de 16 caractères, `.` = transparent | voir `textures/wooden_pickaxe.ron` |
| `Recolor(base, swap)` | Le même dessin avec d'autres rampes | `Recolor(base: "strata:wooden_pickaxe", swap: {"oak_wood": "iron"})` |

Motifs (`pattern`) : `Noise(cells: (x, y), octaves)` (grain ; `(8, 2)` donne des stries verticales), `Rings(border)` (cernes d'une bûche), `Planks(boards)` (planches), `Leaves(holes)` (feuillage ajouré), `Stripes(period)` (côtes du cactus), `TopFringe(depth)` (frange en haut), `Frame` (cadre de verre).

Règles de style : lumière unique venant d'**en haut à gauche** ; contour des objets et des mobs dans un ton **plus foncé de leur propre couleur** ; couleurs prises dans la palette globale pour garder un ensemble harmonieux.

## Couleurs des biomes

L'herbe, les feuilles (sauf bouleau et sapin), les plantes et l'eau prennent la couleur du biome : le bloc porte `tint: (kind: Grass)` (ou `Foliage`, `Water`), et chaque biome donne dans `colors` un **facteur** par canal (rouge, vert, bleu) : `(1.0, 1.0, 1.0)` garde la couleur peinte, `(1.4, 1.05, 0.6)` la jaunit (savane), 2 au plus. Peins donc ces textures dans la couleur des plaines.

Pour le côté du bloc d'herbe (`faces: TopFringe`), seule la frange prend la couleur : les pixels qui doivent garder leur couleur (la terre) ont une transparence de **254** au lieu de 255 (invisible à l'œil). La recette `Overlay` le fait d'elle-même ; dans un PNG, mets l'alpha de ces pixels à 254.

## Textures vivantes : animées, connectées, variantes

Une texture peut avoir **plusieurs images**. Le bloc la nomme comme d'habitude (`textures: All("strata:water")`) ; le jeu se charge de choisir l'image.

### Textures animées

Les images défilent en boucle, chacune pendant `frame_time` **ticks** (1 tick = 1/20 s ; 2 par défaut, 255 au plus). La carte graphique choisit l'image selon le temps : rien n'est recalculé.

```ron
// textures/fire.ron : la flamme dessinée dans fire_base.ron, qui ondule sur 8 images
Animated(frames: Sway(base: "strata:fire_base", count: 8, amplitude: 1), frame_time: 2)
// textures/portal.ron : un grain violet qui glisse en diagonale, 16 images
Animated(frames: Scroll(base: "strata:portal_base", count: 16, step: (1, 1)), frame_time: 2)
// des images dessinées une à une
Animated(frames: List(["mon_pack:braise_1", "mon_pack:braise_2", "mon_pack:braise_3"]), frame_time: 4)
```

Façons de fabriquer les images (`frames`), 64 images au plus :

| Forme | Effet |
|---|---|
| `List([...])` | une image par texture citée (PNG ou recette) |
| `Reseed(recipe, count)` | la même recette dessinée `count` fois avec un autre tirage (grain différent) |
| `Scroll(base, count, step)` | `base` décalée de `step` pixels (à l'échelle 16 px) par image, en boucle (textures raccordables) |
| `Sway(base, count, amplitude)` | les lignes de `base` balancées de gauche à droite (flammes, eau) |

**En PNG**, comme Minecraft : une **bande verticale** d'images carrées (16×48 = 3 images de 16×16). Une bande qui remplace une texture animée garde son rythme (`frame_time`) ; sinon 2 ticks par image. Attention : une bande posée sur une texture **à variantes** (`stone.png` de 16×48) en fait une **animation**, pas trois variantes ; pour des variantes dessinées, écris une recette `Random` avec `List` (voir plus bas).

`List` n'accepte que des textures d'une seule image : citer une texture animée, connectée ou à variantes est une erreur signalée au chargement.

Le réglage graphique « Textures animées » fige toutes les animations (première image).

### Textures connectées

Les bordures disparaissent entre deux blocs identiques voisins. Le jeu fabrique toutes les images à partir d'une texture de base en remplaçant la bordure de chaque côté raccordé par la bande juste à l'intérieur (`border` pixels à l'échelle 16 px, 1 par défaut, 4 au plus).

```ron
// textures/glass.ron : les 4 côtés de chaque face (16 images)
Connected(base: "strata:glass_base", connect: Edges)
// textures/bookshelf.ron : seulement en haut et en bas des faces de côté (4 images)
Connected(base: "strata:bookshelf_base", connect: Vertical)
```

**Pour redessiner du verre ou une bibliothèque**, remplace la **base** (`glass_base.png`, `bookshelf_base.png`) : le jeu en tire toutes les images raccordées. Un `glass.png` remplacerait la recette entière et le verre perdrait ses raccords.

Un voisin ne se raccorde pas si sa propre face est cachée par un bloc identique devant elle : l'arête intérieure d'un mur en L garde sa bordure. Les coins entre deux côtés raccordés s'ouvrent aussi (pas de petit coin isolé quand seule la diagonale manque, comme les textures connectées simples). La texture de base peut être un PNG.

### Variantes aléatoires

Chaque bloc prend une variante selon un **hachage de sa position** : toujours la même au même endroit, pour tout le monde, sans rien sauvegarder.

```ron
// textures/stone.ron : trois tirages du grain de la pierre, aussi fréquents
Random(variants: Reseed(recipe: Material(ramp: "stone", pattern: Noise(cells: (4, 4), octaves: 3)), count: 3))
// des dessins choisis, le premier deux fois plus fréquent
Random(variants: List(["mon_pack:herbe_a", "mon_pack:herbe_b"]), weights: [2, 1])
```

**Pour redessiner la pierre en gardant des variantes**, un simple `stone.png` ne suffit pas : il remplace la recette et la pierre n'a plus qu'une image. Dessine plusieurs PNG à la racine de `textures/` (`stone_a.png`, `stone_b.png`…) et un `textures/strata/stone.ron` (sans `stone.png` à côté, qui gagnerait) qui les liste : `Random(variants: List(["mon_pack:stone_a", "mon_pack:stone_b"]))`.

`weights` (facultatif) : une valeur de 1 à 64 par variante. Les recettes qui partent d'une texture à variantes (`Ore(base: "strata:stone")`) utilisent sa première image.

Le réglage graphique « Variantes de textures » désactive variantes et raccords (les variantes ne coûtent pas de faces en plus : la carte graphique les choisit pixel par pixel ; sans raccords, les vitres voisines fusionnent).

### Limites

- Le tableau de textures de la carte graphique a **au moins 256 couches** sur toute machine Vulkan (2 048 sur la plupart) ; chaque image compte pour une couche. Le jeu de base compte près de 500 textures depuis les familles de blocs : une carte limitée à 256 couches montrerait de mauvaises images (le jeu tourne quand même et le dit dans le journal).
- Une texture animée, connectée ou à variantes ne peut pas en contenir une autre (pas d'animation de variantes).

## Peaux des créatures

Une créature n'utilise pas une texture de bloc mais une **peau** (`skins/<nom>.ron` ou `.png`) : l'image de tous ses cubes dépliés. Pour remplacer celle de la vache, place `skins/strata/cow.png` dans ton pack de ressources. Sa taille est celle du modèle (64×64 pour la vache) ou un multiple entier (128×128…), 512 px de côté au plus.

Un cube de largeur `l`, hauteur `h` et profondeur `p` posé en `uv: (u, v)` se déplie ainsi (vu de l'extérieur) :

```
            u+p       u+p+l
  v           | dessus  | dessous |
  v+p  | droite | avant | gauche | arrière |
         p        l       p        l          hauteur h
```

« Droite » est le côté droit de la créature. Le bas du dessus, et le haut du dessous, touchent l'avant.

En recette, les couches sont peintes l'une sur l'autre :

```ron
Skin(
    size: (64, 64),
    colors: { 'c': ("cow_patch", 2), 'k': "#1d1512" },
    layers: [
        // un motif sur les six faces d'un cube, bords assombris de 20 %
        Cube(uv: (0, 28), size: (8, 8, 6), ramp: "cow_hide", pattern: Noise(cells: (4, 5), octaves: 2), edge: 0.2),
        // un motif sur un rectangle
        Fill(at: (4, 16), size: (4, 4), ramp: "zombie_tunic", pattern: Noise(cells: (8, 3), octaves: 2)),
        // des pixels ; `.` laisse la couche du dessous
        Drawing(at: (6, 37), rows: ["ck.cc.kc"]),
    ],
)
```

`Recolor(base: "strata:cow", swap: {"cow_hide": "coal"})` donne la même peau avec d'autres rampes. La `base` doit être une recette `Skin`, pas un PNG ni un autre `Recolor`.

### La peau du joueur

`skins/strata/player.png` : 64×64 pixels, ou un multiple entier. Les places ne changeront plus. Chaque partie du corps a deux couches : la peau, puis une couche un peu plus grande (cheveux, veste, manches, bottes) qui peut rester transparente.

| Partie | Taille (l × h × p) | Peau | Couche du dessus |
|---|---|---|---|
| Tête | 8 × 8 × 8 | (0, 0) | (32, 0) |
| Corps | 8 × 12 × 4 | (0, 16) | (24, 16) |
| Bras droit | 3 × 11 × 4 | (0, 32) | (0, 48) |
| Bras gauche | 3 × 11 × 4 | (16, 32) | (16, 48) |
| Jambe droite | 4 × 11 × 4 | (32, 32) | (32, 48) |
| Jambe gauche | 4 × 11 × 4 | (48, 32) | (48, 48) |

Le visage est à (8, 8). Les bras de la vue à la première personne utilisent les mêmes places. Le carré de 16 pixels à (48, 16) est réservé. Un pixel est peint ou transparent (alpha sous 128) : pas de demi-transparence. La peau de base ne doit pas avoir de trou.

Ce PNG de pack change l'apparence **par défaut**. Pour sa propre apparence, pas besoin de pack : voir ci-dessous.

### Sa propre apparence

Menu principal ou pause → **Apparence**. Les images vont dans le dossier `skins/` des données du jeu ; son chemin est affiché à l'écran.

- Format : PNG de **64 × 64** pixels, ou un multiple entier (128, 192, 256… jusqu'à 512 de côté), 4 Mo au plus, places du tableau ci-dessus.
- La peau de base doit être entièrement peinte ; la couche du dessus peut être ajourée. Une image refusée est expliquée à l'écran (taille reçue, premier pixel transparent), et l'apparence du jeu est portée à la place.
- **Créer un modèle à peindre** écrit `template.png` (64 × 64, une couleur par partie) et `guide/guide.png` (le même en grand, avec le nom de chaque face : [exemple](captures/skin-guide-fr.png)). **Exporter en PNG** part de ce qui est fait dans l'éditeur. Aucun des deux n'écrase une image existante, sauf l'ancien guide.

### Ce que propose l'éditeur

Coiffures, tenues et visages sont des fichiers de pack ; un pack de ressources peut en ajouter ou en remplacer.

```ron
// skin_parts/moustache.ron
SkinPart(
    kind: Face,          // Body, Face, Outfit ou Hair : peints dans cet ordre
    order: 4,            // le plus petit est proposé en premier et porté par défaut
    colors: { 'h': ("player_hair", 1) },
    layers: [Drawing(at: (10, 14), rows: ["hhhh"])],   // couches des peaux, sur 64 × 64
)
```

```ron
// skin_colors/eyes.ron
SkinColor(
    ramp: "player_eyes",                 // rampe de la palette que le joueur recolore
    order: 1,
    colors: ["#6b4526", "#3f6fa8"],      // 11 au plus, en plus de la couleur de la palette
)
```

Une pièce qui utilise les rampes `player_*` suit les couleurs du joueur ; le jeu recalcule les ombres et les lumières. Noms affichés : `skin-part-<namespace>-<nom>` et `skin-color-<namespace>-<nom>` dans `lang/`.

Pour ne changer que des couleurs, un `Recolor` de `strata:player` remplace ses rampes : `player_skin`, `player_hair`, `player_shirt`, `player_coat`, `player_scarf`, `player_trousers`, `player_boots`.

## Équipement porté

`worn_looks/<nom>.ron` dit ce que montre un objet porté : des modèles enfilés sur celui du porteur.

```ron
WornLook(
    skin: "strata:gold_plate_armor",       // facultatif : à la place de la peau de chaque modèle
    skins: {"mod:golem_chest": "mod:rust"},  // facultatif : une autre peau pour l'un d'eux
    items: {
        "strata:gold_plate_chestplate": ["strata:plate_chest", "strata:plate_sleeves"],
    },
    unless: {"strata:cloak": [Back]},      // modèle caché si quelque chose se voit à cet emplacement
)
```

- Chaque modèle (`rigs/`) nomme avec `over` celui qu'il recouvre : `strata:player` (le corps), `strata:player_hands` (les bras à la première personne) ou un monstre. Un plastron sans manches pour `player_hands` laisse les bras nus à la première personne.
- Un pack remplace l'apparence d'un objet **sur les modèles qu'il habille seulement**. Une liste vide cache l'objet partout. Un fichier fautif est signalé et l'apparence d'avant reste.
- Ordre de dessin, de la peau vers l'extérieur : jambes, pieds, torse, tête, amulette, ceinture, cape, dos.
- **Épaisseur** (`inflate`), pour que rien ne clignote : deux surfaces ne doivent jamais être au même endroit. La seconde couche de la peau prend 0,5 (tête), 0,35 (corps), 0,3 (bras), 0,25 (jambes). Armure légère : 0,4 à 0,75 ; moyenne : 0,5 à 1 ; lourde : 0,6 à 1,18 ; ceinture 1,25 ; col de cape 1,3.
- Les os `cape` et `cape_end` du joueur bougent avec la vitesse : une cape met ses cubes dessus.

Peaux à recolorer par `Recolor` :

| Peau | Taille | Rampe à remplacer | Pour |
|---|---|---|---|
| `light_armor` | 64 × 64 | `armor_leather` | cuir, tissu |
| `mail_armor` | 64 × 64 | `armor_iron` (cuir des bords : `armor_leather`) | mailles, écailles |
| `plate_armor` | 64 × 64 | `armor_iron` | plates |
| `leather_backpack` | 64 × 32 | `stick` (boucles et bords) | palier du sac |
| `wool_cloak` | 64 × 32 | `wool` | cape |

Pour voir le résultat sans carte graphique : `strata --render-worn <dossier>`.

## Teinture de l'équipement

`dyeing/<nom>.ron` dit quels objets se teignent et où. Le jeu en tire une peau et un calque d'icône gris, multipliés par la couleur.

```ron
Dyeing(
    swap: {"armor_leather": "dyed_skin", "leather": "dyed"},  // ces rampes prennent la couleur
    colors: {'2': ("dyed_skin", 2)},
    skin: [Drawing(at: (32, 9), rows: ["2222"])],             // tissu ajouté sur les peaux
    items: [
        Dyed(names: ["strata:leather_cap"]),
        Dyed(names: ["mod:iron_hat"], icon: [/* 16 lignes, comme un Sprite */]),
    ],
)
```

- Peindre en gris (rampes `dyed` et `dyed_skin`) : le gris 200 donne la couleur exacte de la teinture, plus sombre pour les ombres.
- Tout le reste garde sa couleur. Laisser voir le matériau : une bande suffit sur du métal.
- Un PNG n'a pas de rampe : il est teint en entier, sauf si `skin` ou `icon` disent où.

## Tenue en main

`grips/<nom>.ron` dit comment un objet est tenu, par famille (`Block`, `Flat`, `Tool`, `Weapon`) ou objet par objet (l'objet nommé gagne) :

```ron
Grip(
    items: ["strata:torch"],                          // ou fits: [Tool, Weapon]
    held: Hold(size: 12, grab: (8, 2, 8), turn: (-60, 0, 0)),
    view: Hold(size: 10, grab: (8, 3, 8), turn: (0, -20, 0)),
)
```

L'objet est un cube de 16 pixels ; une image plate est au milieu, face au sud. `size` : taille du cube une fois tenu, en seizièmes de bloc. `grab` : le point de l'objet qui est dans la main. `turn` : tangage, lacet, roulis en degrés. `at` : décalage. `held` sert au corps, `view` à la première personne (`held` si absent).

## Particules

Les particules (éclats d'un bloc cassé, gouttes sous les plafonds, éclaboussures, bulles) sont décrites dans `particles/<nom>.ron` ; un pack de ressources peut les remplacer.

```ron
// particles/water_drip.ron
Particle(
    lifetime: (4.0, 5.0),      // secondes, tirées entre les deux
    size: (0.09, 0.09),        // côté du carré, en blocs
    gravity: 14.0,             // blocs/s², négatif pour monter (bulles)
    hang: 1.2,                 // secondes accrochée avant de tomber
    chance: 0.25,              // chance d'apparaître quand le jeu regarde l'émetteur
    impact: (particle: "strata:water_splash", count: 4),
)
```

Sans `texture`, la particule montre un morceau de 4 × 4 pixels de la texture du bloc qui l'émet (avec la couleur du biome) ; avec `texture: Some("strata:bubble")`, l'image entière. Autres champs : `color` (multiplie la texture), `speed`, `drag`, `collides`, `glows` (brille dans le noir), `in_liquid` (ne vit que dans un liquide), `burst` (nombre d'éclats à la casse, réglage « complètes »), `default_for` (particule par défaut d'un rôle).

Un bloc choisit ses particules : `particles: (breaking: None, drip: Some("strata:water_drip"), ambient: Some("strata:bubble"))`. Un bloc sans `breaking` lance la particule déclarée par défaut pour la casse (`default_for: Some(Breaking)`, dans le jeu de base `strata:block_fragments`) ; un pack peut en déclarer une autre, celui de plus haute priorité l'emporte.
