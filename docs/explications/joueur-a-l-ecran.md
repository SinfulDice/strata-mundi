# Le joueur à l'écran

## À quoi ça sert

F5 (croix droite à la manette) fait passer de la vue par les yeux à une vue de derrière, puis de devant. À la première personne, on voit ses bras et ce qu'on tient ; de l'extérieur, son personnage entier.

## Comment ça marche

```mermaid
graph LR
    P[LocalPlayer : position prédite] --> V[PlayerView : posture, objets tenus, tâche]
    V --> A[Avatar : corps et bras animés]
    Y[Yeux] --> T[Visée, minage, lumière tenue]
    Y --> C[ViewCamera : première, derrière, devant]
    C --> R[Rendu, son, chargement du monde]
    A --> R
```

### Deux caméras

`Gameplay::camera` est **les yeux** : elle vise, mine et place, quelle que soit la vue. `Gameplay::seen.camera` est ce que l'image montre. Changer de vue ne change donc jamais ce qu'on peut atteindre. De devant, le viseur est caché : il pointerait ailleurs.

### Ne pas traverser les murs

La caméra part des yeux et recule. On fait glisser une petite boîte (20 cm autour de la caméra) le long de ce trajet, contre les vraies formes des blocs : une dalle basse n'arrête pas une caméra qui passe au-dessus.

- Cette distance libre est une **limite dure** : la caméra n'est jamais plus loin.
- Une boîte plus large repère les murs proches **avant** qu'ils ne gênent : la caméra commence à se rapprocher en douceur.
- Elle s'éloigne plus lentement qu'elle ne s'approche. Quand rien ne bouge, elle ne bouge pas.
- Sous un plafond bas, elle part d'un peu plus bas que les yeux, juste ce qu'il faut.
- Certains blocs l'arrêtent sans arrêter le joueur : la toile de tente (`stops_camera` dans `blocks/`).
- Tout près des yeux, ou dans le corps quand on regarde droit en l'air, le corps remplirait l'écran : on montre les bras à la place (de devant, rien). Il y a deux seuils (65 et 80 cm), sinon corps et bras clignoteraient à la limite.

### Le corps

Il se tourne vers là où il va, au plus à 50° du regard : le cou suit le reste. En reculant, il marche à reculons. Quand il mine, mange ou grimpe, il fait face au regard ; assis, au sens de la chaise ou du bateau.

Le joueur local est connu à chaque image : son corps est dessiné exactement là où sont ses yeux, sans le petit retard des autres entités.

### Les bras

C'est un second modèle (`player_hands`) avec la même peau. Son origine est l'œil. Il est dessiné en dernier, avec :

- son **propre champ de vision** (65°), pour rester pareil quel que soit celui du joueur ;
- la **tranche de profondeur la plus proche**, donc aucun mur ne passe devant ;
- la lumière de la cellule des yeux, et pas de brouillard.

L'option « Animation des créatures » ne les fige pas : leurs gestes disent ce que fait le joueur.

Le bras gauche n'apparaît que s'il tient quelque chose. Changer d'objet baisse la main, qui remonte avec le nouveau.

### Ce qu'il tient

Une image plate reçoit une épaisseur d'un pixel : on ajoute un bord à chaque pixel peint à côté d'un pixel transparent. Ce modèle est fait la première fois qu'on tient l'objet, puis gardé. La prise en main vient des packs (`grips/`), voir le [guide des textures](../guide-textures.md).

### Ce qu'il porte

```mermaid
graph LR
    I[Inventaire] --> S[SeenWorn : objet et teinte, par emplacement]
    S --> W[worn_looks/ : quels modèles sur quel corps]
    W --> O[Outfit du corps]
    W --> M[Outfit des bras : manches]
    S --> P[portrait : image de l'inventaire et du wiki]
```

Chaque pièce est un modèle **enfilé** sur le corps, avec les mêmes os (voir [Modèles articulés](modeles-et-animation.md)). Les trois poids ont chacun leur forme : tunique ajustée, chemise de mailles qui pend sur les cuisses, plates aux larges épaules. Le métal n'est qu'une couleur.

À chaque image, on compare ce qui est porté à l'image d'avant ; rien n'est refait si rien ne change. Équiper, retirer ou casser une pièce se voit donc tout de suite. Une pièce cassée ne se voit plus. Un mort garde son armure pendant sa chute, même si l'inventaire est déjà vide.

Certaines choses en cachent d'autres (`unless`) : un sac à dos remplace le tissu de la cape, dont on ne voit plus que le col ; un plastron cache l'amulette et les bretelles. Cela ne vaut que si ce qui cache a lui-même une apparence.

**La cape** a deux os. Elle se soulève avec la vitesse, toujours derrière les jambes ; assis, son bas se plie sur le siège. Un test joue chaque mouvement et vérifie qu'elle ne traverse ni les jambes ni les bottes.

**Au sol** (mort, endormi), le corps monte juste assez pour que son dos, sa cape ou son sac reposent sur le sol au lieu de s'y enfoncer.

**Le portrait** de l'inventaire est dessiné par le processeur, une seule fois à chaque changement, avec les mêmes modèles. Il ne montre pas les objets en main.

### Montrer autre chose que ce qu'on porte

