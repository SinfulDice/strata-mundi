# Camp de départ, notes signées et feu de camp

## À quoi ça sert

Un nouveau joueur ne part pas les mains vides ni sans repère : il se réveille dans un petit camp (tente, feu de camp, sièges, coffre), avec de quoi manger, un outil, de la lumière, les premières pages de recettes, une note signée d'un symbole et une carte griffonnée qui mène vers un gisement. Le journal s'ouvre déjà sur ses premières lignes. Tout se désactive (option de monde « Camp de départ »).

## Ce que dit le pack

| Fichier | Effet |
|---|---|
| `start_camp.ron` | `layout` (lignes du nord au sud ; `.` sol gardé, `@` réveil, espace : hors du camp), `blocks` (lettre → bloc), `by_biome` (lettres changées par biome : bois des sièges), `chest` (objets et nombres), `notes` (messages signés mis en notes dans le coffre), `journal` (lignes écrites au réveil), `hint` (objet de la carte, message, minerais des gisements visés, rayon), `search_radius` |
| `signers/<nom>.ron` | `Signer(seal: objet)` : le symbole d'un signataire est l'objet note qui porte ses messages (Sanatrix : feuille ; Somnifer : lune) |
| `messages/<nom>.ron` | `Message(signer: …, icon: …)` ; le texte est la traduction `message-<espace>-<nom>`, la signature `signer-<espace>-<nom>` |
| `utility: (note: true)` d'un objet | l'objet se lit d'un clic droit |
| `grills/<nom>.ron` | `Grill(blocks, kinds, slots, time)` : bloc qui cuit sans combustible (feu de camp : nourriture, 4 places, 300 %) |

Les textes des notes et du camp sont provisoires (`[LORE À ÉCRIRE]`, voir `docs/lore/emplacements.md`).

## Comment le camp est posé

```mermaid
graph TD
    A[Nouveau monde, nouveau joueur, survie ou aventure, option active] --> B[Point d'apparition]
    B --> C[Anneaux autour du point, rayon 32]
    C --> D{Chaque case : sol solide et sec du relief, rien au-dessus sur 3 blocs, pas de grotte ni de ravin, dénivelé ≤ 1 ?}
    D -- non --> C
    D -- oui --> E[Plan : sol comblé, plantes retirées, blocs du camp selon le biome]
    E --> F[Colonnes générées, modifiées, rangées dans la sauvegarde]
    F --> G[Coffre rempli, journal commencé, regard vers le feu]
```

- Le plan ne dépend que de la graine : même graine, même camp. Une seule passe, sur quelques colonnes (25 au pire), réutilisées pour poser le camp.
- Le chargeur relit ces colonnes comme n'importe quelle colonne modifiée : rien de spécial dans la génération.
- Pas de terrain convenable (océan) : pas de camp, le joueur part du point d'apparition avec les provisions, la note et la carte dans son sac.
- Le camp n'est posé qu'une fois par monde (`camp_laid`), même si sa tente est cassée ensuite.
- La carte vise le gisement de fer ou de cuivre le plus proche, hors de l'eau (pierres rouillées ou vert-de-gris en surface). Elle garde la dimension du lieu marqué. Le village (v0.7) pourra prendre sa place en changeant `hint`.

## Réapparition

Sans lit, le joueur revient devant la tente du camp (mécanisme à part : une tente ne fixe jamais la réapparition, D115). Un lit le remplace ; une tente cassée fait oublier le camp et renvoie au point d'apparition. Si la tente est loin, hors du monde chargé, le joueur attend au camp que sa colonne arrive, puis elle est vérifiée comme un lit.

## Notes et journal

Une note garde dans ses données son message (et le lieu qu'elle marque). Lue (clic droit), elle est recopiée dans le journal (onglet Notes), gardée, et le journal s'ouvre dessus. Une carte ajoute un repère bleu à la bande de cap et à l'onglet Lieux.

## Où c'est dans le code

- `crates/core/src/camp.rs`, `messages/`, `cooking/grill.rs` : lecture du pack.
- `crates/server/src/start_camp/` : `wanted` (conditions), `plan` (recherche du terrain, carte), `build` (colonnes), `welcome`.
- `crates/server/src/game/start_camp.rs` (coffre, réapparition), `notes.rs` (lecture, journal, repères), `grill.rs` (cuisson).
- `crates/client/src/screens/journal/messages.rs` (onglet Notes), `instruments.rs` (`read_note`), `interaction.rs` (clic droit sur un feu avec de la nourriture).

<details><summary>Côté Rust</summary>

- **`find_map`** : parcourt les anneaux et s'arrête au premier emplacement qui convient (`lay_out` renvoie `Option`).
- **`HashMap::entry(...).or_insert_with`** : les colonnes générées pendant la recherche sont gardées pour ne pas les générer deux fois.
- **`let ... else`** : sort tôt d'une fonction quand une valeur manque, sans `unwrap`.

</details>
