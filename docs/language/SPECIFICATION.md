# Spécification du langage Rythme

Version 5.x. Ce document dit **ce que tout programme qui exécute du Rythme doit faire** : la machine virtuelle, le code
machine, le playground, et toute autre mise en œuvre. Pour apprendre le langage, lire plutôt le
[manuel](../reference.fr.md), qui explique et montre ; ici, chaque règle est courte, numérotée, et suivie d'un programme
qui la montre.

## 1. Comment lire ce document

### 1.1 Les mots

**Doit** : une mise en œuvre qui fait autre chose n'est pas du Rythme. **Peut** : elle a le choix, et un programme ne doit
pas compter dessus. Ce qui n'est écrit ni ici ni dans le manuel est un défaut de ces documents, pas une liberté.

### 1.2 Les essais

Chaque règle numérotée à partir de 2.1 a au moins un programme. Le bloc qui le suit dit ce qu'il doit faire :

- un bloc `text` : ce que le programme écrit sur la sortie, à la lettre ; il finit avec le code 0 ;
- un bloc `erreur` : le code de l'erreur et sa place, `ligne:colonne`. Le programme finit avec le code 1. Un bloc `text`
  avant lui dit ce qui est écrit avant l'erreur ; sans ce bloc, rien ne doit être écrit.

Le texte des messages n'est pas fixé : il change avec la langue de la personne, et s'améliore. Le code et la place, si.
Les avertissements (W001...) ne changent jamais ce que fait un programme.

`tests/spec.rs` lance chaque programme de cette page avec la machine virtuelle. Les mêmes programmes sont dans
`tests/spec/`, où le code machine, WASI et le module du navigateur les lancent aussi.

### 1.3 Ce qui ne change pas

Dans toute la version 5, un programme qui marche garde son résultat ([COMPATIBILITY.md](../COMPATIBILITY.md)). Une règle
de cette page peut donc être précisée, jamais inversée. Le numéro d'une règle ne sert qu'à elle, même si elle disparaît.

## 2. Le texte d'un programme

La grammaire complète est dans l'[annexe A du manuel](../reference.fr.md#annexe-a-grammaire). Un fichier est un texte en
UTF-8.

### 2.1 Les lignes

Une fin de ligne finit une instruction, et `;` vaut une fin de ligne. Entre `( )`, `[ ]` et `{ }`, les fins de ligne ne
comptent pas, sauf dans un bloc écrit à l'intérieur.

```rythme
a = 1; b = 2
xs = [a
  b]
print(xs)
```

```text
[1 2]
```

### 2.2 Les lignes qui continuent

Une expression continue sur la ligne suivante quand la ligne finit par un opérateur à deux côtés, `=`, `->`, `then` ou
`else`, ou quand la suivante commence par `|>`, `.`, `+`, `*`, `/`, `//`, `%`, `**`, une comparaison, `and`, `or`, `..`,
`then` ou `else`.

```rythme
total = 1 +
  2
  + 3
print(total
  |> text)
print([3 1 2]
  .sort)
```

```text
6
[1 2 3]
```

### 2.3 Le signe moins en tête de ligne

Une ligne qui commence par `-` est une nouvelle instruction.

```rythme
total = 10
  - 3
print(total)
```

```erreur
E024 2:3
```

### 2.4 L'indentation

Les espaces en début de ligne n'ont pas de sens : seul `end` ferme un bloc.

```rythme
fn f(x)
      y = x + 1
  y * 2
end
print(f(1))
```

```text
4
```

### 2.5 Les commentaires

`#` commence un commentaire, jusqu'à la fin de la ligne, sauf dans un texte.

```rythme
print("a # b") # print("c")
```

```text
a # b
```

### 2.6 Les noms

