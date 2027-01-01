# Modes de jeu, options du monde et commandes

## À quoi ça sert

Chaque monde se règle à la carte : on choisit à sa création le **mode de jeu** (survie, créatif, aventure), si les **commandes de triche** sont permises, le **hardcore**, puis, sur la page « Plus d'options », chaque règle de survie (faim, soif, endurance, température, chutes, vitesse des besoins), chaque règle du monde (fluides, jour/nuit, feu, objets usés, mobilité, aimants, durée des objets au sol) et ce qui reste **à découvrir** (recettes, statistiques, notes). En jeu, `/gamemode` et `/gamerule` changent tout cela ; un monde où l'on a triché est marqué dans la liste, sans que rien soit bloqué.

## Comment ça marche

### Les quatre modes

| Mode | Ce qu'il change |
|---|---|
| **Survie** | jauges, dégâts, blocs pris dans l'inventaire, casse qui prend du temps |
| **Créatif** | vol (double appui sur Espace), aucun dégât, blocs sans compter, casse immédiate, inventaire créatif, tout est connu |
| **Aventure** | comme la survie, mais on ne casse et ne pose que les blocs marqués par les packs ; pas de seau ni de briquet |
| **Spectateur** | vol à travers les blocs, aucun dégât, invisible, ne touche à rien (ni casse, ni pose, ni ramassage, ni inventaire), HUD réduit aux sous-titres et messages |

- Le **mode est propre à chaque joueur** et sauvegardé dans `player.ron`. Le mode écrit dans `world.ron` est celui **des nouveaux joueurs** (le « mode par défaut » du monde), c'est lui que montre la liste des mondes.
- Le serveur décide de tout : `GameMode` (crate `protocol`) dit ce qu'un mode permet (`can_fly`, `invulnerable`, `is_creative`, `interacts`), et le serveur s'en sert partout (`game/modes.rs`). Un clic d'un spectateur est refusé avant même d'être lu ; en aventure, la casse et la pose vérifient le bloc.
- **Traverser les blocs** : la physique partagée (`core::physics`) a un réglage `no_clip` ; le serveur l'envoie avec le mode, le client l'applique à sa prédiction, donc les deux bougent pareil.

### Blocs autorisés en aventure

Deux **tags d'objets** de pack : `tags/adventure_breakable.ron` (ce qu'on peut casser) et `tags/adventure_placeable.ron` (ce qu'on peut poser). Le pack `strata` n'en autorise aucun : chaque carte dit elle-même ce qu'on peut casser ou poser. Une houe, un burin ou une trousse d'amélioration ne changent un bloc que s'il est cassable et que son résultat est posable. Une carte créée par quelqu'un d'autre ajoute ses propres blocs dans son pack (les tags s'additionnent d'un pack à l'autre). Une explosion suit la même règle : elle ne casse que ce que le joueur pourrait casser. Un bloc compte par son objet : une bûche couchée compte comme la bûche.

### L'écran de création

- Page principale : nom, graine, bordure, **mode** (survie → créatif → aventure ; le spectateur ne s'obtient que par commande), **commandes** (interdites par défaut en survie, autorisées en créatif : changer de mode remet la valeur conseillée), **hardcore** (survie seulement), à la mort, type de monde, génération, **Plus d'options…**
- Page « Plus d'options » : trois blocs (Survie, Monde, Savoir), un bouton par option. Tout tient sur le plus petit écran (320 × 220 pixels d'interface) et se parcourt à la croix de la manette.

### `/gamerule`

- `/gamerule` liste les règles (trois par ligne), `/gamerule <règle>` en lit une, `/gamerule <règle> <valeur>` la change ; Tab complète les noms puis les valeurs.
- **Registre extensible** : la liste des règles et de leurs valeurs possibles est une table (`protocol::gamerules::GAME_RULES`), partagée avec le client pour la complétion ; le serveur a une seconde table qui relie chaque nom au champ de `WorldMeta` (`server::gamerules`). Ajouter une règle = une ligne dans chacune ; un test vérifie qu'aucune n'est oubliée. Pas de grand `match` : chaque valeur sait s'afficher et se lire (`RuleValue`).
- Après un changement, le serveur **repasse toutes les options** au jeu (`gamerules::apply`), la même fonction qu'à l'ouverture du monde.

