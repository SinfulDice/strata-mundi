# Savoir et journal

## À quoi ça sert

« Le savoir est une ressource » : recettes et statistiques des objets se découvrent en jouant, sans wiki. Le **journal** rassemble ce qui est appris. Tout se règle à la création du monde (« Plus d'options », bloc Savoir) et par `/gamerule` ; en créatif, tout est connu.

## Ce que dit le pack

| Fichier ou champ | Effet |
|---|---|
| `starting: true` dans une recette | connue dès le départ (planches, bâtons, établi, outils en bois et en pierre, torches, coffre, four, tannerie, métier, table d'étude) |
| `knowledge.ron` | `uses_to_learn` (20), `item_uses` (épée et houe en bois : 10 ; un objet sans chiffres cachés y donne un avertissement), `worn_ticks_per_use` (1 200 ticks = une minute portée), `consumed_by_study` (tag `strata:rare`) |
| `recipe_pages/<objet>.ron` | `RecipePage(recipes: [...])` : l'objet devient une page de recettes |
| `station: Some(Study)` | le bloc est une table d'étude |

Un pack ajoute une page avec un objet et son fichier `recipe_pages/`, et retire ou change le reste comme toute entrée.

## Comment l'usage révèle un objet

```mermaid
graph LR
    A[Coup, bloc miné, coup reçu, minute portée] --> B[Compteur +1 sur le serveur]
    B --> C{Seuil atteint ?}
    C -- non --> D[Rien n'est envoyé]
    C -- oui --> E[Objet compris]
    F[Bonus d'ensemble atteint] --> E
    G[Table d'étude] --> E
    E --> H["ServerMessage::Studied (liste) + message"]
    H --> I[Infobulles complètes]
```

- Les compteurs (`Studies::uses`) vivent dans un composant ECS du joueur ; ils ne quittent jamais le serveur. Le client ne reçoit que la **liste des objets compris**, à l'arrivée et à chaque déblocage : pas de trafic à chaque coup.
- Le compteur des objets en main passe par `wear_held` (même endroit que l'usure) ; l'armure compte dans `wear_armor` ; les pièces portées comptent une fois par minute ; les bonus d'ensemble sont regardés toutes les secondes.
- Rien n'est compté quand tout est connu (option ou créatif).

## Infobulles

`Content::item_tooltip(objet, langue, statistiques_connues)` : deux versions de chaque infobulle sont écrites une fois au chargement (avec et sans statistiques). Sans statistiques, une ligne « Statistiques inconnues : sers-t'en ou étudie-le » remplace les chiffres (seulement si l'objet en a). Côté client, `ItemKnowledge { studied, all }` répond à `stats_known(objet)` ; `all` vient de l'option du monde (`ServerMessage::Discovery`).

## Table d'étude

Une case. Le serveur calcule ce que l'étude révélerait (`StudyView` : recettes inconnues qui fabriquent l'objet, statistiques, destruction) et l'écran l'affiche avant le clic. « Étudier » apprend tout cela ; un objet du tag `strata:rare` (objets en diamant) est détruit, les autres restent. Sans rien de nouveau à apprendre, rien ne se passe.

## Journal

Onglets : Recettes, Objets (étudiés, infobulle complète de l'objet choisi), Bestiaire (vide jusqu'à la v0.4), Lieux (point d'apparition et lit, distance au sol), puis Statistiques. Les onglets Quêtes (v0.7) et Sorts (v0.9) arriveront avec leur version.

## Sauvegarde

`player.ron` gagne `studies: (studied: [...], uses: {...})` par identifiant. Un monde plus ancien n'a pas le champ : aucun objet compris, les statistiques se découvrent. Les objets d'un pack retiré sont gardés tels quels et réécrits.

## Tests

`core/knowledge/tests.rs` (seuil exact, seuil par objet), `server/game/knowledge_tests.rs` (recettes de départ, seuil et message unique, pièces portées, tout connu et créatif, pages, table d'étude commune et rare, bonus d'ensemble), `persistence_utility_tests.rs` (sauvegarde, pack retiré, ancien monde), `client/screens/journal/tests.rs` (onglets, objets étudiés, lieux, infobulle cachée puis complète).