L'inventaire a cinq emplacements de plus, dans le panneau **Tenue**. `PlayerInventory::seen` choisit ce qui se voit, dans cet ordre : rien si la pièce est masquée, sinon l'objet de l'emplacement d'apparence, sinon la pièce portée. Tous les calculs (protection, poids, ensembles, usure) lisent la pièce portée et ignorent ces emplacements : une apparence ne peut donc rien changer d'autre.

### Les couleurs

Une pièce se teint au métier à bannières. La pile retient le nom d'une ou deux teintures ; la couleur est calculée à l'affichage. Pour chaque pièce, le jeu prépare une fois une **version grise** de sa peau, où seules les parties en tissu ou en cuir sont grises. La carte graphique multiplie ce gris par la couleur : une seule peau suffit pour toutes les couleurs. Les pixels à ne pas teindre sont marqués par une opacité de 254 au lieu de 255, invisible à l'œil. L'icône et le portrait suivent la même règle.

### Son apparence

Trois choix : celle du jeu, celle de l'**éditeur**, ou une **image** du dossier `skins/`. Le choix est dans `settings.toml` (`[skin]`).

- **L'éditeur ne garde pas une image mais une description** : le nom de chaque pièce et les couleurs changées. La même description donne la même image partout. Le joueur choisit une couleur ; le jeu en tire toute la rampe, avec les écarts d'ombre et de lumière de la palette.
- **Une image n'est jamais crue sur parole** : poids limité, signature, puis taille annoncée jugée *avant* de réserver la mémoire des pixels, puis recherche d'un trou dans la peau de base. Sinon, un petit fichier qui annonce 60 000 × 60 000 pixels suffirait à remplir la mémoire.
- **Quand une image est lue** : au moment où on la choisit, avec « Relire les images », et au rechargement des packs. Entre-temps, le jeu garde l'image décodée : changer un réglage ne relit rien, et effacer le fichier en pleine partie ne déshabille personne.
- **Une pièce indispensable de l'éditeur retirée par un pack** : apparence du jeu et message, plutôt qu'un joueur troué.
- **L'aperçu** porte l'équipement de la partie en cours ; un bouton l'enlève.
- **Fichier disparu ou abîmé** : apparence du jeu et message dans l'écran ; le choix reste dans les réglages et revient avec le fichier.
- **F6** relit les packs, donc repeint aussi l'apparence.

### Assis

Le modèle est posé pour que ses yeux soient exactement aussi hauts que debout au pied de la chaise : s'asseoir ne fait pas monter la vue. Ses cuisses sont à plat et un peu relevées par l'animation, sinon elles entreraient dans l'assise ; une armure de plates, plus épaisse, y entre encore de moins d'un pixel. S'il n'y a pas la place pour la tête, le jeu refuse avec un message.

### Cas particuliers

| Situation | Vue |
|---|---|
| Spectateur, endormi | par les yeux, ni bras ni corps |
| Mort | la vue choisie : sans bras, ou le corps qui tombe |
| Cinématique | sa caméra ; le corps se voit si elle s'éloigne |
| Scène de bench, capture sans `--view` | ni bras ni corps |

### Réglages

Options → Interface : **Vue**, **Distance de la caméra** (2 à 8 blocs), **Balancement des bras** (aussi coupé par « Réduire les effets caméra »). Options → Graphismes : **Équipement visible**.

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Caméra et collisions | `crates/client/src/view_camera.rs` |
| Liaison avec le jeu | `crates/client/src/gameplay/seen.rs` |
| Corps, bras, changement d'objet | `crates/client/src/avatar/mod.rs`, `show.rs` |
| Choix de la posture | `crates/client/src/avatar/posture.rs` |
| Poses des captures | `crates/client/src/avatar/shot.rs` |
| Apparence de ce qui est porté | `crates/core/src/content/worn_look.rs`, `assets/packs/strata/worn_looks/` |
| Emplacements d'apparence | `crates/core/src/inventory/looks.rs`, `crates/client/src/screens/slots/looks.rs` |
| Teintures | `crates/core/src/{dye_mix.rs,content/dyeing.rs,crafting/banner_loom.rs}`, `assets/packs/strata/dyeing/` |
| Portrait sans carte graphique | `crates/client/src/avatar/portrait.rs`, `crates/core/src/rig/draw.rs` |
| Pièces et couleurs de l'éditeur | `crates/core/src/content/skin_maker.rs`, `assets/packs/strata/{skin_parts,skin_colors}/` |
| Gabarit et guide | `crates/core/src/rig/sheet.rs` |
| Dossier des images, apparence portée | `crates/client/src/skins/` |
| Écran | `crates/client/src/screens/skin/`, `assets/ui/skin.ron` |
| Objets en main | `crates/client/src/models/held.rs`, `crates/core/src/content/grip.rs` |
| Dessin devant les yeux | `crates/client/src/render/uniforms.rs` |
| État visible d'un joueur | `crates/protocol/src/player_view.rs` |
| Modèles, peau, animations | `assets/packs/strata/{rigs,skins,animations,grips}/` |

<details><summary>Côté Rust</summary>

- **`&impl Solids`** : la caméra accepte tout ce qui répond « quelle forme ici ? ». En jeu, c'est le monde ; dans les tests, une simple fonction `|x, y, z| z >= 2`.
- **`HashMap::entry(..).or_insert_with(..)`** : fabrique le modèle d'un objet seulement s'il n'existe pas encore.
- **`std::mem::take`** : lit « le bras frappe » et le remet à faux d'un seul geste.

</details>
