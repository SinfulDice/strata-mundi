## Principe

Chaque monstre a sa façon de se battre et de se laisser battre. Où et quand ils apparaissent : voir [Apparition des créatures](spawning.md).

## Zombie

Lent et têtu : on lui échappe en marchant. Il voit, il **entend**, et cherche un moment là où il a perdu sa proie. Il lève le bras juste avant de frapper : reculer à ce moment évite le coup.

**Le soleil le brûle** : à découvert, il prend feu et meurt en une vingtaine de secondes. Un toit, l'eau ou la nuit le sauvent, et quelques-uns portent un **bonnet** qui les protège ; ils le laissent en mourant.

Rarement, son coup laisse le **froid de la tombe**, une [malédiction](effects.md) qu'un feu dissipe.

Il laisse jusqu'à deux tissus, parfois une pépite de fer. **Ce que le soleil tue dans la nature ne laisse rien** : il faut s'en mêler, d'un coup donné dans les dernières secondes ou d'un **sol bâti** sous ses pieds (voir plus bas).

Quand les **nuits sont terribles**, il **casse les portes** derrière lesquelles il entend quelqu'un. Coups sourds, éclats et fissures préviennent pendant une douzaine de secondes. S'éloigner de la porte et ne plus faire de bruit le décourage ; le frapper aussi. La porte cassée se ramasse. L'option **Portes cassées par les monstres**, à la création du monde, l'interdit ou l'étend à tous les mondes (`/gamerule monsters_break_doors`).

## Squelette

Un archer. Il tire jusqu'à quatorze blocs et **recule** quand on approche, moins vite qu'on ne court. Il bande son arc une seconde, ce qui se voit et s'entend.

- **Bouger** : il vise un peu à côté de qui change de sens. Rester immobile est la pire idée.
- **Se couvrir** : ses flèches ne traversent ni les murs ni les vitres, et il ne tire pas à travers.
- **Le jour**, il court à l'ombre, même en plein combat.

Il laisse jusqu'à deux flèches, et parfois une plume pour en faire d'autres.

## Araignée

**Un mur ne l'arrête pas** : elle grimpe, passe par-dessus et redescend de l'autre côté. Le jour, elle vaque à ses affaires et ne se défend que si on la frappe ; la nuit, elle chasse.

- **Tout fermer** : elle ne traverse ni porte close, ni vitre, ni toit. Un trou d'un bloc lui suffit : une fenêtre sans vitre ou un toit ouvert n'est pas un abri.
- **Un toit qui dépasse** du mur l'arrête : elle ne marche pas la tête en bas.
- **La frapper** quand elle est sur un mur la fait lâcher prise.
- Elle se dresse en sifflant avant de mordre, ou de bondir de quelques blocs : s'écarter sur le côté.
- Sa morsure **empoisonne** une fois sur trois : du lait ou une trousse de soin arrêtent le poison.

Elle laisse une ou deux cordes : il en faut trois pour un arc.

## Vesse-de-loup marcheuse

Un champignon qui se dandine vers sa proie. À trois blocs, il s'enracine et **gonfle pendant deux secondes** en sifflant : plein, il **éclate**.

- **S'éloigner** de cinq blocs, ou se cacher derrière un mur ou une vitre : il se dégonfle.
- **L'eau** le vide aussitôt, et rien ne peut le regonfler tant qu'il est mouillé.
- **Le tuer** avant la fin : il n'éclate pas, et laisse jusqu'à deux champignons bruns, à cuire. S'il éclate, il ne laisse rien.
- **Le frapper** quand il est gonflé : léger comme un ballon, il s'envole au loin. Pourquoi pas vers un zombie.
- **En chaîne** : une explosion en fait gonfler d'autres, qui éclatent deux secondes plus tard. Seule l'eau les arrête alors.
- Son nuage **ralentit** qui est touché, et laisse parfois des **spores collantes** : un bain les retire.

### Les explosions

Elles creusent la terre et la pierre, d'autant moins que le bloc est dur. **Rien n'est perdu** : chaque bloc cassé laisse son objet, et les objets au sol ne craignent rien. Coffres, fours, établis, tombes, lits et tableaux tiennent bon. Un mur protège des dégâts, l'armure les réduit. Désactiver l'option **Cratères**, à la création du monde, les rend inoffensives pour les constructions (`/gamerule explosions_break_blocks`).

## Rôdeur des grottes

Il n'a pas d'yeux. La lumière ne le gêne pas et il ne voit personne, sauf à deux pas ; mais il **entend** presque deux fois mieux que les autres, et court plus vite qu'on ne marche. Il ne vit que dans les grottes naturelles.

- **S'accroupir** pour s'éloigner : ces pas-là ne s'entendent qu'à deux ou trois blocs.
- **Ne plus bouger** : il va fouiller là où il a entendu le dernier bruit, puis renonce. Mieux vaut ne pas y être resté.
- **Faire du bruit ailleurs** : un objet jeté ou une flèche plantée l'attire là où ils tombent.
- Une inspiration brève suivie de deux clics : il vient d'entendre quelque chose. Il gronde avant de griffer, fort.
- Ses griffes **étourdissent** parfois un instant. Rarement, elles laissent une **lassitude** qu'une nuit de sommeil efface.
- Miner, courir, sauter et ouvrir une porte s'entendent de loin.

Le plus dangereux est aussi celui qui laisse le plus : un à trois charbons, et jusqu'à deux pépites de fer.

## Chauve-souris géante

Elle vit en petites colonies dans les grottes naturelles, et dort **pendue au plafond**, la tête en bas. Endormie, elle voit et entend mal : passer accroupi, à plus de six blocs, suffit souvent.

- Réveillée, elle tourne au-dessus de sa proie, puis s'arrête en l'air, **crie**, et plonge droit là où l'on se trouve à cet instant.
- **Un pas de côté après le cri** suffit : elle ne change pas de trajectoire et passe à côté.
- Elle ne plonge que si tout son corps passe : un couloir étroit ou un toit bas la gêne.
- Fragile, elle tombe en peu de coups ; la frapper quand elle vient de manquer est le plus simple.

Elle laisse parfois un morceau de cuir.

## Butin et fermes

Le butin de chaque monstre est le même pour tous : aucune arme rare à espérer, mais de quoi fabriquer. **L'expérience demande un coup du joueur** dans les cinq dernières secondes.

Un monstre laisse son butin **quelle que soit sa mort** : chute, lave, noyade, explosion ou coup d'un autre. Une seule exception, le soleil : il faut alors un sol bâti (planches, pierre taillée, briques, coffres, fours, établis…). La terre ou la pierre brute ne comptent pas, même posées à la main. Une ferme peut donc sortir les zombies d'une salle noire et les laisser brûler sur une cour pavée.

## Découverte en jeu

Les gestes et les bruits préviennent : le bras levé du zombie, l'arc qui se tend. Les flèches des monstres ne se ramassent pas.
