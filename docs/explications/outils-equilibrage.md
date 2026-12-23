# Outils d'équilibrage

Une petite application à part, `balance`, lit les packs et répond à deux questions : « combien coûte chaque chose ? » et « un joueur moyen avance-t-il au bon rythme ? ».

## Les commandes

```sh
cargo run --release -p balance -- export   # tableaux et rapport dans docs/equilibrage/
cargo run --release -p balance -- worlds   # mondes de test dans test-worlds/
```

À relancer après chaque changement de recette, d'outil, d'armure ou de génération. Un test le rappelle : il compare une **empreinte** des packs, écrite en tête du rapport, avec les packs du moment (textures, sons et traductions ne comptent pas). Deux exports du même contenu donnent exactement les mêmes fichiers : dans Git, seules les lignes vraiment changées apparaissent.

## Les fichiers

Commence par `docs/equilibrage/rapport.md` : il dit en tête ce qui est dans la cible et ce qui ne l'est pas. Les `.csv` s'ouvrent dans LibreOffice ou Excel (réglages français : séparateur `;`, virgule décimale).

| Fichier | Contenu |
|---|---|
| `armes.csv`, `outils.csv`, `armures.csv` | valeurs du pack, coût en secondes et en matières premières |
| `paliers.csv` | une ligne par palier : l'équipement entier |
| `recettes.csv` | chaque recette de chaque station, et si c'est la moins chère |
| `couts.csv` | chaque objet du jeu et sa source la moins chère |
| `temps-de-farm.csv` | matières premières par heure, selon les outils |
| `minerais.csv` | rareté mesurée, par tranche de 16 blocs de haut |

## Comment un coût est calculé

Une matière première coûte le temps de la trouver et de la casser. L'usure de l'outil compte aussi : une pioche qui dure 250 blocs perd 1/250 de son prix à chacun. Un objet fabriqué coûte ses ingrédients, plus le geste, plus une part de l'attente au four. S'il y a plusieurs recettes, la moins chère gagne. Le calcul refuse les boucles : une recette qui rendrait plus qu'elle ne prend, ou un objet qui aurait besoin de lui-même, arrête l'export avec une erreur.

Les coûts de référence supposent des outils en pierre, et mieux seulement pour ce que la pierre ne casse pas.

## La rareté des minerais

L'outil génère de vrais morceaux de plusieurs mondes, y creuse des tunnels imaginaires, suit les veines touchées et regarde ce qui affleure dans les grottes. Changer un filon dans un pack change donc le résultat, sans rien recopier.

## Le joueur moyen

Sa vitesse, ses pauses et ses habitudes sont des **suppositions**, écrites dans `crates/balance/src/player.rs` et recopiées dans le rapport. Elles ne doivent pas bouger pour « faire tomber juste » : on change les packs. Le tableau « Si les hypothèses changent » montre de combien le résultat dépend d'elles. Seule une vraie partie chronométrée peut les confirmer.

## Les mondes de test

Trois sauvegardes dans `test-worlds/`, avec la même graine et les commandes autorisées :

| Dossier | Contenu |
|---|---|
| `test-1-debut` | monde neuf ; le camp de départ se pose à la première ouverture |
| `test-2-fer` | équipement de `/kit iron`, toutes les recettes et statistiques connues |
| `test-3-diamant` | équipement de `/kit diamond`, idem |

Pour les ouvrir, copie-les dans le dossier des sauvegardes, puis choisis-les dans la liste des mondes :

```sh
mkdir -p ~/.local/share/strata-mundi/saves
cp -r test-worlds/test-* ~/.local/share/strata-mundi/saves/
```

Sous Windows, le dossier est `%APPDATA%\strata-mundi\saves`. Recopier un monde remet les fichiers d'origine, mais les blocs que tu y as changés restent : supprime d'abord l'ancienne copie pour repartir de zéro.

Ils sont décrits dans `assets/packs/strata/test_worlds/`. Un monde sans construction ne contient que sa graine et son joueur : quelques dizaines de Ko.

<details><summary>Côté Rust</summary>

- **Crate binaire** : `balance` n'a pas de bibliothèque, seulement un `main.rs` et ses modules. Elle réutilise `core`, `worldgen` et `server`, donc les formules du jeu lui-même (dégâts, armure, casse, cuisson).
- **Threads** : les colonnes de terrain sont réparties entre les cœurs, puis les comptes sont additionnés ; l'ordre des additions ne change rien, le résultat reste identique.
- **`BTreeMap`** : une table toujours parcourue dans l'ordre de ses clés, contrairement à `HashMap`. C'est elle qui rend les fichiers stables.

</details>
