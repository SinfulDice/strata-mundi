# Distribution : le jeu en un seul fichier

## À quoi ça sert

Sous Windows, on télécharge `strata-windows.exe`, on double-clique, on joue : pas d'installateur, pas de dossier `assets/` à garder à côté, pas de « redistribuable Visual C++ ». Les mods se posent dans un dossier `packs/` à côté de l'exe.

## Comment ça marche

- **Fichiers intégrés** : à la compilation en release (en debug avec `STRATA_EMBED_ASSETS=1`), `crates/app/build.rs` parcourt `assets/` et écrit une table `(chemin, octets)` où chaque fichier est inclus avec `include_bytes!`. Les octets font partie de l'exécutable : rien n'est copié au lancement.
- **Système de fichiers virtuel** (`crates/core/src/vfs/`) : le jeu ne lit plus `assets/...` directement mais `<assets>/...`. Ce chemin virtuel est cherché dans des **couches**, la première gagnant :
  1. `packs/` à côté de l'exe (mods) : un fichier au même chemin qu'un fichier du jeu le remplace ; un nouveau dossier ajoute un pack ;
  2. le dossier `assets/` sur le disque s'il existe (développement avec `cargo run`, rechargement à chaud ; à côté d'un exe de release, seulement s'il contient un `version.txt` à la version du jeu) ;
  3. sinon, les fichiers intégrés.
  Les dossiers des couches sont fusionnés quand on les liste. Un chemin qui ne commence pas par `<…>` est lu normalement sur le disque : tests, wiki et packs de ressources marchent comme avant.
- **CRT statique** : `.cargo/config.toml` demande au compilateur Windows d'inclure la bibliothèque C dans l'exe.
- **Direct3D 12** : sous Windows, si Vulkan ne s'ouvre pas ou ne tourne que sur le processeur, le jeu essaie DX12 (`crates/client/src/render/backend.rs`). Réglage « API graphique » (lu au lancement), option `--backend`, variable `WGPU_BACKEND`.
- **Publication** : à chaque tag, la CI joint `strata-windows.exe` à la release (le `.zip` et le `.msi` restent proposés).

## Où c'est dans le code

- `crates/core/src/vfs/` : `Vfs`, `Layer`, `mount`, lecture (`read`, `open`, `read_dir`…).
- `crates/app/build.rs`, `crates/app/src/paths.rs` : table intégrée et choix des couches.
- `.github/workflows/release.yml` : job `windows`.

<details>
<summary>Côté Rust</summary>

- `include_bytes!("fichier")` met le contenu d'un fichier dans le binaire comme un `&'static [u8]` : une donnée qui vit tant que le programme tourne.
- `Cow<'static, [u8]>` (« copy on write ») vaut soit un emprunt (`Borrowed`, fichiers intégrés : aucune copie), soit une valeur possédée (`Owned`, fichier lu sur le disque).
- `include!(concat!(env!("OUT_DIR"), "/assets.rs"))` colle dans le code le fichier écrit par `build.rs`.
</details>
