## Description

`/goto` envoie quelque part les créatures qui vous entourent, à 48 blocs au plus : pratique pour voir comment elles trouvent leur chemin, ou pour essayer un enclos.

## Syntaxe

- `/goto me` : elles viennent vers vous et vous suivent.
- `/goto away` : elles s'éloignent de l'endroit où vous êtes.
- `/goto <x y z>` : elles vont à cet endroit. `~` reprend votre position, `~4` quatre blocs plus loin.
- `/goto stop` : elles s'arrêtent là et reprennent leur vie. Jusque-là, elles ne font qu'obéir.

## Exemples

- `/goto me`
- `/goto ~20 ~ ~`

## Comportement

Exécutée par le serveur, là où les commandes de triche sont permises. Les créatures marchent, nagent ou volent selon leur espèce, contournent les obstacles et évitent la lave et le feu. Si l'endroit est hors d'atteinte, elles s'en approchent autant qu'elles peuvent.

## Découverte en jeu

`/help goto` rappelle la syntaxe ; Tab complète les choix possibles.
