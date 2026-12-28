---
name: add-mob
description: Ajouter un mob (animal, monstre, PNJ) à Strata Mundi (RON, modèle et texture 16 px/bloc, IA par briques, élevage, butin, apparition, signes, traductions, wiki). Disponible à partir de la v0.4.
---

# Ajouter un mob

Tout est en pack (`assets/packs/strata/`), aucun code propre à une espèce. Pars des fichiers du mouton (`sheep.ron`) pour un animal, du loup (`wolf.ron`) pour un chasseur. Le zombie est incomplet : ni butin ni signes avant le J8. Formats expliqués dans `docs/explications/` : `creatures.md`, `modeles-et-animation.md`, `comportement-des-creatures.md`, `elevage.md`, `apparition.md`.

1. **Espèce** : `entities/<id>.ron` : `rig`, `mind`, `size`, `loot`, `signs`, et `mob: Some(Mob(…))` (vie, vitesses, yeux, recul, expérience, `path`, `hostile` pour un monstre).
2. **Modèle** : `rigs/<id>.ron` (et celui du petit), animations partagées dans `animations/`, **peau** dans `skins/<id>.ron` (générée, 16 px par bloc) : contour plus foncé, lumière en haut à gauche. Inspiration mythologique libre de droits, aucune créature propre à une marque.
3. **Esprit** : `minds/<id>.ron`, composé de briques nommées. Une brique manquante s'ajoute au code pour toutes les espèces.
4. **Élevage** (facultatif) : `livestock/<id>.ron` : `eats`, `young`, `breeding`, `coat`, `milk`, `lays`, `taming` (`sits`, `heals`), `leashable`, `hides` (robes), `traits` (dons hérités) ; étiquette d'aliments dans `tags/`.
   **Monture** (facultatif) : `mount` dans l'espèce (`seat`, `speed`, `jump`, `places`, `needs`…), pièces dans `harnesses/` ; voir `montures.md`.
5. **Butin** : `loot_tables/<id>.ron`, conditions `Young` et `OnFire` comprises.
6. **Apparition** : `creature_spawns/<id>.ron` (biomes, sol, lumière, heure, groupe, distance), dans une catégorie de `spawn_categories/`. Après un ajout, revoir `settles` pour les animaux et relancer l'exemple `census` ; pour un monstre, relancer `cargo run --release -p strata-server --example nights`.
7. **Signes** : `signs` dans l'espèce (son et particules de `Murmur`, `Hurt`, `Die`, `Eat`…), sons synthétisés dans `sounds/` (repli CC0 seulement avec accord de l'utilisateur).
8. **Équilibrage** : `docs/regles/equilibrage.md`, puis `cargo run --release -p balance -- export`.
9. **Traductions** fr, en, lol ; **wiki** et `history.ron` ; nom propre en latin `[NOM À VALIDER]`, lore en `[LORE À ÉCRIRE]`.
10. **Vérifier** : `/summon <espèce>` et **F3 + I** en jeu ; captures ultra et DS ouvertes ; tests d'apparition, de butin et d'élevage sur un cas déterministe.
