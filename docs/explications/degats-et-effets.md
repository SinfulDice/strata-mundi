# Dégâts, éléments et effets

Tout ce qui fait mal passe par une seule fonction du serveur, `Game::hurt` (`crates/server/src/game/damage.rs`). Elle reçoit une victime, une **sorte de dégâts** et une quantité.

## De la sorte à l'élément

Une sorte (`damage_types/burning.ron`) dit de quel **élément** elle est faite (`elements/fire.ron`). L'élément dit quelle statistique d'équipement le réduit. Ajouter une attaque de foudre demande donc un fichier, pas une ligne de Rust.

## La nature d'une espèce

Le champ `nature` d'une espèce est lu dans la structure `Nature` (`crates/core/src/nature.rs`). Sa fonction `answer` rend deux choses :

- la **part** des dégâts reçue (1,5, 1 ou 0,5) ;
- le **trait** qui explique cette part, s'il y en a un.

En Rust, rendre deux valeurs se fait avec un tuple : `-> (f32, Option<Trait>)`. `Option` veut dire « peut-être » : `Some(trait)` ou `None`. Le compilateur oblige à traiter les deux cas.

Le calcul dans l'ordre : quantité × part de l'espèce, puis armure, puis résistances, puis la courte invulnérabilité entre deux coups (`take_hit`).

## Chez soi

Chaque créature regarde toutes les deux secondes si elle est dans son milieu (`settle_at_home`). La réponse est gardée dans `Mob::at_home`, pour ne pas relire le biome à chaque coup.

## Ce que le joueur apprend

Frapper révèle un trait : `learn_nature` range un `Insight` dans un `BTreeSet`. Un ensemble ne garde jamais deux fois la même valeur, donc le message n'apparaît qu'une fois.

## Un effet dans le temps

Les effets d'un corps sont une liste d'`ActiveEffect` (`crates/core/src/survival/effects.rs`), dans un composant de l'ECS. Le joueur et les créatures utilisent le même code.

Pour un même effet, la liste est rangée du plus fort au plus faible. `in_force` ne rend que le premier de chaque sorte : c'est lui qui agit. Les autres vieillissent aussi, et reprennent s'il reste du temps. Exemple : poison force 2 pendant 3 s, puis force 1 pendant 10 s. Trois secondes de force 2, puis sept de force 1.

`in_force` rend un `impl Iterator<Item = &ActiveEffect>` : une suite de références calculée à la demande, sans copier la liste.

## Une seule porte d'entrée

Sur le serveur, tout passe par `Game::give_effect` (`game/vitals/effects.rs`). Elle vérifie dans l'ordre : l'espèce y est-elle insensible, le mode créatif, une malédiction sur une créature, le répit après un contrôle. Morsure, explosion, arme, repas et commande `/effect` obéissent donc aux mêmes règles.

## Ce que le client sait

Le serveur envoie « tu es tenu », « tu ne peux pas frapper » (`VitalsView`). Le client s'en sert pour prédire le mouvement sans à-coup, mais c'est le serveur qui décide : un client modifié ne peut pas marcher quand il est étourdi.
