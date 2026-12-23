# Équilibrage de départ (v0.3)

## À quoi ça sert

Équilibrer, c'est choisir les nombres du jeu : combien de coups pour casser une pierre, combien de lingots pour une armure, combien de temps avant le premier diamant. Ce fichier résume les choix de la v0.3 et ce qu'il reste à vérifier. Les valeurs complètes sont dans [les règles d'équilibrage](../regles/equilibrage.md) ; ici, on explique le raisonnement.

## Les cibles

Elles sont fixées par le projet, avant tout calcul :

| Palier | Cible pour un joueur moyen |
|---|---|
| Fer | environ 1 h |
| Diamant | environ 5 h |
| Terra entière | environ 20 h |
| Jusqu'à Ianitor | 50 à 80 h |

L'idée : **rapide au début, plus lent ensuite**. Un palier est jugé « dans la cible » entre 1/1,5 et 1,5 fois la durée voulue, soit de 40 min à 1 h 30 pour le fer, et de 3 h 20 à 7 h 30 pour le diamant.

## Où on en est

| Palier | Première pioche | Équipement complet | Cible | Verdict |
|---|---|---|---|---|
| Fer | 0,17 h (10 min) | **0,86 h** (52 min) | 1 h | dans la cible, équipement complet |
| Diamant | 1,3 h (1 h 18) | **4,22 h** (4 h 13) | 5 h | dans la cible, équipement complet |

« Équipement complet » veut dire pioche, hache, pelle, épée et armure de plates. Si on comptait la première pioche, les deux paliers seraient trop courts.

Ce sont des **estimations calculées**, pas des parties chronométrées. Selon la façon de jouer, le diamant va de 2,86 h (que des grottes) à 8,34 h (que des tunnels).

## Les outils

La crate `balance` lit les packs et fait les calculs ; [son mode d'emploi](outils-equilibrage.md) est à part. En bref :

```mermaid
graph LR
    A[Packs RON] --> B[balance export]
    H[Hypothèses du joueur moyen] --> B
    B --> C[Tableaux CSV]
    B --> D[rapport.md : dans la cible ou non]
    D -->|hors cible| A
```

On change **les packs**, jamais les hypothèses. Sinon, on finirait par régler le joueur imaginaire au lieu du jeu.

Exemple vécu : le diamant complet sortait à 2,83 h, trop tôt. Le nombre de filons par colonne est passé de 1,2 à 0,7 dans `features/diamond_ore.ron`, et l'estimation à 4,22 h.

## Les valeurs de départ

- **Minage** : les règles de Minecraft (dureté et vitesse de l'outil). La pierre est 2 fois plus rapide que le bois, le fer 3 fois, le diamant 4 fois.
- **Durée des outils** : 59 utilisations en bois, 131 en pierre, 250 en fer, 1 561 en diamant. L'or est très rapide, mais ne dure que 48 utilisations.
- **Épées** : 4 dégâts en bois, 5 en pierre, 6 en fer, 7 en diamant, pour 20 points de vie.
- **Jauges** : vie, faim et soif sur 20. Au repos, on perd environ 1 point de soif toutes les 80 s.

### L'armure : 3 % par point

Chaque point de protection retire **3 %** des dégâts, jusqu'à 80 % au plus. Ce plafond est atteint à 27 points.

Avant, c'était 4 % par point : le plafond tombait à 20 points, et l'ensemble de diamant le dépassait déjà avec son bonus. Ses améliorations ne servaient donc à rien. À 3 %, chaque point compte :

| Ensemble, bonus compris | Protection | Dégâts retirés |
|---|---|---|
| Plates de fer | 18 | 54 % |
| Écailles de diamant | 19 | 57 % |
| Plates de diamant | 22 | 66 % |

Les trois poids restent un vrai choix : la légère ne gêne pas, l'intermédiaire réduit un peu l'endurance, la lourde protège le mieux mais ralentit de 10 % et réduit davantage l'endurance. Un test compare les trois.

## Ce qui reste à valider

- **La définition d'un palier** : équipement complet (retenu pour l'instant) ou première pioche. C'est à l'utilisateur de trancher.
- **Les hypothèses du joueur moyen** : seule une vraie partie chronométrée peut les confirmer.
- **La protection à 3 %** : à revoir avec les monstres de la v0.4. Aujourd'hui, rien n'attaque.
- **La voie mécanique 1,5 fois plus longue que la magie** : mesurable seulement quand les deux existeront.

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Outils et leurs matériaux | `assets/packs/strata/tiers/` |
| Protection et poids | `assets/packs/strata/items/`, `armor_weights/` |
| Jauges, combat, plafond d'armure | `assets/packs/strata/survival.ron` |
| Rareté des minerais | `assets/packs/strata/features/` |
| Hypothèses du joueur moyen | `crates/balance/src/player.rs` |
| Résultats | `docs/equilibrage/rapport.md` et les `.csv` |

Le test `diamond_tests.rs` du serveur joue tout le parcours, de la première bûche à la pioche en diamant, sans qu'aucun objet soit donné. Il prouve que le chemin **existe** ; il ne mesure pas sa durée.

<details><summary>Côté Rust</summary>

- **Données plutôt que code** : aucune de ces valeurs n'est dans un fichier `.rs`. `serde` transforme chaque fichier RON en `struct` au chargement ; changer un nombre ne demande pas de recompiler les règles du jeu.
- **Test de bout en bout** : `diamond_tests.rs` est un module fils de `integrated`. En Rust, un module fils voit les éléments privés de son parent, ce qui permet au test d'envoyer les vrais messages d'un client et de faire avancer le serveur tick par tick, sans attendre l'horloge.

</details>
