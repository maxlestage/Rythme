# Les contrats : ce qu'une fonction promet

**Existe depuis la 5.0**, vérifié à l'exécution (E029). Le mode d'emploi est dans le
[manuel, 4.12](../reference.fr.md#412-promesses--requires-ensures-invariant-where), ou `rythme help promises` ; ce document
garde les raisons. La cible était la partie 7 du
[second cahier des charges](../RYTHME_5_SPEC_2.md#7-vérification-formelle--rythme-formal-proof-system), dont les exemples
entre accolades ne sont pas du Rythme.

Trois mots :

- une **précondition** dit ce que doit recevoir une fonction ;
- une **postcondition** dit ce que vaut son résultat ;
- un **invariant** dit ce qui reste vrai à chaque tour d'une boucle.

## La règle

**Qui n'écrit pas de contrat ne paie rien et ne voit rien** : aucun mot réservé, aucun message de plus,
aucune instruction de plus dans la VM. `requires`, `ensures`, `invariant`, `where` et `result` restent des noms
permis partout.

## Ce qui existait avant

La condition d'une définition est presque une précondition. Ceci marche depuis la 4.0 :

```rythme
fn half(n) if n % 2 == 0 = n // 2
print(half(4))
```

`half(3)` s'arrête sur E006, et le message montre **l'appel**, pas l'intérieur de la fonction. Il manque deux
choses : l'avertissement W002 croit à un oubli (« `half` ne traite pas tous les arguments possibles »), et le
message ne dit pas quelle promesse est rompue.

La postcondition se teste aussi, avec `check_all`, sur des valeurs tirées au hasard. Ceci passe avec 4.0.2 :

```rythme
fn divide(_ 0) = Err("division by zero")
fn divide(a b) = Ok(a // b)

fn right({a: a b: b}) = match divide(a b)
  Ok(q) -> a == q * b + a % b
  Err(_) -> b == 0
end

test "divide" = check_all(right records_of({a: ints() b: ints(-9 9)}))
```

L'exemple du cahier des charges, `value * b == a`, est **faux** pour des entiers : `7 // 2` vaut 3, et `3 * 2` ne
vaut pas 7. Il manque le reste, `a % b`. Le texte prévient lui-même que ce n'est qu'une illustration. Un contrat se
trompe aussi facilement qu'un programme.

## Les formes

```text
fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

fn sum_of_squares(xs: List(Int)) -> Int
  sum = 0
  for x in xs do
    invariant sum >= 0
    sum += x * x
  end
  sum
end

type Age = Age(value: Int) where value >= 0
```

- **Une promesse par ligne**, en tête du corps, avant toute autre ligne. Une fonction écrite avec `=` n'en a pas :
  elle prend la forme avec `end`.
- **`requires`** parle des paramètres. **`ensures`** parle des paramètres, **tels qu'ils sont arrivés**, et de
  `result`, le résultat. `result` n'a ce sens que sur cette ligne ; si un paramètre s'appelle déjà `result`, la
  ligne est refusée et le message demande de le renommer.
- **`invariant`** est en tête d'une boucle : vrai au début de chaque tour, et quand la boucle finit d'elle-même.
  Après un `return` ou un `break` (4.1) au milieu d'un tour, il ne dit rien.
- **La condition est du Rythme ordinaire**, qui donne un `Bool`. Elle ne peut ni afficher, ni lire un fichier, ni changer
  un nom. Pas de mot `implies` : `if` et `match` suffisent.
- **Pour commencer, elle n'appelle que des fonctions du langage**, comme `len` ou `is_empty`. Rythme sait lesquelles
  touchent au dehors ; il ne le sait pas encore pour celles du programme ([types et effets](../../ROADMAP.md#phase-2--types-effets-et-hir)).
- **Une condition peut elle-même échouer** : `requires 10 // n > 1` avec `n = 0` s'arrête sur E008, comme partout.

### Un type avec une condition

Le cahier des charges écrit `type UserId = Int where value > 0`. Cette forme est libre, mais **trompeuse** : en
4.0.2, `type Age = Int` marche déjà et fait un type dont la seule valeur s'appelle `Int`. Ajouter `where`
changerait le sens du début de la ligne. D'où la forme proposée : un vrai type, avec **un seul** constructeur, dont les
champs ont des noms. La condition est vérifiée quand la valeur est **construite** ; comme une valeur ne change jamais
ensuite, elle reste vraie. `p.x = 3`, qu'apporte la 4.1, donne à `p` une autre valeur : c'est une construction, à
vérifier aussi.

Le mot `where` sert déjà dans la proposition des traits ([TYPES.md](TYPES.md)) : `where t: Comparable`, à la fin d'un
`fn`. Ici il est à la fin d'un `type`. Les deux ne se rencontrent jamais.

Pour ce qui vient de l'utilisateur, une condition fausse n'est pas un défaut du programme, donc elle ne doit
pas l'arrêter. La bonne forme existe déjà et reste conseillée :

```rythme
type Age = Age(value: Int)

fn age(n) if n >= 0 = Ok(Age(n))
fn age(_) = Err("an age is never negative")
```

### Ces formes sont-elles libres ?

Essayé avec le programme publié 4.0.2 : `requires`, `ensures` et `invariant`, chacun devant plus de 50 débuts de ligne,
seul puis avec un nom, un paramètre ou une fonction du même nom.

| Forme | 4.0.2 répond |
|---|---|
| `requires n > 0`, `ensures result > n`, `invariant n >= 0` sur leur ligne | E028, toujours |
| la même ligne, avec `requires = 10` ou `fn requires(x) = x` plus haut | E028, toujours |
| `requires n > 0` sur la ligne du `fn` | E001 |
| `type Age = Age(value: Int) where value >= 0` | E001, toujours |
| `type Age = Int where value >= 0`, `fn f(n: Int where n > 0)` | E001 |
| `rythme verify x.ry` | commande inconnue |
| **`requires (n > 0)`** avec `fn requires(x) = x` | **marche** : c'est un appel |
| **`requires -n < 0`**, **`requires [0] == 1`**, **`requires .a == 1`**, si `requires` a une valeur | **peut marcher**, en dernière ligne surtout : une soustraction, un indice, un champ |
| **`requires > 0`**, **`requires == n`**, **`requires + n > 0`**, si `requires` a une valeur | **marche** en dernière ligne : un calcul avec ce nom |
| **`requires = 10`**, `requires` seul sur sa ligne | **marche** : donner ou lire un nom |

D'où la règle : `requires`, `ensures` ou `invariant` ouvre une promesse quand la 4.x aurait répondu E028, c'est-à-dire
quand **la condition commence juste après, par un nom, un nombre, un texte ou un mot comme `not`**. Devant `(`, `[` ou `-`,
c'est une promesse **si le fichier ne donne aucun autre sens au mot** (ni valeur, ni fonction, ni nom d'un fichier utilisé) et
si la ligne est à la place d'une promesse. Ainsi `requires (a + b) % 2 == 0` marche, et aucun programme accepté par la 4.x
ne change.

`tests/promises.rs` garde chaque ligne de ce tableau.

## Ce que chaque niveau peut dire

Quatre mots, un seul par promesse, jamais l'un pour l'autre. Leur définition exacte est dans
[VERIFICATION.md](../VERIFICATION.md#les-mots-du-rapport), avec un cinquième, `BROKEN`, pour une promesse dont on a
trouvé un cas faux : c'est une erreur du programme, pas un niveau.

| Mot | Pour `requires n % 2 == 0` de `half` |
|---|---|
| `PROVED` | vrai chaque fois que cet appel a lieu : `half(4)`, ou `half(2 * k)` avec `k` entier |
| `CHECKED` | regardé à chaque appel, pendant l'exécution : s'il est faux, le programme s'arrête. Personne ne dit qu'il est toujours vrai |
| `TESTED` | vrai pour les valeurs essayées par `rythme test`, dont le nombre est donné |
| `NOT PROVED` | rien n'a pu être établi, et rien ne le vérifie |

- `requires` se juge **à chaque appel** : le même contrat peut être `PROVED` à une ligne et `CHECKED` à une autre.
  Une fonction donnée à `map` est appelée avec on ne sait quoi : `CHECKED`.
- `ensures` se juge une fois par fonction, en **supposant** son `requires`. Une supposition est écrite dans le
  rapport, à côté du mot. Il parle des résultats **rendus** : une fonction qui s'arrête sur une erreur, ou qui ne finit
  jamais, ne rompt pas son `ensures`.
- Une vérification n'est enlevée du programme que si la promesse est `PROVED`, jamais parce qu'elle est `TESTED`.
- Les entiers sont plus faciles ici qu'ailleurs : `Int` ne déborde pas, donc `n + 1 > n` est vrai pour tout `n`,
  comme en mathématiques. Au-delà de 100 000 chiffres, le calcul s'arrête (E023) : jamais un résultat faux. Les `Float` sont plus
  difficiles (arrondis, `nan`) : au début, `CHECKED`.

## Ce que cela coûte

- `requires` se vérifie à l'entrée et ne change rien aux appels. `ensures` oblige à revenir dans la fonction après son
  dernier appel, qui n'est donc **plus terminal** : une récursion de plus de 600 000 appels demande alors une boucle.
- Un programme sans promesse a exactement les mêmes instructions qu'avant.

## Ce qui n'est pas là

- Une condition qui appelle une fonction **du programme** : Rythme ne sait pas encore lesquelles touchent au dehors.
- Une promesse sur une fonction à plusieurs définitions.
- Enlever une vérification parce qu'elle est `PROVED` : `rythme` vérifie tout, prouvé ou non.
- Dans le code machine (`rythme build --native`), les promesses d'une `async fn`, refusée tout entière. Les autres y sont vérifiées.
- Un solveur extérieur, en option ([VERIFICATION.md](../VERIFICATION.md#le-solveur)).

## Les choix faits

- **Un mot ou la condition qui existe ?** On pourrait garder `fn half(n) if ... =` et n'ajouter que le rapport.
  Choisi : `requires`. La condition choisit entre des définitions ; un contrat accuse l'appel. Ce sont
  deux idées, et W002 ne peut pas deviner laquelle est voulue.
- **Peut-on couper les vérifications pour aller plus vite ?** Non. Les deux cahiers des charges
  refusent la vitesse payée par une garantie. Une promesse trop chère s'enlève en la prouvant.
- **`where value >= 0` sur `Int` directement ?** Non, pour la raison donnée plus haut.
