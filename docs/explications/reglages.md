# Réglages

## À quoi ça sert

Adapter le jeu à la machine (du PC puissant au DS à 8 W), au joueur (sensibilité, touches, police lisible, filtres daltoniens) et à ses habitudes (sauvegardes, packs de ressources). Règle du projet : **tout s'active, se désactive ou se règle**, et chaque réglage coûteux peut être baissé.

## Comment ça marche

### Un seul fichier

Tout est dans `config/settings.toml` (dans le dossier de données), en six parties :

```toml
preset = "ds"            # absent = « personnalisé »

[graphics]               # distance, échelle de rendu, images/s, VSync, FOV, AO, brouillard…
[interface]              # langue, taille, police, filtre daltonien, effets caméra, HUD
[sound]                  # volumes, sous-titres, audio spatial, fréquence de la musique
[controls]               # sensibilités, axe inversé, zone morte, saut auto, touches
[skin]                   # apparence portée, image choisie, choix de l'éditeur
[game]                   # mises à jour, sauvegarde auto, copies, arrière-plan, packs
```

Une valeur absente reprend sa valeur par défaut. Une valeur illisible fait revenir toute sa partie aux valeurs par défaut (celles du préréglage pour `graphics`), sans toucher aux autres : une faute dans `[skin]` ne coûte pas les touches. Un fichier qui n'est plus du TOML n'est lu que jusqu'à sa première partie, de quoi garder le préréglage (`base_preset`, le dernier choisi, même en « personnalisé »). Dans tous ces cas, le fichier d'origine est d'abord copié à côté (`settings.toml.bad`) et le jeu prévient au menu principal. Un fichier abîmé ne casse jamais le jeu. Les touches sont écrites par action (`MoveForward = [{ Key = "KeyW" }, { Pad = "DPadUp" }]`) pour rester modifiables à la main. `KeyW` est la **position** de la touche (Z sur un clavier AZERTY).

### Préréglages

Très bas, bas, moyen, haut, ultra et **DS** remplissent toute la partie `graphics` d'un coup, plus un seul réglage de son : l'**audio spatial** (stéréo simple pour DS et très bas, avancé ailleurs). Les volumes et la fréquence de la musique ne changent jamais avec un préréglage. Toucher ensuite un seul de ces réglages fait passer en « personnalisé ». `--preset <nom>` en ligne de commande applique un préréglage pour ce lancement sans l'écrire.

### Application à chaud

L'écran d'options modifie une **copie** des réglages. À chaque image, la session compare cette copie à celle en vigueur et ne refait que ce qui a changé :

