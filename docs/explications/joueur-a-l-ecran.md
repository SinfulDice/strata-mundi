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

### Cas particuliers

| Situation | Vue |
|---|---|
| Spectateur, endormi | par les yeux, ni bras ni corps |
| Mort | la vue choisie : sans bras, ou le corps qui tombe |
| Cinématique | sa caméra ; le corps se voit si elle s'éloigne |
| Scène de bench, capture sans `--view` | ni bras ni corps |

### Réglages

Options → Interface : **Vue**, **Distance de la caméra** (2 à 8 blocs), **Balancement des bras** (aussi coupé par « Réduire les effets caméra »).

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Caméra et collisions | `crates/client/src/view_camera.rs` |
| Liaison avec le jeu | `crates/client/src/gameplay/seen.rs` |
| Corps, bras, changement d'objet | `crates/client/src/avatar/mod.rs`, `show.rs` |
| Choix de la posture | `crates/client/src/avatar/posture.rs` |
| Poses des captures | `crates/client/src/avatar/shot.rs` |
| Objets en main | `crates/client/src/models/held.rs`, `crates/core/src/content/grip.rs` |
| Dessin devant les yeux | `crates/client/src/render/uniforms.rs` |
| État visible d'un joueur | `crates/protocol/src/player_view.rs` |
| Modèles, peau, animations | `assets/packs/strata/{rigs,skins,animations,grips}/` |

<details><summary>Côté Rust</summary>

- **`&impl Solids`** : la caméra accepte tout ce qui répond « quelle forme ici ? ». En jeu, c'est le monde ; dans les tests, une simple fonction `|x, y, z| z >= 2`.
- **`HashMap::entry(..).or_insert_with(..)`** : fabrique le modèle d'un objet seulement s'il n'existe pas encore.
- **`std::mem::take`** : lit « le bras frappe » et le remet à faux d'un seul geste.

</details>
