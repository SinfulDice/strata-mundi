# Contenu chiffré et équilibrage

Cibles fixées avec l'utilisateur. Toutes les valeurs de jeu vivent dans les packs (RON) : les ajuster ne demande jamais de toucher au code.

## Contenu visé à la v0.13 (jeu solo complet)

| Élément | Cible | Répartition indicative |
|---|---|---|
| Blocs | Pas d'objectif chiffré | Ce que demande le contenu ; familles de blocs générées automatiquement |
| Mobs (hors boss) | **~100** | v0.4 ~20, v0.6 +15 (bestiaire mythologique), v0.9 +10, v0.10 ~40 (≈10 par dimension), v0.11 +5, v0.12 +10 |
| Sorts | **~80** | 10 par école : ~7 par école en v0.9, ~3 sorts divins par école en v0.12 |
| Boss principaux | Ce que demande le contenu | Boss de structure, boss magiques, boss de dimension, Ianitor, épreuves divines, Arbiter |
| **Boss secondaires** | En plus des principaux | **Errants** (créatures uniques et rares qui parcourent un biome), **d'événement** (lune de sang, éclipse, raid), **de quête** (contrats de taverne), **gardiens de gisements** (protègent un grand gisement ou un trésor) |

## Durée et rythme

- **50-80 h jusqu'à Ianitor**, dont **~20 h dans Terra**.
- Progression **rapide au début, plus lente ensuite** : fer en ~1 h, diamant en ~5 h (joueur moyen), puis paliers plus longs (Ignium, Nihilium, Siderium, Divinium).
- La **voie mécanique** prend environ **1,5× plus de temps** que la voie magique pour atteindre un même palier, mais une usine terminée produit sans limite.

## Difficulté

- **Boss : exigeants mais pas trop.** On apprend leurs attaques ; un joueur bien préparé gagne en quelques essais.
- **Épreuves divines : 3 à 6 essais** pour un joueur moyen ; Arbiter le plus dur.
- Mobs à force fixe par espèce, bonus dans leur environnement naturel, pas de difficulté qui monte avec le temps.

## Ressources

- **Finies comme Minecraft** : un minerai miné ne revient pas ; on explore plus loin.
- **Non farmables** (aucune machine, aucune ferme ne peut les produire) : butin de boss et uniques nommés, matériaux magiques, cornes et fragments de licorne, sceaux, pièces de bâton. Tout le reste peut s'automatiser par la mécanique.

## Feu (v0.2, `blocks/fire.ron`, champ `fire`)

Valeurs de Minecraft (difficulté normale), toutes réglables dans le pack ; bornes dans `FireDef::clamped`.

| Champ | Défaut | Bornes | Effet |
|---|---|---|---|
| `tick_rate` | 30 | 1-10 000 | Ticks minimum entre deux pas d'un feu |
| `tick_jitter` | 10 | 1-1 000 | Le pas dure `tick_rate` + 0 à `tick_jitter − 1` ticks |
| `max_age` | 15 | 1-15 | Âge maximal : le feu ne se propage plus, et peut mourir |
| `bare_age` | 3 | 0-15 | Sans combustible voisin, meurt au-delà de cet âge |
| `burn_out_odds` | 4 | 1-10 000 | À l'âge maximal, 1 chance sur N de mourir (sauf sur un combustible) |
| `side_odds`, `vertical_odds` | 300, 250 | 1-100 000 | Un voisin prend avec `burn` chances sur N (côtés, dessus-dessous) |
| `rekindle_chance`, `rekindle_base` | 5, 10 | 0-10 000, 1-10 000 | Le voisin consumé devient un feu avec 5 chances sur (âge + 10) |
| `spread_bonus`, `spread_age_base` | 54, 30 | 0-10 000, 1-10 000 | L'air voisin s'allume avec `(catch + 54) / (âge + 30)` chances… |
| `spread_odds` | 100 | 1-100 000 | … sur 100, et 100 de plus par bloc au-delà d'un au-dessus |
| `spread_reach`, `spread_below`, `spread_above` | 1, 1, 4 | ≤ 3, ≤ 3, ≤ 8 | Zone d'air allumable : 3 × 6 × 3 par défaut |

Inflammabilité `(catch, burn)` des blocs : bûches (5, 5), planches (5, 20), feuilles (30, 60), herbes, fougères, buissons, fleurs (60, 100), liane (15, 100).

## Recettes de base (v0.3, `recipes/` du pack `strata`)

Coûts de Minecraft, pour qu'un joueur habitué ne soit pas dérouté. « Départ » : connue dès le début (sinon apprise en la posant, ou toutes connues selon l'option de monde).

| Résultat | Ingrédients | Grille | Départ |
|---|---|---|---|
| 4 planches (par essence) | 1 bûche de la même essence | 2×2 | oui |
| 4 bâtons | 2 planches quelconques en colonne | 2×2 | oui |
| Établi | 4 planches quelconques en carré | 2×2 | oui |
| 4 torches | 1 charbon sur 1 bâton | 2×2 | oui |
| Coffre | 8 planches quelconques en anneau | 3×3 | oui |
| Tonneau | 6 planches + 2 bâtons (haut et bas) | 3×3 | non |
| Grès | 4 sables en carré | 2×2 | non |
| 4 boues | 4 terres + 1 seau d'eau (le seau revient vide) | 3×3, sans forme | non |
| Bateau (par essence) | 5 planches de l'essence en U | 3×3 | non |

| Four | 8 pierres taillées en anneau | 3×3 | oui |
| Fumoir | four + 4 bûches en croix | 3×3 | non |
| Haut fourneau | four + 5 lingots de fer + 3 pierres polies | 3×3 | non |
| Tailleur de pierre | 1 lingot de fer sur 3 pierres | 3×3 | non |
| Forge | 3 lingots de fer sur 1 four entouré de 5 galets | 3×3 | non |
| Tannerie | 4 bâtons en cadre autour d'1 boue, sur 3 planches | 3×3 | oui |
| Métier à tisser | 3 bâtons sur 3 fibres végétales sur 3 planches | 3×3 | oui |
| 4 briques de pierre / pierres polies / grès taillés | 4 pierres / briques / grès en carré | 2×2 | non |

Butin associé : la pierre donne de la pierre taillée, les minerais de charbon un charbon, les minerais de diamant un diamant (pioche requise). Les outils en bois et en pierre sont des recettes de départ (voir « Outils, armes et armures »).

### Familles de blocs (v0.3, jalon 16, `block_forms/`, `block_families/`)

Mêmes coûts pour tous les matériaux ; façon Minecraft, sauf ce qui est noté. Le tailleur ne travaille pas le bois.

| Forme | Établi | Tailleur (1 bloc) |
|---|---|---|
| Dalle | 3 blocs en ligne → 6 ; 2 dalles → 1 bloc | 2 |
| Escalier | 6 blocs → 4 | 1 |
| Muret | 6 blocs (2 lignes de 3) → 6 | 1 |
| Pilier | 2 blocs en colonne → 2 | 1 |
| Poutre (bois) | 3 planches en colonne → 3 | — |
| Poli, briques, taillé | 4 blocs en carré → 4 | 1 |
| Ciselé | 3 blocs en colonne → 3 (Minecraft : 2 dalles → 1) | 1 |
| Fissuré | four : 1 → 1 | — |
| Moussu | 1 bloc + 1 liane → 1 | — |