Un nom commence par une lettre (de n'importe quel alphabet) ou `_`, puis a des lettres, des chiffres et des `_`. Les
majuscules comptent. Un nom qui commence par une majuscule est celui d'un type ou d'un constructeur ; les autres sont ceux
des valeurs, des fonctions et des champs.

```rythme
été = 1
Été2 = 2
```

```erreur
E003 2:1
```

### 2.7 Les mots clés

Dix-huit mots ne peuvent pas être des noms : `and do else end false fn for if match not or return test then true type use
while`. Ils restent permis comme noms de champs. Les mots `let var const def function class elif elsif import try catch
except raise throw null nil lambda switch` sont réservés de la même façon.

```rythme
r = {type: 1 let: 2}
print(r.type r.let)
```

```text
1 2
```

```rythme
while = 3
```

```erreur
E001 1:1
```

### 2.8 Les mots qui restent des noms

`async`, `await`, `as`, `in`, `break`, `continue`, `requires`, `ensures`, `invariant`, `where` et `result` n'ont un sens
qu'à une place précise. Ailleurs, ce sont des noms.

```rythme
result = 1
where = 2
in = 3
print(result + where + in)
```

```text
6
```

### 2.9 Les nombres

Un nombre entier s'écrit en base dix, ou en base seize après `0x`, ou en base deux après `0b`. Un nombre à virgule a des
chiffres des deux côtés du point, ou un exposant. `_` peut séparer les chiffres.

```rythme
print(1_000 0xff 0b101 2.50 1e3)
```

```text
1000 255 5 2.5 1000.0
```

```rythme
print(2x)
```

```erreur
E018 1:7
```

### 2.10 Les textes

Un texte est entre `"`. Il peut aller sur plusieurs lignes. `\n \t \r \0 \\ \" \{ \} \#` et `\u{...}` écrivent un
caractère ; un autre `\` est une erreur.

```rythme
print("a\tb\\\"\{\u{e9}")
print("un
deux")
```

```text
a	b\"{é
un
deux
```

```rythme
print("\q")
```

```erreur
E018 1:8
```

### 2.11 Les valeurs dans un texte

`{expression}` dans un texte y met la valeur, écrite comme `print` l'écrit.

```rythme
xs = ["a"]
print("{xs} {1 + 1} {"x{3}"}")
```

```text
["a"] 2 x3
```

### 2.12 Les éléments séparés par une espace

Dans une liste, un appel, une fiche, des paramètres ou un motif, une espace suffit entre deux éléments ; la virgule est
permise. Un `-` ou un `..` après une espace et collé à ce qui suit, un `[` ou un `(` après une espace commencent un nouvel
élément.

```rythme
x = 5
f = fn(n) = n
print([1, 2] == [1 2] [x -1] [x - 1] [x-1] [[1] [2]] len([f (x)]) [f(x)])
```

```text
true [5 -1] [4] [4] [[1] [2]] 2 [5]
```

## 3. Les valeurs

### 3.1 Une valeur ne change jamais

Aucune opération ne change une valeur. Seuls les noms prennent d'autres valeurs (5.2).

```rythme
xs = [1 2]
ys = xs
xs[0] = 9
print(xs ys push(xs 3) xs)
```

```text
[9 2] [1 2] [9 2 3] [9 2]
```

### 3.2 Les sortes

`type_of` donne le nom de la sorte : `Int Float Text Bool Unit Symbol List Record Dict Set Function Option Result Task
Channel`, ou le nom d'un type du programme.

```rythme
type Shape = Circle(radius) | Dot
print(type_of(1) type_of(1.0) type_of("") type_of(true) type_of(()) type_of(:a) type_of([]) type_of({}))
print(type_of(dict()) type_of(set()) type_of(print) type_of(None) type_of(Ok(1)) type_of(Dot) type_of(Circle))
```

```text
Int Float Text Bool Unit Symbol List Record
Dict Set Function Option Result Shape Function
```

### 3.3 Les entiers sont exacts

Un `Int` n'a pas de taille fixe et ne déborde pas. Une mise en œuvre doit accepter 100 000 chiffres, et s'arrêter avec
E023 au-delà.

```rythme
print(9223372036854775807 + 1)
print(2 ** 100 - 2 ** 100 + 1)
print(len(text(10 ** 99_999)))
print(10 ** 100_000)
```

```text
9223372036854775808
1
100000
```

```erreur
E023 4:10
```

### 3.4 Les nombres à virgule

Un `Float` est un nombre IEEE 754 sur 64 bits, arrondi au plus proche. Il s'écrit avec le moins de chiffres qui redonnent
le même nombre, et toujours avec un point ou un exposant. À partir de 10^16, et sous 10^-5, il a un exposant.

```rythme
print(0.1 + 0.2 2.0 1e15 1e16 0.00001 0.000001)
print(10.0 ** 400 -(10.0 ** 400) 10.0 ** 400 - 10.0 ** 400)
```

```text
0.30000000000000004 2.0 1000000000000000.0 1e16 0.00001 1e-6
inf -inf nan
```

### 3.5 Les caractères

Un texte est une suite de caractères Unicode (points de code). Les longueurs et les places se comptent en caractères.

```rythme
print(len("été") "été"[2] "été"[-1] len("🎵"))
```

```text
3 é é 1
```

### 3.6 Les suites de nombres

`a..b` est la liste des entiers de `a` à `b`, les deux compris ; vide quand `b < a`.

```rythme
print(1..4 3..1 1..3 == [1 2 3])
```

```text
[1 2 3 4] [] true
```

### 3.7 Les fiches

Une fiche garde ses champs dans l'ordre où ils sont écrits. Cet ordre ne compte pas pour `==`.

```rythme
p = {b: 2 a: 1 "deux mots": 3}
print(p p == {a: 1 "deux mots": 3 b: 2})
print({..p b: 9 c: 4})
```

```text
{b: 2 a: 1 "deux mots": 3} true
{b: 9 a: 1 "deux mots": 3 c: 4}
```

### 3.8 Les dictionnaires et les ensembles

Ils sont gardés dans l'ordre de leurs clés, quel que soit celui où elles sont ajoutées. Deux clés égales (`==`) sont la
même. Une fonction et `nan` ne peuvent pas être une clé (E023).

```rythme
print(dict([["b" 1] ["a" 2] ["b" 3]]) set([3 1 3.0]))
print(set([:x "x" 2 true () [1] {a: 1} None]))
print(set([print]))
```

```text
dict("a" => 2 "b" => 3) set(1 3)
set(() true 2 "x" :x [1] {a: 1} None)
```

```erreur
E023 3:7
```

### 3.9 L'égalité

`==` accepte deux valeurs quelconques et ne s'arrête jamais. Un `Int` et un `Float` sont égaux quand ils valent exactement
le même nombre. Deux valeurs de sortes différentes sont différentes. Une fonction n'est égale qu'à elle-même, et `nan` à
rien.

```rythme
nan = 10.0 ** 400 - 10.0 ** 400
f = fn(x) = x
print(1 == 1.0 9007199254740993 == 9007199254740992.0 [1 [2]] == [1 [2.0]])
print(f == f nan == nan Some(1) == Ok(1) :a == :a)
```

```text
true false true
true false false true
```

### 3.10 L'ordre

`<`, `<=`, `>`, `>=` comparent deux nombres, deux textes (caractère par caractère, par leur code), deux `Bool` (`false`
d'abord), deux symboles, deux listes (élément par élément, la plus courte d'abord), deux ensembles, deux dictionnaires, ou
deux valeurs du même type (par la place du constructeur, puis champ par champ). Le reste est E005.

```rythme
type Size = Small | Big(n)
print(2 < 2.5 "Z" < "a" false < true :a < :b [1 2] < [1 2 0] [2] < [1 9])
print(Small < Big(0) Big(1) < Big(2) None < Some(0) sort([Some(2) None Some(1)]))
```

```text
true true true true true false
true true true [None Some(1) Some(2)]
```

```rythme
print({a: 1} < {a: 2})
```

```erreur
E005 1:14
```

### 3.11 Les deux façons d'écrire une valeur

`print`, `text` et `{...}` écrivent un texte tel quel. Dans une liste, une fiche ou une autre valeur, un texte est entre
guillemets, avec `"`, `\`, `{` et les fins de ligne précédés de `\`.

```rythme
t = "a\"\{\n"
print([t] text("b") Some("c"))
```

```text
["a\"\{\n"] b Some("c")
```

## 4. Les expressions

### 4.1 De gauche à droite

Les côtés d'un opérateur, les arguments, les éléments et les champs sont calculés de gauche à droite, chacun une seule
fois.

```rythme
fn say(x)
  print(x)
  x
end
r = {b: say(1) a: [say(2) say(3)]}
print(say(4) + say(5) * say(6))
```

```text
1
2
3
4
5
6
34
```

### 4.2 L'ordre des opérateurs

Du plus serré au plus lâche : appel, `[ ]`, `.champ` et `?` ; `**` (de droite à gauche) ; `-` devant ; `* / // %` ;
`+ -` ; `..` ; `|>` ; les comparaisons ; `not` ; `and` ; `or`.

```rythme
print(2 ** 3 ** 2 -2 ** 2 2 + 3 * 4 10 - 3 - 2 1..2 + 1)
print(not 1 == 2 true or false and false 1 + 2 |> text == "3")
```

```text
512 -4 14 5 [1 2 3]
true true true
```

### 4.3 Une comparaison à la fois

`a < b < c` est une erreur.

```rythme
x = 5
print(0 < x < 10)
```

```erreur
E001 2:13
```

### 4.4 Les calculs

Deux `Int` donnent un `Int` pour `+ - * // %`, et pour `**` quand l'exposant n'est pas négatif ; `/` donne toujours un
`Float`. Dès qu'un des deux est un `Float`, le résultat en est un.

```rythme
print(7 + 1 7 * 2 7 // 2 7 % 2 7 ** 2 7 ** -1 6 / 3 1 + 1.0)
```

```text
8 14 3 1 49 0.14285714285714285 2.0 2.0
```

### 4.5 La division entière

`//` arrondit vers le bas, et `%` a le signe du diviseur : `a == b * (a // b) + a % b`.

```rythme
print(-7 // 2 -7 % 2 7 // -2 7 % -2 -7.5 // 2 -7.5 % 2)
```

```text
-4 1 -4 -1 -4.0 0.5
```

### 4.6 La division par zéro

`/`, `//` et `%` par zéro sont l'erreur E008, pour un `Float` aussi ; et `0 ** -1` de même.

```rythme
z = 0.0
print("avant")
print(1.0 / z)
```

```text
avant
```

```erreur
E008 3:11
```

### 4.7 `+` joint aussi

`+` joint deux textes, deux listes, ou un texte et un nombre. Rien d'autre n'est converti.

```rythme
print("a" + "b" [1] + [2] "n" + 1 1.5 + "n")
```

```text
ab [1 2] n1 1.5n
```

```rythme
print("a" + true)
```

```erreur
E005 1:11
```

### 4.8 `and`, `or`, `not`

Ils demandent `true` ou `false` (E005 sinon). Le côté droit n'est calculé que quand le gauche ne suffit pas.

```rythme
fn no() = fail("jamais")
print(false and no() true or no() not false)
```

```text
false true true
```

```rythme
print(1 and true)
```

```erreur
E005 1:7
```

### 4.9 Les places

`x[i]` donne l'élément d'une liste ou le caractère d'un texte ; la première place est 0, et `-1` est la dernière. Hors de
la liste, c'est E007. `d[clé]` et `fiche["nom"]` sont E010 quand il n'y a rien.

```rythme
xs = [10 20 30]
print(xs[0] xs[-1] "abc"[1] {a: 1}["a"] dict([[1 "un"]])[1.0])
print(xs[3])
```

```text
10 30 b 1 un
```

```erreur
E007 3:10
```

### 4.10 Les champs et les appels après un point

`v.nom` lit le champ `nom`. S'il n'y en a pas, il appelle la fonction `nom` avec `v`. `v.nom(a)` appelle la fonction gardée
dans ce champ, sinon `nom(v a)`.

```rythme
type Shape = Circle(radius)
fn area(Circle(r)) = r * r * 3
r = {len: 7 twice: fn(x) = x * 2}
print(Circle(2).radius Circle(2).area r.len r.twice(4) [1 2].len "a".pad_left(3 "-"))
```

```text
2 12 7 8 2 --a
```

```rythme
print({a: 1}.side)
```

```erreur
E010 1:14
```

### 4.11 `|>`

`x |> f(a)` est `f(x a)`, et `x |> f` est `f(x)`. Ce qui suit l'étape s'applique à son résultat.

```rythme
fn sub(a b) = a - b
print(10 |> sub(3) [3 1] |> sort |> first [1 2] |> reverse[0])
```

```text
7 Some(1) 2
```

### 4.12 Les appels

Un appel a toujours ses parenthèses. Le nombre d'arguments doit être celui des paramètres (E004), moins ceux qui ont une
valeur par défaut. Appeler autre chose qu'une fonction est E009.

```rythme
fn f(a b = a + 1 c = b * 2) = [a b c]
print(f(1) f(1 5) f(1 5 0))
```

```text
[1 2 4] [1 5 10] [1 5 0]
```

```rythme
fn f(a b = 1) = a
f()
```

```erreur
E004 2:1
```

```rythme
g = 3
print(g(1))
```

```erreur
E009 2:7
```

### 4.13 `if`

La condition doit être `true` ou `false`. Seule la branche choisie est calculée. Sans `else`, un `if` ne donne pas de
valeur : s'en servir est E019.

```rythme
n = 3
if n > 2 then print("grand")
size = if n > 5 then
  "g"
else if n > 1 then
  "m"
else
  "p"
end
print(size)
```

```text
grand
m
```

```rythme
x = if true then 1
```

```erreur
E019 1:5
```

### 4.14 Les blocs

`do ... end`, le corps d'une fonction et les branches sur plusieurs lignes sont des blocs. Un bloc vaut sa dernière ligne ;
`()` quand elle donne une valeur à un nom, ou quand il est vide. Une ligne qui calcule sans que rien s'en serve est E024.

```rythme
x = do
  y = 2
  y * 3
end
empty = do end
print(x empty)
```

```text
6 ()
```

```rythme
fn f(x)
  x + 1
  x
end
```

```erreur
E024 2:3
```

### 4.15 Les fonctions sans nom

`fn(x) = ...` est une valeur. Écrite dans une fonction, elle garde les valeurs que les noms de cette fonction ont quand
elle est faite.

```rythme
fn counter(n)
  add = fn(x) = x + n
  n = 100
  [add(1) n]
end
print(counter(10) map([1 2] fn(x) = x * x))
```

```text
[11 100] [1 4]
```

## 5. Les noms

### 5.1 Donner un nom

`motif = expression` calcule l'expression, puis donne ses parties aux noms du motif. Si elle n'a pas cette forme, c'est
E006.

```rythme
[a ..rest] = [1 2 3]
{name born: year} = {name: "Ada" born: 1815}
print(a rest name year)
fn two(xs)
  [x y] = xs
  x + y
end
print(two([1]))
```

```text
1 [2 3] Ada 1815
```

```erreur
E006 5:3
```

### 5.2 Donner une autre valeur

`nom = expression`, pour un nom qui existe, lui donne une autre valeur ; l'expression est calculée avant. `+=`, `-=`, `*=`
et `/=` calculent avec l'ancienne.

```rythme
a = 1
b = 2
[a b] = [b a]
a += 10
print(a b)
```

```text
12 1
```

### 5.3 Changer une partie

`x[i] = v`, `x.champ = v` et leurs suites (`x.a[0].b = v`) donnent au nom une nouvelle valeur, où cette partie est changée.
La place d'une liste doit exister (E007) ; une clé et un champ sont ajoutés.

```rythme
game = {player: {hp: 3} grid: [[0 0] [0 0]]}
old = game
game.player.hp -= 1
game.grid[1][0] = 5
game.over = false
ages = dict()
ages["Ada"] = 36
print(game ages)
print(old)
xs = [1]
xs[1] = 2
```

```text
{player: {hp: 2} grid: [[0 0] [5 0]] over: false} dict("Ada" => 36)
{player: {hp: 3} grid: [[0 0] [0 0]]}
```

```erreur
E007 11:4
```

### 5.4 Où un nom existe

Un nom nouveau appartient au bloc où il est écrit : fichier, fonction, `do`, branche, tour de boucle ou cas. Le corps d'une
boucle et les branches donnent une autre valeur aux noms d'autour.

```rythme
total = 0
for x in 1..3 do
  double = x * 2
  total += double
end
print(total)
print(double)
```

```erreur
E003 7:7
```

### 5.5 Une fonction est une frontière

Une fonction lit les noms du dehors, et ne les change pas : lire puis changer un nom du dehors est E011, trouvé avant de
commencer. Un nom qu'elle fait est à elle.

```rythme
x = 1
fn f()
  x = 5
  x
end
print(f() x)
```

```text
5 1
```

```rythme
score = 0
fn add() = do
  score = score + 1
end
add()
```

```erreur
E011 3:3
```

### 5.6 Quand un nom est lu

Une fonction lit un nom du fichier quand elle est appelée, pas quand elle est écrite.

```rythme
fn show() = print(n)
n = 1
show()
n = 2
show()
```

```text
1
2
```

### 5.7 Avant sa valeur

Les fonctions et les types d'un fichier existent dans tout le fichier. Un nom donné avec `=` n'existe qu'après sa ligne.

```rythme
print(double(4))
fn double(x) = x * 2
fn show() = print(late)
show()
late = 1
```

```text
8
```

```erreur
E003 3:19
```

## 6. Les motifs

### 6.1 `match`

Les cas sont essayés dans l'ordre. Le premier dont le motif va, et dont la condition après `if` est vraie, donne le
résultat. Aucun : E006.

```rythme
fn say(n) = match n
  0 -> "zéro"
  n if n < 0 -> "moins"
  1..9 -> "chiffre"
end
print(say(0) say(-3) say(9))
print(say(10))
```

```text
zéro moins chiffre
```

```erreur
E006 1:19
```

### 6.2 Les motifs simples

`_` accepte tout ; un nom accepte tout et le garde ; une valeur écrite accepte une valeur égale. `a..b` accepte un nombre
entre les deux, compris. `"début" + reste` accepte un texte qui commence ainsi.

```rythme
fn kind(x) = match x
  0 -> "zéro"
  1.5..2 -> "entre"
  "Mr " + name -> name
  "x" | "y" -> "lettre"
  :ok -> "symbole"
  () -> "rien"
  _ -> "autre"
end
print(map([0.0 2 1.7 "Mr Bean" "y" :ok () [0]] kind))
```

```text
["zéro" "entre" "entre" "Bean" "lettre" "symbole" "rien" "autre"]
```

### 6.3 Les listes, les fiches, les constructeurs

`[a b]` accepte une liste de cette longueur, `[a ..rest]` une liste au moins aussi longue. `{a}` et `{a: motif}` acceptent
une fiche qui a au moins ces champs. `C(a b)` accepte une valeur faite avec `C`.

```rythme
type Shape = Rect(w h) | Dot
fn kind(x) = match x
  [] -> "vide"
  [a] -> "un {a}"
  [a ..rest] -> "{a} puis {len(rest)}"
  Rect(w _) if w > 9 -> "large"
  Rect(1 | 2 h) -> "étroit {h}"
  Dot -> "point"
  {name: "Ada" age} -> "Ada {age}"
  {name} -> name
  _ -> "autre"
end
print(map([[] [1] [1 2 3] Rect(10 1) Rect(2 7) Rect(5 5) Dot] kind))
print(map([{age: 36 name: "Ada"} {name: "Bob"} {}] kind))
```

```text
["vide" "un 1" "1 puis 2" "large" "étroit 7" "autre" "point"]
["Ada 36" "Bob" "autre"]
```

### 6.4 Un nom une seule fois

Un nom ne peut pas être deux fois dans un motif, ni dans les cas d'un `|`.

```rythme
fn same([a a]) = true
```

```erreur
E011 1:12
```

## 7. Les fonctions

### 7.1 Le résultat

Une fonction donne la valeur de sa dernière ligne, ou celle de `return`, qui la quitte tout de suite.

```rythme
fn find_even(xs)
  for x in xs do
    if x % 2 == 0 then return x
  end
  -1
end
print(find_even([1 4 6]) find_even([1]))
```

```text
4 -1
```

### 7.2 Plusieurs définitions

Des définitions du même nom, écrites à la suite, font une seule fonction. À chaque appel, la première dont les motifs vont
et dont la condition est vraie est prise. Aucune : E006.

```rythme
fn fact(0) = 1
fn fact(n) if n > 0 = n * fact(n - 1)
print(fact(20))
print(fact(-1))
```

```text
2432902008176640000
```

```erreur
E006 4:7
```

### 7.3 Les appels en dernière place

Un appel qui est la dernière chose que fait une fonction n'utilise pas de place : il peut se répéter sans fin.

```rythme
fn count(0 total) = total
fn count(n total) = count(n - 1 total + 1)
print(count(1_000_000 0))
```

```text
1000000
```

### 7.4 Les appels l'un dans l'autre

Une mise en œuvre doit accepter au moins 600 appels l'un dans l'autre, et s'arrêter avec E014 quand elle n'a plus de place,
jamais autrement. Le nombre exact est libre.

```rythme
fn depth(0) = 0
fn depth(n) = 1 + depth(n - 1)
print(depth(500))
```

```text
500
```

### 7.5 Les fonctions d'une fonction

Une fonction écrite dans un bloc voit les noms d'avant elle ; celles écrites à la suite se voient toutes.

```rythme
fn outer(limit)
  fn even(0) = true
  fn even(n) = odd(n - 1)
  fn odd(0) = false
  fn odd(n) = even(n - 1)
  filter(1..limit even)
end
print(outer(6))
```

```text
[2 4 6]
```

## 8. Les boucles

### 8.1 `for`

`for x in xs do ... end` fait un tour par élément d'une liste ou d'un ensemble ; pour un dictionnaire, il donne la clé et la
valeur ; pour un canal, ce qui y arrive. Ce qu'il parcourt est calculé une fois, avant le premier tour. Il vaut `()`.

```rythme
xs = [1 2]
for x in xs do xs += [x * 10]
print(xs)
for k v in dict([["b" 1] ["a" 2]]) do print(k v)
for [i x] in enumerate(["u" "v"]) do
  x += "!"
  print(i x)
end
```

```text
[1 2 10 20]
a 2
b 1
0 u!
1 v!
```

### 8.2 `while`

La condition est calculée avant chaque tour.

```rythme
n = 1
while n < 50 do n *= 3
print(n)
while n > 100 do print("jamais") end
```

```text
81
```

### 8.3 `break` et `continue`

`break` finit la boucle la plus proche, `continue` passe à son tour suivant. Hors d'une boucle, c'est E016.

```rythme
for a in 1..3 do
  for b in 1..9 do
    if b == 2 then continue
    if b > 3 then break
    print(a b)
  end
end
```

```text
1 1
1 3
2 1
2 3
3 1
3 3
```

```rythme
each([1] fn(x)
  break
end)
```

```erreur
E016 2:3
```

## 9. Les types

### 9.1 Un type à soi

`type T = A(champ) | B` fait un type, une fonction `A` et une valeur `B`. Les champs se lisent par leur nom.

```rythme
type Tree = Leaf | Node(left value right)
t = Node(Leaf 5 Node(Leaf 7 Leaf))
print(t.value t.right.value t.left == Leaf)
print(map([1] Some))
print(t)
```

```text
5 7 true
[Some(1)]
Node(Leaf 5 Node(Leaf 7 Leaf))
```

### 9.2 `Option` et `Result`

Ils existent dans tout programme : `Some(value)`, `None`, `Ok(value)`, `Err(error)`. Les définir encore est E011.

```rythme
type Mine = Some(x)
```

```erreur
E011 1:13
```

### 9.3 Les types écrits

Un type écrit (`x: Int`, `-> Text`) est vérifié avant de commencer : une valeur qui est sûrement d'une autre sorte est
E027. Il ne change jamais ce que fait le programme.

```rythme
fn area(w: Int h: Int) -> Int = w * h
print(area(2 3))
```

```text
6
```

```rythme
total: Float = 3
```

```erreur
E027 1:16
```

## 10. Les erreurs

### 10.1 Avant de commencer

Tout le programme est lu et vérifié avant sa première ligne. Quand une erreur est trouvée, rien ne s'exécute. Le
vérificateur ne refuse que ce qui s'arrêterait sûrement : un nom inconnu, un mauvais nombre d'arguments, un calcul entre
deux sortes certaines... Une mise en œuvre peut trouver ainsi plus d'erreurs ; le programme n'écrit alors rien avant elle.

```rythme
print("jamais écrit")
print(unknown)
```

```erreur
E003 2:7
```

### 10.2 Pendant

Une erreur pendant l'exécution arrête le programme avec le code 1. Ce qui est déjà écrit le reste.

```rythme
print("a")
fail("fini")
print("b")
```

```text
a
```

```erreur
E021 2:1
```

### 10.3 `?`

`v?` donne la valeur dans `Some` ou `Ok`. Sur `None` ou `Err`, la fonction rend tout de suite cette valeur. Sur autre
chose, c'est E016.

```rythme
fn add(a b)
  x = parse_int(a)?
  Ok(x + parse_int(b)?)
end
print(add("1" "2") is_err(add("1" "x")))
```

```text
Ok(3) true
```

```rythme
fn bad() = 3?
print(bad())
```

```erreur
E016 1:12
```

### 10.4 Les promesses

`requires` est vérifié avant le corps d'une fonction, `ensures` après, sur `result` ; `invariant` au début de chaque tour et à
la fin de la boucle ; `where` à chaque valeur faite. La première qui est fausse est E029.

```rythme
type Age = Age(n) where n >= 0
fn half(n)
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
print(half(4) Age(3))
print(half(3))
```

```text
2 Age(3)
```

```erreur
E029 8:7
```

## 11. Les tâches

### 11.1 `async fn` et `await`

L'appel d'une `async fn` donne une tâche ; `await` attend sa fin et donne son résultat. Une tâche reçoit des copies et ne
change rien au-dehors : le résultat est le même que si elle s'exécutait à son appel.

```rythme
async fn square(n) = n * n
tasks = map(1..4 fn(n) = square(n))
print(await_all(tasks) await tasks[0])
```

```text
[1 4 9 16] 1
```

### 11.2 Quand une tâche s'exécute

Une mise en œuvre peut exécuter les tâches en même temps ou l'une après l'autre. L'ordre de ce que deux tâches écrivent
n'est donc pas fixé ; celui de leurs résultats, si.

```rythme
async fn slow(n)
  sleep(0.001 * (3 - n))
  n
end
print(await_all([slow(1) slow(2) slow(3)]))
```

```text
[1 2 3]
```

### 11.3 Les canaux

`send` met une valeur dans un canal, `for x in canal` les prend dans l'ordre, et `close` finit la boucle.

```rythme
async fn numbers(out)
  for n in 1..3 do send(out n)
  close(out)
end
c = channel()
task = numbers(c)
total = 0
for n in c do total += n
await task
print(total receive(c))
```

```text
6 None
```

## 12. Les fichiers

### 12.1 `use`

`use nom` donne les définitions du fichier `nom.ry`, à côté de celui qui l'écrit, par `nom.definition`. Chaque fichier
s'exécute une seule fois, avant celui qui l'utilise. Un nom qui commence par `_` reste privé (E003). Un fichier absent est
E017.

```rythme
use nowhere_to_be_found
```

```erreur
E017 1:5
```

### 12.2 Les tests

`test "nom" ...` ne s'exécute qu'avec `rythme test`.

```rythme
test "jamais ici" = fail("non")
print("ici")
```

```text
ici
```

## 13. Ce qu'une mise en œuvre peut choisir

- Le texte des messages, et les avertissements.
- Le nombre d'appels l'un dans l'autre, à partir de 600, et la taille des listes et des textes au-delà de 50 000 000
  éléments et 100 000 000 octets : elle peut s'arrêter là avec E023, comme `rythme`.
- L'ordre dans lequel deux tâches avancent.
- Ce qu'elle n'a pas : une page n'a ni fichiers, ni réseau. La fonction doit alors le dire, par une erreur ou par `Err`,
  et ne jamais donner une valeur fausse.
- Sa vitesse, et la façon dont elle garde les valeurs, tant que cela ne se voit pas.

Tout le reste est fixé.
