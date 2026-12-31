## DESCRIPSHUN

`/gamerule` SEEZ OR CHANGEZ TEH **WURLD RULZ** U PIKD WEN U MAED IT: HUNGRY, THIRSTY, ZOOMIEZ JUICE, HOT AN COLD, FALL OUCH, HOW FAST HUNGRY GOEZ, WUT HAPPENZ 2 UR STUFFZ WEN DED, HARDCOR (ONLY LOOK, NO CHANGE), MAGNETZ, HOW LONG STUFFZ STAY ON FLOOR, STUFF 2 FIND OUT (HOW 2 MAEK, NUMBRZ, NOETZ), ZOOMIEZ FROM GEAR, OLD STUFFZ, DAY AN NITE, WATUR, HOT FIRE, KRITTERS COMIN, MONSTERZ AN KRITTERS EATIN BLOKZ.

## HOW 2 TYPE

- `/gamerule`: LISTZ ALL TEH RULZ.
- `/gamerule <rule>`: SHOWZ WUN RULE.
- `/gamerule <rule> <value>`: CHANGEZ IT.

YESH/NOPE RULZ TAEK `true` OR `false` (`on` AN `off` 2). `on_death` TAEKZ `drop`, `tomb` OR `keep`; `durability` TAEKZ `break` OR `keep`; `needs_rate` 10 2 1000; `item_lifetime` SECONDZ (0: 4EVR) OR `default`.

## XAMPLZ

- `/gamerule on_death keep`: U KEEP ALL WEN DED.
- `/gamerule hunger false`: NO MOAR HUNGRY.
- `/gamerule monsters false`: NO NEW MONSTERZ, NO BITE FURST. OLD WUNZ STAY.
- `/gamerule wild_danger 0`: SAEM MONSTERZ EVRYWER (100: NORMUL, 200: SUPR SCARY).
- `/gamerule creature_spawning false`: NO KRITTERS COM BY DEMSELVZ.
- `/gamerule creatures_change_blocks false`: MOO MOOZ NOM BUT GRASS STAYZ.
- `/gamerule monsters_break_doors never`: DOORZ STAY (`hard`: ONLY WEN `wild_danger` OVR 100; `always`: ALWAYZ BONK).
- `/gamerule explosions_break_blocks false`: BOOMZ HURTZ BUT BLOKZ STAY.
- `/gamerule companion_limit 5`: 5 FRENZ AT WUNCE (0 2 8, OR `default`).
- `/gamerule companion_death die`: BONKD FREN IZ DED (`rest`: NAPZ).
- `/gamerule item_lifetime 0`: STUFFZ ON FLOOR NEVR GO POOF.

## HOW IT ACTZ

TEH SERVR DOEZ IT, ONLY IF COMMANDZ R OK IN DIS WURLD. SAEVD WIF TEH WURLD. A CHEAT COMMAND PUTZ A TINY MARK ON TEH WURLD IN TEH LIST, BUT NOTHIN IZ BLOKD.

## HOW KITTEH FINDZ OUT

`/help gamerule` SHOWZ HOW; TAB FINISHEZ TEH RULE NAEMZ AN VALUEZ.