| Matériau de base | Ingrédients |
|---|---|
| 4 briques | 4 terres cuites en carré (pas d'argile dans le jeu) |
| 2 briques de boue | 2 boues + 2 fibres végétales |
| 1 grès rouge | 4 sables rouges en carré |
| Terre cuite | 1 boue au four |

### Menuiserie et meubles (v0.3, jalon 16b, `block_forms/`, `recipes/`)

Par essence de bois sauf mention ; façon Minecraft, sauf ce qui est noté.

| Objet | Établi |
|---|---|
| Porte | 6 planches (2 colonnes) → 3 |
| Trappe | 6 planches (2 lignes) → 2 |
| Portillon | bâton, planche, bâton × 2 lignes → 1 |
| Barrière | planche, bâton, planche × 2 lignes → 3 |
| Échelle | 6 bâtons + 1 planche → 3 (Minecraft : 7 bâtons ; la planche donne l'essence) |
| Panneau | 6 planches + 1 bâton → 3 |
| Bibliothèque | 6 planches + 3 livres → 1 |
| Chaise | 4 planches + 2 bâtons → 2 |
| Table | 3 planches + 4 bâtons → 2 |
| Étagère | 3 planches + 2 bâtons → 2 |
| Tapis (16 couleurs) | 2 blocs de laine → 3 |
| Pot de fleurs | 3 terres cuites → 3 (Minecraft : 3 briques → 1) |
| Chaîne | pépite, lingot, pépite de fer → 1 |

| Valeur | Base |
|---|---|
| Panneau | 4 lignes de 18 caractères |
| Étagère, pot | 3 objets, 1 plante |
| Collision des barrières et portillons fermés | 1,5 bloc |
| Combustible (menuiserie et meubles en bois) | 200 ticks |
| Distance du texte des panneaux | très bas 0, bas et DS 8, moyen 16, élevé 24, ultra 32 blocs |

Règle vérifiée par un test sur toutes les familles : aucun aller-retour entre établi, tailleur et four ne rend plus de matière qu'il n'en prend. Combustibles : escalier et poutre en bois 300 ticks, dalle en bois 150. Portées en surplomb : celles du matériau (briques 6, briques de boue 4, grès rouge 3).

### Couleurs, tableaux et bannières (v0.3, jalon 16c, `dyes/`, `recipes/`)

Seize teintures : blanc, gris clair, gris, noir, marron, rouge, orange, jaune, vert clair, vert, cyan, bleu clair, bleu, violet, magenta, rose.

| Teinture | Source (1 → 1) |
|---|---|
| Blanche, rouge, jaune, bleue, violette | pâquerette, coquelicot, pissenlit, bleuet, lavande |
| Marron, noire | champignon brun, charbon (ou charbon de bois) |
| Orange, cyan | roche ferrugineuse, roche vert-de-gris |
| Verte | four : 1 cactus |
| Gris clair, grise, vert clair, bleu clair, magenta, rose | mélange de 2 teintures → 2 |
| Orange, verte, cyan, violette, marron | aussi par mélange de 2 → 2 |

| Objet | Établi |
|---|---|
| Bloc de laine blanche | 4 laines → 4 (la laine vient du métier à tisser) |
| Laine, terre cuite, verre teints | 8 blocs de n'importe quelle couleur + 1 teinture → 8 |
| Poudre de béton | 4 sables + 4 graviers + 1 teinture → 8 ; durcit au contact de l'eau |
| Tableau | 7 bâtons + 1 bloc de laine + 1 teinture → 1 |
| Bannière | 6 blocs de laine d'une couleur + 1 bâton → 1 |
| Métier à bannières | 2 bâtons + 1 bloc de laine + 3 planches → 1 |

| Valeur | Base |
|---|---|
| Couche de bannière | 1 teinture ; 6 couches au plus ; 16 motifs |
| Copie d'une bannière | 1 bannière unie de la même couleur, sans teinture |
| Images de tableau | 11, de 1 × 1 à 4 × 2 blocs ; changer d'image est gratuit |
| Motifs de bannières visibles | 3 fois la distance des panneaux ; même plafond de nombre par préréglage |
| Laine, tapis, bannières, tableaux | inflammables ; terre cuite, béton et verre ne brûlent pas |

## Cuisson et combustibles (v0.3, `cooking/`, `fuels/`)

Valeurs de Minecraft, en ticks d'un four en pierre (20 ticks = 1 s ; une cuisson = 200 ticks).

| Combustible | Durée | Cuissons (four en pierre) |
|---|---|---|
| Charbon, charbon de bois | 1 600 | 8 |
| Seau de lave (rend le seau) | 20 000 | 100 |
| Bateau | 1 200 | 6 |
| Bûche, planche, établi, coffre, tonneau, bibliothèque | 300 | 1,5 |
| Bâton | 100 | 0,5 |

| Recette | Type | XP |
|---|---|---|
| Minerai de fer / cuivre → lingot | minerai | 0,7 |
| Minerai d'or → lingot, minerai de diamant → diamant | minerai | 1 |
| Minerai de charbon → charbon | minerai | 0,1 |
| Sable → verre, pierre taillée → pierre | divers | 0,1 |
| Bûche → charbon de bois | divers | 0,15 |

L'expérience compte une fois par cuisson, même avec le module de double sortie (sinon il doublerait aussi l'XP). Le four cuit tous les types, le haut fourneau les minerais, le fumoir la nourriture (aucune avant le jalon 8), ces deux-là deux fois plus vite (et le combustible brûle d'autant plus vite).

## Expérience (v0.3, jalon 9, `experience.ron`, `entities/xp_orb.ron`)

Courbe de Minecraft : passer du niveau L à L + 1 coûte 7 + 2L points jusqu'au niveau 15, 5L − 38 de 16 à 30, 9L − 158 ensuite. Niveau 1 = 7 points, 5 = 55, 10 = 160, 16 = 352, 30 = 1 395, 31 = 1 507, 40 = 2 920.

| Source | Expérience |
|---|---|
| Minerai de charbon (et profond) | 0 à 2 points, avec une pioche |
| Minerai de diamant (et profond) | 3 à 7 points, avec une pioche en fer ou mieux |
| Minerais de fer, cuivre, or | rien au minage ; l'XP vient du four (tableau des cuissons) |
| Four | l'XP des cuissons (0,1 à 1 par cuisson), donnée au retrait des résultats ; lâchée en orbes si le four est cassé |
| Mort (jalon 10) | 7 points par niveau, 100 au plus, en orbes |

| Orbes | Valeur |
|---|---|
| Valeurs | 1, 3, 7, 17, 37, 73, 149, 307, 617, 1 237, 2 477 (un don se découpe en 16 orbes au plus) |
| Attirance | à moins de 8 blocs des yeux, accélération 0,1 × (1 − d/8)² bloc/tick |
| Ramassage | à 0,5 bloc de la boîte du joueur |
| Fusion | à moins de 1 bloc, toutes les 20 ticks |
| Durée de vie | 300 s |
| Limite | 256 orbes par dimension (au-delà, les points rejoignent l'orbe la plus proche) |

Dépenses : l'enclume coûte des **niveaux** (tableaux ci-dessous) ; la magie (v0.9) paiera par la même API.

## Casse et outils (v0.3, champs `hardness` et `tool` des blocs)

Formule de Minecraft : un bloc cède après **dureté × 30 / vitesse** ticks (dureté × 1,5 s à mains nues) avec le bon outil ou quand aucun n'est requis, **dureté × 100** ticks sans l'outil requis (et alors sans butin). Dureté négative : incassable. Le serveur accepte une casse jusqu'à `max(2 ticks, 10 %)` en avance (latence).

Niveaux de minage : 0 bois, 1 pierre, 2 fer et or, 3 diamant (Ignium, Nihilium, Siderium au-delà). Vitesses : main 1, bois 2, pierre 4, fer 6, diamant 8, or 12 (table des tiers ci-dessous).

| Blocs | Dureté | Outil | Requis (niveau) |
|---|---|---|---|
| Pierre, pierre profonde, grès, terres cuites, roches ferreuse et vert-de-gris, lanterne | 1,5 / 3 / 0,8 / 1,25 / 1,8 / 3,5 | pioche | oui (0) |
| Minerais de charbon (et profond) | 3 / 4,5 | pioche | oui (0) |
| Minerais de cuivre, de fer (et profonds) | 3 / 4,5 | pioche | oui (1) |
| Minerais d'or, de diamant (et profonds) | 3 / 4,5 | pioche | oui (2) |
| Obsidienne | 50 | pioche | oui (3) |
| Glace | 0,5 | pioche | non |
| Bûches, planches, coffre, tonneau, bibliothèque, blocs et pied de champignon | 2 / 2 / 2,5 / 2,5 / 1,5 / 0,2 | hache | non |
| Terre, herbe, podzol, mycélium, boue, sables, gravier | 0,5-0,6 | pelle | non |
| Bloc de neige | 0,2 | pelle | oui (0) |
| Feuilles, liane | 0,2 | cisailles | non (butin seulement aux cisailles) |
| Plantes, fleurs, torche | 0 (instantané) | — | — |
| Socle, liquides | incassable | — | — |

## Outils, armes et armures (v0.3, `tiers/`, `armor_weights/`, `items/`)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17).

| Tier | Niveau | Vitesse | Utilisations | Dégâts ajoutés | Enchantabilité | Emplacements d'amélioration |
|---|---|---|---|---|---|---|
| Bois | 0 | 2 | 59 | 0 | 15 | 0 |
| Pierre | 1 | 4 | 131 | 1 | 5 | 0 |
| Fer | 2 | 6 | 250 | 2 | 14 | 1 |
| Or | 2 | 12 | 48 | 1 | 22 | 2 |
| Diamant | 3 | 8 | 1 561 | 3 | 10 | 2 |
| Ignium, Nihilium, Siderium | 4, 5, 6 | à définir (v0.10-v0.11) | | | | |

| Outil | Recette (M = matériau, S = bâton) | Particularité |
|---|---|---|
| Pioche, hache, pelle, houe, épée | formes de Minecraft ; bois (toute planche) et pierre (pierre taillée) connus au départ | épée : 4 + dégâts du tier, 1,6 coup/s |
| Cisailles | 2 lingots de fer en diagonale | vitesse 5, 238 utilisations |
| Faucille | 3 lingots de fer en crochet + 1 bâton | tier fer, coupe à 2 blocs autour (une utilisation) |
| Burin | 1 lingot de fer sur 1 bâton | tier fer, 128 utilisations |
| Outil multi-usage | 5 lingots de fer + 2 bâtons | pioche + hache + pelle au niveau du fer, 150 utilisations (au lieu de 250) |

Armures : protection par pièce (tête / torse / jambes / pieds), utilisations = facteur × (11 / 16 / 15 / 13), quantités de Minecraft (5 / 8 / 7 / 4 du matériau) à la station du matériau (voir « Stations de travail »).

| Ensemble | Poids | Protection | Total | Facteur | Matériau |
|---|---|---|---|---|---|
| Cuir | légère | 1 / 3 / 2 / 1 | 7 | 5 | cuir |
| Tissu | légère | 1 / 2 / 2 / 1 | 6 | 4 | tissu |
| Mailles de fer | intermédiaire | 2 / 5 / 4 / 1 | 12 | 13 | anneaux de fer (1 lingot → 2) |
| Plates de fer | lourde | 2 / 6 / 5 / 2 | 15 | 15 | lingots de fer |
| Mailles d'or | intermédiaire | 1 / 4 / 3 / 1 | 9 | 6 | anneaux d'or |
| Plates d'or | lourde | 2 / 5 / 4 / 2 | 13 | 7 | lingots d'or |
| Écailles de diamant | intermédiaire | 3 / 6 / 5 / 2 | 16 | 28 | écailles de diamant (1 diamant → 2) |
| Plates de diamant | lourde | 3 / 7 / 5 / 3 | 18 | 33 | diamants |

| Poids (par pièce) | Vitesse | Endurance | Mana |
|---|---|---|---|
| Légère | 0 | 0 | 0 |
| Intermédiaire | 0 | 2,5 % | 2,5 % |
| Lourde | 2,5 % (−10 % pour l'ensemble) | 5 % | 5 % |

Matériaux : fibre végétale (hautes herbes et fougères sans cisailles, 1 chance sur 4), tissu = 3 fibres (métier à tisser), cuir = vache, ou 4 fibres + 1 boue à la tannerie (provisoire), anneaux = 2 lingots + 1 charbon → 4, écailles de diamant = 1 diamant → 2 (forge).

## Améliorations, enclume et marteau de mineur (v0.3, `upgrades/`, `anvil.ron`)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17). Les coûts « XP » sont des **niveaux** d'expérience, payés depuis le jalon 9 (gratuits en créatif). Chaque niveau **remplace** le précédent ; un même effet ne se cumule pas entre améliorations (le plus fort compte).

| Amélioration (famille) | Objets | Niveau 1 | Niveau 2 | Niveau 3 |
|---|---|---|---|---|
| Aiguisage (artisanal) | outils, armes | +10 % dégâts et vitesse de minage ; 2 lingots de cuivre, 2 XP | +20 % ; 2 lingots de fer, 4 XP | +30 % ; 1 diamant, 7 XP |
| Renfort (artisanal) | outils, armes, armures | +20 % utilisations, +1 protection ; 2 lingots de fer, 2 XP | +40 %, +2 ; 4 lingots de fer, 4 XP | +60 %, +3 ; 2 diamants, 7 XP |
| Allègement (artisanal) | armures | −25 % de poids ; 4 tissus, 2 XP | −50 % ; 2 lingots d'or, 4 XP | −75 % ; 2 diamants, 7 XP |

Renfort et allègement s'excluent. Emplacements artisanaux : fer 1, or 2, diamant 2, cuir et tissu 1, bois et pierre 0.

| Marteau de mineur | Tier | Vitesse | Utilisations | Recette |
|---|---|---|---|---|
| Pierre | pierre (niveau 1) | 2,4 | 262 | 5 pierres taillées + 2 bâtons |
| Fer | fer (2) | 3,6 | 500 | 5 lingots de fer + 2 bâtons |
| Or | or (2) | 7,2 | 96 | 5 lingots d'or + 2 bâtons |
| Diamant | diamant (3) | 4,8 | 3 122 | 5 diamants + 2 bâtons |

Vitesse = 60 % de la pioche du tier, utilisations = deux fois celles du tier. Emplacements : une tête (`strata:area`), plus les emplacements artisanaux du tier (fer 1, or et diamant 2 ; pierre 0).

| Tête élargie | Zone | Coût |
|---|---|---|
| Niveau 1 | 3×1 | 4 lingots de fer, 3 XP |
| Niveau 2 | 5×1 | 8 lingots de fer, 5 XP |
| Niveau 3 | 3×3 | 8 lingots d'or, 8 XP |
| Niveau 4 | 3×5 | 3 diamants, 12 XP |
| Niveau 5 | 5×5 | 6 diamants, 18 XP |

Temps de casse de la zone = celui du bloc le plus dur qu'elle emporte ; une utilisation par bloc cassé.

| Réparation (`anvil.ron`) | Valeur |
|---|---|
| Une unité du matériau de l'objet (lingot du tier, planches, pierre taillée, cuir, tissu) | rend 25 % des utilisations (arrondi au-dessus), autant d'unités que nécessaire |
| Deux objets identiques (le second sans amélioration) | utilisations additionnées + 12 % d'un neuf |
| Coût en niveaux | 1 la première fois, +1 par réparation précédente de l'objet, 10 au plus |
| Enclume | 7 lingots de fer ; ne s'use pas |

## Accessoires, ensembles et mobilité (v0.3, `items/`, `sets/`, `bench_recipes/`, `mobility.ron`)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17). Un même effet (même stat, même opération) ne se cumule pas : de toutes les pièces portées et des bonus d'ensemble atteints, seul le plus fort compte.

| Objet (case) | Effet porté | Recette (joaillier sauf mention) |
|---|---|---|
| Anneau de vitalité (anneau) | +4 vie max (appliqué au jalon 8) | 1 lingot d'or, 2 lingots de cuivre |
| Amulette de respiration courte (amulette) | +5 s de souffle (jalon 8) | 2 lingots de cuivre, 1 lingot de fer, 1 tissu |
| Ceinture à fioles (ceinture) | +3 emplacements de potion (potions à venir) | 3 cuirs, 1 lingot de fer |
| Cape de laine (cape) | +4 isolation contre le froid (jalon 8) | métier à tisser : 4 laines, 2 fibres végétales |
| Ceinture de course (ceinture) | esquive | 2 cuirs, 1 lingot d'or, 1 lingot de cuivre |
| Bottes de saut (pieds, légères, protection 1, 65 utilisations) | +1 saut en l'air | forge : 1 paire de bottes en cuir, 2 lingots d'or, 1 charbon |
| Bottes à crampons (pieds, légères, protection 1, 65 utilisations) | escalade | forge : 1 paire de bottes en cuir, 2 lingots de fer, 1 charbon |
| Joaillier | — | à l'établi : 2 lingots de cuivre, 1 lingot de fer, 3 planches |
| Laine | — | métier à tisser : 1 bloc de laine de n'importe quelle couleur, ou 6 fibres végétales (provisoire) |

| Chapeaux et vêtements (v0.4, `strata:clothes`) : ni protection, ni effet, ni usure | Recette |
|---|---|
| Chapeau de paille | grille : 4 fibres végétales (appris avec la première fleur) |
| Couronne de fleurs | grille : 3 fleurs, 2 fibres végétales (appris avec la première fleur) |
| Haut-de-forme, jupe plissée | métier à tisser : 5 tissus, 1 cuir |
| Chapeau pointu | métier à tisser : 5 tissus, 1 cuir, 1 lingot d'or |
| Toque de chef | métier à tisser : 4 tissus |
| Gilet | métier à tisser : 5 tissus, 2 fibres végétales |
| Salopette | métier à tisser : 7 tissus |
| Bonnet à pompon, chaussons lapins, pull en laine | métier à tisser : 3, 4 et 6 laines |
| Teindre une pièce (métier à bannières) | 1 teinture, ou 2 à mélanger ; laver : gratuit |

| Ensemble (4 pièces) | 2 pièces | 3 pièces | 4 pièces |
|---|---|---|---|
| Cuir | +1 protection | — | +2 protection, +1 isolation |
| Tissu | +1 isolation | — | +3 isolation |
| Mailles de fer | +1 protection | — | +2 protection, −20 % de poids |
| Plates de fer | +1 protection | — | +3 protection |
| Mailles d'or | +1 protection | — | +2 protection, +2 vie max |
| Plates d'or | +1 protection | — | +2 protection, +2 vie max |
| Écailles de diamant | +1 protection | +2 protection | +3 protection, −20 % de poids |
| Plates de diamant | +1 protection | +2 protection | +4 protection |

Le bonus atteint remplace le précédent. Une pièce cassée (option « Objets usés ») ne compte pas.

| Mobilité (`mobility.ron`) | Valeur |
|---|---|
| Saut en l'air | 7,6 blocs/s vers le haut (saut au sol : 8,4), une nouvelle pression de Sauter ; rendu seulement en touchant le sol (pas en grimpant) ; 3 au plus (`max_air_jumps`, 0 à 5) |
| Esquive | 14 blocs/s pendant 4 ticks (≈ 2,8 blocs), recharge 30 ticks (1,5 s) |
| Escalade | 2,4 blocs/s en avançant contre un mur ; accroupi : on reste accroché |

## Stations de travail (v0.3, `bench_recipes/`, `benches/`)

Chaque matériau a sa station ; aucune armure ne se fait à l'établi. Valeurs de départ, à ajuster avec la crate `balance` (jalon 17).

| Station | Recettes | Coût particulier |
|---|---|---|
| Forge (32) | lingots de fer, d'or et de cuivre (4 minerais + 1 charbon → 5, instantané ; le four : 1 → 1 en 10 s, 8 par charbon) ; anneaux de fer et d'or, écailles de diamant ; mailles de fer et d'or, plates de fer, d'or et de diamant, écailles de diamant (4 pièces chacune) ; bottes de saut et à crampons | 1 charbon (ou charbon de bois) par pièce de métal ; pas pour les écailles |
| Tannerie (5) | cuir (provisoire : 4 fibres + 1 boue), casque, tunique, pantalon, bottes en cuir | — |
| Métier à tisser (7) | tissu (3 fibres), laine (1 bloc de laine, ou 6 fibres, provisoire), capuche, tunique, pantalon, chaussures en tissu, cape de laine, chapeaux et vêtements décoratifs | — |
| Joaillier (4) | anneau de vitalité, amulette de respiration courte, ceinture à fioles, ceinture de course | — |

Ce que le charbon ajoute : un ensemble de plates (24 lingots) brûle 4 charbons ; un ensemble de mailles (24 anneaux = 12 lingots) 6 charbons d'anneaux + 4 de pièces.

## Coffres et fours améliorables (v0.3)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17).

| Tier | Coffre (cases) | Four : temps d'une cuisson | Four : cuissons par charbon | Emplacements d'amélioration |
|---|---|---|---|---|
| Bois / pierre | 27 | 10 s | 8 | 0 |
| Fer | 45 | 8 s | 10 | 1 |
| Or | 63 | 5 s | 12 | 2 |
| Diamant | 81 | 3 s | 16 | 3 |

Un coffre double a deux fois les cases **et les emplacements** de son tier (les améliorations des deux moitiés comptent pour tout le coffre) ; il monte de tier d'un coup avec **deux kits** (un par bloc), pour garder un seul tier. Le kit passe d'un tier au suivant seulement (pas de saut) ; il coûte moins que la fabrication directe du tier visé. Coffres et tonneaux (`storage_tiers/`) : 3 / 5 / 7 / 9 rangées, 0 / 1 / 2 / 3 emplacements (famille `strata:storage`).

Fours (`furnace_tiers/`) : `cook_time` 100 / 80 / 50 / 30 %, `fuel_value` 100 / 125 / 150 / 200 % (d'où 8 / 10 / 12 / 16 cuissons par charbon). Fumoir et haut fourneau : mêmes tiers, deux fois plus rapides.

| Fabrication | Coût |
|---|---|
| Tier fer / or direct | 8 lingots du métal autour du four du tier précédent |
| Tier diamant direct | 4 diamants + 4 verres autour du four en or |
| Kit fer | 5 lingots de fer + 1 pierre taillée |
| Kit or | 5 lingots d'or + 1 lingot de fer |
| Kit diamant | 3 diamants + 3 verres |

| Module (non cumulable avec lui-même) | Temps d'une cuisson | Cuissons par combustible | Résultats |
|---|---|---|---|
| Vitesse (4 fer, 4 charbon, 1 or) | 75 % | 80 % | ×1 |
| Économie (4 fer, 4 charbon, 1 seau de lave) | 100 % | 150 % | ×1 |
| Double sortie (4 fer, 4 or, 1 diamant) | 125 % | 50 % | ×2 |

Depuis le jalon 7, les modules sont des améliorations (`upgrades/furnace_*.ron`, briques `Stat` sur `strata:cook_time`, `strata:fuel_value`, `strata:output`). Non-cumul : de deux gains d'une même stat, seul le plus fort compte ; les coûts (briques négatives) s'additionnent toujours. Vitesse + double sortie : temps 75 % × 125 %, cuissons par combustible 80 % × 50 % = 40 %.

| Rangement | Coût | Valeurs |
|---|---|---|
| Coffre / tonneau fer ou or direct | 8 lingots du métal autour du tier précédent | — |
| Coffre / tonneau diamant direct | 4 diamants + 4 verres autour du tier or | — |
| Kit de rangement fer | 5 lingots de fer + 1 planche | bois → fer |
| Kit de rangement or | 5 lingots d'or + 1 lingot de fer | fer → or |
| Kit de rangement diamant | 3 diamants + 3 verres | or → diamant |
| Tri automatique | 4 planches, 4 fer, 1 lingot de cuivre | à la fermeture, et après une entrée automatique |
| Filtre | 4 planches, 4 fer, 1 tissu | 9 cases, liste acceptée ou refusée ; vide = tout passe |
| Compression | 4 planches, 4 fer, 1 lingot d'or | 9 pépites → 1 lingot, 9 lingots → 1 bloc (`compression/`) |
| Destruction | 4 planches, 4 fer, 1 obsidienne | détruit ce que son filtre désigne ; vide = rien |
| Aimant | 4 planches, 4 fer, 1 diamant | rayon 5 blocs, toutes les 10 ticks (0,5 s) ; option de monde « Aimants » |

Pépites et blocs : 1 lingot ↔ 9 pépites, 9 lingots ↔ 1 bloc (fer, or, cuivre ; diamant ↔ bloc de diamant), à la grille ou par compression.

## Sacs à dos, bourses et sacoches (v0.3)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17). Le sac à dos a **un emplacement de plus** que le coffre du même rang : il porte aussi ses améliorations propres (ramassage, établi, réservoir, nourrissage).

| Tier (`storage_tiers/backpack_*`) | Cases | Emplacements d'amélioration | Obtention |
|---|---|---|---|
| Cuir | 27 | 1 | 7 cuirs + 1 laine + 1 coffre |
| Fer | 45 | 2 | kit : 5 lingots de fer + 1 cuir |
| Or | 63 | 3 | kit : 5 lingots d'or + 1 lingot de fer |
| Diamant | 81 | 4 | kit : 3 diamants + 3 cuirs |

Pas de recette directe des tiers supérieurs : un sac ne sert jamais d'ingrédient (son contenu serait perdu) ; le kit s'utilise sur le sac **posé**.

| Amélioration de sac (famille `strata:storage`, tag `strata:backpacks`) | Coût | Valeurs |
|---|---|---|
| Ramassage | 4 cuirs, 4 fer, 1 pépite d'or | ce qui est ramassé entre d'abord, à travers le filtre |
| Nourrissage | 4 cuirs, 4 fer, 1 champignon brun | mange un aliment du sac quand rien ne serait gâché |
| Établi intégré | 4 cuirs, 4 fer, 1 établi | grille 3×3 dans l'écran du sac |
| Réservoir | 4 cuirs, 4 fer, 1 seau | 8 seaux d'un liquide (borné à 64 par le moteur) |

Tri, filtre, compression, destruction et aimant vont aussi dans un sac (aimant : rayon 5, toutes les 10 ticks, vers le joueur ; option de monde « Aimants »).

| Bourse / sacoche | Cases | Tag accepté | Coût |
|---|---|---|---|
| Bourse à graines | 9 | `strata:seeds` (fleurs, champignons ; graines avec les cultures) | 3 cuirs + 1 fibre |
| Sacoche à minerais | 9 | `strata:ores` (minerais, charbon, diamants, pépites) | 3 cuirs + 1 lingot de fer |
| Bourse à munitions | 9 | `strata:ammo` (les flèches) | 3 cuirs + 1 bâton |
| Sacoche à potions | 9 | `strata:potions` (vide jusqu'à l'alchimie) | 3 cuirs + 1 verre |

Manque pour plus tard : les tiers Ignium, Nihilium et Siderium (v0.10-v0.11) n'ont ni objets ni fichiers de tier (coffres, fours et sacs à dos).

## Jauges de survie (v0.3, `survival.ron`, `consumables/`, `damage_types/`, `status_effects/`, `contacts/`)

Valeurs de départ, à ajuster avec la crate `balance` (jalon 17).

| Jauge | Valeurs |
|---|---|
| Vie | 20 (+4 anneau de vitalité) ; régénère 1 PV / 4 s à faim ≥ 18, 1 PV / 0,5 s faim pleine avec saturation ; 6 d'épuisement par PV |
| Faim | 20, saturation de départ 5 ; 4 d'épuisement = 1 point ; sprint 0,1/bloc, saut 0,05, saut en sprint 0,2, nage 0,01/bloc, bloc cassé 0,005 (attaques : jalon 10) ; pas de sprint à 6 ou moins ; à 0 : 1 PV / 4 s, plancher 1 |
| Soif | 20 ; 75 % de l'épuisement (hors soins) + 0,0025 par tick (≈ 1 point / 80 s au repos) ; à 0 : 1 PV / 4 s, plancher 1 |
| Endurance | 100 ; sprint 0,6/tick, saut 6, esquive 20 (attaques : jalon 10) ; +1/tick après 15 ticks ; reprise du sprint à 25 ; maximum −2,5 % (intermédiaire) / −5 % (lourde) par pièce |
| Souffle | 15 s (+5 amulette) ; noyade 2 PV / s |
| Chute | 1 PV par bloc au-delà de 3 |
| Armure | 3 % par point de protection, 80 % au plus (atteint à 27 points) ; résistances en % (stat `strata:fire_resistance`) |
| Invulnérabilité | 10 ticks |
| Lave / feu | 4 / 1 PV toutes les 0,5 s au contact + brûlure 8 / 4 s (1 PV / s, seule à traverser l'invulnérabilité, éteinte dans l'eau) ; suffocation 1 PV / 0,5 s |

| Objet | Faim | Saturation | Soif | Durée | Effet | Recette / obtention |
|---|---|---|---|---|---|---|
| Baies | 2 | 0,4 | — | 0,8 s | — | buisson sans faucille (1/2) |
| Pomme | 4 | 2,4 | — | 1,6 s | — | feuilles de chêne sans cisailles (1/20) |
| Pomme cuite | 5 | 6 | — | 1,6 s | — | fumoir / four / feu de camp |
| Pain | 5 | 6 | — | 1,6 s | — | coffre du camp de départ (recette avec le blé, v0.4) |
| Champignon grillé | 4 | 4,8 | — | 1,6 s | — | champignon brun, fumoir / four |
| Bœuf, porc crus | 3 | 1,8 | — | 1,6 s | — | vache, cochon |
| Bœuf, porc cuits | 8 | 12,8 | — | 1,6 s | — | four / fumoir / feu de camp |
| Mouton cru / cuit | 3 / 6 | 1,8 / 9,6 | — | 1,6 s | — | mouton ; mêmes cuissons |
| Poulet cru / rôti | 2 / 6 | 1,2 / 7,2 | — | 1,6 s | — | poule ; mêmes cuissons |
| Lapin cru / rôti | 3 / 5 | 1,8 / 6 | — | 1,6 s | — | lapin ; mêmes cuissons |
| Truite crue / grillée | 2 / 5 | 0,4 / 6 | — | 1,6 s | — | truite ; mêmes cuissons |
| Sardine crue / grillée | 1 / 3 | 0,2 / 3,6 | — | 1,6 s | — | sardine ; mêmes cuissons |
| Œuf au plat | 4 | 4,8 | — | 1,6 s | — | œuf cuit (cru, il ne se mange pas) |
| Seau de lait | 2 | 1,2 | 6 | 1,6 s | — | seau sur une vache (rend le seau) |
| Ragoût de champignons | 6 | 7,2 | — | 1,6 s | soin ×0,5, 10 s | bol + champignons brun et rouge (rend le bol) |
| Bouteille d'eau | — | — | 6 | 1,6 s | — | bouteille remplie (eau douce) ou eau salée bouillie |
| Bouteille d'eau salée | — | — | −3 | 1,6 s | — | bouteille remplie en océan/plage |
| Gourde d'eau (4 gorgées) | — | — | 5 | 1,2 s | — | gourde (3 cuirs + 1 fibre) |
| Boire à la source (accroupi) | — | — | 2 (−1 salée) | — | — | — |
| Bandage | — | — | — | 2 s | soin 1 PV/s, 6 s ; arrête le saignement | tissu + fibre → 2 |
| Trousse de soin | — | — | — | 3 s | soin 2 PV/s, 7 s ; arrête le saignement | cuir + 3 bandages + pépite de fer |

Bol : 3 planches → 4 ; bouteille en verre : 3 verres → 3.

## Température (v0.3, `temperature.ron`, `heat_sources/`, `damage_types/freezing.ron`, `overheating.ron`)

Température ressentie en °C = somme de contributions nommées ; elle suit l'ambiance avec une constante de 20 s (≈ 2/3 du chemin en 20 s), échantillonnée toutes les 20 ticks.

| Zone | Seuils | Effet |
|---|---|---|
| Glacial | < −4 °C (on ne quitte une zone qu'à 0,5 °C au-delà de ses bornes) | effets du froid + 1 PV / 4 s (gel, `strata:cold_resistance`) |
| Froid | −4 à 8 °C | vitesse × 0,85 ; +0,003 d'épuisement de faim par tick (≈ 1 point de saturation ou de faim / 67 s) |
| Agréable | 8 à 30 °C | — |
| Chaud | 30 à 42 °C | +0,004 d'épuisement de soif par tick (soif ≈ 2,6 × plus rapide au repos) ; endurance regagnée × 0,5 |
| Brûlant | > 42 °C | effets du chaud + 1 PV / 4 s (coup de chaleur, `strata:fire_resistance`) |

| Contribution | Valeur |
|---|---|
| Biome (jour / nuit) | toundra −3 / −12 ; pics enneigés −2 / −9 ; taïga 5 / −2 ; montagnes 12 / 5 ; forêt de bouleaux 16 / 9 ; forêt 18 / 11 ; plaines 20 / 12 ; prairie 21 / 13 ; marais 23 / 17 ; jungle 31 / 24 ; savane 32 / 19 ; montagnes chaudes 27 / 17 ; désert 40 / 9 ; badlands 38 / 12 ; champignons 16 / 12 ; plage 23 / 16 ; rivière 17 / 11 ; océan 16 / 12 ; océan profond 13 / 10 ; autre 18 / 11 |
| Nuit | (nuit − jour) × (1 − lumière du jour) |
| Altitude | −0,06 °C par bloc au-dessus de y = 140 (sommet à y 270 : −7,8) |
| Eau | mouillé −6 × humidité (sèche en 60 s, 20 s près d'une source de chaleur) ; tête sous l'eau −6 de plus |
| Chaleur (la plus forte seulement ; 25 % à travers un bloc solide) | lave +20 sur 6 blocs ; feu de camp +14 sur 6 ; feu +12 sur 5 ; four, fumoir, haut fourneau allumés +10 sur 4 ; torche, lanterne +4 sur 2,5 ; décroît linéairement avec la distance |
| Abri (bloc solide ≤ 12 au-dessus) | garde 50 % de la baisse de nuit ; retire 50 % de la chaleur du jour au-delà de 30 °C |
| Vêtements | 3 °C par point vers le confort (19 °C), sans le dépasser : cape de laine 4 (+12), tissu 2/4 pièces +1/+3, cuir 4 pièces +1 ; la laine au chaud ajoute 50 % de sa chaleur ; `strata:heat_insulation` refroidit de même |
| Dimension | décalage par dimension (aucun en v0.3) |

Feu de camp : 3 bûches + 3 bâtons + 1 charbon (de bois) → 1 ; lumière 15 ; contact 1 PV / 0,5 s (feu, sans brûlure) ; la pelle l'éteint, le briquet le rallume (1 usage).

## Combat et mort (v0.3, jalon 10, `survival.ron` : `combat`, `sleep`, `gravestone`, `void_*`)

| Valeur | Valeur de base | Effet |
|---|---|---|
| Poing | 1 dégât, 4 coups/s | sans arme, ou outil qui n'est pas une arme |
| Part sans charge | 0,2 | dégâts = arme × (0,2 + 0,8 × charge²) |
| Critique | ×1,5 dès 0,9 de charge en tombant | |
| Portée | 3,5 blocs (+0,5 de marge serveur) | yeux → boîte de la cible, ligne de vue |
| Recul | 0,4 horizontal, 0,2 vertical (×charge) | mannequin : résistance 0,8 |
| Coût d'un coup | 8 d'endurance, 0,1 d'épuisement | |
| Usure | arme 1, outil 2 ; armure 1 par tranche de 4 dégâts | |
| Épée en diamant | 7 dégâts (4 + tier 3), 1,6 coup/s : 12,5 ticks de recharge | |
| Mannequin | 1000 PV comptés, entier après 100 ticks sans coup | |
| Vide | sous y = −32, 4 dégâts par tick | |
| Sommeil | lumière du jour ≤ 0,3, aucun danger à 8 blocs, 100 ticks | |
| Mort, « tout lâcher » | XP lâchée = 7 × niveau, 100 au plus (`experience.ron`) | délai de ramassage des objets (40 ticks) |

### Arc et flèches (v0.4, jalon 8a, `items/bow.ron`, `items/arrow.ron`)

| Valeur | Arc |
|---|---|
| Dégâts, entièrement bandé | 6 (épée de fer : 6 ; épée de bois : 4) |
| Temps pour bander | 1,1 s, soit au mieux 5,5 dégâts par seconde (épée de bois 6,4 ; de fer 9,6) |
| Puissance selon la part `t` bandée | (t² + 2t) ÷ 3 ; rien sous 20 % |
| Vitesse de la flèche | 42 blocs par seconde × puissance |
| Écart au plus | 6° à peine bandé, 0 entièrement bandé |
| Marche en bandant | 35 % de la vitesse, sans courir |
| Durabilité | 320 tirs ; se répare avec de la corde |
| Coût | l'endurance d'un coup, une flèche |
| Recettes | arc : 3 bâtons et 3 cordes ; 4 flèches : 1 silex, 1 bâton, 1 plume |

Une flèche plantée se reprend, aussi longtemps qu'un objet au sol (`item_lifetime`). Celles des monstres et du créatif jamais.

## Intégrité structurelle (v0.3, jalon 11b, champ `overhang` des blocs)

Portée en surplomb : nombre de blocs dont un bloc peut s'avancer dans le vide depuis son appui (0 à 16). Sans champ : bloc rigide.

| Blocs | Portée |
|---|---|
| Sable, sable rouge, gravier | 0 |
| Boue | 1 |
| Terre, herbe, herbe enneigée, podzol, mycélium, terre labourée ; verre | 2 |
| Grès, bibliothèque | 3 |
| Bûches et planches (5 essences), grès taillé | 4 |
| Pavés, terre cuite (toutes couleurs) | 5 |
| Pierre, pierre profonde, roches (ferreuse, vert-de-gris), minerais, pierre polie, bloc d'or | 6 |
| Briques de pierre (taillées, à motifs) | 7 |
| Obsidienne | 8 |
| Bloc de cuivre | 9 |
| Bloc de diamant | 10 |
| Bloc de fer (« acier » en attendant l'acier) | 12 |
| Rigides (ne bougent jamais, portent comme 16 tant qu'ils sont soutenus) : feuilles, glace, neige, champignons géants, pierre lumineuse, conteneurs, établis, fours, lits, sacs posés, tombe | — |
| Ancres (`anchor: true`, portent tout) : roche-mère ; portail (jamais écrasé) | — |

Budget : 8 192 unités par tick (bloc examiné ou lu dans une colonne ; une grande structure est examinée sur plusieurs ticks) (`world.ron`, `structure.cells_per_tick`). Une salle de mine en pierre tient jusqu'à 13 blocs de large ; au-delà, son milieu s'effondre. Rayon d'examen : 16 blocs autour du changement d'origine (`/gamerule structural_radius`, 4 à 64) ; au-delà, tenu.

## Savoir (v0.3, jalon 13, `knowledge.ron`, `recipe_pages/`)

| Valeur | Base | Pourquoi |
|---|---|---|
| Utilisations avant de comprendre un objet | 20 | une petite séance de minage ou de combat |
| Épée et houe en bois | 10 | la première arme se comprend vite (pioche, hache et pelle n'ont pas de chiffres cachés) |
| Pièce portée | 1 utilisation par minute | un accessoire se comprend en ~20 min de jeu |
| Bonus d'ensemble atteint | pièces portées comprises aussitôt | l'effet s'est montré |
| Table d'étude | gratuite ; détruit le tag `strata:rare` (diamant) | la recette d'un objet rare a un prix |
| Recettes de départ | planches, bâtons, établi, outils bois/pierre, torches, coffre, four, tannerie, métier, table d'étude | — |
| Pages de base | orientation, cordages, bivouac, écriture | recettes du J12 non connues d'emblée |
| Recettes apprises par les progrès | four : fumoir ; fer : seau, briquet, lanterne, enclume, forge ; pioche en fer : kits en fer (four, rangement), haut fourneau, tailleur de pierre ; cuivre : joaillier ; or et diamant : leurs kits ; coffre : sac en cuir ; sac : kit en fer du sac, bourses ; épée : mannequin | tout ce que l'arbre demande de fabriquer s'apprend en jeu |

## Seau, briquet, lanterne et diamant (v0.3, jalon 17)

| Élément | Valeur |
|---|---|
| Seau | 3 lingots de fer ; vidé ou rempli en survie |
| Silex | 1 chance sur 8 en cassant du gravier (à la place du gravier) |
| Briquet | 1 lingot de fer + 1 silex ; 64 utilisations |
| Lanterne | 1 torche + 8 pépites de fer |
| Filons de diamant (`features/diamond_ore.ron`) | 0,7 par colonne (1,2 avant le jalon 17), hauteurs 5 à 28 |
| Palier « atteint » pour les estimations | équipement complet : pioche, hache, pelle, épée, plates |

## Créatures (v0.4, `entities/`, `minds/`, `perception.ron`)

Joueur : 20 PV, marche 4,3 blocs/s, course 5,6.

| Valeur | Animaux | Zombie |
|---|---|---|
| Vie | 10 | 20 |
| Marche, course (blocs/s) | 1,6 ; 4,6 | 1,8 ; 3,4 : on lui échappe en marchant |
| Vue (portée, cône) | 14 blocs, 220° | 22 blocs, 130° |
| Vue dans le noir | 40 % | 70 % |
| Mémoire | 5 s | 9 s, puis 6 s de recherche |
| Rancune après un coup | 6 s, fuit à 14 blocs | 20 s |
| Coup | — | 4 dégâts toutes les 1,2 s, 0,25 s pour reculer, portée 0,7 bloc entre les corps |
| Promenade | à 8 blocs au plus, toutes les 6 à 18 s, autour de chez elle (20 blocs) | 7 blocs, 5 à 15 s, 24 blocs |

- **Contre un zombie, sans armure** : 5 coups, soit environ 5 s au contact sans reculer. L'armure enlève 3 % par point.
- **À l'épée en bois** (4 dégâts) : 5 coups chargés, un peu plus de 3 s.
- **Soleil** (D228) : 1 point par seconde, ×1,5 car il craint le feu, soit un zombie mort en 13 s environ ; un sur dix porte un bonnet et n'a rien. Le squelette court à l'ombre sans brûler.
- **Butin du zombie** (D237) : 0 à 2 tissus, une pépite de fer une fois sur cinq, 5 points d'expérience ; rien si le soleil seul l'a tué sur un sol naturel.
- **Portes** (D229) : une porte tient 12 s sous les coups, un coup par seconde, autant à plusieurs que seul ; intacte après 3 s sans coup. Un détour de moins de 16 blocs est préféré.
- **Squelette (D227)** : 16 PV, marche 2,0, course 3,6, vue 24 blocs ; une flèche à 2 dégâts toutes les 3,5 s, écart de 5°, après 1 s de geste, de 2 à 14 blocs ; il recule sous 6 blocs. Il apparaît seul, poids 3 contre 8 au zombie. Butin : 0 à 2 flèches, 0 à 1 plume, 5 points d'expérience.
- **Araignée (D231)** : 16 PV, marche 2,2, course 3,9, monte et descend les murs à 2,4 blocs/s ; morsure à 3 dégâts toutes les 1,4 s, bond de 2 à 4,5 blocs après 0,5 s de geste ; ne chasse que la nuit. Poids 4 contre 8 au zombie. Butin : 1 à 2 cordes, 5 points d'expérience.
- **Chauve-souris géante (D234)** : 8 PV, vol 5, piqué 10 ; plonge de 2 à 9 blocs après 0,6 s de cri, 3 dégâts, au plus une fois toutes les 2 à 3,5 s. Poids 3, par 1 à 3, dans les grottes naturelles seulement. Butin : 0 à 1 cuir, 4 points d'expérience.
- **Rôdeur des grottes (D233)** : 30 PV, marche 1,5, course 4,5 ; voit à 2 blocs, ouïe × 1,8 (pas entendus à 12,6 blocs, course à 25, accroupi à 2,7, objet jeté à 21) ; griffes à 6 dégâts toutes les 1,5 s après 0,45 s de geste. Poids 4, dans les grottes naturelles seulement. Butin : 1 à 3 charbons, 0 à 2 pépites de fer, 8 points d'expérience.
- **Vesse-de-loup marcheuse (D232)** : 14 PV, marche 1,5, course 2,6 ; gonfle à 3 blocs, renonce au-delà de 5, éclate en 2 s. Explosion : puissance 2,9, portée 5, 16 dégâts au contact (environ 6 à 3 blocs, sans armure). Poids 2 contre 8 au zombie, par 1 ou 2. Butin : 0 à 2 champignons bruns si elle est tuée avant, 5 points d'expérience.

| Bruit | Portée (blocs) | Bruit | Portée (blocs) |
|---|---|---|---|
| Pas | 7 | Bloc cassé | 16 |
| Course | 14 | Bloc posé | 10 |
| Accroupi | 1,5 | Porte | 12 |
| Atterrissage | 10 | Coup | 14 |

Accroupi, on est vu à 60 % de la distance. Lumière de plein jour pour l'œil : 9 sur 15.

Flèche (`entities/arrow.ron`) : demi-gravité, 10 % de vitesse perdue par seconde, 8 s de vol, 5 s plantée, 60 % du recul. Vitesse et dégâts viennent du tireur ; aucune espèce du jeu ne tire encore.

### Élevage (`livestock/`, `loot_tables/`, `regrowth/`)

Valeurs **provisoires** : aucune n'a été jugée en jeu.

| Valeur | Vache | Mouton | Cochon |
|---|---|---|---|
| Aliments | hautes herbes, fougères, fleurs | les mêmes | pommes, baies, pain, champignons |
| Butin d'un adulte | 1 à 3 bœufs, 1 à 2 cuirs | 1 à 2 moutons, sa toison | 1 à 3 porcs |
| Croissance (un repas : −10 %) | 20 min | 20 min | 16 min 40 s |
| Prêt après un repas | 30 s | 30 s | 30 s |
| Repos après une naissance | 5 min | 5 min | 4 min |
| Autre produit | lait, toutes les 5 min | 1 à 3 blocs de laine par tonte | — |

| Valeur | Poule | Lapin | Loup |
|---|---|---|---|
| Aliments | hautes herbes, fougères, pissenlits, pâquerettes, baies | les mêmes | viande crue |
| Butin d'un adulte | 1 poulet, 0 à 2 plumes | 1 lapin, 0 ou 1 peau (4 peaux → 1 cuir) | expérience seule |
| Croissance (un repas : −10 %) | 15 min | 11 min 40 s | 20 min |
| Repos après une naissance | 4 min | 3 min | 10 min (12 à la ronde au plus) |
| Vie, course | 4, 3,8 blocs/s | 3, 5,2 blocs/s | 16, 5,6 blocs/s |
| Particularité | un œuf toutes les 5 à 10 min ; tombe à 2,5 blocs/s sans blessure | bonds de 0,35 bloc | morsure 4 (3 sur une proie), une par seconde ; apprivoisé en 3 à 6 repas |

| Familiers | Valeur |
|---|---|
| Actifs à la fois | 3 (option de monde : 0 à 8) |
| Chien | 20 de vie, morsure 3 toutes les 0,9 s, course 5,4 blocs/s, apprivoisé en 1 à 3 viandes crues ou cuites |
| Battu | se repose 10 min de jeu (option : meurt) |
| Perdu | au-delà de 24 blocs, ou 10 s à plus de 10 blocs ; revient après 5 s sans combat |
| Poursuite | jusqu'à 24 blocs du maître ; « défendre » : monstres à 8 blocs |

| Cheval | Valeur |
|---|---|
| Apprivoisé | en 3 à 7 pommes, pommes cuites ou pains ; ensuite, chacun rend 4 de vie |
| Galop (don de 0 à 1) | 7 à 13,5 blocs/s, trot à la moitié (joueur qui court : 5,6) |
| Saut chargé en 0,9 s | 1,3 à 3 blocs |
| Vie | 15 à 30 |
| Hérité | moyenne des deux parents, à 0,12 près, dans les bornes |
| Croissance, repos | 20 min, 10 min ; 12 à la ronde au plus |
| Sacoches | 18 cases |
| Armure | fer 10, or 12, diamant 16 (comme celle d'un joueur), sans usure |
| Apparition | troupeaux de 2 à 4, plaines, prairie fleurie, savane |

Mesuré avec le cheval (`census 3 6 40`, 8 mondes, réglage DS) : 10,8 monstres au troisième jour, contre 10,6 sans lui. Sa part reste faible, 0,4 cheval autour d'un joueur immobile : il faut parcourir les plaines.

**Faim du loup** : une prise rassasie toute la meute 20 min (un jour). La proie est mangée sur place, sans butin. Simulé avec `cargo run --release -p strata-server --example census 5 8` (8 mondes, 5 jours, joueur immobile) : 15,1 animaux au départ, 14,7 au cinquième jour, avec 2,4 loups. Même toujours affamés, ils n'en prendraient guère plus (13,9 au cinquième jour) : les proies fuient et les meutes sont loin.

Les plumes n'ont pas encore d'usage : elles attendent les flèches.

Bornes : 24 de l'espèce à 24 blocs, et pour toute la catégorie le double de sa part (16 au moins), soignés compris : au-delà, ni naissance ni nouvel arrivant. Expérience d'une naissance : 1 à 7, seulement si on a nourri à la main.

Couleurs naturelles : blanc 82 %, gris clair 6, gris 5, noir 4, brun 3. L'herbe repousse sur la terre voisine en 3,5 à 4 minutes par case, jusqu'à 64 colonnes modifiées autour du joueur ; au-delà, en proportion (100 colonnes : environ 5 min 20 s).

**Laine et cuir de fibres (provisoire)** : 6 fibres par laine et 4 fibres + 1 boue par cuir (4 et 2 avant), pour que l'élevage soit plus rapide sans être obligatoire.

### Apparition (`creature_spawns/`, `spawn_categories/`)

| Valeur | Animaux | Zombie |
|---|---|---|
| Où | sur l'herbe. Vache : plaines, prairie fleurie, forêts, savane, montagnes ; mouton : plaines, prairie fleurie, montagnes, taïga ; cochon : forêts, marais, jungle | partout, sur un bloc plein |
| Lumière, heure | 9 à 15, le jour | 0 à 5, à toute heure |
| Groupe, écart | 3 à 5 (cochon 2 à 4), 6 blocs ; 15 % de petits | 1 à 3, 5 blocs |
| Distance au joueur | 24 à 80 blocs | 24 à 72 blocs |
| Limite de la catégorie | 50 | 24 loin de tout, 1 dans un refuge (`near` 5 %), 12 partout si `wild_danger` vaut 0 (`even` 50 %) ; 35 % au plus de l'autre côté d'un toit (`apart`) |
| Rythme | terres nouvelles : 4 % des colonnes ; ensuite un essai toutes les 30 s, sous 8 animaux | un groupe toutes les 8 s au plus, cherché chaque seconde s'il n'a pas de place |
| Disparition | jamais | au-delà de 112 blocs ; 40 s en moyenne au-delà de 48 ; 30 s en moyenne si l'endroit est devenu trop clair ; de l'autre côté d'un toit, l'un d'eux, au hasard, cède sa place à un nouveau groupe |

Mesuré sur trois mondes (distance de vue 8, joueur immobile) : la nuit, 24 monstres après six minutes, dont 15 à 22 dehors ; le jour, 23 ou 24, le plus souvent sous terre (1 à 12 dehors, à l'ombre ; mesure d'avant D228). Une torche tient les zombies à environ 8 blocs.

| Valeur | Loups (`predators`) | Poissons (`fish`) |
|---|---|---|
| Où | forêts, taïga, toundra, montagnes ; loin des maisons (`near` 2 %) | truite : rivières et eaux des terres ; sardine : océans et plages |
| Groupe | 2 ou 3 | truite 2 à 4, sardine 4 à 6 |
| Limite | 4 | 8 |
| Rythme | terres nouvelles : 0,6 % des colonnes ; un essai par minute sous 2 | un essai toutes les 12 s |
| Disparition | jamais | au-delà de 80 blocs ; 30 s en moyenne au-delà de 32 |

La somme des limites passe de 74 à 86 : avec 40 créatures au plus (DS), 11 monstres au lieu de 13. Mesuré en DS (vue 6, trois jours) : 8,6 monstres, 9,1 animaux, 1,9 loup, 1,7 poisson.

Avec les cinq espèces à 4 % (16 graines) : 13,9 animaux et 0,8 loup à une distance de vue de 8, 28,7 et 1,4 à 12. Avant, avec les trois premières :

| `settles` | Vue 8 (moyenne, de … à …) | Vue 12 |
|---|---|---|
| 3 % | 11,0 (0 à 25) | 22,6 (9 à 36) |
| **4 %** | **15,2 (8 à 33)** | **30,7 (15 à 49)** |

À 4 %, aucune des 16 graines n'est vide et la limite de 50 n'est pas atteinte.

**Refuge** (`refuge.ron`) : portée 40 blocs, calme complet à 30 points. Lumière d'au moins 10 : 8 points (pierre lumineuse : 2) ; meuble, rangement, station, lit, établi : 5 ; menuiserie : 1 ; bloc de construction, forme ou bloc coloré : 0,5, l'ensemble des murs étant plafonné à 9.

**Ferme à monstres** : une salle noire et vide de 20 × 20, sol et plafond bâtis, à 30 blocs du joueur qui reste dehors, loin de sa maison et parmi de vraies grottes, donne en moyenne 2,6 monstres par minute de jour et 1,3 la nuit (DS : 2,4 et 0,9). Mesure : `cargo run --release -p strata-server --example farms 12 10`. C'était 3,6 et 2,0 en D210, avec les seuls zombies, qui viennent à plusieurs ; les poids de D241 n'y sont pour presque rien (3,0 et 1,5 avec les anciens). À `wild_danger` 200 % : 3,4 le jour et 1,4 la nuit (DS : 3,1 et 1,2).

**Insectes** (`insects`) : 4 au plus, toutes les 20 s, la nuit, partent au-delà de 40 blocs ou dès le jour. La somme des limites est de 90 ; en DS, 11 monstres, 2 prédateurs. Mesuré après l'ajout des cinq familiers (`census 3 6 40`, 8 mondes, trois jours) : 10,5 zombies, 2 prédateurs (1,2 loup, 0,8 chat), 9,4 animaux ; la nuit, 1,5 à 2,6 lucioles.

### Familiers (v0.4, jalon 7)

| Espèce | Rôle | Vie | Course | Ce qu'il fait | Se gagne avec (repas) |
|---|---|---|---|---|---|
| Loup | attaquant | 16 | 5,6 | mord (4) | viande crue (3 à 6) |
| Chien | attaquant | 20 | 5,4 | mord (3) | viande (1 à 3) |
| Chat sauvage | attaquant | 12 | 6,4 | bond (5, toutes les 3 à 4 s), griffes (2) | poisson cru (2 à 4) |
| Perroquet | soigneur | 8 | vol 7 | 4 s de soin toutes les 13 à 15 s, sous 70 % de vie, à 12 blocs | fruits (2 à 5) |
| Tortue géante | protecteur | 60 | 2,4 | provoque 6 s toutes les 14 à 16 s, à 8 blocs ; mord (1) | plantes et fleurs (4 à 8) |
| Furet | utilitaire | 8 | 5,8 | rapporte ce qui traîne à 12 blocs | œuf, poulet, lapin (2 à 4) |
| Luciole géante | utilitaire | 8 | vol 5,5 | éclaire (13, une torche : 14) | fleurs (2 à 5) |

**Équipement de familier** (D223). Même effet non cumulable : par sorte, la pièce la plus forte, puis l'amélioration la plus forte.

| Pièce | Effet | Emplacements | Coût |
|---|---|---|---|
| Armure en cuir / fer / or / diamant | protection 6 / 10 / 12 / 16 | 1 / 1 / 2 / 2 | 5 cuirs, ou 6 du matériau, 1 cuir, 1 charbon |
| Collier de cuir / d'or | vie +4 / +6 | 1 / 2 | 3 cuirs, 1 fer / 3 ors, 1 cuir |
| Harnais / renforcé | vitesse +10 % / +15 % | 1 / 2 | 4 cuirs, 1 corde / 6 cuirs, 1 corde, 3 fers |

| Amélioration (niveaux) | Se pose sur | Effet |
|---|---|---|
| Doublure (3) | armure | protection +1 / +2 / +3 |
| Vigueur (3) | armure, collier | vie +10 / +20 / +30 % |
| Grelot doux (3) | collier | durée du soin +15 / +30 / +45 % |
| Grosse cloche (3) | collier | durée de la provocation +15 / +30 / +45 % |
| Crocs et griffes (3) | harnais | dégâts +15 / +25 / +35 % (D240) |
| Flair (2) | harnais | distance pour rapporter +25 / +50 % |
| Verre poli (2) | harnais | lumière +1 / +2, 15 au plus |

**Équipe de trois** (`cargo run --release -p strata-server --example team 24 0 <équipement> <danger>`, 24 mondes, les mêmes pour tous, joueur avec épée de fer sans armure, moyennes). Mesuré après D225. « Diamant » : les meilleures pièces et améliorations.

| Équipe | Joueur | Danger 100 %, nues | Fer | Diamant | Danger 200 %, nues | Diamant |
|---|---|---|---|---|---|---|
| seul | se défend | 5 (39) | 10 (38) | 5 (37) | 3 (44) | 6 (35) |
| un attaquant | se défend | 19 (30) | 19 (30) | 21 (32) | 15 (38) | 16 (33) |
| trois attaquants | se défend | 23 (25) | 23 (25) | 21 (23) | 20 (31) | 22 (29) |
| soigneur, protecteur | se défend | 15 (32) | 16 (23) | 17 (20) | 6 (41) | 17 (23) |
| **attaquant, soigneur, protecteur** | se défend | 23 (19) | 22 (16) | 22 (16) | 22 (19) | 21 (20) |
| seul | immobile | 0 (25) | 1 (24) | 1 (24) | 2 (23) | 1 (24) |
| trois attaquants | immobile | 8 (21) | 4 (23) | 5 (22) | 4 (24) | 4 (24) |
| attaquant, soigneur, protecteur | immobile | 16 (20) | 16 (20) | 19 (23) | 10 (28) | 13 (32) |

Nuits survécues sur 24, et vie perdue entre parenthèses. « Seul » ne dépend pas de l'équipement et varie de 5 à 10 : **un écart de 5 nuits ne prouve rien**. Un seul gain est net : soigneur et protecteur en danger double (6 à 17 nuits, et la tortue n'est plus battue). Pour les attaquants, les nuits ne montrent aucun gain, car l'équipe survit déjà presque toujours ; les duels ci-dessous le montrent. Le joueur immobile n'est jamais invincible. Coût d'un tick en marchant : 31 à 38 µs seul, 49 à 56 à trois, 70 à 72 à huit, avec ou sans équipement.

**Duels d'attaquants** (`cargo run --release -p strata-server --example duels`, 200 graines, les mêmes sur chaque ligne ; un familier seul contre 1, 2 puis 3 zombies à la fois, jusqu'à sa défaite). Zombies tués et écart avec le même familier nu (intervalle à 95 %), secondes par zombie, vie perdue par zombie.

| Porte | Loup : tués (écart), s, vie par zombie | Chien | Chat sauvage |
|---|---|---|---|
| nu | 0,92 ; 10,7 ; 17,4 | 1,17 ; 12,4 ; 17,1 | 0,00 ; — ; — |
| fer, armure | 1,63 (+0,71 ± 0,06) ; 9,5 ; 9,8 | 2,21 (+1,04 ± 0,07) ; 11,8 ; 9,0 | 0,61 (+0,61 ± 0,07) ; 13,2 ; 19,7 |
| fer, collier | 1,63 (+0,71 ± 0,06) ; 9,5 ; 13,5 | 1,87 (+0,70 ± 0,06) ; 12,4 ; 13,9 | 0,61 (+0,61 ± 0,07) ; 13,2 ; 29,5 |
| fer, crocs | 0,93 (+0,00 ± 0,05) ; 10,6 ; 17,3 | 1,32 (+0,15 ± 0,09) ; 11,6 ; 15,2 | 0,00 (+0,00 ± 0,01) ; — ; — |
| fer, tout | 2,95 (+2,04 ± 0,09) ; 7,8 ; 7,4 | 3,22 (+2,05 ± 0,10) ; 10,2 ; 8,1 | 1,01 (+1,01 ± 0,01) ; 10,6 ; 17,8 |
| diamant, armure | 4,45 (+3,53 ± 0,08) ; 12,2 ; 4,7 | 5,03 (+3,86 ± 0,10) ; 21,0 ; 5,2 | 1,58 (+1,58 ± 0,07) ; 9,9 ; 10,2 |
| diamant, collier | 2,46 (+1,54 ± 0,07) ; 8,6 ; 11,8 | 2,57 (+1,40 ± 0,07) ; 11,7 ; 13,2 | 0,90 (+0,90 ± 0,04) ; 10,7 ; 25,6 |
| diamant, crocs | 1,12 (+0,20 ± 0,06) ; 8,6 ; 14,3 | 2,00 (+0,83 ± 0,11) ; 7,7 ; 10,0 | 0,22 (+0,22 ± 0,06) ; 21,9 ; 53,3 |
| diamant, tout | 7,45 (+6,53 ± 0,11) ; 14,5 ; 3,9 | 10,81 (+9,65 ± 0,22) ; 14,3 ; 3,1 | 3,54 (+3,54 ± 0,08) ; 6,8 ; 6,5 |

À retenir : l'armure apporte le plus, puis le collier ; les crocs seuls presque rien en fer, un peu en diamant (surtout au chien). Les effets se renforcent : l'ensemble vaut plus que la somme. Le chat sauvage nu ne bat pas un zombie seul.

**Cibles des nuits (J8c, proposées, à valider par l'utilisateur).** Part des nuits survécues par le joueur simulé, qui n'esquive pas, ne s'abrite pas et manque 35 % de ses coups : un vrai joueur fait mieux. Depuis J11, la simulation retire **tous** les monstres amassés pendant les 6 minutes d'attente où le joueur est intouchable ; celle de J8e en laissait au-delà de 24 blocs. La colonne « sans J11 » a donc été refaite : même simulation, sans éléments, natures ni effets.

| Situation (`wild_danger` 100 %) | Cible de J8c | Sans J11 | Avec J11 |
|---|---|---|---|
| nature, sans armure, épée | 30 à 55 % | 76/96 (70 à 86 %) | 71/96 (64 à 82 %) : au-dessus |
| nature, sans armure, arc | 60 à 85 % | 89/96 (86 à 96 %) | 91/96 (88 à 98 %) : au-dessus |
| nature, fer, épée | 75 à 92 % | 89/96 (86 à 96 %) | 89/96 (86 à 96 %) |
| nature, fer, arc | 90 % et plus | 95/96 (94 à 100 %) | 94/96 (93 à 99 %) |
| nature, diamant, épée | 90 % et plus | 94/96 (93 à 99 %) | 93/96 (91 à 99 %) |
| nature, immobile, sans armure puis en fer | 25 % au plus | — | 4/48 (3 à 20 %) ; 4/48 (3 à 20 %) |
| nature, DS, sans armure, épée | 65 à 85 % (moins de monstres) | — | 40/48 (70 à 91 %) |
| camp, épée, sans armure puis en fer | 95 % et plus | — | 47/48 (89 à 100 %) ; 48/48 (93 à 100 %) |
| camp, immobile, sans armure puis en fer | 80 % et plus | — | 42/48 (75 à 94 %) ; 42/48 (75 à 94 %) |
| maison fermée et éclairée | 100 % | — | 48/48 au J8e |

**J11 ne change pas la survie de façon mesurable** : tous les intervalles se recouvrent. Le poison prend 3 à 13 % de la vie perdue dehors. Les duels de familiers (`duels`) sont les mêmes, à l'arrondi.

Chaque ligne porte sur ses propres mondes, toujours les mêmes d'une ligne à l'autre : deux lignes ne s'additionnent donc pas.

**Nuits simulées** (`cargo run --release -p strata-server --example nights 48`, 48 ou 96 mondes, 6 minutes de jour puis du coucher au lever, vie sur 20, médianes). Dans la nature, le joueur va vers les archers. Le camp a quatre torches, un coffre et un établi, sans mur ; la maison est ce camp dans une boîte de planches fermée ; la grotte est la plus proche qui soit spacieuse, 10 minutes de jour, le joueur y mine ; un monde sans grotte est annoncé et laissé de côté. « DS » : 40 créatures au plus. Entre parenthèses, l'intervalle où se trouve le vrai taux 19 fois sur 20. « Dehors » : monstres à ciel ouvert en moyenne. Ces chiffres comparent des réglages, ils ne disent pas ce qu'on ressent en jeu. Ils ne se comparent pas à ceux d'avant J11 (D247).

| Lieu | Danger | Armure | Joueur | Nuits survécues (95 %) | Mort (médiane) | Vie perdue | Tués | Dehors | Vie perdue par (%) |
|---|---|---|---|---|---|---|---|---|---|
| nature | 100 % | aucune | épée | 71/96 (64 à 82 %) | 6,5 min | 24 | 2 | 10 | zombie 60, araignée 14, squelette 14 |
| nature | 100 % | aucune | arc | 91/96 (88 à 98 %) | 6,9 min | 8 | 4 | 11 | zombie 55, araignée 16, squelette 14 |
| nature | 100 % | fer | épée | 89/96 (86 à 96 %) | 5,7 min | 13 | 3 | 10 | zombie 60, squelette 15, araignée 11 |
| nature | 100 % | fer | arc | 94/96 (93 à 99 %) | 7,0 min | 4 | 4 | 10 | zombie 52, araignée 15, poison 10 |
| nature | 100 % | diamant | épée | 93/96 (91 à 99 %) | 7,3 min | 10 | 3 | 10 | zombie 58, squelette 17, araignée 11 |
| nature | 100 % | diamant | arc | 96/96 (96 à 100 %) | — | 3 | 4 | 11 | zombie 51, poison 13, araignée 13 |
| nature | 200 % | aucune | épée | 21/48 (31 à 58 %) | 6,5 min | 28 | 3 | 15 | zombie 53, squelette 16, araignée 15 |
| nature | 200 % | aucune | arc | 41/48 (73 à 93 %) | 6,6 min | 17 | 5 | 16 | zombie 55, araignée 18, squelette 16 |
| nature | 200 % | fer | épée | 42/48 (75 à 94 %) | 6,8 min | 24 | 5 | 15 | zombie 50, squelette 16, araignée 14 |
| nature | 200 % | fer | arc | 47/48 (89 à 100 %) | 7,7 min | 8 | 5 | 16 | zombie 51, araignée 17, squelette 14 |
| nature, DS | 200 % | aucune | épée | 40/48 (70 à 91 %) | 7,4 min | 20 | 2 | 11 | zombie 56, araignée 19, squelette 11 |
| nature, DS | 200 % | fer | épée | 47/48 (89 à 100 %) | 8,4 min | 9 | 3 | 11 | zombie 52, araignée 16, squelette 14 |
| nature, DS | 100 % | aucune | épée | 40/48 (70 à 91 %) | 8,0 min | 21 | 2 | 7 | zombie 59, squelette 17, araignée 14 |
| nature, DS | 100 % | fer | épée | 48/48 (93 à 100 %) | — | 9 | 2 | 7 | zombie 50, squelette 24, araignée 12 |
| camp | 100 % | aucune | immobile | 42/48 (75 à 94 %) | 5,8 min | 0 | 0 | 1 | zombie 66, squelette 17, araignée 16 |
| camp | 100 % | aucune | épée | 47/48 (89 à 100 %) | 7,0 min | 0 | 0 | 1 | squelette 92, zombie 4, araignée 3 |
| camp | 100 % | fer | immobile | 42/48 (75 à 94 %) | 6,0 min | 0 | 0 | 1 | zombie 66, squelette 16, araignée 13 |
| camp | 100 % | fer | épée | 48/48 (93 à 100 %) | — | 0 | 0 | 1 | squelette 85, zombie 11, poison 2 |
| nature | 100 % | aucune | immobile | 4/48 (3 à 20 %) | 4,5 min | 25 | 0 | 9 | zombie 55, araignée 27, squelette 10 |
| nature | 100 % | fer | immobile | 4/48 (3 à 20 %) | 4,7 min | 25 | 0 | 9 | zombie 61, araignée 20, poison 8 |
| grotte | 100 % | aucune | immobile | 33/48 (55 à 80 %) | 6,4 min | 0 | 0 | 0 | zombie 58, araignée 31, poison 4 |
| grotte | 100 % | aucune | épée | 41/48 (73 à 93 %) | 4,7 min | 3 | 0 | 0 | rôdeur 48, zombie 18, squelette 10 |
| grotte | 100 % | aucune | arc | 45/48 (83 à 98 %) | 8,5 min | 0 | 1 | 0 | rôdeur 56, zombie 12, lave 8 |
| grotte | 100 % | fer | immobile | 33/48 (55 à 80 %) | 6,5 min | 0 | 0 | 0 | zombie 57, araignée 28, poison 11 |
| grotte | 100 % | fer | épée | 46/48 (86 à 99 %) | 8,5 min | 1 | 0 | 0 | rôdeur 31, squelette 26, zombie 22 |
| grotte | 100 % | fer | arc | 46/48 (86 à 99 %) | 8,5 min | 0 | 1 | 0 | rôdeur 49, zombie 15, lave 15 |
| grotte | 100 % | diamant | immobile | 33/48 (55 à 80 %) | 6,6 min | 0 | 0 | 0 | zombie 57, araignée 25, poison 13 |
| grotte | 100 % | diamant | épée | 47/48 (89 à 100 %) | 8,5 min | 1 | 0 | 0 | rôdeur 33, zombie 23, squelette 17 |
| grotte | 100 % | diamant | arc | 47/48 (89 à 100 %) | 8,5 min | 0 | 1 | 0 | rôdeur 45, lave 20, zombie 13 |
| maison | 100 % | aucune | immobile | 48/48 (93 à 100 %) | — | 0 | 0 | 0 | — (J8e) |
| maison | 100 % | aucune | épée | 48/48 (93 à 100 %) | — | 0 | 0 | 0 | — (J8e) |
| maison | 100 % | fer | immobile | 48/48 (93 à 100 %) | — | 0 | 0 | 0 | — (J8e) |
| maison | 100 % | fer | épée | 48/48 (93 à 100 %) | — | 0 | 0 | 0 | — (J8e) |
| nature | 0 % | aucune | épée | 48/48 (93 à 100 %) | — | 7 | 1 | 5 | zombie 55, squelette 19, araignée 16 (J8e) |
| nature | 0 % | fer | épée | 48/48 (93 à 100 %) | — | 3 | 1 | 5 | zombie 52, squelette 20, araignée 18 (J8e) |

Marquées « (J8e) » : non refaites au J11. Non refait depuis J8c : torche en grotte.

À retenir :
- **L'arc protège autant que l'armure de fer** sans danger accru : 91/96 et 89/96, contre 71/96 sans rien.
- **Le zombie reste le premier danger** dehors (environ la moitié de la vie perdue), puis l'araignée et le squelette.
- **Le camp immobile** n'est pas sûr à 100 % : sans mur, un monstre qui passe trouve quelqu'un qui ne se défend jamais.
- **Sans armure, les nuits sont plus douces que la cible** de J8c, avec ou sans J11. À trancher : garder, ou remonter la cible.
- **`wild_danger` change le nombre de monstres** (D247) : 10 à 11 dehors à 100 %, 15 à 16 à 200 %. En DS, 7 puis 11, toujours sous 40 créatures.

**Poids** (D241) : zombie 8, araignée 4, squelette 3, vesse-de-loup 2 ; en grotte, rôdeur 4 et chauve-souris 3 en plus. Avant : 10, 3, 2, 2. Sans armure à l'épée, 21/48 (31 à 58 %) avec les anciens poids, 35/96 (28 à 46 %) avec les nouveaux : aucun écart démontré.

**Présents en moyenne** (`census`, 8 mondes, troisième jour) :

| Espèce | DS, midi | DS, minuit | 90 créatures, minuit |
|---|---|---|---|
| Zombie | 4,0 | 4,5 | 12,2 |
| Araignée | 1,9 | 2,8 | 3,8 |
| Squelette | 0,6 | 2,1 | 4,1 |
| Vesse-de-loup | 0,5 | 0,8 | 1,5 |
| Rôdeur | 0,8 | 0,1 | 0,6 |
| Chauve-souris | 2,4 | 0,4 | 1,2 |

**Équipes** (`team 48 0 0`, sans armure, familiers nus, nouveaux poids) :

| Équipe | Se défend | Immobile |
|---|---|---|
| seul | 18/48 | 6/48 |
| un attaquant | 38/48 | — |
| trois attaquants | 43/48 | 23/48 |
| soigneur, protecteur | 39/48 | — |
| attaquant, soigneur, protecteur | 45/48 | 34/48 (57 à 82 %) |

Une équipe variée garde donc un joueur immobile en vie deux nuits sur trois. Laissé tel quel : il faut trois familiers gagnés, et un tiers des nuits le tue encore. À trancher par l'utilisateur.

**Coût par tick** de 40 monstres de la même espèce qui chassent un joueur hors d'atteinte (`cargo bench -p strata-server --bench mobs -- mobs_40`) : vesse-de-loup 103 µs, zombie 111, chauve-souris 124, squelette 126, rôdeur 128, araignée 133 ; soit environ 3 µs par monstre. Mesure sur la machine cloud, à comparer entre elles seulement.

### Têtes de créatures (v0.4, jalon 9, `heads.ron`, champ `head` des espèces)

| Valeur | Réglage |
|---|---|
| Chance de base | 2 % : 50 créatures en moyenne pour une tête |
| Hache de bourreau | +10 points si son coup tue : 12 %, soit 8 créatures |
| Hache | fer, 9 dégâts (7 + 2), 0,8 coup par seconde |
| Déguisement (casque réel) | monstres et loup 50 %, chat sauvage et lapin 40 %, perroquet 30 %, les autres 0 |
| Boss et dieux | à fixer avec eux, plus rare |

À surveiller : une ferme de 2,6 monstres par minute donne environ 3 têtes par heure, sans hache.

### Éléments et natures (v0.4, jalon 11a, `elements/`, champ `nature` des espèces)

Parts des dégâts reçus : ×1,5 (craint), ×0,5 (résiste), 0 (insensible). Ce qui n'est pas écrit vaut 1.

| Espèce | Craint | Résiste | Plus fort chez lui |
|---|---|---|---|
| Zombie | feu, vie | glace | marais ×1,25 |
| Squelette | vie | glace, flèches | désert, badlands ×1,25 |
| Araignée | feu | terre | jungle ×1,25 |
| Vesse-de-loup | feu, air | eau | champs de champignons ×1,15 |
| Rôdeur des grottes | feu, foudre | terre | grottes ×1,2 (base 5, soit 6) |
| Chauve-souris géante | flèches, foudre | air | grottes ×1,2 (base 2,5, soit 3) |
| Loup | feu | glace | taïga, toundra et pics enneigés ×1,25 |
| Chat sauvage | eau | air | jungle ×1,25 |
| Tortue géante | glace | terre, flèches | savane, désert, badlands ×1,5 |
| Chien | foudre | esprit | — |
| Furet | eau | terre | — |
| Luciole géante | eau | foudre | — |
| Perroquet | glace | air | — |
| Vache | foudre | terre | — |
| Cheval | foudre | air | — |
| Cochon | glace | terre | — |
| Lapin | air | terre | — |
| Mouton | feu | glace | — |
| Poule | feu | air | — |
| Truite, sardine | foudre | eau (insensible) | — |

Utile dès maintenant : le feu (lave, torche, soleil) et l'arc, bon contre les chauves-souris, mauvais contre les squelettes. Les autres éléments attendent leurs sources.

### Effets et malédictions (v0.4, jalon 11, `status_effects/`)

Un même effet ne se cumule jamais : le plus fort agit, le plus long prend la suite.

| Effet | Ce qu'il fait | Source (chance, durée) | Ce qui l'arrête |
|---|---|---|---|
| Saignement | 1 PV toutes les 2 s | loup 25 % 4 s, chat sauvage 20 % 4 s, hache 30 % 4 s | bandage, trousse de soin |
| Poison | dégâts lents, jamais le dernier point | araignée 35 % 4 s | lait, trousse de soin |
| En feu | 1 PV par seconde | feu, lave, soleil (zombie), coup de torche 3 s | eau |
| Ralentissement | allure ×0,7 | vesse-de-loup qui éclate, 4 s | — |
| Étourdi | ni pas ni geste | rôdeur 20 % 0,8 s | — |
| Ressaisi | aucun contrôle pendant 8 s | après chaque contrôle | — |
| Régénération | vie rendue peu à peu | repas et soins | — |
| Gel, enraciné, peur, sommeil, hâte, bouclier, invisibilité | ×0,5 ; pieds tenus ; fuite ; endormi ; ×1,25 ; 10 points ; remarqué à 15 % | **aucune source pour l'instant** : magie (v0.9), potions | feu pour le gel, coup pour le sommeil |

| Malédiction | Ce qu'elle fait | Source (chance par coup) | Ce qui la lève |
|---|---|---|---|
| Froid de la tombe | allure ×0,85 | zombie 4 % | 15 s près d'un feu (+6 °C ou plus) |
| Lassitude | vie rendue divisée par deux | rôdeur 4 % | une nuit de sommeil |
| Spores collantes | remarqué 40 % plus loin | vesse-de-loup qui éclate 25 % | 10 s dans l'eau |

Contrôle sur le joueur : 2,5 s au plus, puis 8 s de répit (`survival.ron`, `control`).

**Coût par tick** (machine cloud, à comparer entre elles seulement ; `mobs_100_effects`, `mobs_300_effects`) : 100 créatures, 95 µs sans effet et 141 µs avec cinq effets chacune ; 300 créatures, 292 et 462 µs. Soit environ 0,5 µs par créature chargée d'effets.

## Outils d'équilibrage (créés en v0.3, enrichis à chaque version)

Résultats : [`rapport.md`](../equilibrage/rapport.md) et les CSV de `docs/equilibrage/` ; mode d'emploi : [`outils-equilibrage.md`](../explications/outils-equilibrage.md).

- **Tableur généré** : `cargo run -p balance -- export` produit des CSV dans `docs/equilibrage/` (armes, armures, outils, recettes et coûts, mobs, boss, sorts, temps de farm) ouvrables dans LibreOffice ou Excel, avec comparaisons par palier.
- **Simulations** : la même crate simule des combats (dégâts par seconde contre vie et résistances, temps pour vaincre un boss avec l'équipement d'un palier) et des temps de production ; les résultats sont comparés aux cibles ci-dessus et les écarts signalés dans le rapport de version.
- **Mondes de test** : `test-worlds/` contient une sauvegarde par palier (début, fer, diamant, chaque dimension, Caelum), régénérée à chaque version, pour tester un boss sans rejouer.
- **Commandes de test** : `/kit <palier>` équipe le joueur comme à un palier donné (voie magique, mécanique ou mixte), `/boss <id>` invoque un boss, `/know all` révèle tout.

## Camp de départ (v0.3, `start_camp.ron`, `grills/`)

| Élément | Valeur |
|---|---|
| Coffre | 4 pains, 3 pommes, pioche et hache en bois, 8 torches, pages « survie », « bivouac », « orientation », 1 note signée, 1 carte griffonnée |
| Recherche du terrain | carré de 32 blocs autour du point d'apparition, dénivelé ≤ 1 bloc (comblé) |
| Carte | gisement de fer ou de cuivre le plus proche, 768 blocs au plus |
| Feu de camp (gril) | 4 pièces à la fois, sans combustible, 300 % du temps de four (pomme : 30 s), nourriture seulement |