| Changement | Ce qui est refait |
|---|---|
| Distance de rendu | message `ViewDistance` au serveur |
| Occlusion ambiante, végétation, fils de maillage | tout le monde est re-maillé (l'ancien maillage reste affiché en attendant) |
| Mipmaps, anisotropie | le tableau de textures et son échantillonneur |
| VSync | la surface de la fenêtre |
| Échelle de rendu, filtre daltonien, brouillard | rien à reconstruire : des valeurs passées aux shaders |
| Touches, sensibilités, zone morte | l'état des entrées |
| Saut auto, montée des demi-blocs | message `MovementPreferences` au serveur |
| Volumes, sous-titres, fréquence de la musique | valeurs lues par le mixeur et le planificateur de musique (voir [Audio](audio.md)) |
| Audio spatial | rayons de lieu et occlusion côté jeu, réverbération et filtre côté mixeur : tous coupés en « simple » |
| Packs de ressources | rechargement des ressources (comme F6) |

Le fichier est écrit quand un changement est fini (pas à chaque image d'un glissement de curseur).

### Les effets de rendu

- **Échelle de rendu** : la 3D est dessinée dans une image plus petite (ou plus grande) que la fenêtre, puis étirée par une **passe finale** ; l'interface reste nette, dessinée par-dessus à pleine résolution. À 75 %, la carte graphique a 44 % de pixels en moins à calculer.
- **Filtres daltoniens** (protanopie, deutéranopie, tritanopie) : dans la même passe finale. On simule ce que l'œil ne distingue pas, puis on reporte cet écart vers des couleurs qu'il distingue (méthode « daltonize »). Sans échelle ni filtre, la passe finale n'existe pas : coût nul.
- **Brouillard** : dans le shader des blocs, le lointain se fond dans la couleur du ciel, ce qui cache la limite du monde chargé.
- **Mipmaps** : des copies réduites de chaque texture pour les blocs lointains (moins de scintillement). **Anisotropie** : sols nets vus de biais, au prix de pixels adoucis de près.
- **Panneaux lisibles** (0 à 48 blocs, 0 = jamais) : distance du texte écrit sur les panneaux. Chaque caractère coûte quelques rectangles. Préréglages : coupé en très bas, 8 en bas et DS, 32 en ultra.
- **Panneaux affichés** (8 à 256) : nombre de panneaux dont le texte est dessiné, les plus proches d'abord. Préréglages : 16 en bas et DS, 32, 64, puis 128 en ultra.
- **Végétation** (complète, réduite, désactivée) : les plantes en croix coûtent 4 quadrilatères chacune. « Réduite » n'en dessine qu'une sur trois, choisie par un hachage de sa position (toujours les mêmes, pas de scintillement) ; « désactivée » saute la passe. Préréglages : désactivée en très bas, réduite en DS, complète ailleurs. Seul l'affichage change : les plantes restent dans le monde.
- **Limite d'images/s** et **arrière-plan** : la boucle attend avant l'image suivante (`ControlFlow::WaitUntil`) ; fenêtre inactive = 5 images/s, ce qui économise la batterie du DS.

### Accessibilité

- **Police lisible** : DejaVu Sans, rastérisée au chargement à la taille réelle de l'écran (×2, ×3… selon l'échelle d'interface) pour rester lisse. Remplaçable par un pack de ressources (`fonts/readable.ttf` + `readable.ron`).
- **Taille de l'interface** : auto (le plus grand multiple entier qui tient) ou ×1 à ×6.
- **Réduire les effets caméra** : pas d'élargissement du champ de vision au sprint, pas de balancement des bras.
- **Vue**, **distance de la caméra** (2 à 8 blocs) et **balancement des bras** : voir [Le joueur à l'écran](joueur-a-l-ecran.md). La vue choisie avec F5 est gardée d'une partie à l'autre.

### Packs de ressources

L'onglet **Packs** liste les dossiers de `resourcepacks/` qui contiennent un `pack.ron`. Valider active ou désactive un pack ; gauche/droite change sa priorité (n° 1 = gagne sur les autres). Le changement recharge aussitôt textures, traductions et interface.

## Où c'est dans le code

- `crates/client/src/settings/` : `Settings` et ses quatre parties, chargement et écriture, préréglages.
- `crates/client/src/settings/sound.rs` : `SoundSettings` (volumes, `SpatialAudio`, `MusicFrequency`).
- `crates/client/src/screens/options/` : l'écran (onglets, lignes, valeurs, pas de chaque réglage, packs).
- `crates/client/src/session/apply.rs` : comparaison des réglages et application.
- `crates/client/src/render/post.rs` et `shaders/post.wgsl` : passe finale (échelle, filtres).
- `crates/core/src/font/truetype.rs` : police TrueType rastérisée avec `fontdue`.

<details><summary>Côté Rust</summary>

- **`#[serde(default)]`** sur une structure : chaque champ absent du fichier prend la valeur de `Default::default()`. C'est ce qui rend le fichier tolérant aux versions plus anciennes.
- **`#[serde(from = "…", into = "…")]`** : les touches sont gardées en mémoire comme une liste de paires, mais écrites dans le fichier sous une autre forme (une table par action) ; serde passe par le type intermédiaire.
- **`PartialEq` sur `Settings`** : comparer deux réglages entiers d'un `==` permet de savoir en une ligne s'il y a quelque chose à appliquer.

</details>
