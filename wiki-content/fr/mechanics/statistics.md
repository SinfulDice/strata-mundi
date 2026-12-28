## Principe

Le jeu compte ce que vous faites : temps de jeu, morts, coups portés, dégâts infligés et subis, sauts, distances (à pied, en courant, accroupi, à la nage, en chute, en vol, en bateau), nuits dormies, petits animaux nés chez vous, et pour chaque bloc ou objet : blocs minés, posés, objets fabriqués. Les créatures vaincues seront comptées quand elles arriveront.

## Où les voir

Bouton **Statistiques** du menu pause, dernier onglet du **journal**, et bouton de l'écran de mort. Trois onglets : Général, Blocs (minés et posés), Objets (fabriqués). Elles sont enregistrées avec le joueur.

## Hardcore

En hardcore, l'écran complet s'ouvre de lui-même à la mort.

## Pour les créateurs de packs

Dossier `statistics/` : `Statistic(unit: Count | Distance | Time | Health, per: Some(Block | Item), order)` ; nom traduit `stat-<espace>-<nom>`.
