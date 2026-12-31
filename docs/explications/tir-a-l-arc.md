# Tir à l'arc

## À quoi ça sert

Toucher de loin. On garde le bouton d'utilisation enfoncé, l'arc se bande ; on relâche, la flèche part.

## Comment ça marche

```mermaid
graph TD
    P[Bouton enfoncé] -->|StartUse| B[Serveur : heure de début notée]
    B --> R{Suite}
    R -->|StopUse| T[Durée tenue, puissance, tir]
    R -->|CancelUse, autre geste, autre case| A[Arc abaissé, rien n'est perdu]
    T --> V[Projectile en vol]
    V -->|corps| D[Dégâts, flèche perdue]
    V -->|bloc| K[Plantée]
    K -->|le joueur passe| I[Retour dans la bourse ou l'inventaire]
    K -->|bloc cassé| O[Tombe en objet]
```

- **La puissance** dépend du temps tenu, compté en ticks par le serveur (`BowDef::shot`). Le client compte la même durée de son côté, seulement pour montrer la jauge, l'image de l'arc et le pas ralenti.
- **Les munitions** sont cherchées par `core::bag::find_ammo` : bourses d'abord, puis main gauche, barre et sac. Le client utilise la même fonction pour ne pas montrer un arc bandé sans flèche.
- **Une flèche, un seul endroit** : elle est dans l'inventaire, ou dans le projectile (`item`), ou au sol. Chaque passage la retire d'un côté en la mettant de l'autre, donc rien ne se perd ni ne se double, même à la sauvegarde.
- **Hors du monde chargé**, une flèche plantée attend avec son bloc ; en vol, elle tombe en objet au bord.

## Comment le tester en jeu

1. `/give strata:bow`, puis `/give strata:arrow 16`, en survie.
2. Clic droit tenu : l'arc se bande, la jauge monte. Relâchez : la flèche part.
3. Clic droit tenu puis clic gauche : l'arc s'abaisse, le compte de flèches ne change pas.
4. Tirez dans un mur, marchez sur la flèche : elle revient. Cassez le bloc : elle tombe.

<details><summary>Côté Rust</summary>

- `core/content/bow.rs` : les définitions `Bow` et `Ammo` du pack.
- `core/bag/ammo.rs` : trouver et prendre une munition.
- `server/game/archery.rs` : bander, lâcher, tirer. `server/game/arrows.rs` : ce que deviennent les flèches. `server/game/projectiles.rs` : le vol.
- `client/gameplay/archery.rs` : les gestes. `client/avatar/` : l'animation `draw` et les images de l'arc.

</details>