### Commandes autorisées et monde marqué

- Les commandes de triche (`/gamemode`, `/gamerule`, `/give`, `/tp`, `/time`, `/xp`…) ne marchent que si l'option « commandes » du monde est active.
- La première commande de triche réussie met `commands_used` dans `world.ron` : la liste des mondes affiche alors une petite **invite dorée** (`>_`) après le nom. Les progrès et statistiques continuent de compter.
- À la manette : **Pause → Commandes** ouvre la console avec le clavier à l'écran ; « OK » ferme le clavier, A envoie la ligne, X rouvre le clavier, B ferme.

### Hardcore

Une seule vie, sans commandes de triche (les deux s'excluent à la création ; `/gamerule hardcore` est en lecture seule). Dès la mort, le monde est **verrouillé** et sauvegardé aussitôt : quitter ne l'annule pas. L'écran propose **Regarder (spectateur)** au lieu de Réapparaître : le joueur reste là où il est tombé, en spectateur, et le monde est **verrouillé** (`locked` dans `world.ron`) : `/gamemode` est refusé, et à la réouverture on est encore spectateur. La liste des mondes montre un **cœur rouge** pour un monde hardcore, **gris** une fois verrouillé.

### Savoir à découvrir

**Options sans effet pour l'instant** : monstres (v0.4), bestiaire (v0.4), sorts (v0.9) et mort hors de Terra (v0.10) restent enregistrés dans le monde, mais ne sont montrés ni à la création ni par `/gamerule`. Une option visible doit toujours faire quelque chose ; elles reviendront avec leur contenu. Les **notes** (`discover_lore`), elles, marchent : tout connu, l'onglet Notes du journal montre aussi celles qu'on n'a pas lues. La sauvegarde ne garde que les notes vraiment lues : réactiver l'option cache de nouveau les autres.

`WorldMeta::discovery` garde, pour les statistiques, les sorts, le bestiaire et l'histoire, s'ils sont à découvrir ou tous connus (les recettes ont leur option depuis le jalon 3). En créatif tout est connu. Le serveur envoie au client ce qui reste à découvrir (`ServerMessage::Discovery`, rangé dans `Gameplay::discovery`) ; le jalon 13 branchera le vrai savoir sur les statistiques : `Content::stats_known` (le seul point qui décide d'afficher une statistique) devra consulter `Discovery::stats_known`.

## Où c'est dans le code

- `crates/protocol/src/worlds.rs` : `GameMode`, `NewWorld`, `WorldSummary` (icônes).
- `crates/protocol/src/gamerules.rs` : les règles et leurs valeurs.
- `crates/server/src/gamerules.rs` : la table règle → champ, `apply`.
- `crates/server/src/commands.rs` : `/gamemode`, `/gamerule`, marquage.
- `crates/server/src/game/modes.rs` : changer de mode, verrou hardcore, ce que chaque mode permet.
- `crates/server/src/save/meta.rs` : options sauvegardées (valeurs par défaut pour les anciens mondes).
- `crates/core/src/content/adventure.rs` : blocs autorisés en aventure ; `crates/core/src/discovery.rs`.
- `crates/client/src/screens/creation/` : écran de création, `options.rs` pour « Plus d'options ».
- `crates/client/src/ui/widgets/list.rs` : les petites icônes de la liste des mondes.

<details>
<summary>Côté Rust</summary>

- **Pointeurs de fonction dans une table** : `const FIELDS: [(&str, fn(&mut WorldMeta) -> &mut dyn RuleValue); 23]`. Chaque entrée est une petite fonction sans capture (`|m| &mut m.survival.hunger`) qui rend une référence vers le champ ; `dyn RuleValue` permet de traiter pareil un `bool`, un `u16`, une énumération.
- **Traits avec implémentations par type** : `impl RuleValue for bool`, `for DeathItems`… Chaque type sait s'écrire et se relire ; ajouter un nouveau genre d'option = une implémentation de plus.
- **`#[serde(default)]`** sur chaque nouveau champ de `WorldMeta` et `PlayerData` : un ancien `world.ron` sans ces champs se lit quand même, avec les valeurs par défaut.

</details>
