# Expérience : points, niveaux, orbes, enclume

## À quoi ça sert

L'expérience récompense le joueur qui mine et qui cuit : des **orbes vertes** sortent des minerais, les fours gardent un peu d'expérience à chaque cuisson, et les points s'additionnent en **niveaux**. L'enclume se paie en niveaux ; la magie (v0.9) paiera de la même façon.

## Comment ça marche

```mermaid
graph TD
    A[Minerai récolté] -->|table de butin : experience| B[Game::spawn_xp]
    F[Four : cuissons] -->|FurnaceState::experience| G[Résultats retirés]
    G -->|part retirée| C[Game::grant_xp]
    H[Four cassé] --> B
    B --> O[Orbes : tombent, volent vers le joueur, fusionnent, expirent]
    O -->|contact| C
    K[/xp] --> C
    C --> X[Experience points]
    X --> V[VitalsView::experience : niveau, barre]
    V --> HUD[Barre verte et niveau]
    V --> S[Sons : tintement, niveau]
    E[Enclume] -->|can_pay_xp / pay_xp XpCost::Levels| X
```

- **Un seul nombre** : le joueur a des **points**, c'est tout ce qui est sauvegardé. Le niveau et le remplissage de la barre se calculent avec la **courbe** du pack (`experience.ron`) : passer du niveau L au suivant coûte `base + per_level × L` points, par paliers (les valeurs de Minecraft : 7 points pour le niveau 1, de plus en plus ensuite).
- **Une seule entrée, une seule sortie** : toutes les sources passent par `Game::grant_xp(entité, points)` (points donnés tout de suite) ou `Game::spawn_xp` (points posés au sol en orbes) ; toutes les dépenses passent par `Game::can_pay_xp` et `Game::pay_xp` avec un `XpCost` (des niveaux pour l'enclume, des points pour ce qui viendra). En créatif, tout est gratuit.
- **Les orbes** sont des entités comme les objets au sol : elles tombent avec la même physique, volent vers le joueur quand il est à moins de 8 blocs (plus vite quand il est proche), se **rassemblent** (une grille de cases évite de comparer chaque orbe à toutes les autres) et disparaissent au bout de 5 minutes. Au-delà de 256 orbes, une nouvelle orbe donne ses points à la plus proche : aucun point ne se perd.
- **Les fours** gardent l'expérience de chaque cuisson (par exemple 0,7 point pour un lingot de fer). Quand le joueur retire des résultats, il reçoit les points entiers de sa part ; la fraction reste dans le four, et vider la sortie donne le reste, arrondi. Retirer les lingots un par un ne crée donc aucun point.
- **L'enclume** vérifie le niveau avant de donner le résultat ; sinon, un message explique et rien n'est pris. L'écran colore le prix : vert si on peut payer, rouge sinon.
- **Le HUD** montre la barre au-dessus de la barre d'objets et le niveau à sa gauche (déplaçables dans l'éditeur de HUD). Le client joue un tintement quand les points montent et une petite fanfare à chaque niveau, en comparant deux messages `Vitals` : aucun message réseau de plus.

## Où c'est dans le code

- `crates/core/src/experience/` : `mod.rs` (`Experience`, `XpCost`, paiement, `whole_points`), `curve.rs` (`ExperienceRules` : courbe, orbes, mort), `load.rs`, `tests.rs`.
- `crates/core/src/content/loot.rs` (`LootXp`, `roll_experience`) et `entity.rs` (`XpOrbDef`).
- `crates/server/src/game/experience.rs` (API, fours), `orbs.rs` (orbes), `anvil.rs` (paiement), `commands.rs` (`/xp`), `persistence.rs`, `persistence/entities.rs` et `save/` (sauvegarde).
- `crates/protocol/src/vitals.rs` (`ExperienceView`).
- `crates/client/src/entities.rs` (orbes qui flottent et scintillent), `gameplay/vitals.rs` (sons), `screens/hud.rs` (barre et niveau), `screens/anvil.rs` (prix coloré), `ui/rich.rs` (encres `<c:good>` et `<c:bad>`).
- Pack : `experience.ron`, `entities/xp_orb.ron`, `models/xp_orb.ron`, `textures/xp_orb.ron`, `sounds/xp_pickup.ron`, `sounds/level_up.ron`, champ `experience` de `loot_tables/coal.ron` et `diamond.ron`.

<details><summary>Côté Rust</summary>

- **`u32` et `u64`** : les points tiennent dans un `u32` (plus de 4 milliards) ; les sommes de la courbe se font en `u64` (et `i128` pour les séries) pour ne jamais déborder, puis sont ramenées dans le `u32`.
- **`saturating_add` / `saturating_sub`** : une addition qui s'arrête au maximum au lieu de déborder (ou à zéro pour une soustraction). Utile quand une commande ajoute un nombre énorme.
- **Recherche dichotomique** : pour trouver le niveau de 1 507 points, on essaie le niveau du milieu, puis la moitié qui convient, et ainsi de suite : une quinzaine d'essais pour 10 000 niveaux.
- **`Arc::clone(&self.rules.experience)`** : on garde un pointeur partagé vers les règles pour pouvoir modifier en même temps le composant du joueur (le compilateur refuse d'emprunter `self` deux fois).
- **`HashMap<IVec3, Vec<Entity>>`** : la grille de fusion ; chaque orbe va dans la case de sa position divisée par le rayon, et on ne compare qu'avec les 27 cases voisines.

</details>
