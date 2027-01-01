# Têtes de créatures. Une seule phrase pour toutes les espèces : chacune donne son
# attribut `.of` (« de loup », « d'araignée ») sous son nom, dans creatures.ftl.
mob-head = { $has_of ->
    [yes] Tête { $of }
   *[no] Tête ({ $name })
}

category-strata-heads = Têtes
tag-strata-heads = Têtes
item-strata-executioner_axe = Hache de bourreau
item-stat-strata-beheading = de chance de garder la tête
gear-beheading-line = Bourreau : +{ $points } points de chance de garder la tête, si ce coup achève
gear-disguise-line = En casque : les siens te repèrent { $percent } % moins loin
upgrade-stat-beheading = +{ $value } points de chance de tête
advancement-strata-first_head = Ne perds pas la tête
advancement-strata-first_head-hint = Une créature adulte et sauvage laisse parfois sa tête. Il suffit d'une.
advancement-strata-masquerade = Un air de famille
advancement-strata-masquerade-hint = Porte une tête à la place du casque : certaines trompent les leurs.
advancement-strata-gallery = Belle galerie
advancement-strata-gallery-hint = Trouve la tête de dix espèces ; la collection est dans le journal. Une hache de bourreau aide.
advancement-strata-all_heads = Toute la ménagerie
advancement-strata-all_heads-hint = Trouve la tête de chaque espèce.
option-head-count = Têtes affichées
option-head-count-help = Nombre de têtes posées dessinées, les plus proches d'abord. Moins = moins de calcul.
ui-journal-heads = Têtes
ui-journal-head-missing = Pas encore trouvée
ui-journal-head-found = Dans la collection
ui-journal-heads-count = { $found ->
    [one] { $found } tête sur { $all }
   *[other] { $found } têtes sur { $all }
}
ui-journal-heads-hint = Une créature adulte et sauvage laisse parfois sa tête, plus souvent sous une hache de bourreau. Celles des compagnons et des petits, jamais.
