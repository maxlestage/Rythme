# Les types : aujourd'hui, et vers Rythme 5

État mesuré sur Rythme 4.0.2. La cible est la section 5.1 du
[cahier des charges](../RYTHME_5_SPEC.md#51-système-de-types).
Le manuel décrit les types écrits dans sa partie
[4.10](../reference.fr.md#410-types-écrits) ; ce document dit ce qui manque et par où commencer.

Trois mots, une fois pour toutes :

- **inférer** un type : le trouver tout seul, sans que personne l'écrive ;
- une **variable de type** : une lettre (`a`, `t`) qui veut dire « n'importe quel type, mais le même partout » ;
- un **trait** : une liste de fonctions qu'un type promet d'avoir.

## La règle

**Un débutant n'écrit jamais un type s'il n'en a pas envie.** C'est vrai aujourd'hui et cela reste vrai :

- un programme sans aucun type écrit reste correct, et n'est jamais refusé pour cela ;
- le vérificateur se tait quand il n'est pas sûr (`crates/rythme-vm/src/types.rs` : le type `Any`) ;
- l'exécution ne regarde pas les types écrits : en retirer un ne change rien.

## Ce qui existe

Le cahier des charges présente les génériques comme une nouveauté. Une bonne partie est déjà là.

| Demandé (5.1) | État | Aujourd'hui | Où |
|---|---|---|---|
| Inférence globale | partiel | les types certains sont trouvés, y compris ce qu'une fonction demande à ses paramètres (`double("a")` est signalé avant l'exécution). D'un fichier à l'autre, le type du résultat est connu, mais ce qu'une fonction demande à ses paramètres ne l'est que si un type est écrit | `crates/rythme-vm/src/types.rs`, `crates/rythme-vm/src/check.rs`, `crates/rythme-vm/src/check/needs.rs` |
| Génériques | existe | `fn premier(xs: List(a)) -> a`, `type Arbre(a) = Feuille \| Noeud(...)` ; une variable tient un seul type par appel | `crates/rythme-vm/src/check/annot.rs` |
| Contraintes de types | partiel | trouvées toutes seules (`a > b` exige des valeurs qui se comparent), mais on ne peut pas les écrire | `crates/rythme-vm/src/check/needs.rs` |
| Traits | à faire | aucun | |
| Types associés | à faire | dépendent des traits | |
| Types algébriques | existe | `type Forme = Cercle(rayon) \| Rect(largeur hauteur)` | `crates/rythme-syntax/src/parser.rs` |
| Types récursifs | existe | `Arbre(a)` contient des `Arbre(a)` | `crates/rythme-syntax/src/parser.rs` |
| Types de fonctions | existe | `fn(Int Int) -> Bool` | `crates/rythme-vm/src/check/annot.rs` |
| Types immuables | existe | toute valeur est immuable ; seul un **nom** reçoit une nouvelle valeur | `crates/rythme-vm/src/value.rs` |
| Types numériques spécialisés | à faire | `Int` sans limite de taille et `Float` ; ni décimal exact, ni entier de 8 ou 32 bits | `crates/rythme-syntax/src/bigint.rs` |
| Types de références | à faire | sans objet tant que les valeurs ne changent pas | |
| Vérification des conversions | existe | E022, E005 ; seul `+` convertit, un nombre ajouté à un texte | `crates/rythme-vm/src/builtins.rs` |
| Exhaustivité des motifs | partiel | un cas oublié est l'avertissement W002, pas une erreur ; à l'exécution il devient E006 | `crates/rythme-vm/src/check.rs` |

L'exemple du cahier des charges marche déjà sans trait, car `<` et `>` comparent deux
valeurs du même type, celles de vos propres types comprises (pas les enregistrements ni les fonctions) :

```rythme
fn maximum(a: t b: t) -> t = if a > b then a else b
print(maximum(3 5) maximum("a" "b"))
```

```text
5 b
```

Un trait `Comparable` ne sert donc qu'à celui qui veut **son propre** ordre. Le premier trait
vraiment utile est plutôt un comportement que Rythme n'a pas du tout.

## Les conflits de syntaxe, et la forme proposée

Essayé avec 4.0.2 : chaque forme de gauche est une erreur aujourd'hui. Elle est donc libre, mais pas
forcément bonne pour Rythme.

| Cahier des charges | Le problème aujourd'hui | Forme proposée |
|---|---|---|
| `trait Comparable { ... }` | `{ }` écrit un enregistrement ; Rythme a refusé les accolades de bloc (E001) et a retiré celles de Ruby en 3.0 (E028) | `trait Comparable` puis des lignes, puis `end` |
| `T` pour un type quelconque | une majuscule nomme un type précis : `type inconnu T` (E027) | une lettre minuscule, `t`, comme maintenant |
| `where T: Comparable` sur sa ligne | l'en-tête d'une fonction tient sur une ligne ; `where` y est une erreur (E001) | `where t: Comparable` sur la même ligne, après le résultat |
| `=` seul sur sa ligne, puis le corps | après `=`, une seule expression ; un corps de plusieurs lignes n'a pas de `=` et finit par `end` | sans `=`, avec `end` |
| `trait`, `where`, `self` comme mots-clés | un programme 4.x peut avoir ces noms, et la promesse de stabilité interdit un nouveau mot-clé | des mots **contextuels** : ils ne comptent qu'à leur place, comme `async` aujourd'hui |

L'exemple entier, à la façon de Rythme (**proposition, ne marche pas encore**) :

```text
trait Comparable
  fn compare(self other) -> Ordering
end

type Carte = Carte(valeur: Int couleur: Text)

trait Comparable for Carte
  fn compare(self other) = ...
end

fn maximum(a: t b: t) -> t where t: Comparable
  if a.compare(b) == Greater then a else b
end
```

- `trait Nom ... end` dit ce qu'il faut savoir faire ; `trait Nom for Type ... end` dit comment un type
  le fait. Un seul mot nouveau, avec `for` qui existe déjà.
- `a.compare(b)` veut déjà dire `compare(a b)` : l'appel ne change pas de forme.
- Plusieurs contraintes : `where t: Comparable a: Affichable`, séparées par une espace.
- Un type associé s'écrirait dans le trait, `type Element`, une ligne. À décider après les traits.

**Le coût.** Aujourd'hui, `compare(a b)` désigne une seule fonction, connue avant l'exécution. Avec un
trait, elle est choisie d'après le type de la valeur. Cela touche la machine virtuelle, les modules
(qui voit quelle définition ?), le serveur de langage, `rythme doc` et le compilateur natif.
`Ordering`, `Less`, `Equal` et `Greater` seraient aussi des noms nouveaux : un type du programme qui
les a déjà doit passer devant, comme pour les fonctions intégrées (W003).

## Par où commencer

1. **Le plus petit pas, en 4.x : `rythme check --types`.** Une option qui liste les fonctions dont un
   paramètre ou le résultat n'a pas de type certain, et compte les `match` incomplets. Aucun changement
   du langage, rien d'imposé. C'est aussi la mesure dont le compilateur natif a besoin : plus un type
   est sûr, plus le code produit est rapide.
2. **`where` sur des contraintes déjà connues** (`Comparable`), vérifié avant l'exécution seulement,
   comme tout type écrit. L'exécution n'est pas touchée.
3. **Un nom pour « Int ou Float ».** `fn aire(r: Float)` refuse `aire(2)` (E027). Rythme répond
   aujourd'hui « pour les deux, n'écrivez pas de type ». C'était un choix ; un nom `Number` le
   changerait. À décider par le propriétaire.
4. **`trait` et `trait ... for`**, en 5.0 alpha, une fois la représentation intermédiaire en place
   (phase 3) : le choix de la fonction doit se faire à un seul endroit pour les deux sorties.
5. **Types associés, décimaux exacts, erreurs composées**, ensuite, chacun avec un programme réel qui
   en a besoin.

À ne pas faire : rendre W002 bloquant en 4.x (des programmes qui tournent s'arrêteraient) ; demander
des types aux paquets seulement parce que ce sont des paquets.

## Ce qu'a apporté la 4.1

Des valeurs par défaut pour les paramètres, avec ou sans type (`fn f(n: Int = 2)`), et `p.x = 3`, qui
donne au **nom** `p` une nouvelle valeur. Les valeurs restent immuables. Le vérificateur connaît
les deux ; le système de types n'a pas changé.
