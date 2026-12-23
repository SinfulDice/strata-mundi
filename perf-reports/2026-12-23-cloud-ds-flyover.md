# Rapport de performance — `flyover` — profil `ds`

> **Cloud, lavapipe, indicatif** : rendu logiciel sur une VM partagée. Les FPS ne valent rien ; seules la mémoire et la durée du chargement comptent, à titre indicatif. Graine 42 (la mesure du 13/11 utilisait une graine au hasard : mondes différents). Lancement → carte graphique prête : 0,7 s. Chargement initial ≈ 9,8 s d'après le journal, même méthode que le 13/11 (démarrage du serveur → rapport : 132,8 s − 3 s de préchauffage − 120 s de mesure). Pic de mémoire du processus entier, vu par le système : 317 Mio.

| Contexte | Valeur |
|---|---|
| Date | 2026-12-23 |
| Version | 0.3.0 |
| Machine | vm |
| Système | Linux (Ubuntu 24.04) |
| Processeur | Intel(R) Xeon(R) Processor @ 2.10GHz (4 threads) |
| Mémoire totale | 16087 Mio |
| Carte graphique | llvmpipe (LLVM 20.1.2, 256 bits) (llvmpipe, Cpu) |
| Résolution | 1280×720 |
| Présentation | Mailbox |
| Durée mesurée | 120.0 s, 7085 images |

| Mesure | Valeur |
|---|---|
| FPS moyen | 59.0 |
| 1 % low (FPS) | 17.0 |
| 0,1 % low (FPS) | 13.6 |
| Temps de frame moyen | 16.94 ms |
| Temps CPU moyen / 1 % pire | 0.77 ms / 1.88 ms |
| Temps GPU moyen / 1 % pire | n/d / n/d |
| Mémoire (pic, RSS) | 286 Mio |
| Ticks serveur par seconde | 20.0 |
