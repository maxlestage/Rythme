# Manuel de référence de Rythme

*[English version →](reference.md)*

Ce manuel décrit le langage Rythme et ses outils, tels que les réalise
l'interpréteur `rythme`, version 5.11.0. Il se veut complet et précis :
quelqu'un qui voudrait écrire une seconde implémentation de Rythme doit y
trouver toutes les règles. Il se veut aussi lisible par des étudiants :
chaque règle est accompagnée d'un petit programme et de ce qu'il affiche
exactement.

Pour une entrée en matière plus douce, lancez `rythme learn` (un cours
pas à pas), lisez le [README](../README.fr.md) et les [exemples](../examples),
ou essayez le playground du [site](https://maxlestage.github.io/Rythme/).

**Lire les exemples.** Chaque programme de ce manuel a été enregistré dans un
fichier `.ry` et lancé avec `rythme --lang fr` ; le bloc qui le suit est ce
qu'il affiche réellement, messages d'erreur compris, suivi du code de sortie
quand il compte. Si une règle et l'interpréteur ne sont pas d'accord, c'est
l'interpréteur qui a raison et ce manuel qui a un bug.

**Stabilité.** Rythme 1.0 a été la première version stable. Rythme 2.0 a
été la première à retirer des choses : d'anciens noms de fonctions (voir
[6](#6-bibliothèque-standard)). Rythme 3.0 a retiré les secondes façons
d'écrire la même chose, venues de Ruby, pour que chaque chose ait une seule
façon de s'écrire (erreur E028, voir
[5.6](#56-codes-derreur-et-davertissement)). Rythme 4.0 a rapproché le
langage de ce qu'attend un débutant : un nom peut recevoir une nouvelle
valeur ([4.2](#42-donner-une-nouvelle-valeur-à-un-nom)), les boucles
changent les noms qui les entourent, et `while` et `return` existent
([3.18](#318-répéter--while), [3.19](#319-quitter-une-fonction--return)).
Rythme 4.1 a ajouté `break` et `continue`
([3.20](#320-quitter-une-boucle--break-et-continue)), les valeurs par défaut
des paramètres ([4.5](#45-fonctions)), la nouvelle valeur donnée à une partie
(`xs[0] = 9`, [4.2](#42-donner-une-nouvelle-valeur-à-un-nom)), et des
fonctions qui travaillent avec les fichiers et avec des programmes en d'autres
langages ([6](#6-bibliothèque-standard)). Rythme 5.0 a ajouté les promesses,
vérifiées pendant que le programme tourne ([4.12](#412-promesses--requires-ensures-invariant-where)),
et `rythme verify`, qui en prouve une partie ([7.13](#713-ce-qui-est-prouvé--rythme-verify)).
Ce que décrit ce manuel (la
syntaxe, les valeurs, les règles d'évaluation, les fonctions intégrées, les
codes d'erreur et d'avertissement, `rythme.toml` et les commandes) vaut pour
toutes les versions 5.x, comme le dit la [promesse de
stabilité](../README.fr.md#promesse-de-stabilité) : les versions suivantes y
ajoutent, et ce qui doit être retiré donne d'abord un avertissement pendant
une version mineure entière. La formulation des messages montrés dans les
exemples peut encore s'améliorer ; leurs codes restent. Ce qui a changé
d'une version à l'autre est dans le [journal des
modifications](../CHANGELOG.md).

## Sommaire

1. [Structure lexicale](#1-structure-lexicale)
2. [Valeurs et types](#2-valeurs-et-types)
3. [Expressions](#3-expressions)
4. [Définitions](#4-définitions)
5. [Erreurs](#5-erreurs)
6. [Bibliothèque standard](#6-bibliothèque-standard)
7. [Outils](#7-outils)
- [Annexe A. Grammaire](#annexe-a-grammaire)
- [Annexe B. Limites de l'implémentation](#annexe-b-limites-de-limplémentation)

---

## 1. Structure lexicale

### 1.1 Fichiers source

Un programme Rythme est un fichier texte encodé en UTF-8. Par convention, son
nom finit par `.ry` ; `rythme` lance aussi les autres fichiers, après un
avertissement. Une marque d'ordre des octets (BOM) au tout début du fichier
est ignorée. Les lignes finissent par `\n` ou `\r\n` : un `\r` compte comme
une espace, et un `\r\n` à l'intérieur d'un texte devient `\n`.

Un fichier est une suite d'*éléments* séparés par des retours à la ligne. Un
élément est une définition (`nom = ...`, `fn`, `type`, `test`, `use`) ou une
expression.

### 1.2 Commentaires

`#` commence un commentaire qui va jusqu'à la fin de la ligne. Dans un texte,
`#` est un caractère comme un autre.

`##` commence un **commentaire de documentation** quand c'est la première
chose sur la ligne (seulement des espaces avant). Les lignes `##`
consécutives sont réunies, une espace après `##` est retirée, et le texte
documente la définition `fn` qui suit : `help(f)` dans un programme et
`:doc f` dans le mode interactif l'affichent. Une ligne vide entre les lignes `##` et
la définition les détache ; des lignes de commentaire ordinaire `#`, non. Un
`##` placé après du code sur la même ligne est un commentaire ordinaire. Les
commentaires de documentation écrits au-dessus d'un `type` documentent le
type : `help` les affiche pour chacun de ses constructeurs (voir
[4.7](#47-types)). `rythme doc` en tire la documentation de fichiers entiers
(voir [7.6](#76-la-documentation--rythme-doc)).

```rythme
# Un commentaire ordinaire : de `#` jusqu'à la fin de la ligne.
reponse = 6 * 7  # un commentaire peut suivre du code

## Aire d'un rectangle.
## Un commentaire de documentation peut tenir sur plusieurs lignes.
fn aire(largeur hauteur) = largeur * hauteur

help(aire)
```

```text
aire(largeur hauteur)
  Aire d'un rectangle.
  Un commentaire de documentation peut tenir sur plusieurs lignes.
  définie en 01-commentaires.ry:6:4
```

### 1.3 Espaces et indentation

Les espaces et les tabulations séparent les éléments du code et sont ignorés
pour le reste. **L'indentation n'a aucun sens** : les blocs se ferment par le
mot-clé `end`, pas par l'indentation. Les exemples utilisent deux espaces par
niveau, c'est la convention.

### 1.4 Noms

Un nom commence par une lettre ou `_`, suivie de lettres, de chiffres et de
`_`. « Lettre » et « chiffre » s'entendent au sens d'Unicode : les lettres
accentuées et les autres alphabets sont permis. Majuscules et minuscules sont
différentes.

Le **premier caractère** décide de la sorte de nom :

- une **majuscule** : un type ou un constructeur (`Forme`, `Cercle`, `Some`) ;
- tout le reste (une minuscule, `_`, ou une lettre sans casse comme 日) : un
  nom ordinaire, pour les valeurs, les fonctions, les paramètres et les
  champs.

`_` seul est le *joker* : il ne peut apparaître que dans les motifs (`_`
utilisé comme valeur est l'erreur E001). Les noms qui commencent par `_` ne
sont jamais signalés comme inutilisés (W001). Un nombre immédiatement suivi
d'une lettre, comme `2x`, est une erreur (E018) : Rythme ne multiplie jamais
implicitement.

```rythme
prénom = "Ada"           # les lettres accentuées sont permises
_brouillon = 0           # un nom peut commencer par `_`
élément2 = 2             # des chiffres après le premier caractère
日本 = "Japon"           # n'importe quel caractère alphabétique
type Reponse = Oui | Non # une majuscule au début : un type ou un constructeur
e = {type: "un mot-clé comme nom de champ" "nom complet": "un texte comme nom de champ"}
print(prénom élément2 日本 Oui e.type e["nom complet"])
```

```text
Ada 2 Japon Oui un mot-clé comme nom de champ un texte comme nom de champ
```

Les mots-clés et les fonctions intégrées sont en anglais, mais vos propres
noms peuvent être en français, accents compris.

**Noms qui finissent par `?`.** Le nom d'une fonction qui répond à une
question peut finir par `?`, comme en Ruby : `fn majeur?(personne) = ...`,
`majeur?(ada)`. Comme `?` est aussi l'opérateur qui s'arrête
sur `None` ou `Err` ([5.2](#52-lopérateur-)), la règle est précise : un nom
suivi directement de `?` (sans espace entre les deux) est un seul nom qui
finit par `?`

- après `fn` (`fn majeur?(p)`), ou quand `(` suit directement le `?`
  (`majeur?(ada)`) ;
- sinon, quand une fonction de ce nom est définie avec `fn` dans le même
  fichier, ou quand c'est l'un des noms retirés dans Rythme 2.0 (`even?`,
  `empty?`... voir [6](#6-bibliothèque-standard)), pour que son erreur
  nomme la fonction à écrire à la place.

Dans tous les autres cas, `?` est l'opérateur : `valeur?`, `parse_int(t)?`,
`x |> parse_int?`. Pour appliquer l'opérateur à une valeur dont le nom est
aussi celui d'une telle fonction, écrivez `(valeur)?` ou `valeur ?`. Seules
les fonctions peuvent avoir un nom qui finit par `?` (E001 pour `ok? = 1`),
et `is_even` et les autres noms marchent toujours.

```rythme
fn majeur?(personne) = personne.age >= 18
ada = {nom: "Ada" age: 36}
print(majeur?(ada) is_even(4) contains([1 2] 2) is_empty([]))
print(ada |> majeur?)
print([1 2 3 4] |> filter(is_even))
fn premier_double(xs)
  x = first(xs)?             # `first` n'est pas suivi de `(` : l'opérateur
  Some(x * 2)
end
print(premier_double([5]) premier_double([]))
```

```text
true true true true
true
[2 4]
Some(10) None
```

### 1.5 Mots-clés et mots réservés

Rythme a 18 mots-clés :

```text
and  do  else  end  false  fn  for  if  match  not  or  return  test  then
true  type  use  while
```

Ils ne peuvent pas servir de noms. Ils peuvent servir de **noms de champs**,
après un point ou devant `:` dans un enregistrement (`e.type`, `{type: 1}`),
mais pas dans la forme courte `{type}`. `as` n'est pas un mot-clé : il n'a
de sens qu'après le chemin d'un `use` (`use geometrie as geo`). `unless`
n'en est pas un non plus : la forme Ruby `unless condition then a else b` a
été retirée dans Rythme 3.0 (E028, `rythme fix` écrit
`if not condition then a else b`) ; partout ailleurs, `unless` est un nom
comme un autre. `async` et `await` n'en sont pas non
plus ([4.11](#411-tâches--async-fn-et-await)) : `async` commence une
`async fn` seulement juste devant `fn` et un nom de fonction, et `await` est
la fonction prédéfinie `await`, qui peut aussi s'écrire sans parenthèses
devant un nom, un constructeur ou une liste (`await tache`) ; partout
ailleurs, ce sont des noms comme les autres. `in` n'est pas un mot-clé : il
n'a de sens qu'entre les noms d'un `for` et ce qu'il parcourt
([3.17](#317-parcourir-une-liste--for)) ; partout ailleurs, c'est un nom.
`break` et `continue` n'en sont pas non plus : écrits seuls, ils agissent sur
la boucle qui les entoure
([3.20](#320-quitter-une-boucle--break-et-continue)), et un programme peut
toujours s'en servir comme noms. `requires`,
`ensures`, `invariant` et `where` non plus : ils n'ont de sens que là où s'écrit
une promesse ([4.12](#412-promesses--requires-ensures-invariant-where)).

Les mots suivants, venus d'autres langages, sont **réservés** : en utiliser
un comme nom est une erreur (E001) dont le message explique comment faire la
même chose en Rythme. Comme les mots-clés, ils sont permis comme noms de
champs.

```text
let  var  const  def  function  class  elif  elsif  import  try  catch
except  raise  throw  null  nil  lambda  switch
```

### 1.6 Nombres

Les **nombres entiers (Int)** s'écrivent en décimal (`42`), en hexadécimal
après `0x` (`0xFF`, chiffres en majuscules ou minuscules) ou en binaire après
`0b` (`0b1010`). Les préfixes s'écrivent en minuscules ; il n'y a pas de
notation octale. `_` peut séparer les chiffres partout après le premier
(`1_000_000`, `0xFF_FF`). Les nombres entiers n'ont pas de limite de taille
(voir 2.1) : un littéral de plus de 100000 chiffres est l'erreur E023, dans
toutes les bases ; un littéral hexadécimal ou binaire avec un mauvais chiffre
ou sans chiffre (`0b12`, `0x`) est l'erreur E018.

Les **nombres décimaux (Float)** ont des chiffres des deux côtés du point
(`3.14`, `2.0`), un exposant (`1e3`, `1.5e-3`, `6.02E23`), ou les deux. `.5`
et `5.` ne sont pas des nombres ; `5.max(3)` est un appel de méthode sur
l'Int 5 ([3.8](#38-champs-et-appels-de-méthode)). `_` est permis dans la partie entière et la partie
décimale, pas dans l'exposant. Un littéral Float trop grand pour être
représenté devient `inf`.

Il n'y a pas de littéraux négatifs : `-7` est l'opérateur `-` appliqué à `7`.

```rythme
print(42 -7 1_000_000 0xFF 0b1010)
print(3.14 2.0 1e3 1.5e-3 6.02E23)
print(9223372036854775807 -9223372036854775808 123456789012345678901234567890)
```

```text
42 -7 1000000 255 10
3.14 2.0 1000.0 0.0015 6.02e23
9223372036854775807 -9223372036854775808 123456789012345678901234567890
```

### 1.7 Textes

Un texte s'écrit entre guillemets droits `"`. Il peut tenir sur plusieurs
lignes ; les retours à la ligne font alors partie du texte. Les apostrophes,
les accents graves et les guillemets typographiques (« », “ ”) sont des
erreurs (E018). Un texte jamais fermé est l'erreur E002.

Séquences d'échappement :

| Écrire | Pour obtenir |
|--------|--------------|
| `\n` | un retour à la ligne |
| `\t` | une tabulation |
| `\r` | un retour chariot |
| `\0` | le caractère U+0000 |
| `\\` | une barre oblique inverse |
| `\"` | un guillemet |
| `\{` et `\}` | des accolades |
| `\#` | `#` ; `\#{` donne `#{`, écrit tel quel |
| `\u{e9}` | le caractère de ce code hexadécimal (ici é) |

Toute autre séquence `\` est l'erreur E018.

**Insertion.** `{expression}` dans un texte insère la valeur de
l'expression, affichée comme le ferait `print` (les textes sans guillemets).
Toute expression est permise, enregistrements et autres textes compris ; les
accolades qu'elle contient sont appariées, et les retours à la ligne entre
les accolades sont ignorés. Un `{}` vide est une erreur (E001). Pour écrire
une `{`, utilisez `\{`. Une `}` qui ne ferme pas d'insertion est un caractère
ordinaire (`\}` est aussi accepté). La forme Ruby `#{expression}` a été
retirée dans Rythme 3.0 (E028, `rythme fix` écrit `{expression}`) ; `\#{`
écrit toujours `#{` tel quel.

Les textes utilisés comme motif, comme nom de test ou comme chemin de `use`
doivent être des textes simples, sans insertion.

```rythme
nom = "Ada"
print("Bonjour, {nom} ! 2 + 2 = {2 + 2}")
print("tab :\t| guillemet : \" | barre : \\ | accolades : \{ et }")
print("\u{e9}t\u{e9} \u{1F3B5}")
print("un texte peut tenir
sur plusieurs lignes")
print("{ {x: 1}.x } et {"imbriqué {nom}"}")
print("{nom}, {2 * 21}, \#{nom}")
```

```text
Bonjour, Ada ! 2 + 2 = 4
tab :	| guillemet : " | barre : \ | accolades : { et }
été 🎵
un texte peut tenir
sur plusieurs lignes
1 et imbriqué Ada
Ada, 42, #{nom}
```

### 1.8 Opérateurs et ponctuation

```text
+  -  *  /  //  %  **  ==  !=  <  <=  >  >=  |>  ..  .  ,  :  =  ->  ?  |
+=  -=  *=  /=  (  )  [  ]  {  }  ;
```

Certains symboles d'autres langages ne sont reconnus que pour expliquer quoi
écrire à la place, et sont toujours des erreurs : `=>`, `++`, `&&`, `||`, `!` (seul), `&`, `...`, `'`, `` ` ``, `^`, `$`, et les
guillemets typographiques.

Les caractères souvent copiés depuis un document ou une page web sont aussi
des erreurs (E018), avec ce qu'il faut faire : les sosies des opérateurs
(`−` `–` `×` `÷` `≠` `≤` `≥` `→`, la ponctuation pleine chasse comme `（`)
donnent le caractère à écrire à la place ; les caractères invisibles (une
espace insécable ou une autre espace spéciale, une espace sans largeur, une
marque d'ordre des octets ailleurs qu'au début du fichier, un caractère de
contrôle) sont désignés par leur code, comme `U+00A0`, puisqu'on ne les
verrait pas dans le message.

```rythme
prix = 6 × 7
```

```text
erreur[E018]: caractère inattendu `×`
 --> 08-sosie.ry:1:10
  |
1 | prix = 6 × 7
  |          ^
  |
  = aide: écrivez plutôt `*`
  = en savoir plus : `rythme explain E018`
```

### 1.9 Retours à la ligne, `;` et lignes de continuation

Un retour à la ligne termine une instruction. `;` équivaut exactement à un
retour à la ligne : `a = 1; b = 2` fait deux instructions. Les lignes vides et
les lignes qui ne contiennent qu'un commentaire ne comptent pas.

Les retours à la ligne sont **ignorés dans `( )`, `[ ]` et `{ }`**, sauf à
l'intérieur d'un bloc (`do`, corps de fonction sur plusieurs lignes, `match`)
écrit entre ces parenthèses ou crochets, où ils comptent à nouveau.

Hors des parenthèses, une expression **continue à la ligne suivante**
quand :

1. la ligne finit par quelque chose qui attend une suite : un opérateur
   binaire (`or and == != < <= > >= |> .. + - * / // % **`), le `=` d'une
   définition, le `->` d'un cas de `match`, `then`, `else`, ou le `=` et le
   `|` d'un `type` ;
2. ou la ligne suivante commence par l'un de ces éléments :
   `|>` `.` `+` `*` `/` `//` `%` `**` `==` `!=` `<` `<=` `>` `>=` `and` `or`
   `..`, ou par `then` ou `else` (pour un `if`), ou par `|` (dans un `type`).

Une ligne qui commence par `-` n'est **pas** une continuation : c'est une
nouvelle instruction, car `-x` est aussi une expression valable à elle seule.
Un appel `(...)`, un indice `[...]` et `?` doivent commencer sur la même ligne
que ce à quoi ils s'appliquent. `not` et le `-` unaire doivent avoir leur
opérande sur la même ligne.

```rythme
total = 1 +
  2                       # la ligne finit par un opérateur : elle continue
resultat = [1 2 3 4]
  |> filter(is_even)      # la ligne suivante commence par |> : elle continue
  |> map(fn(x) = x * 10)
point = {
  x: 1                   # dans ( ), [ ] et { }, les retours à la ligne ne comptent pas
  y: 2
}
taille = if total > 2
  then "grand"            # `then` et `else` peuvent commencer une ligne
  else "petit"
a = 1; b = 2              # `;` équivaut à un retour à la ligne
print(total resultat point taille a + b)
```

```text
3 [20 40] {x: 1 y: 2} grand 3
```

Une ligne qui commence par `-` est une instruction à part, et sa valeur est
perdue :

```rythme
prix = 10
remise = 3
total = prix
  - remise
print(total)
```

```text
erreur[E024]: cette ligne calcule une valeur mais n'en fait rien
 --> 06-moins.ry:4:3
  |
4 |   - remise
  |   ^^^^^^^^ cette valeur est perdue
  |
  = aide: une ligne qui commence par `-` est une nouvelle instruction. Pour continuer la ligne
      précédente, terminez plutôt cette ligne par `-` :
        total = prix -
          remise
  = en savoir plus : `rythme explain E024`
```

---

## 2. Valeurs et types

Toutes les valeurs sont **immuables** : aucune opération ne modifie une
valeur ; « changer » quelque chose, c'est construire une nouvelle valeur.
Rythme est typé dynamiquement : les valeurs portent leur type, et chaque
opération vérifie les types qu'elle reçoit, et ne convertit rien, sauf `+`,
qui écrit un nombre dans le texte auquel il l'ajoute.

| Type (`type_of`) | Valeurs | Exemples |
|------------------|---------|----------|
| `Int` | nombres entiers, de toute taille | `42`, `-7`, `0xFF` |
| `Float` | nombres décimaux, 64 bits | `3.14`, `2.0`, `1e3` |
| `Text` | textes | `"bonjour"`, `"total : {x}"` |
| `Bool` | `true`, `false` | |
| `Unit` | `()`, « pas de valeur intéressante » | `()` |
| `Symbol` | des noms utilisés comme valeurs | `:ok`, `:erreur` |
| `List` | suites ordonnées | `[1 2 3]`, `1..5`, `[]` |
| `Record` | enregistrements : des champs nommés | `{nom: "Ada" naissance: 1815}` |
| `Dict` | dictionnaires : une valeur pour chaque clé, des clés de toute sorte | `dict([["Ada" 36]])`, `dict()` |
| `Set` | ensembles : des valeurs sans répétition | `set([1 2 3])`, `set()` |
| `Function` | fonctions, fonctions intégrées, constructeurs avec champs | `fn(x) = x + 1`, `print`, `Some` |
| `Option` | `Some(valeur)`, `None` | `Some(3)` |
| `Result` | `Ok(valeur)`, `Err(erreur)` | `Err("oups")` |
| vos types | les variantes d'un `type` | `Cercle(2.0)` |

```rythme
type Forme = Cercle(rayon) | Carre(cote)
fn double(x) = x * 2
exemples = [42 3.5 "salut" true () [1 2] 1..3 {a: 1} Some(1) None Ok(1) Cercle(2) double print Cercle]
print(map(exemples type_of))
```

```text
["Int" "Float" "Text" "Bool" "Unit" "List" "List" "Record" "Option" "Option" "Result" "Forme" "Function" "Function" "Function"]
```

### 2.1 Int

Des nombres entiers de toute taille, toujours exacts : ils grandissent autant
que nécessaire, comme en Python ou en Ruby, et ne « font jamais le tour ».
Les nombres habituels, de −9223372036854775808 à 9223372036854775807
(64 bits), sont calculés le plus vite ; au-delà, le résultat est encore un
Int, avec tous ses chiffres. `+`, `-`, `*`, `//`, `%`, `**`, les comparaisons
(avec les Floats aussi, voir 2.11), `abs`, `gcd`, `lcm`, `is_even`, `text`,
`int`, `parse_int`, `to_json` et `parse_json` sont exacts sur tous ; une
fonction qui a besoin d'une position ou d'un nombre d'éléments (`take`,
`get`, `repeat`...) refuse un nombre au-delà de 64 bits (E023), et `[...]`
dit qu'il est hors limites (E007).

```rythme
grand = 9223372036854775807
print(grand + 1 grand * grand)
fn factorielle(n) = if n == 0 then 1 else n * factorielle(n - 1)
print(factorielle(25) 2 ** 100)
huge = 2 ** 64
print(-huge // 3 huge / 3 -huge % 3)
print(type_of(2 ** 64) 2 ** 64 - 2 ** 64 + 1)
```

```text
9223372036854775808 85070591730234615847396907784232501249
15511210043330985984000000 1267650600228229401496703205376
-6148914691236517206 6.148914691236517e18 2
Int 1
```

Un nombre entier a au plus 100000 chiffres : au-delà, le programme s'arrête
avec E023 plutôt que de remplir la mémoire (un nombre aussi grand vient en
général d'un calcul qui grandit sans fin).

```rythme
print(len(text(10 ** 99999)))
print(10 ** 100000)
```

```text
100000
erreur[E023]: ce nombre entier serait trop grand (plus de 100000 chiffres)
 --> 11-entier.ry:2:10
  |
2 | print(10 ** 100000)
  |          ^^
  |
  = aide: grandit-il sans fin, dans une fonction qui s'appelle elle-même ? Pour une valeur approchée, utilisez un nombre décimal (Float), comme `2.0 ** 1000`
  = en savoir plus : `rythme explain E023`
```

Code de sortie : 1.

### 2.2 Float

Nombres à virgule flottante en double précision (IEEE 754). Les résultats
trop grands deviennent `inf` ou `-inf`, les résultats indéfinis `nan` ; mais
**une division par zéro est toujours une erreur** (E008), pour les Float
comme pour les Int, et `0 ** -n` aussi, qui vaut `1 / 0 ** n`. Un calcul qui
n'a pas de valeur parmi les nombres réels est l'erreur E023 plutôt que
`nan` : un nombre négatif à une puissance fractionnaire (`(-8.0) ** 0.5`),
`sqrt` d'un nombre négatif, `log` de 0 ou d'un nombre négatif, `asin` et
`acos` hors de −1...1.

Un Float s'affiche toujours avec un point ou un exposant, pour qu'on ne le
confonde pas avec un Int : `2.0`, `0.5`, `1e16`. Les valeurs dont la valeur
absolue vaut au moins 10¹⁶ ou est inférieure à 10⁻⁵ (sauf 0) s'écrivent avec
un exposant ; les autres s'écrivent en entier, avec le moins de chiffres
possible pour retrouver le même nombre.

```rythme
print(7 / 2 6 / 3 0.1 + 0.2 1 / 3)
print(1e15 1e16 0.00001 0.000001)
enorme = 10.0 ** 400
print(enorme -enorme enorme - enorme 2.0 ** 100)
print(1.0 / 0)
```

```text
3.5 2.0 0.30000000000000004 0.3333333333333333
1000000000000000.0 1e16 0.00001 1e-6
inf -inf nan 1.2676506002282294e30
erreur[E008]: division par zéro
 --> 12-decimal.ry:5:11
  |
5 | print(1.0 / 0)
  |           ^
  |
  = aide: vérifiez d'abord le diviseur : `if b == 0 then ... else a / b`,
      ou renvoyez un Result : `if b == 0 then Err("division par zéro") else Ok(a / b)`
  = en savoir plus : `rythme explain E008`
```

### 2.3 Text

Un texte est une suite de caractères Unicode (des points de code). `len`, les
indices et `slice` comptent des caractères, pas des octets : `len("été")`
vaut 3.

Un texte contient au plus 100 Mo (100 000 000 octets) en UTF-8 : 1 octet
pour une lettre sans accent, un chiffre ou une espace, 2 pour `é`, 4 pour un
émoji, donc 100 000 000 caractères pour un texte sans accents. En construire
un plus long, avec `+`, `{...}`, `join`, `replace`, `repeat`, `pad_left` ou
`pad_right`, est l'erreur E023. Cette limite, comme celle de la longueur
des listes (voir [2.6](#26-list)), arrête une valeur qui grandit sans fin
avant que la mémoire de l'ordinateur ne soit épuisée :

```rythme
fn doubler_texte(t) = doubler_texte(t + t)   # ne s'arrête jamais
doubler_texte("ab")
```

```text
erreur[E023]: ce texte serait trop grand (plus de 100 Mo)
 --> 13-trop-grand.ry:1:39
  |
1 | fn doubler_texte(t) = doubler_texte(t + t)   # ne s'arrête jamais
  |                                       ^
  |
  = aide: grandit-il dans une fonction qui s'appelle elle-même ? Vérifiez que la fonction atteint toujours un cas où elle s'arrête
  = appels en cours (le plus récent d'abord) :
      dans `doubler_texte` appelée en 13-trop-grand.ry:1:23
  = en savoir plus : `rythme explain E023`
```

### 2.4 Bool

`true` et `false`. Les conditions (`if`, gardes, `and`, `or`, `not`,
`filter`...) doivent être des Bool : rien n'est « vrai » ou « faux » par
défaut, donc `if 1 then ...` ou `if liste then ...` est l'erreur E005.

### 2.5 Unit

`()` est la seule valeur du type `Unit`. C'est le résultat des fonctions qui
n'ont qu'un effet (`print`, `each` ; `write_file` donne `Ok(())`), d'un bloc
vide et d'un bloc qui finit par une définition. Le mode interactif et
`rythme -e` ne l'affichent pas.

### 2.6 List

Une suite ordonnée et immuable de valeurs de n'importe quels types
(`[1 "deux" 3.0]` est valable). Les positions commencent à 0. Les listes se
construisent avec `[...]`, avec les intervalles, avec `+` et avec les
fonctions de listes.

Un **intervalle** `a..b` est la liste des nombres entiers de `a` à `b`, tous
deux inclus. C'est une liste ordinaire (`type_of(1..3)` vaut `"List"`). Il
est vide quand `b < a`, ses deux bornes doivent être des Int (sinon E005), et
il contient au plus 50 000 000 éléments (E023).

La même limite vaut pour toutes les listes : construire une liste de plus de
50 000 000 éléments, avec `+`, `..xs` entre crochets, `repeat`, `flatten`,
`flat_map` ou `chars`, est aussi l'erreur E023 (voir [2.3](#23-text)).

### 2.7 Record

Un enregistrement est un ensemble de champs, chacun avec un nom (n'importe
quel texte) et une valeur. Les champs gardent l'ordre dans lequel ils ont été
écrits : cet ordre sert à l'affichage et à `keys`, `values` et `entries`,
mais pas à l'égalité. Un nom de champ qui n'est pas un nom simple
(`"nom complet"`) s'écrit comme un texte.

### 2.8 Function

Les fonctions nommées, les fonctions anonymes, les fonctions intégrées et les
constructeurs avec champs sont tous des valeurs de type `Function` : on peut
les passer en argument, les renvoyer, les ranger dans des listes et des
enregistrements.

### 2.9 Option et Result

Deux types sont prédéfinis, comme s'ils étaient écrits :

```text
type Option = Some(value) | None
type Result = Ok(value) | Err(error)
```

`Option` sert pour une valeur qui peut manquer, `Result` pour une opération
qui peut échouer (voir [5.1](#51-les-erreurs-sont-des-valeurs)). Leurs champs
ont des noms : `Some(3).value` vaut `3` et `Err("oups").error` vaut `"oups"`.
Ils font partie du langage : définir un type `Option` ou `Result`, ou un
constructeur `Some`, `None`, `Ok` ou `Err`, est l'erreur E011.

### 2.10 Vos propres types

`type` définit un nouveau type et ses variantes (voir [4.7](#47-types)). Une
valeur d'un tel type s'affiche comme son constructeur suivi de ses champs :
`Cercle(2.0)`, `Feuille`.

### 2.11 Égalité

`==` et `!=` acceptent **deux valeurs quelconques** et n'échouent jamais :

- un Int et un Float sont égaux quand ils ont la même valeur numérique
  (`1 == 1.0`), comparée exactement : l'Int n'est pas d'abord arrondi en
  Float, donc `9007199254740993 == 9007199254740992.0` vaut `false` ;
- les textes, les Bool et `()` sont égaux quand ils sont identiques ;
- deux listes sont égales quand elles ont la même longueur et des éléments
  égaux, dans l'ordre ;
- deux enregistrements sont égaux quand ils ont les mêmes noms de champs avec
  des valeurs égales, quel que soit l'ordre des champs ;
- deux variantes sont égales quand elles ont le même type, le même
  constructeur et des champs égaux ;
- deux dictionnaires sont égaux quand ils ont les mêmes clés avec des valeurs
  égales, et deux ensembles quand ils ont les mêmes éléments ;
- une fonction n'est égale qu'à elle-même (la même valeur de fonction) ;
- des valeurs de sortes différentes ne sont jamais égales (`"1" == 1` vaut
  `false`) ;
- `nan` n'est égal à rien, pas même à lui-même.

```rythme
type Couleur = Rouge | Vert
print(1 == 1.0 [1 2] == [1 2] {a: 1 b: 2} == {b: 2 a: 1})
print(Some(1) == Some(1) Rouge != Vert "1" == 1 [] == {})
```

```text
true true true
true true false false
```

### 2.12 Ordre

`<`, `<=`, `>` et `>=` comparent :

- les nombres, Int et Float mélangés, selon leur valeur exacte ;
- les textes, caractère par caractère selon le point de code Unicode (donc
  `"Z" < "a"`, et les lettres accentuées viennent après `z` : ce n'est pas
  l'ordre du dictionnaire) ;
- les Bool (`false < true`), et `()` avec lui-même ;
- les listes, élément par élément, une liste plus courte venant d'abord quand
  elle est le début de l'autre ;
- deux valeurs **du même type** : d'abord selon le constructeur, dans l'ordre
  de la définition du type (`None < Some(x)`, `Ok(x) < Err(e)`, et pour
  `type Taille = Petit | Moyen | Grand`, `Petit < Moyen < Grand`), puis champ
  par champ ;
- les ensembles, élément par élément dans leur ordre, comme des listes ; et
  les dictionnaires de même, comme les listes de leurs paires
  `[clé valeur]`. Ce n'est pas l'inclusion : `set([1 2]) < set([1 3])`
  vaut `true` (utilisez `is_subset` pour l'inclusion).

Tout le reste (enregistrements, fonctions, valeurs de deux types différents,
un nombre et un texte...) est l'erreur E005. `sort`, `sort_by`, `min` et `max`
utilisent le même ordre et échouent de la même façon.

```rythme
type Taille = Petit | Moyen | Grand
print(1 < 2.5 "Zèbre" < "abeille" "abeille" < "banane" false < true)
print([1 2] < [1 3] [1 2] < [1 2 0] Some(1) < Some(2))
print(sort(["poire" "Figue" "abricot" "été"]))
print(None < Some(1) Ok(5) < Err(1) Petit < Grand)
print(sort([Some(2) None Some(1)]))
```

```text
true true true true
true true true
["Figue" "abricot" "poire" "été"]
true true true
[None Some(1) Some(2)]
```

Quand la nature des valeurs est certaine, comme ici, l'erreur est trouvée
avant que le programme ne s'exécute (voir
[5.5](#55-la-vérification-avant-lexécution)) :

```rythme
print({a: 1} < {a: 2})
```

```text
erreur[E005]: impossible d'utiliser `<` avec Record et Record
 --> 14b-ordre.ry:1:14
  |
1 | print({a: 1} < {a: 2})
  |              ^ Record {a: 1} < Record {a: 2}
  |
  = en savoir plus : `rythme explain E005`
```

### 2.13 Affichage des valeurs

Chaque valeur a deux formes écrites :

- la forme **affichée**, utilisée par `print`, par `{...}` dans les textes,
  par `text(x)` et par `join` : un texte y apparaît tel quel, sans
  guillemets ;
- la forme **code**, utilisée par `debug`, par le mode interactif et
  `rythme -e`, à l'intérieur des listes et des enregistrements, et dans les
  messages d'erreur : un texte y apparaît entre guillemets, avec `"`, `\`, les
  retours à la ligne, les tabulations, les retours chariot et `{` échappés.

En dehors des textes, les deux formes sont identiques :

| Valeur | Affichée comme |
|--------|----------------|
| Int | `42`, `-7` |
| Float | voir [2.2](#22-float) : `2.0`, `0.5`, `1e16`, `inf`, `-inf`, `nan` |
| Bool | `true`, `false` |
| Unit | `()` |
| List | `[1 "a" 2.0]` |
| Record | `{nom: "Ada" "nom complet": "Ada L."}` : un nom de champ s'écrit comme un texte quand ce n'est pas un nom simple |
| variante | `None`, `Some(3)`, `Cercle(2.0)` |
| Dict | `dict("Ada" => 36 [0 0] => "départ")`, `dict()` : les paires dans l'ordre des clés |
| Set | `set(1 2 3)`, `set()` : les éléments dans l'ordre |
| fonction | `<fn nom>` pour une fonction nommée ou intégrée, `<fn>` pour une fonction anonyme |
| constructeur avec champs | `<constructeur Cercle>` (en anglais : `<constructor Cercle>`) |
| Symbol | `:ok` |

`print` écrit ses arguments séparés par une espace, puis un retour à la
ligne, sur la sortie standard. `debug(x)` écrit `[debug fichier:ligne:colonne]`
et la forme code de `x` sur la **sortie d'erreur**, puis renvoie `x` tel
quel : on peut donc le glisser au milieu d'un enchaînement.

```rythme
elements = ["a" "b"]
print("texte" 42 2.0 elements {nom: "Ada" "nom complet": "Ada L."} None ())
print(text(elements) "{elements}" text("simple"))
taille = debug(elements) |> len
print(taille)
print([print Some None fn(v) = v])
```

```text
texte 42 2.0 ["a" "b"] {nom: "Ada" "nom complet": "Ada L."} None ()
["a" "b"] ["a" "b"] simple
[debug 15-affichage.ry:4:10] ["a" "b"]
2
[<fn print> <constructeur Some> None <fn>]
```

### 2.14 Symbol

Un **symbole** est un nom utilisé comme valeur, comme en Ruby : `:ok`,
`:erreur`, `:en_attente`. Il s'écrit `:` suivi directement d'un nom, et
s'affiche de la même façon ; un `?` collé au nom en fait partie, comme en
Ruby (`:pair?`). Deux symboles sont égaux quand leurs noms le
sont ; ils sont ordonnés par nom ; ils ne sont jamais égaux à un texte
(`:ok == "ok"` est faux, et le vérificateur avertit, W006). On les utilise
dans les motifs de `match`, et `to_json` les écrit comme des textes.

Un `:` est celui d'un enregistrement quand il suit un nom de champ qui suit
`{` ou `,` (`{etat:ok}` est le champ `etat` avec la valeur de `ok`) ;
partout ailleurs, `:nom` est un symbole : `{etat: :ok}`, `[:a :b]`,
`f(:ok)`.

```rythme
etat = :en_attente
fn etiquette(e) = match e
  :ok -> "fait"
  :en_attente -> "en attente"
  _ -> "inconnu"
end
print(etat etiquette(etat) type_of(:ok) :a < :b :ok == :ok)
print({etat: :ok nombre: 2} to_json([:ok 1]) text(:ok))
```

```text
:en_attente en attente Symbol true true
{etat: :ok nombre: 2} ["ok", 1] :ok
```

### 2.15 Dict et Set

Un **dict** (dictionnaire) donne une valeur pour chacune de ses clés ; un
**set** (ensemble) contient des valeurs sans répétition. Comme toutes les
valeurs, ils ne changent jamais. Ils n'ont pas de syntaxe propre : ils se
construisent avec les fonctions `dict` et `set`, et s'utilisent avec les
fonctions de la [bibliothèque standard](#6-bibliothèque-standard).

- `dict()` est le dictionnaire vide ; `dict(paires)` prend une liste de
  paires `[clé valeur]` (quand une clé revient plusieurs fois, sa dernière
  valeur l'emporte) ; `dict(enregistrement)` prend les noms des champs comme
  clés (des textes).
- `set()` est l'ensemble vide ; `set(liste)` garde chaque élément une fois.
- Les clés et les éléments peuvent être n'importe quelle valeur sauf une
  fonction ou `nan` (E023) : nombres (entiers de toute taille aussi), textes,
  symboles, Bool, `()`, listes, enregistrements, variantes, dictionnaires et
  ensembles. Deux clés sont la
  même clé quand elles sont égales (`==`, voir [2.11](#211-égalité)) : `1` et
  `1.0` sont une seule clé, tout comme `{x: 1 y: 2}` et `{y: 2 x: 1}` ; la
  clé qui reste est celle mise en premier.
- Ils sont gardés **dans l'ordre de leurs clés**, quel que soit l'ordre dans
  lequel ils ont été construits : l'ordre de [2.12](#212-ordre), étendu à
  toutes ces valeurs (des valeurs de sortes différentes vont dans l'ordre
  `()`, Bool, nombres, textes, symboles, listes, enregistrements, variantes,
  dictionnaires, ensembles ; les symboles selon leurs noms ; les
  enregistrements selon leurs noms de champs
  dans l'ordre alphabétique, puis selon leurs valeurs). Cet ordre sert à
  l'affichage, à `keys`, `values`, `entries`, `filter`, `map_values` et
  `to_json`.
- `dico[clé]` donne la valeur d'une clé, E010 s'il n'y en a pas (voir
  [3.7](#37-indices)) ; `get(dico clé)` donne une Option.
- Ce sont des arbres équilibrés persistants : `get`, `contains`, `[...]`, `put`,
  `push` et `remove` prennent un temps en O(log n), et un nouveau
  dictionnaire ou ensemble partage presque tout l'ancien au lieu de le
  copier.
- Ils s'affichent comme `dict(clé => valeur, ...)` et `set(a, b, ...)`. Ces
  formes montrent seulement ce qu'ils contiennent : dans le code, écrivez
  `dict([[clé valeur] ...])` et `set([a b ...])`.

```rythme
ages = dict([["Bob" 25] ["Ada" 36]])
print(ages ages["Ada"] get(ages "Eve") len(ages))
plus_vieux = put(ages "Bob" 26)
print(plus_vieux ages)
print(set([3 1 3 2]) set([1 1.0]) dict({x: 1 y: 2}))
grille = dict([[[0 0] "départ"] [[2 1] "arrivée"]])
print(grille[[2 1]] keys(grille))
print(type_of(ages) type_of(set()) dict() == dict([]))
```

```text
dict("Ada" => 36 "Bob" => 25) 36 None 2
dict("Ada" => 36 "Bob" => 26) dict("Ada" => 36 "Bob" => 25)
set(1 2 3) set(1) dict("x" => 1 "y" => 2)
arrivée [[0 0] [2 1]]
Dict Set true
```

```rythme
type Couleur = Rouge | Vert
print(dict([[1 "a"]]) == dict([[1.0 "a"]]) set([[1 2] [1]]) == set([[1] [1 2]]))
print(set([1 2]) < set([1 3]) sort([set([2]) set([1 3]) set()]))
print(set([Vert Rouge 2 "x" [1] ()]))
```

```text
true true
true [set() set(1 3) set(2)]
set(() 2 "x" [1] Rouge Vert)
```

`for k v in d do ... end` ([3.17](#317-parcourir-une-liste--for)) parcourt
les paires d'un dictionnaire, et `each`, `filter` et `reject` donnent à une
fonction de deux paramètres la clé et la valeur de chaque paire
(`filter(d fn(k v) = v > 40)`). Les symboles et les entiers de toute taille sont des
clés comme les autres :

```rythme
ages = dict([[:ada 36] [:alan 41]])
for nom age in ages do
  print(nom age)
end
print(contains(ages :ada) len(ages) filter(ages fn(_ age) = age > 40))
vus = set([10 ** 20 1 10 ** 20])
print(vus contains(vus 1) len(vus) to_json(ages))
```

```text
:ada 36
:alan 41
true 2 dict(:alan => 41)
set(1 100000000000000000000) true 2 {"ada": 36, "alan": 41}
```

Une fonction ne peut pas être une clé (les fonctions ne se comparent pas) :

```rythme
fn double(x) = x * 2
print(set([1 double]))
```

```text
erreur[E023]: `set` : <fn double> ne peut pas être une clé de dictionnaire, ni un élément d'ensemble
 --> 16-ensemble.ry:2:7
  |
2 | print(set([1 double]))
  |       ^^^^^^^^^^^^^^^
  |
  = aide: les clés et les éléments doivent être des valeurs comparables : tout sauf les fonctions et `nan`
  = en savoir plus : `rythme explain E023`
```

---

## 3. Expressions

Tout ce qui donne une valeur est une expression, `if`, `match` et blocs
compris. Les expressions s'évaluent **de gauche à droite** : opérandes,
arguments, éléments de listes et champs d'enregistrements, dans l'ordre où
ils sont écrits.

### 3.1 Opérateurs : priorité et associativité

Du plus prioritaire au moins prioritaire :

| Niveau | Opérateurs | Associativité |
|--------|------------|---------------|
| 1 | appel `f(...)`, indice `x[i]`, champ `x.f`, `?` | de gauche à droite |
| 2 | `**` | à droite (`2 ** 3 ** 2` vaut `2 ** 9`) ; son opérande de droite peut commencer par `-` |
| 3 | `-` unaire | préfixe (`-a * b` vaut `(-a) * b` ; `-2 ** 2` vaut `-(2 ** 2)`) |
| 4 | `*` `/` `//` `%` | à gauche |
| 5 | `+` `-` | à gauche |
| 6 | `..` | aucune : un seul intervalle par expression |
| 7 | `\|>` | à gauche |
| 8 | `==` `!=` `<` `<=` `>` `>=` | aucune : `a < b < c` est une erreur |
| 9 | `not` | préfixe (`not a == b` vaut `not (a == b)`) |
| 10 | `and` | à gauche |
| 11 | `or` | à gauche |

Deux règles supplémentaires évitent des lectures trompeuses, toutes deux
signalées par E001 : une comparaison ne s'enchaîne pas (`0 < x < 10` ; écrivez
`0 < x and x < 10`), et un opérateur de calcul ou `..` ne peut pas suivre
directement une étape `|>` (`x |> f + 1` ; écrivez `(x |> f) + 1`).

```rythme
fn plus1(x) = x + 1
print((2 + 3) * 4 2 + 3 * 4)           # 20 14
print(2 ** 3 ** 2 -2 ** 2 2 ** -1)   # ** se groupe à droite, et avant le - unaire
print(10 - 3 - 2 7 // 2 * 2)           # de gauche à droite
print(1 + 2 |> plus1)                   # |> passe après les calculs : plus1(3)
print(1..3 |> map(plus1))               # .. passe avant |>
print(5 |> plus1 == 6)                  # |> passe avant les comparaisons
print(not 1 == 2 not true and false)   # not passe après les comparaisons, avant and
print(true or false and false)          # and passe avant or
```

```text
20 14
512 -4 0.5
5 6
4
[2 3 4]
true
true false
true
```

```rythme
x = 5
print(0 < x < 10)
```

```text
erreur[E001]: les comparaisons ne peuvent pas s'enchaîner
 --> 22-enchaine.ry:2:13
  |
2 | print(0 < x < 10)
  |             ^
  |
  = aide: combinez-les avec `and` : `a < b and b < c`
  = en savoir plus : `rythme explain E001`
```

```rythme
fn plus1(x) = x + 1
print(1 |> plus1 + 1)
```

```text
erreur[E001]: `+` ne peut pas suivre directement une étape `|>`
 --> 24-erreur-enchainement.ry:2:18
  |
2 | print(1 |> plus1 + 1)
  |                  ^
  |
  = aide: `|>` passe après les calculs : mettez l'enchaînement entre parenthèses,
      comme `(x |> f) + 1`, ou continuez-le avec une fonction : `x |> f |> fn(v) = v + 1`
  = en savoir plus : `rythme explain E001`
```

### 3.2 Calcul

| Opération | Entre Int | Avec un Float | Autres valeurs |
|-----------|-----------|---------------|----------------|
| `a + b` | Int, exact à toute taille | Float | deux textes : mis bout à bout ; un texte et un nombre, dans les deux sens : mis bout à bout, le nombre écrit comme par `text` (`"âge : " + 36` donne `"âge : 36"`, `"1" + 1` donne `"11"`) ; deux listes : mises bout à bout ; sinon E005 |
| `a - b`, `a * b` | Int, exact à toute taille | Float | E005 |
| `a / b` | **toujours un Float** (`6 / 3` vaut `2.0`) | Float | E005 |
| `a // b` | Int, arrondi vers le bas (vers −∞) | Float, arrondi vers le bas | E005 |
| `a % b` | Int, du signe de `b` | Float : le reste exact, du signe de `b` | E005 |
| `a ** b` | Int si `b >= 0`, exact à toute taille, Float si `b < 0` (`0 ** -n` est E008) | Float (E023 pour un nombre négatif à une puissance fractionnaire) | E005 |
| `-a` | Int | Float | E005 |

`/`, `//` et `%` par zéro donnent l'erreur E008, pour les Int comme pour les
Float. Rythme ne convertit jamais entre textes et nombres : `"1" + 1` est
E005 (écrivez `"{x}"`, `text(x)`, `int(t)` ou `float(t)`).

```rythme
print(7 / 2 7 // 2 7 % 3 2 ** 10 2 ** -1)
print(-7 // 2 -7 % 3 7 % -3)
print(7.5 // 2 7.5 % 2 1 + 2.0 9 ** 0.5)
print("ab" + "cd" [1 2] + [3])
```

```text
3.5 3 1 1024 0.5
-4 2 -2
3.0 1.5 3.0 3.0
abcd [1 2 3]
```

### 3.3 Comparaisons et logique

`==` et `!=` suivent [2.11](#211-égalité) ; `<`, `<=`, `>` et `>=` suivent
[2.12](#212-ordre).

`and`, `or` et `not` demandent des Bool (sinon E005). `and` et `or` sont
**paresseux** : la partie droite n'est évaluée que si la partie gauche ne
décide pas du résultat (`false and ...` vaut `false` sans évaluer `...`).

### 3.4 Intervalles

`a..b` construit la liste `[a, a + 1, ..., b]`, voir [2.6](#26-list). Les
deux côtés sont des expressions de calcul : `1..n + 1` vaut `1..(n + 1)`.
Dans un motif, `1..9` n'est pas une liste mais n'importe quel nombre de 1 à 9
(voir [3.10](#310-match-et-motifs)).

### 3.5 Appels

`f(a b)` évalue `f`, puis les arguments de gauche à droite, puis appelle la
fonction. Une virgule finale est permise, et les retours à la ligne entre les
parenthèses sont ignorés. Le nombre d'arguments doit être le nombre de
paramètres (E004) ; les derniers peuvent manquer quand leurs paramètres ont
une valeur par défaut ([4.5](#45-fonctions)), et certaines fonctions intégrées
acceptent aussi un nombre variable d'arguments. Appeler une valeur qui n'est pas une fonction
est l'erreur E009, et `None()` aussi : un constructeur sans champs est une
valeur, pas une fonction. Il n'y a ni arguments nommés, ni application
partielle. Un appel a toujours ses parenthèses
([3.15](#315-les-appels-ont-toujours-des-parenthèses)) ; pour donner une
valeur à une fonction d'étape en étape, utilisez `|>`
([3.6](#36-enchaînements-)).

### 3.6 Enchaînements `|>`

`x |> étape` passe `x` comme **premier argument** d'un appel. L'étape est
une fonction, éventuellement suivie de ses autres arguments :

| Écrit | Signifie |
|-------|----------|
| `x \|> f` | `f(x)` |
| `x \|> f(a b)` | `f(x a b)` |
| `x \|> e.f` | `e.f(x)` : la fonction rangée dans le champ `f` de `e` |
| `x \|> geometrie.aire(a)` | `geometrie.aire(x a)` : une fonction d'un module, voir [3.8](#38-champs-et-appels-de-méthode) |
| `x \|> fn(v) = ...` | la fonction anonyme appliquée à `x` |
| `x \|> f?`, `x \|> f[0]`, `x \|> f(a).nom` | `f(x)?`, `f(x)[0]`, `f(x a).nom` : ce qui suit l'étape s'applique à son résultat |

Un `.nom` écrit juste après la fonction d'une étape, avant toute parenthèse,
fait partie de la fonction (`x |> e.f` appelle le champ `f` de `e`) ; écrit
après les parenthèses, il s'applique au résultat.

La tête d'une étape est une seule expression simple : un nom, un
constructeur, une fonction anonyme ou une expression entre parenthèses. Le
corps d'une fonction anonyme s'étend aussi loin que possible vers la droite :
une telle étape doit donc être la dernière (ou être mise entre parenthèses).
Les enchaînements passent après les calculs et `..`, et avant les
comparaisons (voir [3.1](#31-opérateurs--priorité-et-associativité)). Une
ligne qui commence par `|>` continue la ligne précédente.

```rythme
fn ajouter(a b) = a + b
outils = {double: fn(x) = x * 2}
print(3 |> ajouter(10))                 # ajouter(3, 10)
print(3 |> outils.double)               # outils.double(3)
print(3 |> Some)                        # Some(3)
print(" Salut " |> trim |> upper)       # upper(trim(" Salut "))
print([1 2 3] |> map(fn(x) = x * 2) |> sum)
print([4 5] |> reverse[0])             # [0] s'applique à reverse([4 5])
print(3 |> fn(x) = x * 100)             # une fonction anonyme comme étape
fn total(a b)
  x = a |> parse_int?                   # ? s'applique à parse_int(a)
  Ok(x + b)
end
print(total("2" 3) total("deux" 3))
```

```text
13
6
Some(3)
SALUT
12
5
300
Ok(5) Err("\"deux\" n'est pas un nombre entier")
```

### 3.7 Indices

| Écrit | Donne | Quand ça échoue |
|-------|-------|-----------------|
| `liste[i]` | l'élément à la position `i` (à partir de 0) ; `-1` est le dernier, `-2` l'avant-dernier... | E007 hors limites, E005 si `i` n'est pas un Int |
| `texte[i]` | le caractère à la position `i`, sous forme de texte | E007, E005 |
| `enregistrement["nom"]` | le champ qui a ce nom | E010 s'il n'existe pas |
| `dico[clé]` | la valeur de cette clé | E010 si elle n'existe pas |

`get(x i)` fait la même chose, mais renvoie une Option au lieu d'échouer. Pour
donner une nouvelle valeur à un élément, écrivez `liste[i] = valeur`
([4.2](#42-donner-une-nouvelle-valeur-à-un-nom)).

### 3.8 Champs et appels de méthode

`valeur.nom` lit un champ : le champ d'un enregistrement, ou le champ d'une
variante nommé dans son `type` (`Cercle(2).rayon`). Un champ absent est
l'erreur E010. Le nom après le point peut être n'importe quel nom, un
mot-clé ou un mot réservé.

`valeur.nom(args)` est un **appel en style méthode** :

- si `valeur` est un enregistrement qui a un champ `nom`, il appelle la
  fonction rangée dans ce champ avec `args` (l'enregistrement lui-même n'est
  pas passé) ;
- sinon il appelle la fonction `nom` visible à cet endroit avec
  `(valeur, args...)` : `"salut".upper()` vaut `upper("salut")`, `10.max(20)`
  vaut `max(10 20)`.

`valeur.nom` **sans parenthèses** lit le champ `nom` quand la valeur en a un
(un champ d'enregistrement, ou un champ d'une variante) ; quand elle n'en a
pas, il appelle la fonction `nom` avec la valeur : `xs.sum` vaut `sum(xs)`,
`"salut".upper` vaut `upper("salut")`, `forme.aire` vaut `aire(forme)`
quand `Cercle` n'a pas de champ `aire`. Le champ gagne toujours : les
enregistrements gardent leur sens. Un nom qui finit par `?` marche de la même
façon : `ada.majeur?`, `xs.is_empty`. Quand il n'y a ni champ ni fonction, c'est
l'erreur E010.

Le vérificateur avertit (W005) quand aucune fonction ni aucun champ
d'enregistrement du fichier ne porte ce nom. Une ligne qui commence par `.`
continue la ligne précédente : on peut donc enchaîner les appels de méthode
sur plusieurs lignes, une étape par ligne, comme on écrit en Ruby (des lignes
vides et des commentaires peuvent venir entre les étapes).

```rythme
type Forme = Cercle(rayon)
xs = [10 20 30]
ada = {nom: "Ada" "nom complet": "Ada Lovelace"}
print(xs[0] xs[-1] "été"[1] ada.nom ada["nom complet"] Cercle(2).rayon)
print("salut".upper() [3 1 2].sort() 10.max(20))
calcul = {deux_fois: fn(x) = x * 2}
print(calcul.deux_fois(21))             # la fonction rangée dans le champ
print(get(xs 5))
print(xs[5])
```

```text
10 30 t Ada Ada Lovelace 2
SALUT [1 2 3] 20
42
None
erreur[E007]: l'indice 5 est hors limites : la liste a 3 élément(s)
 --> 25-acces.ry:9:10
  |
9 | print(xs[5])
  |          ^ aucun élément ici
  |
  = aide: les indices valides vont de 0 à 2 (ou -1 pour le dernier élément)
  = aide: pour obtenir une Option au lieu d'une erreur, utilisez `get(x 5)`
  = en savoir plus : `rythme explain E007`
```

Sans parenthèses, et sur plusieurs lignes :

```rythme
xs = [3 1 4 1 5 9 2 6]
print(xs.sum xs.len xs.sort.first "rythme".upper xs.unique.len)
top = xs
  .sort
  .reverse
  # les trois plus grands
  .first(3)
print(top)
point = {x: 1 sum: "un champ"}
print(point.sum)                        # le champ gagne sur la fonction
```

```text
31 8 Some(1) RYTHME 7
[9 6 5]
un champ
```

### 3.9 `if`

```text
if condition then valeur else autre_valeur

if condition then
  instructions
else if autre_condition then
  instructions
else
  instructions
end
```

La condition doit être un Bool (E005). Seule la branche choisie est évaluée.
Sur une ligne, chaque branche est une seule expression ; quand le `if` est
une instruction, une branche peut aussi donner une valeur à un nom
(`if x > record then record = x`, voir
[4.2](#42-donner-une-nouvelle-valeur-à-un-nom)). Quand une branche
commence sur la ligne après `then` ou `else`, les branches contiennent des
instructions, comme un bloc ([3.11](#311-blocs-et-do)), et un seul `end`
ferme toute la chaîne. La valeur du `if` est celle de la branche choisie.

```rythme
fn signe(n) = if n < 0 then "négatif" else if n == 0 then "zéro" else "positif"
print(signe(-2) signe(0) signe(3))
fn decrire(n)
  if n > 100 then
    print("un grand nombre")
    "grand"
  else
    "petit"
  end
end
print(decrire(500))
```

```text
négatif zéro positif
un grand nombre
grand
```

**Sans `else`**, un `if` fait quelque chose, ou rien. Il peut être une
instruction, la dernière ligne d'une fonction ou d'un bloc, le corps après le
`=` d'une fonction, une branche ou un cas. Il donne `()` quand la condition
est fausse.

```rythme
stock = 3
if stock < 5 then print("plus que {stock}")
if stock == 0 then
  print("épuisé")
end
for n in 1..5 do if n > 3 then print(n) end
```

```text
plus que 3
4
5
```

Quand la valeur d'un `if` est utilisée, le `else` est nécessaire (E019) :
après un `=`, comme argument, dans un texte... et dans la dernière ligne d'une
fonction, quand la branche ne fait que calculer une valeur.

```rythme
x = 5
etiquette = if x > 0 then "positif"
```

```text
erreur[E019]: ce `if` n'a pas de `else`
 --> 26b-si-erreur.ry:2:13
  |
2 | etiquette = if x > 0 then "positif"
  |             ^^ sa valeur est utilisée : il lui faut les deux cas
  |
3 | 
  | - `else` attendu ici
  |
  = aide: pour donner une valeur, `if` a besoin des deux cas :
        if age >= 18 then "majeur" else "mineur"
  = en savoir plus : `rythme explain E019`
```

**Le `end` peut être omis** quand chaque branche est une seule expression, avec
un `else`, comme avant Rythme 3.0.1 : un programme est d'abord lu ainsi, pour
garder son sens. Quand ce n'est pas possible, un `end` ferme le `if` de même
indentation ; quand le code n'est pas indenté, chaque `if` sur plusieurs
lignes a besoin de son `end`. `rythme fmt` garde la forme de l'auteur. Sans `end`,
une deuxième ligne sous le `else` n'en fait pas partie : le vérificateur
avertit (W013).

**`if not`** teste le contraire d'une condition : `not` passe après les
comparaisons ([3.1](#31-opérateurs--priorité-et-associativité)), donc
`if not stock > 0` vaut `if not (stock > 0)`. La forme Ruby
`unless condition then a else b` a été retirée dans Rythme 3.0 : c'est
l'erreur E028, et `rythme fix` écrit `if not condition then a else b`.

```rythme
fn decrire(stock) = if not stock > 0 then "épuisé" else "{stock} restant(s)"
print(decrire(0) decrire(3))
```

```text
épuisé 3 restant(s)
```

### 3.10 `match` et motifs

```text
match valeur
  motif -> résultat
  motif if condition -> résultat
  ...
end
```

La valeur examinée s'écrit sur la même ligne que `match` ; chaque cas
commence sur sa propre ligne (ou après un `;`), et `end` ferme le `match`. Il
faut au moins un cas, et pas de `|` devant un cas. Le résultat peut commencer
à la ligne qui suit `->`. C'est une seule expression : pour un résultat sur
plusieurs lignes, écrivez `Ok(x) -> do`, les lignes, puis `end` (ou appelez
une fonction) ; des lignes indentées sous un cas n'en font pas partie, et
l'erreur le dit.

Les cas sont essayés **dans l'ordre**. Le premier cas dont le motif
correspond à la valeur, et dont la garde (s'il y en a une) vaut `true`, est
choisi ; les noms donnés par le motif sont visibles dans sa garde et dans son
résultat. Si aucun cas ne correspond, le programme s'arrête avec l'erreur
E006. Avant l'exécution, le vérificateur signale les cas oubliés qu'il peut
prouver (W002), les cas placés après un cas qui accepte tout ou les mêmes
valeurs, et les intervalles vides (W004), et les intervalles qui se
chevauchent (W010).

| Motif | Correspond à |
|-------|--------------|
| `_` | n'importe quoi ; ne donne aucun nom |
| `nom` | n'importe quoi ; le nomme `nom` |
| `42`, `-1`, `2.5`, `-0.5` | un nombre égal à celui-ci (un motif Int correspond à un Float égal, et inversement : `0` correspond à `0.0`) |
| `1..9`, `-5..-1`, `0.0..0.5` | un nombre du premier au second, les deux inclus : un Int ou un Float (`89.5` correspond à `0..100` mais ni à `0..89` ni à `90..100`). Les bornes sont des nombres écrits dans le code |
| `"texte"` | exactement ce texte (pas de `{...}` dans un motif) |
| `"M. " + nom`, `"#" + _` | un texte qui commence par ce texte ; `nom` désigne la suite du texte (après `+` vient un nom ou `_`) |
| `true`, `false` | ce Bool |
| `()` | la valeur unité |
| `Feuille`, `None` | ce constructeur sans champs |
| `Cercle(m)`, `Rect(m1 m2)` | une variante de ce constructeur dont les champs correspondent aux motifs |
| `[]`, `[m]`, `[m1 m2]` | une liste d'exactement cette longueur dont les éléments correspondent |
| `[m1 ..reste]`, `[m1 ..]`, `[..reste]` | une liste d'au moins cette longueur ; `reste` désigne les éléments restants. `..` doit venir en dernier |
| `{nom}`, `{nom age: m}`, `{"nom complet": m}`, `{nom ..}` | un enregistrement qui a au moins ces champs (il peut en avoir d'autres) ; `{nom}` abrège `{nom: nom}` ; un `..` parmi les champs ne change rien (`{nom ..}` vaut `{nom}`), et `{nom, ..autres}` est E001 : on ne peut pas donner de nom aux autres champs ; `{}` correspond à n'importe quel enregistrement |
| `m1 \| m2 \| m3` | l'une des possibilités ; elles ne peuvent pas donner de noms (E001) |
| `(m)` | la même chose que `m` |

Un nom ne peut apparaître qu'une fois dans un motif (E011) : pour comparer deux
parties, utilisez deux noms et une garde, `[a, b] if a == b -> ...`. Un
constructeur utilisé dans un motif doit exister (E003) et avoir le bon nombre
de champs (E004).

```rythme
type Forme = Cercle(rayon) | Rect(largeur hauteur) | Point

fn decrire(valeur) = match valeur
  0 -> "le nombre zéro"
  -1 | -2 -> "moins un ou moins deux"
  2.5 -> "deux et demi"
  "salut" -> "une salutation"
  true -> "vrai"
  () -> "la valeur unité"
  [] -> "une liste vide"
  [x] -> "une liste à un élément, {x}"
  [premier ..reste] if len(reste) > 3 -> "une longue liste qui commence par {premier}"
  [premier second ..] -> "une liste qui commence par {premier}, {second}"
  {nom age: 36} -> "{nom}, 36 ans"
  {nom} -> "un enregistrement avec un nom : {nom}"
  Cercle(r) -> "un cercle de rayon {r}"
  Rect(l h) if l == h -> "un carré"
  Rect(_ _) | Point -> "un rectangle ou un point"
  Some(Some(v)) -> "une Option dans une Option : {v}"
  _ -> "autre chose"
end

exemples = [0 -2 2.5 "salut" true () [] [7] 1..10 [1 2 3]
  {nom: "Ada" age: 36} {nom: "Alan" age: 41} Cercle(1) Rect(2 2) Point Some(Some(4)) 0.0 99]
exemples |> each(fn(v) = print(decrire(v)))
```

```text
le nombre zéro
moins un ou moins deux
deux et demi
une salutation
vrai
la valeur unité
une liste vide
une liste à un élément, 7
une longue liste qui commence par 1
une liste qui commence par 1, 2
Ada, 36 ans
un enregistrement avec un nom : Alan
un cercle de rayon 1
un carré
un rectangle ou un point
une Option dans une Option : 4
le nombre zéro
autre chose
```

Quand aucun cas ne correspond :

```rythme
fn nom(n) = match n
  1 -> "un"
  2 -> "deux"
end
print(nom(1))
print(nom(3))
```

```text
avertissement[W002]: ce `match` ne traite pas tous les cas
 --> 27b-aucun-cas.ry:1:13
  |
1 | fn nom(n) = match n
  |             ^^^^^^^
  |
  = note: non traité : `_`
  = aide: ajoutez un dernier cas `_ -> ...` pour toutes les autres valeurs

un
erreur[E006]: aucun cas de ce `match` ne traite Int 3
 --> 27b-aucun-cas.ry:1:19
  |
1 | fn nom(n) = match n
  |                   ^ cette valeur
  |
  = aide: ajoutez un cas pour cette valeur, ou un dernier cas `_ -> ...` qui traite tout le reste
  = appels en cours (le plus récent d'abord) :
      dans `nom` appelée en 27b-aucun-cas.ry:6:7
  = en savoir plus : `rythme explain E006`
```

Les intervalles et le début d'un texte :

```rythme
fn note(points) = match points
  90..100 -> "A"
  70..89 -> "B"
  0..69 -> "C"
  _ -> "pas une note"
end

fn piece(0.0..0.5) = "pile"
fn piece(_) = "face"

fn poli("M. " + nom) = "Cher Monsieur {nom}"
fn poli("Mme " + nom) = "Chère Madame {nom}"
fn poli(nom) = "Bonjour {nom}"

print([95 70 100.0 89.5 -3] |> map(note))
print(piece(0.25) piece(0.75) piece(-2))
print(poli("M. Martin") "/" poli("Mme Leroy") "/" poli("Ada"))
```

```text
["A" "B" "A" "pas une note" "pas une note"]
pile face face
Cher Monsieur Martin / Chère Madame Leroy / Bonjour Ada
```

Un intervalle ne couvre jamais tous les nombres : un `match` sur des nombres
a donc toujours besoin d'un dernier cas `_` (W002). Le vérificateur signale,
avant l'exécution, un intervalle qui a des nombres en commun avec un
intervalle placé avant lui (W010 : ces nombres vont toujours au premier), un
cas dont tous les nombres sont déjà traités par les cas placés avant lui,
même par plusieurs ensemble (W004), et un intervalle vide comme `99..65`
(W004) :

```rythme
fn tranche(age) = match age
  0..18 -> "jeune"
  18..64 -> "adulte"
  20..30 -> "vingtaine"
  99..65 -> "senior"
  _ -> "plus âgé"
end
print(tranche(18))
```

```text
avertissement[W010]: ces intervalles se chevauchent
 --> 54-intervalles.ry:3:3
  |
3 |   18..64 -> "adulte"
  |   ^^^^^^ 18 est aussi ici
  |
2 |   0..18 -> "jeune"
  |   ----- 18 va ici, au premier qui convient
  |
  = aide: les deux bouts d'un intervalle sont inclus : faites se suivre les intervalles sans qu'ils se chevauchent, comme `0..9` puis `10..19`

avertissement[W004]: ce cas ne peut jamais être atteint
 --> 54-intervalles.ry:4:3
  |
4 |   20..30 -> "vingtaine"
  |   ^^^^^^
  |
3 |   18..64 -> "adulte"
  |   ------ ce cas traite déjà ces valeurs
  |
  = aide: une valeur va au premier cas qui lui convient : supprimez ce cas, ou modifiez-le

avertissement[W004]: cet intervalle ne correspond jamais
 --> 54-intervalles.ry:5:3
  |
5 |   99..65 -> "senior"
  |   ^^^^^^ aucun nombre ne va de 99 jusqu'à 65
  |
  = aide: un intervalle va du plus petit nombre au plus grand : `65..99`

jeune
```

Seul le début d'un texte peut servir de motif : pour sa fin, ou pour des
bornes qui sont des noms, utilisez une garde (`t if ends_with(t "!") -> ...`,
`n if n >= bas -> ...`).

Les motifs servent aussi dans les définitions (`[a b] = liste`, voir
[4.1](#41-noms)) et dans les paramètres des fonctions (voir
[4.5](#45-fonctions)).

### 3.11 Blocs et `do`

Un **bloc** est une suite d'instructions, une par ligne, fermée par `end`. Le
corps d'une fonction écrite sur plusieurs lignes, le corps d'un `test` écrit
sur plusieurs lignes, le corps d'un `for` ou d'un `while` écrit sur
plusieurs lignes ([3.17](#317-parcourir-une-liste--for)) et `do ... end`
sont des blocs. Une instruction donne une valeur à des noms
(`motif = expression`, `nom += expression`, `xs[0] = expression`), définit
une `fn` locale, est un `break` ou un `continue` dans une boucle, ou est une
expression.

- La valeur d'un bloc est celle de sa **dernière instruction**, quand c'est
  une expression. Quand la dernière instruction est une définition, ou que le
  bloc est vide, la valeur est `()`.
- Une instruction-expression qui n'est pas la dernière doit avoir un effet :
  elle doit appeler une fonction, utiliser `?` ou `return`, boucler, ou
  donner une nouvelle valeur à un nom du code qui l'entoure. Sinon sa valeur
  serait perdue, et c'est l'erreur E024. Dans le corps d'une boucle, dont
  rien n'utilise la valeur, c'est vrai aussi de la dernière :
  `for x in xs do total + x` est une erreur.
- `do ... end` est une expression : un bloc écrit partout où une valeur est
  attendue. Il ouvre une nouvelle portée (voir
  [4.3](#43-portées-et-masquage)). Il peut tenir sur une ligne :
  `do 1 + 1 end`.
- `type`, `test` et `use` ne sont permis qu'au premier niveau d'un fichier.

```rythme
fn decrire(n)
  sorte = if n % 2 == 0 then "pair" else "impair"
  "{n} est {sorte}"               # la dernière ligne donne le résultat
end
fn rien()
end
aire = do
  largeur = 3
  hauteur = 4
  largeur * hauteur
end
print(do 1 + 1 end decrire(7) rien() aire)
```

```text
2 7 est impair () 12
```

### 3.12 Fonctions anonymes

```text
fn(paramètres) = expression

fn(paramètres)
  instructions
end
```

Une fonction anonyme est une valeur. Ses paramètres sont des motifs, comme
ceux des fonctions nommées, et les derniers peuvent avoir une valeur par
défaut (`fn(x n = 2) = x * n`). Elle peut utiliser les noms visibles là où elle
est écrite (c'est une **fermeture**) : créée dans une fonction, elle garde les
valeurs qu'avaient les noms de cette fonction à ce moment-là ; les noms du
premier niveau sont lus quand elle s'exécute
([4.2](#42-donner-une-nouvelle-valeur-à-un-nom)). Le corps de la forme sur une ligne s'étend aussi
loin que possible vers la droite. Une fonction anonyme n'a qu'une définition
et pas de garde : utilisez `match` à l'intérieur pour choisir entre des cas.
Quand elle est définie par `nom = fn(...) ...`, au premier niveau ou dans un
bloc, la fonction peut s'appeler elle-même par `nom` (dans une fonction, un
nom qui avait déjà une valeur est lu tel qu'il était : `f = fn(x) = f(x) + 1`
appelle la fonction que `f` était). Une fonction nommée
(`fn nom(...)`) ne peut pas s'écrire à l'intérieur d'une expression (E001).
Une fonction anonyme est la seule façon d'écrire une fonction sans nom : les
blocs de Ruby ont été retirés dans Rythme 3.0
([3.14](#314-fonctions-données-aux-appels)).

```rythme
double = fn(x) = x * 2
fn ajouteur(n) = fn(x) = x + n        # la fonction anonyme garde n
plus10 = ajouteur(10)
montrer = fn(x)
  y = x * 2
  "valeur : {y}"
end
print(double(4) plus10(5) montrer(3))
print([[1 2] [3 4]] |> map(fn([a b]) = a * b))
fn compte_a_rebours(n)
  etape = fn(k) = if k == 0 then "décollage" else "{k} " + etape(k - 1)
  etape(n)
end
print(compte_a_rebours(3))
```

```text
8 15 valeur : 6
[2 12]
3 2 1 décollage
```

### 3.13 Listes et enregistrements

`[a b c]` construit une liste. `..xs` entre les crochets insère tous les
éléments de la liste `xs`, à n'importe quelle position (`[0 ..xs 9]`) ;
insérer ainsi une valeur qui n'est pas une liste est E005.

`{nom: valeur ...}` construit un enregistrement. Le nom de champ peut être
un nom, un mot-clé, un mot réservé, un nom avec majuscule ou un texte
(`{"nom complet": x}`). `{nom}` abrège `{nom: nom}`. `..e` recopie tous les
champs de l'enregistrement `e`. Les éléments sont traités de gauche à
droite : un champ écrit plus loin avec le même nom remplace la valeur
précédente mais garde sa position. Écrire deux fois explicitement le même nom
de champ est E011. **C'est ainsi qu'on « met à jour » un enregistrement** :
`{..ada naissance: 1816}` est un nouvel enregistrement ; `ada` ne change pas.
Quand c'est le nom `ada` qui doit recevoir le nouvel enregistrement,
`ada.naissance = 1816` est plus court
([4.2](#42-donner-une-nouvelle-valeur-à-un-nom)).

La virgule finale est permise dans les deux cas.

```rythme
ada = {nom: "Ada" naissance: 1815}
print({..ada naissance: 1816} {..ada ville: "Londres"} {ville: "Paris" naissance: 0 ..ada})
nom = "Grace"
print({nom naissance: 1906})
xs = [1 2]
print([0 ..xs 3] xs + [9] 1..5 5..1)
```

```text
{nom: "Ada" naissance: 1816} {nom: "Ada" naissance: 1815 ville: "Londres"} {ville: "Paris" naissance: 1815 nom: "Ada"}
{nom: "Grace" naissance: 1906}
[0 1 2 3] [1 2 9] [1 2 3 4 5] []
```

### 3.14 Fonctions données aux appels

Une fonction donnée à une autre fonction est un argument comme un autre,
écrit entre les parenthèses de l'appel : le nom d'une fonction
(`map(xs len)`), ou une fonction anonyme
([3.12](#312-fonctions-anonymes)), sur une ligne (`fn(x) = x * 2`) ou sur
plusieurs lignes, de `fn(x)` jusqu'à son `end`.

- Le corps de `fn(x) = ...` s'étend aussi loin que possible vers la
  droite : donnez une telle fonction comme dernier argument
  (`fold(xs 0 fn(somme x) = somme + x)`), ou mettez-la entre parenthèses.
- Ses paramètres sont des motifs, comme dans toute fonction :
  `fn([a b]) = a * b`, `fn({nom ..}) = nom` ; un dictionnaire donne à
  `each`, `filter` et `reject` la clé et la valeur (`fn(k v) = ...`).
- Pour faire quelque chose de chaque élément (l'afficher, l'écrire dans un
  fichier), une boucle `for` ([3.17](#317-parcourir-une-liste--for)) est
  plus simple que `each` avec une fonction.

```rythme
noms = ["Ada" "Grace" "Alan"]
print(noms |> map(len))                       # le nom d'une fonction
print(noms |> filter(fn(n) = len(n) > 3))     # une fonction sur une ligne
total = [1 2 3] |> fold(0 fn(somme x) = somme + x)
decrits = noms |> map(fn(nom)                 # sur plusieurs lignes, jusqu'à `end`
  n = len(nom)
  "{nom} : {n} lettres"
end)
print(total decrits)
for [i nom] in enumerate(noms) do print(i nom) end
```

```text
[3 5 4]
["Grace" "Alan"]
6 ["Ada : 3 lettres" "Grace : 5 lettres" "Alan : 4 lettres"]
0 Ada
1 Grace
2 Alan
```

**Avant Rythme 3.0**, une fonction pouvait aussi être donnée sous forme de
**bloc** Ruby, écrit après l'appel : `xs.map do |x| x * 2 end`,
`xs.filter { |x| x > 2 }`, `f(xs) do |x| ... end`. Les blocs ont été
retirés dans 3.0 : chacun est l'erreur E028, et `rythme fix` met la
fonction entre les parenthèses (`xs.map(fn(x) = x * 2)`,
`f(xs fn(x) ...)`) et écrit un bloc donné à `each` sous forme de boucle
`for`.

```rythme
xs = [1 2 3]
print(xs.map do |x| x * 2 end)
```

```text
erreur[E028]: un bloc `do |x| ... end` a été retiré dans Rythme 3.0
 --> 30-bloc.ry:2:14
  |
2 | print(xs.map do |x| x * 2 end)
  |              ^^ un bloc
  |
  = note: Rythme 3.0 a une seule façon d'écrire chaque chose ; `rythme fix` réécrit ceci pour vous
  = aide: donnez la fonction entre les parenthèses de l'appel : `xs.map(fn(x) = x * 2)`
  = en savoir plus : `rythme explain E028`

```

### 3.15 Les appels ont toujours des parenthèses

Un appel met toujours ses arguments entre parenthèses, même quand il n'y en
a qu'un ou aucun : `print("Bonjour")`, `print(x y)`, `today()`.
`await tache` ([4.11](#411-tâches--async-fn-et-await)) est le seul appel qui
s'écrit sans elles.

**Avant Rythme 3.0**, une instruction pouvait appeler une fonction sans
parenthèses, comme en Ruby : `print "Bonjour"`, `print x y`,
`assert_eq a b`. C'est retiré dans 3.0 : c'est l'erreur E028, et
`rythme fix` ajoute les parenthèses (`print("Bonjour")`, `print(x y)`).

```rythme
nom = "Ada"
print "Bonjour, {nom} !"
```

```text
erreur[E028]: un appel sans parenthèses a été retiré dans Rythme 3.0
 --> sample.ry:2:1
  |
2 | print "Bonjour, {nom} !"
  | ^^^^^ écrivez `print(...)`
  |
  = note: Rythme 3.0 a une seule façon d'écrire chaque chose ; `rythme fix` réécrit ceci pour vous
  = aide: un appel met toujours ses arguments entre parenthèses : `print("Bonjour")`, `print(x y)`
  = en savoir plus : `rythme explain E028`

```

### 3.16 Sans virgules : une espace sépare les valeurs

Comme en REBOL, les virgules entre les éléments d'un crochet peuvent être
omises : `[1 2 3]` est `[1, 2, 3]`, `f(a b)` est `f(a, b)`, `{nom: "Ada" age:
36}` est `{nom: "Ada", age: 36}`. Cela marche partout où des éléments se
suivent : les listes, les arguments d'un appel, les enregistrements, les
paramètres d'une fonction (`fn aire(l h)`, `fn(acc x)`), les motifs (`[premier ..reste]`,
`Rect(l h)`), les types (`Result(Int Text)`, `{nom: Text age: Int}`) et les
champs d'une variante.

**Une espace sépare les valeurs.** Parmi des éléments, un `-` ou un `..`
après une espace et collé à ce qui suit, un `[` après une espace et une `(`
après une espace commencent un nouvel élément : `[1 -2]` fait deux nombres,
`[x -1]` deux valeurs, `[[1] [2]]` deux listes, `[xs [0]]` une liste et
`[0]`, `[f (x)]` une fonction et une valeur, `[0 ..reste]` met les éléments
de `reste` après `0`. Sans l'espace, ou avec une espace de chaque côté du
`-`, c'est une seule valeur : `x - 1`, `x-1`, `xs[0]`, `f(x)`. La règle est
la même avec des virgules : `[x -1, 2]` fait trois valeurs, `[x - 1, 2]`
deux.

`rythme fmt` écrit le code sans virgules, et les valeurs s'affichent de la
même façon, comme elles s'écrivent dans le code : `print([1 -2])` affiche
`[1 -2]`, `print([[1] [2]])` affiche `[[1] [2]]`. Aucune valeur ne
s'affiche avec une virgule.

```rythme
xs = [3 1 2]
p = {nom: "Ada" age: 36}
fn area(w h) = w * h
print(len(xs) area(2 3) p.nom)
print([[1 2] [3 4]] {..p age: 37})
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)
print(total(xs) map(xs fn(x) = x * 10))
n = 10
print("n:" n [n - 1] [n -1] [0 ..xs] max(3 -1))
```

```text
3 6 Ada
[[1 2] [3 4]] {nom: "Ada" age: 37}
6 [30 10 20]
n: 10 [9] [10 -1] [0 3 1 2] 3
```

Hors d'une suite d'éléments, il n'y a qu'une valeur : après `=`, dans une
opération, dans la condition d'un `if`, sa branche après `then` et ce que
parcourt un `for`, `x -1` soustrait, `xs [0]` est un indice et `f (x)` un
appel. Ils ressemblent à deux valeurs, donc le vérificateur avertit (W012),
et `rythme fix` et `rythme fmt` les écrivent `x - 1`, `xs[0]` et `f(x)`.
Parmi des éléments, W012 signale aussi une fonction suivie d'une valeur
entre parenthèses (`[f (x)]`, sûrement un appel), et une espace qui sépare
deux valeurs dans un crochet dont les autres éléments sont séparés par des
virgules (`[x -1, 2]`).

**Avant Rythme 2.2.** Rythme 2.1 lisait un crochet d'abord avec ses
virgules, et sans elles seulement quand cela échouait : `[1 -2]` était
`[-1]`, `[x -1]` était `[x - 1]`, `max(3 -1)` était `max(2)`, `[[1] [2]]` un
indice et `[xs [0]]` était `[xs[0]]` ; les valeurs s'affichaient avec une
virgule à cet endroit : `[1, -2]`. W012 trouve ce qui change de sens dans du
code écrit pour la 2.1 (`[x -1, 2]`, `[f (x)]`), et `rythme fmt` écrit la
nouvelle forme.

### 3.17 Parcourir une liste : `for`

```text
for motif in expression do
  instructions
end
```

`for x in xs do ... end` exécute son corps une fois pour chaque élément de
`xs`, dans l'ordre : `each(xs f)` ([6](#6-bibliothèque-standard)) fait la
même chose pour une fonction `f` déjà écrite. La boucle donne `()`.

Le corps s'exécute **dans le code où la boucle est écrite** : il lit les
noms qui entourent la boucle, et il peut leur donner de nouvelles valeurs
([4.2](#42-donner-une-nouvelle-valeur-à-un-nom)). Un nom qui reçoit sa
première valeur dans le corps, comme les noms qui suivent `for`, appartient
au corps : il est nouveau à chaque tour, et n'existe plus après la boucle.
`return` ([3.19](#319-quitter-une-fonction--return)) et `?` dans le corps
quittent la fonction où se trouve la boucle. Ce que la boucle parcourt est
calculé une seule fois, avant le premier tour.

Pour calculer une valeur à partir de toute une liste, `map`, `filter`,
`fold` ou `sum` sont souvent plus courts qu'une boucle. `break` quitte la
boucle avant sa fin, et `continue` passe au tour suivant
([3.20](#320-quitter-une-boucle--break-et-continue)).

- Ce qui suit `for` est un motif, comme pour les paramètres d'une fonction
  ([3.10](#310-match-et-motifs)) : `for [i x] in enumerate(xs)` décompose
  chaque paire, `for {nom age} in personnes` chaque enregistrement,
  `for Some(x) in xs` chaque `Some` ; il peut avoir un type
  (`for x: Int in xs`).
- Le nom de la boucle est **un nom à part** : lui donner une nouvelle valeur,
  ou en changer une partie, ne change pas la liste. Pour changer la liste,
  utilisez l'indice :
  `for [i e] in enumerate(ennemis) do ennemis[i].pv -= 1`. Un changement de ce
  nom que rien ne lit ensuite donne l'avertissement W001, qui le dit.
- Ce que la boucle parcourt peut être une liste (`1..5` aussi), un
  dictionnaire ou un ensemble ([2.15](#215-dict-et-set)). Un dictionnaire
  donne deux noms, la clé et la valeur (`for cle valeur in ages`), dans
  l'ordre de ses clés ; un ensemble donne ses éléments dans l'ordre.
- Le corps est un bloc ([3.11](#311-blocs-et-do)) fermé par `end`. **Sur
  une ligne, `end` est inutile** : quand une instruction suit `do` sur la
  même ligne, la boucle est cette seule instruction
  (`for x in xs do print(x)`), et la ligne suivante n'en fait pas partie.
  (`for x in xs do print(x) end`, avec son `end` sur la même ligne, est
  accepté aussi.)
- `in` n'a de sens que là : ailleurs, c'est un nom comme un autre.

```rythme
for x in [3 1 2] do
  print("élément {x}")
end
for [i nom] in enumerate(["Ada" "Alan"]) do print("{i} : {nom}")
personnes = [{nom: "Ada" age: 36} {nom: "Alan" age: 41}]
doyen = personnes[0]
for personne in personnes do
  if personne.age > doyen.age then
    doyen = personne
  end
end
print("le doyen est {doyen.nom}")
for nom age in dict([["Ada" 36] ["Alan" 41]]) do print(nom age)
total = 0
for ligne in 1..3 do
  for colonne in 1..3 do total += ligne * colonne
end
print(total)
```

```text
élément 3
élément 1
élément 2
0 : Ada
1 : Alan
le doyen est Alan
Ada 36
Alan 41
36
```

Les erreurs disent quoi écrire : `for x in 5` est l'erreur E005 (la boucle
parcourt une liste, un dictionnaire ou un ensemble), deux noms sur une liste
ou un seul sur un dictionnaire font E004, et un `in` ou un `do` qui manque
fait E001, avec la forme d'une boucle :

```rythme
for x in 5 do print(x)
```

```text
erreur[E005]: `for` parcourt une liste, un dictionnaire ou un ensemble, mais a reçu Int 5
 --> boucle.ry:1:10
  |
1 | for x in 5 do print(x)
  |          ^ pas une liste
  |
  = aide: une boucle s'écrit `for x in liste do ... end` ; `for i in 1..5 do ... end` compte de 1 à 5
  = en savoir plus : `rythme explain E005`
```

### 3.18 Répéter : `while`

```text
while condition do
  instructions
end
```

`while condition do ... end` calcule la condition ; tant qu'elle vaut
`true`, il exécute son corps et recommence. Comme `for`, il s'exécute dans
le code où il est écrit, donne `()`, et se passe de `end` quand son corps
suit `do` sur la même ligne. La condition doit valoir `true` ou `false`
(E005). Une boucle dont le corps ne change rien de ce que lit la condition
ne finit jamais, sauf si `break` la quitte
([3.20](#320-quitter-une-boucle--break-et-continue)) : arrêtez le programme avec Ctrl+C (dans le playground, avec
le bouton **Arrêter**).

```rythme
n = 27
etapes = 0
while n != 1 do
  n = if n % 2 == 0 then n // 2 else 3 * n + 1
  etapes += 1
end
print("{etapes} étapes")
puissance = 1
while puissance < 1000 do puissance *= 2
print(puissance)
```

```text
111 étapes
1024
```

### 3.19 Quitter une fonction : `return`

La valeur d'une fonction est celle de sa dernière ligne
([4.5](#45-fonctions)) : la plupart des fonctions n'ont pas besoin de
`return`. `return valeur` quitte la fonction aussitôt, avec cette valeur,
de n'importe où dans son corps : une branche d'un `if`, une boucle.
`return` seul donne `()`. Il quitte la fonction où il est écrit (une
fonction anonyme, quand il est dans l'une d'elles), et il n'est permis que
dans une fonction ou un test (E016).

```rythme
fn indice_du_premier_negatif(xs)
  for [i x] in enumerate(xs) do
    if x < 0 then return i
  end
  -1
end
fn decrire(n)
  if n < 0 then return "négatif"
  if n == 0 then return "zéro"
  "positif"
end
print(indice_du_premier_negatif([3 -1 -2]) indice_du_premier_negatif([]) decrire(0))
```

```text
1 -1 zéro
```

```rythme
return 1
```

```text
erreur[E016]: `return` ne peut être utilisé que dans une fonction
 --> return.ry:1:1
  |
1 | return 1
  | ^^^^^^^^
  |
  = aide: en dehors d'une fonction, le code s'exécute jusqu'à sa dernière ligne : mettez la suite dans un `if`
  = en savoir plus : `rythme explain E016`
```

### 3.20 Quitter une boucle : `break` et `continue`

`break` quitte la boucle aussitôt : le programme continue après son `end`.
`continue` passe au tour suivant : le reste du corps ne s'exécute pas cette
fois. Les deux s'écrivent seuls, sur leur ligne ou après `then`, `else`, `->`
ou `do`, et ne donnent pas de valeur.

```rythme
for x in [3 8 -1 5] do
  if x < 0 then break         # la boucle s'arrête ici : 5 n'est jamais lu
  if x == 3 then continue     # rien de plus pour 3
  print(x)
end
n = 0
while true do                 # une boucle que seul `break` peut arrêter
  n += 1
  if n * n > 50 then break
end
print("{n} est le premier nombre dont le carré dépasse 50")
```

```text
8
8 est le premier nombre dont le carré dépasse 50
```

Ils agissent sur le `for` ou le `while` **le plus proche** autour d'eux, à
travers les `if`, `match` et `do` entre les deux. Pour quitter deux boucles
d'un coup, mettez-les dans une fonction et utilisez `return`
([3.19](#319-quitter-une-fonction--return)).

Une fonction n'est pas une boucle : dans une fonction donnée à `each` ou à
`map`, ou hors de toute boucle, c'est l'erreur E016.

```rythme
each([1 2 3] fn(x) = if x > 2 then break)
```

```text
erreur[E016]: `break` ne peut être utilisé que dans une boucle
 --> break.ry:1:36
  |
1 | each([1 2 3] fn(x) = if x > 2 then break)
  |                                    ^^^^^ pas de boucle autour
  |
  = aide: une fonction donnée à `each` ou à `map` ne peut pas l'arrêter : utilisez une boucle, que `break` quitte :
        for x in xs do
          if x > 3 then break
          print(x)
        end
  = en savoir plus : `rythme explain E016`
```

Ce ne sont pas des mots-clés : un programme écrit avant Rythme 4.1 qui a un
nom `break` ou `continue` s'exécute comme avant, et dans ce fichier le mot est
ce nom.

---

## 4. Définitions

### 4.1 Noms

`motif = expression` donne des noms à une valeur, au premier niveau ou dans
un bloc. La partie gauche est le plus souvent un nom, mais ce peut être
n'importe quel motif de `match` (voir [3.10](#310-match-et-motifs)) qui
décompose la valeur : `_`, un motif de liste (`[a b]`, `[premier ..reste]`,
`[premier ..]`), un motif d'enregistrement (`{nom naissance: annee}`,
`{nom ..}`), un motif de constructeur (`Some(v)`) ou un littéral. Si la
valeur ne correspond pas, le programme s'arrête avec E006 (trouvée avant
l'exécution quand la nature de la valeur est certaine). La valeur peut
commencer à la ligne qui suit `=`.

Comme dans `match`, `{nom, ..autres}` est E001 : on ne peut pas donner de
nom aux autres champs d'un enregistrement (écrivez `{nom ..}`, ou utilisez
`remove`). Une garde n'est pas permise (utilisez `match`), et les
possibilités (`|`) seulement à l'intérieur de parenthèses, de crochets ou
d'accolades, où elles ne peuvent pas donner de noms : `Some(1 | 2) = x` ne fait que vérifier la
valeur.

```rythme
[a b] = [1 2]
{nom naissance: annee} = {nom: "Ada" naissance: 1815 ville: "Londres"}
[tete ..queue] = 1..4
[premier ..] = ["x" "y" "z"]
{ville ..} = {nom: "Ada" ville: "Londres"}
Some(v) = Some(5)
print(a b nom annee tete queue premier ville v)
[x y] = [1 2 3]
```

```text
1 2 Ada 1815 1 [2 3 4] x Londres 5
erreur[E006]: la valeur List [1 2 3] ne correspond pas à ce motif
 --> 40-noms.ry:8:1
  |
8 | [x y] = [1 2 3]
  | ^^^^^
  |
  = aide: utilisez `match` pour traiter les différentes formes possibles d'une valeur
  = en savoir plus : `rythme explain E006`
```

```rythme
ada = {nom: "Ada" naissance: 1815}
{nom ..autres} = ada
```

```text
erreur[E001]: un motif d'enregistrement ne peut pas nommer les autres champs
 --> 40b-reste.ry:2:8
  |
2 | {nom ..autres} = ada
  |        ^^^^^^
  |
  = aide: écrivez `{nom ..}` pour ignorer les autres champs ; pour un enregistrement sans certains champs, utilisez `remove(enregistrement "nom")`
  = en savoir plus : `rythme explain E001`
```

### 4.2 Donner une nouvelle valeur à un nom

`nom = expression`, pour un nom qui a déjà une valeur, lui en donne une
nouvelle : l'expression est calculée d'abord (elle peut lire l'ancienne
valeur), puis le nom désigne la nouvelle. `nom += expression` est
`nom = nom + expression`, et `-=`, `*=`, `/=` fonctionnent de la même façon.
Un motif donne de nouvelles valeurs à ceux de ses noms qui en ont une :
`[a b] = [b a]` échange `a` et `b`.

```rythme
total = 1
total = total + 1
total += 10
total *= 2
nom = "Ada"
nom += " Lovelace"
[a b] = [1 2]
[a b] = [b a]
print(total nom a b)
```

```text
24 Ada Lovelace 2 1
```

Sur une ligne, une branche d'un `if` qui est une instruction, et un cas
d'un `match`, peuvent donner une valeur à un nom :

```rythme
record = 0
pairs = 0
for x in [3 8 5] do
  if x > record then record = x
  match x % 2
    0 -> pairs += 1
    _ -> ()
  end
end
print(record pairs)
```

```text
8 1
```

**Les valeurs, elles, ne changent jamais.** Aucune fonction ne modifie la
liste, l'enregistrement ou le dictionnaire qu'elle reçoit : `push(xs 4)` donne une
nouvelle liste, et `xs` reste tel quel tant que le nom n'a pas reçu la
nouvelle liste. Un autre nom de l'ancienne valeur la garde : une valeur
donnée à une fonction, ou rangée dans une liste, n'est jamais modifiée dans
votre dos.

```rythme
xs = [1 2]
ys = xs
xs = push(xs 3)
print(xs ys)
```

```text
[1 2 3] [1 2]
```

**Une partie d'une valeur reçoit une nouvelle valeur par son nom.**
`xs[0] = 9` veut dire exactement `xs = set_at(xs 0 9)`, `p.x = 3` veut dire
`p = {..p x: 3}`, et `d["k"] = 2` veut dire `d = put(d "k" 2)` : le nom reçoit
une nouvelle valeur, et un autre nom de l'ancienne la garde. `+=`, `-=`, `*=`
et `/=` marchent aussi, et la partie peut être plus profonde :
`jeu.joueur.score += 1`, `grille[y][x] = 1`. Une boucle peut remplir ainsi une
longue liste : elle n'est pas recopiée à chaque tour.

```rythme
xs = [1 2]
ys = xs
xs[0] = 9
p = {x: 1 maison: {pieces: [2 3]}}
p.maison.pieces[-1] += 1
print(xs ys p)
```

```text
[9 2] [1 2] {x: 1 maison: {pieces: [2 4]}}
```

- Ce qui change est un **nom**, suivi d'une partie ou plus (`.champ` ou
  `[indice]`) : un appel ou une valeur écrite dans le code n'a pas de nom à
  changer (E001), et un nom doit d'abord avoir une valeur (E003).
- Dans une **liste**, la position doit exister (E007) : pour ajouter un
  élément, écrivez `xs += [x]`. `xs[-1]` est le dernier.
- Dans un **dictionnaire**, une nouvelle clé est ajoutée. Dans un
  **enregistrement**, `=` peut ajouter un champ, et `p.x += 1` a besoin que le
  champ existe (E010).
- Un **texte** ne change qu'en entier (`s = replace(s "a" "b")`), et une valeur
  d'un de vos types se refait avec son constructeur (E005).
- Le nom d'un `for` est un nom comme les autres : `e.pv -= 1` change `e`, et
  non la liste d'où il vient ([3.17](#317-parcourir-une-liste-for)).
- Chaque indice, puis la valeur, est calculé une seule fois, de gauche à
  droite.

```rythme
stock = dict([["pommes" 3]])
stock["poires"] = 5
stock["pommes"] += 1
print(stock)
xs = [3 1 2]
xs[5] = 1
```

```text
dict("poires" => 5 "pommes" => 4)
erreur[E007]: l'indice 5 est hors limites : la liste a 3 élément(s)
 --> partie.ry:6:4
  |
6 | xs[5] = 1
  |    ^ aucun élément ici
  |
  = aide: les indices valides vont de 0 à 2 (ou -1 pour le dernier élément)
  = aide: pour ajouter un élément à la fin d'une liste, utilisez `xs += [x]`
  = en savoir plus : `rythme explain E007`
```

**Une fonction ne peut pas changer un nom défini hors d'elle.** Dans une
fonction (nommée ou anonyme) et dans un test, `nom = expression` donne une
nouvelle valeur à un nom de cette fonction (un paramètre, ou un nom auquel
elle a donné une valeur), ou sinon crée un nouveau nom qui lui appartient :
ce qu'une fonction fait de ses noms reste chez elle. Une partie suit la même
règle : `xs[0] = 9` dans une fonction ne change qu'un `xs` de cette fonction.
Pour changer un nom du code qui l'appelle, une fonction rend la
nouvelle valeur, et celui qui l'appelle la garde. Écrire
`compteur = compteur + 1` dans une fonction, pour un `compteur` du dehors,
est l'erreur E011, trouvée avant l'exécution :

```rythme
compteur = 0
fn compter()
  compteur = compteur + 1
end
compter()
```

```text
erreur[E011]: `compteur` est défini en dehors de cette fonction, qui ne peut pas le changer
 --> 41-dehors.ry:3:3
  |
3 |   compteur = compteur + 1
  |   ^^^^^^^^ changé ici
  |
1 | compteur = 0
  | -------- défini ici
  |
  = aide: une fonction ne peut pas changer le `compteur` du dehors : faites de la nouvelle valeur la dernière ligne de `compter`, et gardez-la là où vous l'appelez :
        compteur = compter()
  = en savoir plus : `rythme explain E011`
```

```rythme
compteur = 0
fn compter(compteur) = compteur + 1
compteur = compter(compteur)
compteur = compter(compteur)
print(compteur)
```

```text
2
```

Une fonction lit les noms du premier niveau **quand elle s'exécute** : elle
voit les valeurs qu'ils ont à ce moment-là. Une fonction anonyme créée dans
une fonction garde les valeurs que les noms de cette fonction avaient
**quand elle a été créée** : un changement ultérieur de ces noms ne change
pas ce qu'elle voit.

```rythme
facteur = 2
fn agrandir(x) = x * facteur
facteur = 10
print(agrandir(4))
fn fabriquer()
  n = 1
  lire = fn() = n
  n = 2
  [lire() n]
end
print(fabriquer())
```

```text
40
[1 2]
```

Une fonction, un type, un constructeur et un fichier utilisé gardent leur
nom : donner une valeur au nom d'une fonction de la même portée est E011.

### 4.3 Portées et masquage

Une portée, c'est : le premier niveau d'un fichier ; une définition d'une
fonction (ses paramètres et les instructions de son corps partagent une seule
portée) ; chaque bloc `do`, chaque branche d'un `if` sur plusieurs lignes,
chaque corps de boucle ; chaque cas d'un `match` ; chaque fonction anonyme.

- `nom = valeur` donne une nouvelle valeur au nom quand la même fonction
  (ou, hors des fonctions, le premier niveau) l'a déjà, dans cette portée
  ou dans une portée qui l'entoure ; sinon il crée un nouveau nom, qui
  appartient à la portée où il est écrit et disparaît à sa fin.
- Une fonction est une frontière : ses paramètres et les noms qu'elle crée
  sont à elle. Ils **peuvent reprendre un nom** du dehors, qui est alors
  masqué dans la fonction : un paramètre peut porter le nom d'une valeur du
  premier niveau. Les noms d'un motif de `match` et ceux d'un `for` sont
  toujours nouveaux, eux aussi.
- Un motif ne peut pas donner deux fois le même nom (E011).
- Un nom local peut masquer une fonction intégrée sans rien dire ; une
  définition du premier niveau qui masque une fonction intégrée donne
  l'avertissement W003.
- Les noms apportés par `use "fichier.ry"` comptent comme des noms du
  premier niveau : en redéfinir un est E011. Avec `use geometrie`, seul le
  nom `geometrie` est pris (voir 4.9).

```rythme
x = 1
fn fois_dix(x) = x * 10      # un paramètre peut reprendre un nom extérieur
fn g(n)
  y = n + 1
  z = do
    y = 100                  # `y` existe dans `g` : il reçoit une nouvelle valeur
    w = 5                    # `w` est nouveau : il appartient à ce bloc
    y + w
  end
  [y z]
end
print(x fois_dix(2) g(1))
```

```text
1 20 [100 105]
```

### 4.4 L'ordre du premier niveau

Avant l'exécution d'un fichier, toutes ses définitions `type` et toutes ses
définitions `fn` du premier niveau sont enregistrées. Une fonction ou un
constructeur peut donc être utilisé n'importe où dans le fichier, même
au-dessus de sa définition, et les fonctions du premier niveau peuvent
s'appeler les unes les autres dans n'importe quel ordre.

Ensuite, les définitions `nom = ...` et les expressions s'exécutent **de haut
en bas**. Une valeur ne peut être utilisée qu'après sa définition :
directement au premier niveau, le vérificateur le signale avant l'exécution
(E003) ; à travers une fonction appelée trop tôt, l'erreur arrive pendant
l'exécution (E003, « pas encore défini »).

```rythme
print(double(21) Cercle(1))     # fonctions et types sont connus dans tout le fichier
fn double(x) = x * 2
type Forme = Cercle(rayon)
```

```text
42 Cercle(1)
```

```rythme
print(limite)
limite = 10
```

```text
erreur[E003]: `limite` est utilisé avant d'être défini
 --> 48b-ordre.ry:1:7
  |
1 | print(limite)
  |       ^^^^^^ utilisé ici
  |
2 | limite = 10
  | ------ défini plus loin, ici
  |
  = aide: déplacez la définition au-dessus de cette ligne
  = en savoir plus : `rythme explain E003`
```

```rythme
fn montrer_limite() = print(limite)
montrer_limite()
limite = 10
```

```text
erreur[E003]: `limite` n'est pas encore défini
 --> 48c-ordre.ry:1:29
  |
1 | fn montrer_limite() = print(limite)
  |                             ^^^^^^ utilisé ici
  |
3 | limite = 10
  | ------ défini plus loin, ici
  |
  = aide: le fichier s'exécute de haut en bas : déplacez cette définition au-dessus de la ligne qui l'utilise (directement ou via une fonction)
  = appels en cours (le plus récent d'abord) :
      dans `montrer_limite` appelée en 48c-ordre.ry:2:1
  = en savoir plus : `rythme explain E003`
```

La valeur de la dernière expression du premier niveau est affichée par le
mode interactif et par `rythme -e`, pas quand on lance un fichier. Toute
autre expression du premier niveau doit avoir un effet (E024).

### 4.5 Fonctions

```text
fn nom(paramètres) = expression

fn nom(paramètres)
  instructions
end

fn nom(paramètres) if garde = expression
```

- Les parenthèses sont obligatoires, même sans paramètres :
  `fn bonjour() = ...`.
- Les paramètres sont des **motifs** : `fn tete([x ..]) = x`,
  `fn saluer({nom}) = ...`.
- Les derniers paramètres peuvent avoir une **valeur par défaut** :
  `fn saluer(nom formule = "Bonjour") = ...` (voir plus bas).
- Dans la forme en bloc, le corps commence à la ligne qui suit les paramètres
  (ou la garde) et se termine par `end` ; sa dernière instruction donne le
  résultat.
- **Définition par cas.** Plusieurs définitions de la même fonction, écrites
  les unes juste après les autres (des lignes vides et des commentaires
  peuvent les séparer), forment une seule fonction. Elles doivent avoir le
  même nombre de paramètres (E004). À chaque appel, elles sont essayées
  **dans l'ordre** ; la première dont tous les paramètres correspondent, et
  dont la garde (s'il y en a une) vaut `true`, est utilisée. Si aucune ne
  correspond, le programme s'arrête avec E006. Des définitions du même nom
  qui ne se suivent pas sont E011.
- Une **garde** est évaluée une fois que les paramètres correspondent, avec
  leurs noms visibles. Si un `?` dans la garde rencontre `None` ou `Err(...)`,
  l'appel tout entier renvoie aussitôt cette valeur.
- Avant l'exécution, le vérificateur signale les définitions placées après
  une définition qui accepte tous les arguments (W004), et, pour les
  fonctions à un paramètre, les cas qu'aucune définition ne traite (W002).
- Une fonction écrite dans un bloc est **locale** : elle est visible après sa
  définition dans ce bloc et peut s'appeler elle-même, mais elle ne voit que
  les noms définis avant elle. Des fonctions locales écrites **les unes juste
  après les autres** (seulement des lignes vides et des commentaires entre
  elles) forment un groupe, et chaque fonction du groupe voit toutes les
  autres, dans n'importe quel ordre, comme les fonctions du premier niveau :
  elles peuvent s'appeler les unes les autres. Une valeur définie entre deux
  fonctions locales termine le groupe ; pour s'en servir dans les deux
  fonctions, définissez-la avant elles.
- Les appels avec un mauvais nombre d'arguments sont trouvés avant
  l'exécution quand la fonction est connue par son nom (E004), sinon pendant
  l'exécution.

```rythme
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)

fn signe(n) if n < 0 = "négatif"
fn signe(0) = "zéro"
fn signe(_) = "positif"

fn saluer({nom}) = "Bonjour, {nom} !"
fn bonjour() = "bonjour"

print(fib(10) signe(-5) signe(0) signe(9) saluer({nom: "Ada" age: 36}) bonjour())
```

```text
55 négatif zéro positif Bonjour, Ada ! bonjour
```

```rythme
fn parite(n)
  fn pair(0) = true
  fn pair(k) = impair(k - 1)     # impair est écrite juste après : pair la voit
  fn impair(0) = false
  fn impair(k) = pair(k - 1)
  if pair(n) then "pair" else "impair"
end
print(parite(10) parite(7))
```

```text
pair impair
```

```rythme
fn nom(1) = "un"
fn nom(2) = "deux"
print(nom(3))
```

```text
avertissement[W002]: `nom` ne traite pas tous les arguments possibles
 --> 43b-aucune-definition.ry:1:4
  |
1 | fn nom(1) = "un"
  |    ^^^
  |
  = note: non traité : `_`
  = aide: ajoutez une définition pour ce cas, comme `fn nom(_) = ...`

erreur[E006]: aucune définition de `nom` n'accepte ces arguments : nom(3)
 --> 43b-aucune-definition.ry:3:7
  |
3 | print(nom(3))
  |       ^^^^^^ appelée ici
  |
1 | fn nom(1) = "un"
  | --------- ne correspond pas
  |
2 | fn nom(2) = "deux"
  | --------- ne correspond pas
  |
  = aide: ajoutez une définition qui traite ce cas, par exemple une qui se termine par un simple nom ou `_`
  = en savoir plus : `rythme explain E006`
```

**Valeurs par défaut.** `nom = expression`, après les paramètres que chaque
appel donne : un appel peut omettre cet argument, et l'expression donne sa
valeur.

```rythme
fn saluer(nom formule = "Bonjour") = "{formule} {nom} !"
fn boite(largeur hauteur = largeur) = largeur * hauteur
taux = 0.2
fn avec_taxe(prix taxe: Float = prix * taux) = prix + taxe
print(saluer("Ada") saluer("Ada" "Salut") "Grace" |> saluer("Bienvenue"))
print(boite(3) boite(3 4) avec_taxe(10))
taux = 0.5
print(avec_taxe(10))
print([1 2 3] |> map(fn(x n = 2) = x * n))
print(saluer("Ada" "Salut" "encore"))
```

```text
erreur[E004]: `saluer` attend 1 ou 2 arguments, mais en a reçu 3
  --> defaut.ry:10:7
   |
10 | print(saluer("Ada" "Salut" "encore"))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ 3 argument(s) ici
   |
 1 | fn saluer(nom formule = "Bonjour") = "{formule} {nom} !"
   |    ------ définie ici
   |
   = aide: utilisation : `saluer(nom formule = "Bonjour")`
   = en savoir plus : `rythme explain E004`
```

- L'expression est calculée **à chaque appel qui en a besoin**, jamais une
  fois pour toutes : elle voit les paramètres placés avant elle et les noms du
  fichier, avec les valeurs qu'ils ont alors.
- Un paramètre sans valeur par défaut ne peut pas suivre un paramètre qui en a
  une, et seul un nom peut en avoir une, avec son type si on veut
  (`n: Int = 2`) : E001.
- Les arguments se donnent dans l'ordre : il n'y a pas d'arguments nommés.
- Une fonction qui a plusieurs définitions ne peut pas avoir de valeurs par
  défaut (E001) : gardez une seule définition, avec un `match` à l'intérieur.
- Les fonctions anonymes et les `async fn` peuvent en avoir aussi.

### 4.6 Récursion et appels terminaux

À part `for` ([3.17](#317-parcourir-une-liste--for)) et `while`
([3.18](#318-répéter--while)), la répétition s'écrit par récursion ou avec les
fonctions de listes (`map`, `filter`, `fold`...).

Un appel est un **appel terminal** quand c'est la toute dernière chose que
fait une fonction. Les appels terminaux n'utilisent pas de pile : une
fonction peut s'appeler elle-même (ou appeler une autre fonction) en position
terminale des millions de fois. Un appel est en position terminale quand
c'est :

- le corps d'une fonction, ou la dernière instruction de son bloc ;
- une branche d'un `if` en position terminale ;
- le résultat d'un cas de `match` en position terminale (pas sa garde) ;
- la dernière instruction d'un bloc `do` en position terminale ;
- la partie droite d'un `and` ou d'un `or` en position terminale, quand cette
  partie droite est un appel.

Une étape `x |> f(a)` est un appel. Un
appel qui sert d'argument, d'opérande (`n * fact(n - 1)`), de condition, ou
qui est suivi de `?`, n'est pas en position terminale.

Les autres appels s'imbriquent, et l'imbrication est limitée par la pile :
au-delà d'une limite, le programme s'arrête avec E014. Avec la commande
`rythme`, plus de 600 000 appels peuvent s'imbriquer, quelle que soit la
fonction (un peu moins quand les appels passent par des fonctions comme
`map`, qui appellent la fonction qu'on leur donne), et 600 dans le
playground. Les fonctions de listes (`map`, `fold`...) ne s'imbriquent pas.

```rythme
fn decompte(0 acc) = acc
fn decompte(n acc) = decompte(n - 1 acc + 1)       # un appel terminal
fn est_pair(0) = true
fn est_pair(n) = est_impair(n - 1)                    # appels terminaux entre deux fonctions
fn est_impair(0) = false
fn est_impair(n) = est_pair(n - 1)
print(decompte(1000000 0) est_pair(1000001))
fn somme([]) = 0
fn somme([x ..reste]) = x + somme(reste)             # pas un appel terminal : + vient après
print(somme(1..5000000))
```

```text
1000000 false
erreur[E014]: trop d'appels imbriqués (40110 appels en cours)
 --> 44-terminal.ry:9:29
  |
9 | fn somme([x ..reste]) = x + somme(reste)             # pas un appel terminal : + vient après
  |                             ^^^^^^^^^^^^ cet appel va trop loin
  |
  = aide: une fonction récursive qui ne s'arrête jamais ? Vérifiez qu'elle atteint toujours un cas de base.
      Sinon, utilisez une boucle, qui n'a pas de limite :
        total = 0
        for x in xs do total += x
      ou faites de l'appel récursif la dernière chose que fait la fonction, avec un accumulateur :
        fn somme([] acc) = acc
        fn somme([x ..reste] acc) = somme(reste acc + x)
  = appels en cours (le plus récent d'abord) :
      dans `somme` (×40) appelée en 44-terminal.ry:9:29
      … et 40070 autres appels
  = en savoir plus : `rythme explain E014`
```

(Le nombre d'appels en cours peut changer avec la version de Rythme.)

### 4.7 Types

```text
type Nom = Variante | Variante(champ, champ) | ...
```

- Le nom du type et les noms des variantes commencent par une majuscule ; les
  noms des champs commencent par une minuscule et sont distincts dans une
  même variante (E011).
- Un `|` peut précéder la première variante, et les variantes peuvent
  s'écrire sur plusieurs lignes qui commencent par `|`.
- Une variante **avec champs** est un constructeur : une fonction qui prend
  exactement un argument par champ (sinon E004). Une variante **sans champs**
  est une valeur (l'appeler est E009).
- Les noms de constructeurs sont globaux : deux types ne peuvent pas avoir un
  constructeur du même nom, et un type ne peut pas être défini deux fois
  (E011) ; `Option`, `Result` et leurs constructeurs ne peuvent pas non plus
  être redéfinis. Le nom du type n'est pas une valeur ; il apparaît dans
  `type_of` et dans les messages.
- Un type peut se contenir lui-même (arbres, listes...). `type` n'est permis
  qu'au premier niveau.
- On lit les champs avec `.champ` ou avec des motifs. Égalité et ordre : voir
  [2.11](#211-égalité) et [2.12](#212-ordre).
- Le type d'un champ peut être écrit après son nom, pour le vérificateur :
  `Cercle(rayon: Float)`, et un type peut prendre des types, écrits comme
  des variables de type après son nom : `type Arbre(a) = Feuille |
  Noeud(gauche: Arbre(a), valeur: a, droite: Arbre(a))` (voir
  [4.10](#410-types-écrits)).
- Les commentaires `##` écrits au-dessus d'un `type` le documentent : `help`
  les affiche pour chacun de ses constructeurs, après le nom du type.

```rythme
## Une forme à dessiner.
type Forme =
  | Cercle(rayon)
  | Rect(largeur hauteur)
  | Vide

fn aire(Cercle(r)) = pi * r * r
fn aire(Rect(l h)) = l * h
fn aire(Vide) = 0

formes = [Cercle(1.0) Rect(2 3) Vide]
print(formes |> map(aire))
print(Rect(2 3).largeur type_of(Vide) Cercle map([1 2] Cercle))
help(Cercle)
```

```text
avertissement[W009]: ceci affiche une fonction, pas une valeur
  --> sample.ry:13:39
   |
13 | print(Rect(2 3).largeur type_of(Vide) Cercle map([1 2] Cercle))
   |                                       ^^^^^^ un constructeur, affiché comme `<constructeur ...>`
   |
   = aide: pour afficher ce qu'elle donne, appelez-la : `Cercle(...)`

[3.141592653589793 6 0]
2 Forme <constructeur Cercle> [Cercle(1) Cercle(2)]
Cercle(rayon)
  Un constructeur du type `Forme`.
  Une forme à dessiner.
```

(Le vérificateur prévient que `Cercle` seul est affiché comme une fonction :
ici, c'est voulu.)

### 4.8 Tests

```text
test "nom" = expression

test "nom"
  instructions
end
```

Le nom est un texte simple. Les tests ne sont permis qu'au premier niveau.
Ils sont ignorés quand le programme est lancé normalement, et exécutés par
`rythme test fichier.ry` :

1. le fichier et les fichiers qu'il utilise sont chargés et vérifiés ;
2. les définitions `nom = ...` s'exécutent, mais **les expressions du premier
   niveau sont sautées** (dans tous les fichiers), pour qu'un passage de tests
   n'affiche rien et ne demande rien. Une boucle, un `if` ou un `match` qui
   donne une nouvelle valeur à un nom du premier niveau s'exécute, sans
   montrer ce qu'il affiche : les tests voient les noms tels que le programme
   les fait. (Celui qui en vient à utiliser `input`, `sleep`, `exit`, des
   fichiers, un autre programme, le web, une fenêtre ou les touches, lui-même ou dans une fonction
   qu'il appelle, s'arrête là : les noms gardent les valeurs qu'ils avaient
   avant lui.)
3. les tests s'exécutent dans l'ordre : ceux des fichiers utilisés d'abord,
   puis ceux du fichier.

Un test **réussit** s'il se termine sans erreur et que sa valeur n'est ni
`false`, ni `Err(...)`, ni `None`. On peut utiliser `?` dans un test : un `?`
qui rencontre `None` ou `Err(...)` termine le test avec cette valeur, ce qui
le fait échouer. Le code de sortie vaut 0 quand tous les tests réussissent
(ou qu'il n'y en a aucun) et 1 sinon.

```rythme
fn double(x) = x * 2

test "le double de 2 est 4" = assert_eq(double(2) 4)

test "plusieurs vérifications"
  assert_eq(double(0) 0)
  assert(double(-1) < 0 "doit rester négatif")
end

test "un nombre lu"
  n = parse_int("21")?            # `?` est permis dans un test
  assert_eq(double(n) 42)
end

test "une attente fausse" = assert_eq(double(3) 7)

print("pas affiché par rythme test")
```

`rythme test 46-tests.ry` :

```text
Exécution de 4 test(s)
  ✓ le double de 2 est 4
  ✓ plusieurs vérifications
  ✓ un nombre lu
  ✗ une attente fausse
erreur[E015]: assertion échouée : les valeurs sont différentes
  --> 46-tests.ry:15:29
   |
15 | test "une attente fausse" = assert_eq(double(3) 7)
   |                             ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: obtenu :  6
       attendu : 7
   = en savoir plus : `rythme explain E015`

4 test(s) : 3 réussi(s), 1 échoué(s) (2 ms)
```

Code de sortie : 1. Le temps à la fin du résumé est celui de tout le
passage ; un test qui dure une demi-seconde ou plus montre aussi son temps.

**Plusieurs fichiers, un filtre.** `rythme test` accepte des fichiers et des
dossiers : pour un dossier (`rythme test .`), il lance les tests de chaque
fichier `.ry` qu'il contient, sous-dossiers compris, qui a des tests, dans
l'ordre alphabétique (les dossiers cachés, `target` et `node_modules` sont
sautés). Chaque fichier s'exécute à part, après une ligne qui le nomme ; les
tests d'un fichier utilisé par un autre ne sont lancés qu'une fois. Un
fichier avec des erreurs est signalé, et compté dans le résumé. À la fin,
quand plusieurs fichiers ont été lancés ou qu'au moins deux tests ont échoué,
les tests échoués sont listés avec leur position. Les options peuvent venir
n'importe où après `test` :

| Option | Ce qu'elle fait |
|--------|-----------------|
| `--filter TEXTE` (`-f`) | lance seulement les tests dont le nom contient `TEXTE`, sans tenir compte des majuscules ; peut être donnée plusieurs fois. Quand aucun test n'est choisi, le code de sortie est 1 |
| `--seed N` | la graine des tests de propriétés (ci-dessous) ; `--seed random` en choisit une et l'affiche |
| `--watch` (`-w`) | lance les tests, puis à nouveau à chaque changement d'un fichier : un fichier testé, un fichier qu'il utilise, ou un fichier `.ry` d'un dossier donné. Les fichiers sont regardés deux fois par seconde ; Ctrl+C arrête |
| `-- ARGS...` | les mots après `--` sont donnés à `args()` |

**Tests de propriétés.** `check_all(propriete generateur)` appelle la
fonction `propriete` avec 100 valeurs fabriquées par `generateur`
(`check_all(propriete generateur cas)` avec un autre nombre, de 1 à
100 000). La propriété est vraie pour une valeur quand elle donne `true`,
`()`, `Some(...)` ou `Ok(...)` ; elle échoue quand elle donne `false`, `None`
ou `Err(...)`, ou s'arrête sur une erreur (une autre valeur est E005). Les
premières valeurs sont petites, les suivantes utilisent de plus en plus
l'intervalle, et les bords (0, le minimum et le maximum) reviennent souvent.
Quand une valeur fait échouer la propriété, `check_all` la **simplifie** : un
nombre va vers 0 (ou vers le bout de son intervalle le plus proche de 0), un
texte ou une liste raccourcit, puis ses éléments se simplifient, tant que la
propriété échoue encore. Il s'arrête alors avec E015 (ou avec l'erreur de la
propriété, dont le message commence par la valeur), en montrant la valeur la
plus simple trouvée, celle d'où elle vient et la **graine**. Une propriété qui
s'appelle trop profondément s'arrête aussitôt avec E014, sans simplifier. Les valeurs ne
dépendent que de la graine et de la place de l'appel dans son fichier : chaque
lancement, sur chaque machine, essaie les mêmes valeurs ;
`rythme test --seed N` en essaie d'autres. La propriété peut aussi venir en
dernier, ce qui se lit mieux quand elle est longue (voir
[3.14](#314-fonctions-données-aux-appels)) :
`check_all(ints(0 9) fn(x) = x * 0 == 0)`.

Les générateurs sont des enregistrements, fabriqués par `ints(min max)`
(nombres entiers, de -1000 à 1000 sans arguments), `floats(min max)`
(nombres décimaux), `texts(max_length)` (20 au plus sans argument : lettres,
chiffres, espaces, ponctuation, accents), `bools()`,
`lists_of(generateur max_length)` (10 au plus sans longueur),
`one_of(liste)` (une des valeurs ; une valeur qui échoue est remplacée par une
valeur écrite avant elle) et `records_of({champ: generateur, ...})`, pour
donner plusieurs valeurs. `sample(generateur n)` donne `n` valeurs (10 sans
`n`) pour voir ce que fabrique un générateur.

Quand `assert_eq` échoue sur des listes ou des enregistrements, le message dit
aussi où les valeurs diffèrent en premier (`[2].name`), ce qui manque ou est en
trop ; sur deux textes courts, une marque montre le premier caractère qui
diffère.

```rythme
fn mon_max(liste) = fold(liste 0 fn(meilleur x) = if x > meilleur then x else meilleur)

test "inverser deux fois redonne la liste" = check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

test "le plus grand est dans la liste" = check_all(fn(l) = is_empty(l) or contains(l mon_max(l)) lists_of(ints()))

test "un enregistrement" = assert_eq({nom: "Ada" langues: ["en" "fr"]} {nom: "Ada" langues: ["en" "de"]})
```

`rythme test 47-proprietes.ry` :

```text
Exécution de 3 test(s)
  ✓ inverser deux fois redonne la liste
  ✗ le plus grand est dans la liste
erreur[E015]: la propriété est fausse pour [-1]
 --> 47-proprietes.ry:5:42
  |
5 | test "le plus grand est dans la liste" = check_all(fn(l) = is_empty(l) or contains(l mon_max(l)) lists_of(ints()))
  |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ fausse pour [-1]
  |
  = note: trouvé à l'essai 16 sur 100, puis simplifié depuis [-29 -8] en 6 étape(s)
  = note: graine 42 : chaque lancement essaie les mêmes valeurs ; `rythme test --seed N` en essaie d'autres
  = aide: la fonction doit être vraie pour chaque valeur du générateur : corrigez la fonction, ou donnez au générateur un intervalle plus petit, comme `ints(1 100)`
  = en savoir plus : `rythme explain E015`

  ✗ un enregistrement
erreur[E015]: assertion échouée : les valeurs sont différentes
 --> 47-proprietes.ry:7:28
  |
7 | test "un enregistrement" = assert_eq({nom: "Ada" langues: ["en" "fr"]} {nom: "Ada" langues: ["en" "de"]})
  |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: obtenu :  {nom: "Ada" langues: ["en" "fr"]}
      attendu : {nom: "Ada" langues: ["en" "de"]}
  = note: première différence en langues[1] : obtenu "fr", attendu "de"
  = en savoir plus : `rythme explain E015`

Tests échoués :
  ✗ le plus grand est dans la liste (47-proprietes.ry:5:1)
  ✗ un enregistrement (47-proprietes.ry:7:1)
3 test(s) : 1 réussi(s), 2 échoué(s) (3 ms)
```

### 4.9 Modules : `use`

```text
use geometrie              # le fichier geometrie.ry, utilisé par son nom
use formes/cercle          # le fichier formes/cercle.ry, utilisé comme `cercle`
use geometrie as geo       # le même fichier, sous un autre nom
use "geometrie.ry"         # ancienne forme : ses noms s'utilisent directement
```

- **La forme recommandée est `use nom`**, sans guillemets et sans `.ry` :
  ses définitions s'atteignent alors par ce nom, si bien que chaque nom dit
  d'où il vient. `rythme fmt` écrit `use "geometrie.ry" as geo` sous la
  forme `use geometrie as geo`.
- `use` n'est permis qu'au premier niveau. Le chemin est relatif au
  **dossier du fichier qui contient le `use`** (pour `rythme -e` et le mode
  interactif : le dossier actuel). Ses parties sont des noms séparés par `/`
  sur tous les systèmes, et `..` remonte d'un dossier : `use ../outils/calculs`.
  Un fichier dont le nom n'est pas un nom Rythme (`Mes outils.ry`) s'écrit
  comme un texte, avec un nom : `use "Mes outils.ry" as outils`.
- Le nom est celui du fichier (`cercle` pour `formes/cercle`), ou celui écrit
  après `as`. Alors `geometrie.aire_carre(4)` appelle une fonction,
  `geometrie.origine` lit une valeur, `geometrie.Carre(5)` construit une
  valeur d'un type du fichier, `geometrie.Carre(c)` la reconnaît dans un
  `match`, et `x |> geometrie.aire_carre` marche comme d'habitude. Le
  vérificateur les connaît tous : un nom que le fichier n'a pas est E003
  (avec le plus proche), et le nombre d'arguments est vérifié (E004).
- Un fichier donne ses définitions du premier niveau (valeurs, fonctions,
  constructeurs), et celles des fichiers qu'il utilise avec des guillemets.
  **Un nom qui commence par `_` est privé à son fichier** (`fn _verifie(x)`) :
  les autres fichiers ne peuvent pas l'utiliser (E003). Le nom du fichier
  n'est pas une valeur (`geometrie` seul est E003), et il ne peut rien nommer
  d'autre dans le fichier (E011) ; deux fichiers ne peuvent pas recevoir le
  même nom (E011).
- Chaque fichier a ses propres noms : `geometrie.aire` et `cercle.aire` sont
  deux fonctions différentes, et un fichier peut lui-même définir `aire`. Un
  nom utilisé sans son fichier, mais défini par un autre fichier du dossier,
  reçoit une aide qui nomme ce fichier et le `use` à ajouter (le serveur de
  langage l'ajoute).
- `use "chemin.ry"`, avec des guillemets et sans `as`, est l'ancienne forme :
  les définitions du fichier (sauf les privées) deviennent visibles
  directement, avec celles des fichiers qu'il utilise de cette façon ; un nom
  défini à nouveau, ou défini par deux de ces fichiers, est E011, et le
  message nomme les deux fichiers. `.ry` est ajouté quand le chemin n'a pas
  d'extension.
- Chaque fichier est chargé, vérifié et exécuté **une seule fois** par
  programme, avant le fichier qui l'utilise, où que le `use` soit écrit dans
  ce fichier. Ses expressions du premier niveau s'exécutent (un `print` dans
  un fichier utilisé affiche une fois).
- Un fichier introuvable est E017, avec une suggestion quand un nom proche
  existe (ou la liste des fichiers Rythme du dossier), un dossier aussi ; des
  fichiers qui s'utilisent en cercle sont E017, et le message nomme les deux.
  Les messages montrent le chemin d'un fichier utilisé tel qu'on l'atteint
  depuis le dossier actuel.

```rythme
# geometrie.ry
print("geometrie.ry ne s'exécute qu'une fois")
fn aire_rectangle(l h) = l * h
fn aire_carre(cote) = aire_rectangle(cote _verifie(cote))
fn _verifie(x) = if x >= 0 then x else fail("côté négatif")
origine = {x: 0 y: 0}
type Forme = Rectangle(l h) | Carre(cote)
```

```rythme
# formes/cercle.ry
fn aire(r) = pi * r ** 2
```

```rythme
# principal.ry
use geometrie
use formes/cercle
print(geometrie.aire_rectangle(2 3) geometrie.aire_carre(4) geometrie.origine)
print(round(cercle.aire(1) 2))
fn aire(forme) = match forme
  geometrie.Rectangle(l h) -> l * h
  geometrie.Carre(c) -> c * c
end
print(aire(geometrie.Carre(5)))
```

`rythme principal.ry` :

```text
geometrie.ry ne s'exécute qu'une fois
6 16 {x: 0 y: 0}
3.14
25
```

Un fichier à côté de `geometrie.ry` qui oublie le `use`, `rythme oubli.ry` :

```text
erreur[E003]: nom inconnu `aire_rectangle`
 --> oubli.ry:1:7
  |
1 | print(aire_rectangle(2, 3))
  |       ^^^^^^^^^^^^^^ non défini ici
  |
  = aide: `aire_rectangle` est défini dans `geometrie.ry` : ajoutez `use geometrie` en haut du fichier, puis écrivez `geometrie.aire_rectangle`
  = en savoir plus : `rythme explain E003`
```

Un nom privé, `rythme prive.ry` :

```text
erreur[E003]: `_verifie` est privé au fichier `geometrie.ry`
 --> prive.ry:2:7
  |
2 | print(geometrie._verifie(2))
  |       ^^^^^^^^^^^^^^^^^^ privé
  |
  = note: un nom qui commence par `_` ne s'utilise que dans son propre fichier
  = aide: pour l'utiliser depuis d'autres fichiers, renommez-le sans `_` dans `geometrie.ry`
  = en savoir plus : `rythme explain E003`
```

Avec `ping.ry` qui contient `use pong` et `pong.ry` qui contient `use ping`,
`rythme ping.ry` donne :

```text
erreur[E017]: `pong.ry` et `ping.ry` s'utilisent l'un l'autre
 --> pong.ry:1:1
  |
1 | use ping
  | ^^^^^^^^
  |
  = aide: des fichiers ne peuvent pas s'utiliser l'un l'autre : déplacez ce dont les deux ont besoin dans un troisième fichier, utilisé par les deux
  = en savoir plus : `rythme explain E017`
```

### 4.10 Types écrits

```text
fn nom(parametre: Type, ...) -> Type = ...
nom: Type = valeur
type Nom = Variante(champ: Type, ...) | ...
type Nom(a, b) = Variante(champ: a, ...) | ...
fn(parametre: Type, ...) = ...
```

Rythme trouve les types tout seul (voir
[5.5](#55-la-vérification-avant-lexécution)), et n'a jamais besoin qu'ils
soient écrits. On peut quand même les écrire là où ils aident à lire le
code : `rythme check` (et chaque exécution, qui vérifie d'abord) les vérifie
alors. L'exécution d'un programme ne les regarde jamais : en retirer un ne
change rien.

- **Où** : après un paramètre d'une fonction ou d'une fonction anonyme
  (`xs |> map(fn(x: Int) = x * 2)`) ; après un nom qui reçoit une valeur (`total: Float =
  0.0`) ou un motif entre crochets (`[a, b]: List(Int) = xs`), qui reçoit
  alors sa valeur tout de suite ; après un champ d'une variante
  (`Cercle(rayon: Float)`) ; et après les paramètres d'une fonction pour son
  résultat (`fn aire(r: Float) -> Float = ...`, avant une condition `if`).
  Un type ne s'écrit jamais dans un cas de `match`.
- **Les types** : `Int`, `Float`, `Text`, `Bool`, `Unit`, `Symbol` ;
  `List(Int)` (ou `[Int]`), `Set(Text)`, `Dict(Text Int)`, `Option(Int)`,
  `Result(Int Text)` ; `{nom: Text, age: Int}`, un enregistrement avec au
  moins ces champs ; `fn(Int Int) -> Bool`, une fonction ; les types définis
  avec `type` (`Forme`, et `geometrie.Forme` pour un type de
  `use geometrie`), avec les types qu'ils prennent quand ils ont des
  paramètres (`Arbre(Int)`, plus bas) ; et les **variables de type**, une
  lettre minuscule (`a`, `t`), pour n'importe quel type, le même partout
  dans une définition. `List`, `Set`, `Dict`, `Option`, `Result`, `Record`
  et `Function` seuls contiennent n'importe quoi, comme un type à paramètres
  écrit seul (`Arbre`).
- **Ce que fait le vérificateur** : une valeur qui a sûrement un autre type
  est E027, là où elle est donnée : la valeur d'un nom, un argument (le
  message nomme le paramètre et montre son type), le résultat d'une fonction
  ou ce que son `?` peut renvoyer, une valeur donnée à une fonction anonyme
  dont le paramètre a un type. Un nombre entier n'est pas un `Float` (écrivez
  `2.0`). Un type qui n'existe pas, ou qui prend un mauvais nombre de types
  (`List(Int Text)`), est aussi E027, avec le nom Rythme de `int`,
  `String`, `Array`... Comme partout dans le vérificateur, une valeur dont
  le type n'est pas connu à coup sûr n'est jamais signalée.
- **Ce qu'il en tire** : dans sa fonction, un paramètre a son type écrit,
  si bien qu'une erreur y est trouvée avant même tout appel ; un appel
  donne le type écrit du résultat, avec les variables de type trouvées dans
  les arguments (`premier([1 2])` est un Int) ; les champs d'un
  constructeur ont leurs types écrits dans les motifs. Cela marche aussi à
  travers les fichiers donnés à `use`.
- Un `:` collé au type après le premier paramètre (`fn f(x:Int)`,
  `fn(x:Int) = ...`) commence un type, comme après une `,` ; ailleurs `nom:mot`
  reste un [symbole](#214-symbol) (`puts:ok`) : un nom et son type
  s'écrivent donc `total: Float`.
- `rythme fmt` les écrit `l: Int`, `-> Int`, `{nom: Text}` ; le survol du
  serveur de langage, l'aide aux paramètres et `rythme doc` les montrent, et
  les indications de types ne les répètent pas. `rythme help types` les
  résume.

```rythme
## Une forme, avec les types de ses champs.
type Forme = Cercle(rayon: Float) | Rect(largeur: Float hauteur: Float)

fn aire(forme: Forme) -> Float = match forme
  Cercle(r) -> pi * r * r
  Rect(l h) -> l * h
end

fn premier(xs: List(a)) -> a = xs[0]

formes: List(Forme) = [Cercle(1.0) Rect(2.0 3.0)]
total: Float = formes |> map(aire) |> sum
print(round(total 2) premier(["a" "b"]))
print([1 2 3] |> map(fn(n: Int) = n * 10))
```

```text
9.14 a
[10 20 30]
```

Trois erreurs, trouvées avant l'exécution :

```rythme
fn aire_rect(l: Int h: Int) -> Int = l * h
fn etiquette(n: Int) -> Text = n
ratio: Float = 2
print(aire_rect(2 "3") etiquette(1) ratio)
```

`rythme check` :

```text
erreur[E027]: `etiquette` est écrite pour donner `Text`, mais donne une valeur de type Int
 --> sample.ry:2:32
  |
2 | fn etiquette(n: Int) -> Text = n
  |                                ^ pas `Text`
  |
2 | fn etiquette(n: Int) -> Text = n
  |                         ---- le type écrit pour le résultat de `etiquette`
  |
  = aide: changez la valeur, ou le type écrit pour elle ; les types écrits dans le code sont vérifiés avant l'exécution, et ne sont jamais obligatoires (voir `rythme help types`)
  = en savoir plus : `rythme explain E027`

erreur[E027]: `ratio` est écrit `Float`, mais sa valeur est Int 2
 --> sample.ry:3:16
  |
3 | ratio: Float = 2
  |                ^ pas `Float`
  |
3 | ratio: Float = 2
  |        ----- le type écrit pour `ratio`
  |
  = aide: un nombre entier est un Int, pas un Float : écrivez-le avec un point décimal (`2.0`), ou convertissez-le avec `float(...)`
  = en savoir plus : `rythme explain E027`

erreur[E027]: `aire_rect` attend `Int` pour `h`, mais reçoit Text "3"
 --> sample.ry:4:19
  |
4 | print(aire_rect(2 "3") etiquette(1) ratio)
  |                   ^^^ pas `Int`
  |
1 | fn aire_rect(l: Int h: Int) -> Int = l * h
  |                        --- le type écrit pour `h`
  |
  = aide: changez la valeur, ou le type écrit pour elle ; les types écrits dans le code sont vérifiés avant l'exécution, et ne sont jamais obligatoires (voir `rythme help types`)
  = en savoir plus : `rythme explain E027`

✗ sample.ry : 3 erreur(s)
```

Une variable de type désigne un seul type dans un appel, et les types
commencent par une majuscule :

```rythme
fn paire(a: t b: t) -> List(t) = [a b]
fn premier(xs: List(a)) -> a = xs[0]
fn moitie(n: int) = n / 2
print(paire(1 "un") premier([1 2]) - "!" moitie(4))
```

`rythme check` :

```text
erreur[E027]: type inconnu `int`
 --> sample.ry:3:14
  |
3 | fn moitie(n: int) = n / 2
  |              ^^^
  |
  = note: les noms de types commencent par une majuscule ; une variable de type, qui désigne n'importe quel type, est une seule lettre minuscule, comme `a`
  = aide: en Rythme, écrivez `Int`
  = en savoir plus : `rythme explain E027`

erreur[E027]: `t` ne peut pas être à la fois Int et Text dans cet appel à `paire`
 --> sample.ry:4:15
  |
4 | print(paire(1 "un") premier([1 2]) - "!" moitie(4))
  |               ^^^^ `t` est Text ici
  |
4 | print(paire(1 "un") premier([1 2]) - "!" moitie(4))
  |             - `t` est Int ici
  |
  = note: une variable de type comme `t` désigne le même type partout dans les types écrits pour `paire`
  = en savoir plus : `rythme explain E027`

erreur[E005]: impossible d'utiliser `-` avec Int et Text
 --> sample.ry:4:36
  |
4 | print(paire(1 "un") premier([1 2]) - "!" moitie(4))
  |                                    ^ Int - Text "!"
  |
  = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
  = en savoir plus : `rythme explain E005`

✗ sample.ry : 3 erreur(s)
```

**Types à paramètres.** Un type défini avec `type` peut prendre des types,
comme `List` : ses **paramètres**, des variables de type écrites entre
parenthèses après son nom, servent dans les types de ses champs. Un type
écrit lui donne alors ses types : `Arbre(Int)` est un `Arbre` dont les
valeurs sont des Int, `Paire(Text Int)` une paire d'un Text et d'un Int.

- Un paramètre est une lettre minuscule, écrite une fois (sinon E027) ; dans
  un type à paramètres, une variable de type écrite dans un champ est l'un
  d'eux (E027 : `type Boite(a) = Boite(valeur: b)`). Dans un type sans
  paramètres, une variable de type dans un champ désigne toujours n'importe
  quel type.
- Un type à paramètres prend tous ses types ou aucun (`Arbre` seul contient
  n'importe quoi) ; un autre nombre (`Arbre(Int Text)`, ou `Forme(Int)` pour
  un type sans paramètres) est E027.
- Le vérificateur s'en sert comme de ceux de `List` : une valeur d'un autre
  type (`Noeud(Feuille "deux" Feuille)` donné pour un `Arbre(Int)`) est
  E027, et le message montre son type, `Arbre(Text)` ; un constructeur tient
  une variable de type à un seul type (`Noeud(Feuille, 1, Noeud(Feuille, "x",
  Feuille))` est E027) ; un appel donne les types trouvés dans ses arguments
  (`premier_de(Paire(1 "x"))` est un Int) ; dans un cas `Noeud(g v d)`
  d'un `Arbre(Int)`, `v` est un Int. Cela marche aussi à travers les fichiers
  donnés à `use` (`geometrie.Arbre(Int)`).
- Les champs gardent leurs noms : `Noeud(gauche: Arbre(a), valeur: a,
  droite: Arbre(a))`. Un mot en minuscules seul dans une variante est le nom
  d'un champ, dans tout programme, et les valeurs se lisent par ces noms
  (`noeud.valeur`).
- **Pourquoi une lettre.** Dans une fonction, une variable de type ne se
  déclare pas (`fn premier(xs: List(a)) -> a`) : un mot en minuscules écrit
  comme type est donc lu comme ce qu'il est le plus souvent, un type nommé
  comme dans un autre langage (`int`, `string`, `list`), et `rythme check`
  donne son nom en Rythme. Un nom plus long pour une variable de type ne
  pourrait pas être distingué d'une telle erreur.
- L'exécution ne regarde jamais les paramètres : `type Arbre(a)` s'exécute
  exactement comme `type Arbre`. Dans le REPL, un type d'une ligne
  précédente prend n'importe quels types (seul l'interpréteur le connaît
  là) ; `help(Noeud)` montre les types des champs et les paramètres du type.

```rythme
## Un arbre binaire : ses valeurs ont le type `a`.
type Arbre(a) = Feuille | Noeud(gauche: Arbre(a) valeur: a droite: Arbre(a))

fn inserer(t: Arbre(Int) x: Int) -> Arbre(Int) = match t
  Feuille -> Noeud(Feuille x Feuille)
  Noeud(g v d) if x < v -> Noeud(inserer(g x) v d)
  Noeud(g v d) -> Noeud(g v inserer(d x))
end

fn en_liste(t: Arbre(a)) -> List(a) = match t
  Feuille -> []
  Noeud(g v d) -> en_liste(g) + [v] + en_liste(d)
end

arbre = [5 2 8 1] |> fold(Feuille fn(t x) = inserer(t x))
print(en_liste(arbre) arbre.valeur)
help(Noeud)
```

```text
[1 2 5 8] 5
Noeud(gauche: Arbre(a) valeur: a droite: Arbre(a))
  Un constructeur du type `Arbre(a)`.
  Un arbre binaire : ses valeurs ont le type `a`.
```

Les erreurs, trouvées avant l'exécution :

```rythme
type Arbre(a) = Feuille | Noeud(gauche: Arbre(a) valeur: a droite: Arbre(a))
type Paire(a b) = Paire(premier: a second: b)

fn total(t: Arbre(Int)) -> Int = match t
  Feuille -> 0
  Noeud(g v d) -> total(g) + v + total(d)
end

fn premier_de(p: Paire(a b)) -> a = p.premier
fn taille(t: Arbre(Int Text)) -> Int = 0

print(total(Noeud(Feuille "deux" Feuille)))
print(premier_de(Paire(1 "un")) - "!")
```

`rythme check` :

```text
erreur[E027]: `Arbre` prend un seul type : `Arbre(Int)`
  --> sample.ry:10:14
   |
10 | fn taille(t: Arbre(Int Text)) -> Int = 0
   |              ^^^^^^^^^^^^^^^
   |
   = en savoir plus : `rythme explain E027`

erreur[E027]: `total` attend `Arbre(Int)` pour `t`, mais reçoit une valeur de type Arbre(Text)
  --> sample.ry:12:13
   |
12 | print(total(Noeud(Feuille "deux" Feuille)))
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ pas `Arbre(Int)`
   |
 4 | fn total(t: Arbre(Int)) -> Int = match t
   |             ---------- le type écrit pour `t`
   |
   = aide: changez la valeur, ou le type écrit pour elle ; les types écrits dans le code sont vérifiés avant l'exécution, et ne sont jamais obligatoires (voir `rythme help types`)
   = en savoir plus : `rythme explain E027`

erreur[E005]: impossible d'utiliser `-` avec Int et Text
  --> sample.ry:13:33
   |
13 | print(premier_de(Paire(1 "un")) - "!")
   |                                 ^ Int - Text "!"
   |
   = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
   = en savoir plus : `rythme explain E005`

✗ sample.ry : 3 erreur(s)
```

### 4.11 Tâches : `async fn` et `await`

Une fonction définie avec `async fn`, au premier niveau d'un fichier, se lance
quand on l'appelle et donne aussitôt une valeur de type `Task` ; `await`
attend que la tâche ait fini et donne son résultat. Plusieurs tâches tournent
en même temps, sur les autres cœurs de l'ordinateur : lancez-les toutes, puis
attendez-les. `await_all(taches)` attend une liste de tâches et donne leurs
résultats dans l'ordre de la liste.

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

async fn fib_lent(n) = fib(n)

taches = [20 21 22] |> map(fib_lent)
print(await_all(taches))
print(await fib_lent(10) + 1)
```

```text
[6765 10946 17711]
56
```

- `await tache` et `await(tache)` sont le même appel. Une tâche peut être
  attendue à nouveau : elle donne le même résultat.
- Une tâche ne peut rien changer en dehors d'elle, et les valeurs ne changent
  jamais : les tâches n'ont besoin d'aucun verrou et donnent les mêmes
  résultats que si elles tournaient l'une après l'autre. Une tâche voit les
  noms du premier niveau tels qu'ils sont quand on l'appelle.
- Chaque tâche tourne dans un interpréteur à elle, avec le programme chargé
  à nouveau : ses arguments et son résultat sont copiés, ils ne peuvent donc
  pas être des fonctions (celles de la bibliothèque le peuvent). Les fonctions
  et les types du programme y sont, et les valeurs du premier niveau que la
  tâche lit sont copiées avec ses arguments ; aucune ligne du programme n'est
  exécutée une seconde fois.
- Une erreur dans une tâche arrête le programme au `await` qui l'attend, avec
  le message de la tâche.
- Là où les tâches ne peuvent pas tourner ailleurs (le REPL, le playground
  dans un navigateur, un argument qui est une fonction, ou une valeur du premier
  niveau qui en contient une et qui ne peut pas être refaite à l'identique),
  la tâche tourne tout
  de suite, quand on l'appelle, et `await` donne son résultat : le programme
  affiche la même chose.
- `rythme check` sait que l'appel d'une `async fn` donne une `Task` :
  `fib_lent(10) + 1` est une erreur (E005) dont l'aide dit d'écrire `await`.
- Un programme qui finit arrête les tâches encore en cours, et l'erreur d'une
  tâche que personne n'attend est perdue : `rythme check` prévient d'un tel
  appel, seul sur sa ligne au premier niveau (W008). Pour laisser une tâche
  seule exprès, écrivez `_ = fib_lent(10)`.
- `async fn` n'est permise qu'au premier niveau d'un fichier (E001) : une
  tâche tourne à part des valeurs qui l'entourent.

#### Un délai, la première réponse, l'annulation

`await_for(tache secondes)` attend une tâche, mais pas plus que ce temps :
`Ok(résultat)`, ou `Err(message)` si elle n'a pas fini ; elle est alors annulée.
`await_first(taches)` donne le résultat de la première tâche finie d'une liste, et
annule les autres. `cancel(tache)` annule une tâche dont le résultat ne sert plus.

```rythme
async fn reponse(serveur secondes) = do
  sleep(secondes)
  "réponse de {serveur}"
end

print(reponse("Lyon" 0) |> await_for(5))
print(reponse("Oslo" 60) |> await_for(0.1))
print(await_first([reponse("Lyon" 60) reponse("Oslo" 0.1)]))
```

```text
Ok("réponse de Lyon")
Err("la tâche n'avait pas fini après 0.1 seconde")
réponse de Oslo
```

- Une tâche annulée s'arrête à son prochain appel de fonction ou tour de
  boucle, avec les tâches qu'elle a lancées. Ce qu'elle attend est arrêté tout
  de suite : `sleep`, une requête, un programme lancé par `run`. Une fonction du
  langage qui calcule longtemps va d'abord au bout de son calcul.
- Une tâche annulée n'a pas de résultat : `await` est une erreur (E023),
  `await_for` donne un `Err`. Annuler une tâche finie ne change rien.
- Une erreur dans une tâche arrête le programme, avec `await_for` et
  `await_first` comme avec `await`. Une tâche qui peut échouer rend un `Result`
  (avec `?`) : `await_for(charge(url) 2)` donne alors `Ok(Ok(page))`,
  `Ok(Err(raison))` ou `Err(délai)`, et `await_for(charge(url) 2)??` la page seule.
- Une tâche qui attend laisse sa place : cent requêtes partent par 64 à la
  fois, quel que soit le nombre de cœurs. Les calculs, eux, se partagent les
  cœurs, au plus 8.
- Une tâche lancée par une tâche tourne sur place, au moment de l'appel, sauf
  si le code de celle qui la lance se sert de `await_for`, `await_first`,
  `cancel` ou d'un canal. Une tâche ne finit qu'après celles qu'elle a lancées.
- Là où une tâche tourne tout de suite (le REPL, le playground, un argument
  qui est une fonction), aucun délai ne peut l'arrêter : quand `await_for` ou
  `cancel` la reçoit, elle a déjà fini.

#### Les canaux : des valeurs entre deux tâches

Une tâche donne un seul résultat, à la fin. Un **canal** lui permet de donner des
valeurs pendant qu'elle tourne, à une autre tâche ou au programme. `channel()`
en crée un, `send` y met une valeur, `for x in canal` prend les valeurs l'une
après l'autre, et `close` dit qu'il n'en viendra plus : la boucle finit alors.

```rythme
async fn carres(sortie n) = do
  for i in 1..n do send(sortie i * i)
  close(sortie)
end

nombres = channel()
carres(nombres 4)
for n in nombres do print(n)
```

```text
1
4
9
16
```

- `receive(canal)` prend une valeur : `Some(valeur)`, ou `None` quand le canal est
  fermé et vide. Il attend quand il n'y en a pas encore.
- Chaque valeur ne va qu'à une tâche : plusieurs tâches qui reçoivent du même
  canal se partagent le travail.
- `channel(10)` garde au plus 10 valeurs : `send` attend alors de la place, et une
  tâche rapide ne peut pas remplir la mémoire. Sans nombre, `send` n'attend jamais.
- Une valeur envoyée est une copie, comme les arguments d'une tâche. Une fonction,
  ou une tâche en cours, ne peut pas être envoyée (E023) ; un canal, si.
- Envoyer dans un canal fermé est une erreur (E023) ; le fermer à nouveau ne
  change rien.
- Quand plus rien ne peut envoyer, parce que les autres tâches ont fini ou
  attendent aussi, l'attente durerait toujours : le programme s'arrête sur une
  erreur (E023) qui le dit, et montre l'erreur de la tâche qui a échoué, s'il y en
  a une. Le plus souvent, il manque un `close`.
- Là où une tâche tourne tout de suite (le REPL, le playground, un argument qui
  est une fonction), celle qui envoie doit être appelée avant celle qui reçoit, et
  le canal ne doit pas avoir de limite.

Les types s'écrivent `Task(Int)` et `Channel(Int)`, ou `Task` et `Channel`.

### 4.12 Promesses : `requires`, `ensures`, `invariant`, `where`

Ce qu'il faut à une fonction, et ce qu'elle donne, peut s'écrire dans le code.
Le programme vérifie ces promesses pendant qu'il tourne, et s'arrête à la
première qui est fausse (E029). Rien n'est obligatoire : un programme sans
promesse marche pareil, et ne coûte rien de plus.

```rythme
fn moitie(n: Int) -> Int
  requires n % 2 == 0         # ce que l'appel doit donner
  ensures result * 2 == n     # ce que donne la fonction
  n // 2
end
print(moitie(4))
print(moitie(3))
```

```text
2
erreur[E029]: `moitie` demande `n % 2 == 0`
 --> moitie.ry:7:7
  |
7 | print(moitie(3))
  |       ^^^^^^^^^ appelée ici, avec n = 3
  |
2 |   requires n % 2 == 0         # ce que l'appel doit donner
  |            ---------- cette promesse n'est pas tenue
  |
  = aide: changez ce que donne cet appel, ou la promesse
  = en savoir plus : `rythme explain E029`
```

- `requires` et `ensures` s'écrivent en haut du corps d'une fonction, avant ses
  autres lignes, une promesse par ligne, autant qu'il en faut. Une fonction
  écrite avec `=` n'en a pas : elle prend la forme avec `end`.
- `requires` parle des paramètres. S'il est faux, le message montre
  **l'appel** : c'est là qu'est l'erreur.
- `ensures` parle de `result`, ce que donne la fonction, et des paramètres,
  tels que l'appel les a donnés, même si la fonction a donné d'autres valeurs à
  leurs noms. S'il est faux, l'erreur est dans la fonction.
- Une fonction à plusieurs définitions n'a pas de promesse (E001).
- Dans une `async fn`, `requires` se vérifie à l'appel, avant de lancer la tâche :
  le programme s'arrête là. `ensures` se vérifie à la fin de la tâche : c'est le
  `await` qui dit qu'elle est fausse.

**Dans une boucle**, `invariant` dit ce qui reste vrai. Il s'écrit en haut d'un
`for` ou d'un `while` sur plusieurs lignes, et il est vérifié au début de
chaque tour, et quand la boucle finit d'elle-même (pas après un `break` ou un
`return`). Il ne peut pas parler des noms du `for`, qui n'ont pas de valeur à la
fin.

```rythme
fn somme_des_carres(xs)
  somme = 0
  for x in xs do
    invariant somme >= 0
    somme += x * x
  end
  somme
end
print(somme_des_carres([3 -4]))
```

```text
25
```

**Sur un type** qui n'a qu'un constructeur, `where` dit ce qui est vrai de
toutes ses valeurs. Il parle des champs, et il est vérifié chaque fois qu'une
valeur est créée ; il reste donc vrai : une valeur ne change jamais.

```rythme
type Age = Age(valeur: Int) where valeur >= 0
ada = Age(36)
print(ada.valeur)
print(Age(-1))
```

```text
36
erreur[E029]: `Age` demande `valeur >= 0`
 --> age.ry:4:7
  |
4 | print(Age(-1))
  |       ^^^^^^^ créée ici, avec valeur = -1
  |
1 | type Age = Age(valeur: Int) where valeur >= 0
  |                                   ----------- la condition du type
  |
  = aide: vérifiez la valeur avant de la créer : `if valeur >= 0 then Age(...) else ...`
  = en savoir plus : `rythme explain E029`
```

Quand la valeur vient d'une personne ou d'un fichier, regardez-la avant, et
répondez par `Ok` ou `Err` ([5.1](#51-les-erreurs-sont-des-valeurs)) : un âge
faux n'est pas une erreur du programme.

**La condition** donne `true` ou `false`, et ne fait que calculer : elle ne peut
ni afficher, ni lire un fichier, ni donner une valeur à un nom. Elle appelle
les fonctions du langage qui ne font que calculer (`len`, `all`,
`contains`...), pas celles du programme. Quand la condition elle-même s'arrête
sur une erreur (`requires 10 // n > 1` avec `n == 0`), le programme s'arrête sur
cette erreur.

**Ce que cela coûte.** Les promesses sont vérifiées à chaque fois, et ne se
coupent jamais. Une fonction avec `ensures` a encore quelque chose à faire après
son dernier appel, qui n'est donc plus un appel terminal
([4.6](#46-récursion-et-appels-terminaux)) : une récursion de millions d'appels
demande alors une boucle.

**Les mots** `requires`, `ensures`, `invariant`, `where` et `result` ne sont pas
des mots-clés : un programme qui a ces noms marche comme avant. Une ligne est
une promesse seulement à l'un des endroits ci-dessus, et quand le fichier ne
donne pas un autre sens au mot : avec `fn requires(x) = x` dans le fichier,
`requires (n > 0)` est un appel.

`help(moitie)`, `rythme doc` et les éditeurs montrent les promesses avec la
fonction. `rythme verify` dit lesquelles sont vraies à chaque fois
([7.13](#713-ce-qui-est-prouvé--rythme-verify)).

---

## 5. Erreurs

### 5.1 Les erreurs sont des valeurs

Rythme n'a ni `null` ni exceptions. Une valeur qui peut manquer est une
`Option` (`Some(valeur)` ou `None`) ; une opération qui peut échouer renvoie
un `Result` (`Ok(valeur)` ou `Err(erreur)`). La bibliothèque suit cette
règle : `first`, `last`, `get`, `find`, `index_of` et `env` renvoient des
Options ; `parse_int`, `parse_float`, `parse_json`, `options`, `input_lines`,
toutes les fonctions des fichiers et dossiers (`read_file`, `write_file`,
`copy_file`, `find_files`...), du web (`http_get`...) et des autres programmes
(`run`, `ask`) renvoient des Results.

On les traite avec `match`, avec `?`, ou avec les fonctions `unwrap_or`,
`unwrap`, `is_some`, `is_none`, `is_ok`, `is_err`, `map` (qui applique une
fonction à la valeur contenue dans `Some` ou `Ok`), `and_then`, `ok_or` et
`map_err` (voir [6](#6-bibliothèque-standard)).

### 5.2 L'opérateur `?`

`expression?` regarde la valeur de l'expression :

- `Some(x)` ou `Ok(x)` : le résultat est `x` ;
- `None` ou `Err(e)` : la fonction en cours (nommée ou anonyme) **renvoie
  aussitôt cette valeur** ; dans un test, le test se termine avec elle ;
- toute autre valeur : erreur E016.

`?` est un opérateur postfixe de la plus haute priorité : `parse_int(t)? + 1`
ajoute 1 au nombre. On ne peut l'utiliser que dans une fonction ou un test
(E016, trouvée avant l'exécution). Dans une garde, il fait se terminer
l'appel tout entier.

```rythme
fn additionner_textes(a b)
  x = parse_int(a)?          # sur Err(...), la fonction le renvoie aussitôt
  y = parse_int(b)?
  Ok(x + y)
end
print(additionner_textes("1" "2") additionner_textes("1" "deux"))

fn premier_pair_double(liste)
  x = find(liste is_even)?  # sur None, la fonction renvoie None
  Some(x * 2)
end
print(premier_pair_double([1 4 5]) premier_pair_double([1 3]))
```

```text
Ok(3) Err("\"deux\" n'est pas un nombre entier")
Some(8) None
```

### 5.3 Arrêter le programme

- `fail(message)` arrête le programme avec l'erreur E021 et le message.
- `assert(condition message)` et `assert_eq(obtenu attendu)` arrêtent avec
  E015 quand la vérification échoue ; on s'en sert surtout dans les tests.
- `unwrap(x)` arrête avec E013 sur `None` ou `Err(...)`.
- `exit(code)` arrête immédiatement avec ce code de sortie (de 0 à 255, E023
  sinon ; 0 s'il est omis). Les codes avec lesquels Rythme lui-même s'arrête
  sont en [7.1](#71-la-ligne-de-commande).

### 5.4 Erreurs pendant l'exécution

Quand une erreur survient pendant l'exécution, Rythme arrête le programme,
écrit un message sur la **sortie d'erreur** et se termine avec le code
**1**. Ce que le programme a affiché avant reste affiché. Un message
comporte :

1. un en-tête : `erreur[CODE]: ce qui s'est passé` ;
2. l'endroit : `--> fichier:ligne:colonne`, puis la ligne de code avec
   l'endroit exact marqué, et parfois d'autres endroits liés ;
3. des notes et des lignes d'aide (`= note:`, `= aide:`), souvent avec une
   suggestion ;
4. pour les erreurs dans des fonctions, les **appels en cours**, le plus
   récent d'abord : les appels répétés sont regroupés (`×40`), et les appels
   terminaux n'apparaissent pas, puisqu'ils remplacent la fonction qui les a
   faits ;
5. la commande pour en savoir plus : `rythme explain CODE`.

```rythme
fn moyenne(liste) = sum(liste) / len(liste)
fn rapport(listes) = map(listes moyenne)
print("début")
print(rapport([[1 2] []]))
print("jamais affiché")
```

```text
début
erreur[E008]: division par zéro
 --> 51-execution.ry:1:32
  |
1 | fn moyenne(liste) = sum(liste) / len(liste)
  |                                ^
  |
  = aide: vérifiez d'abord le diviseur : `if b == 0 then ... else a / b`,
      ou renvoyez un Result : `if b == 0 then Err("division par zéro") else Ok(a / b)`
  = appels en cours (le plus récent d'abord) :
      dans `moyenne` appelée en 51-execution.ry:2:22
  = en savoir plus : `rythme explain E008`
```

Code de sortie : 1.

### 5.5 La vérification avant l'exécution

Chaque programme est **lu et vérifié en entier avant d'être exécuté** : par
`rythme fichier.ry`, `rythme run`, `rythme test`, `rythme -e`, et pour chaque
saisie du mode interactif. `rythme check fichier.ry` ne fait que cette étape,
et n'exécute rien ; avec plusieurs fichiers (`rythme check a.ry b.ry`), il
vérifie chacun d'eux, même après un fichier qui a des erreurs, et se termine
avec le code 1 si l'un d'eux a une erreur. Un problème d'un fichier que
d'autres utilisent est montré une fois, et compté pour ce fichier.

- Une erreur de syntaxe arrête la lecture à la première.
- Ensuite, le vérificateur signale **tous** les problèmes qu'il trouve d'un
  coup, les erreurs d'abord. S'il y a au moins une erreur, rien ne s'exécute
  (code de sortie 1). Les avertissements sont affichés, et le programme
  s'exécute quand même.

Le vérificateur trouve :

- les noms et constructeurs inconnus, avec le nom existant le plus proche ou
  le nom Rythme d'une fonction venue d'un autre langage (E003) ;
- les valeurs du premier niveau utilisées avant leur définition (E003) ;
- les mauvais nombres d'arguments donnés aux fonctions et aux constructeurs
  connus par leur nom, et les motifs de constructeur avec un mauvais nombre
  de champs (E004) ;
- les appels de choses qui ne sont pas des fonctions : `None()`, `2(x + 1)`
  (E009) ;
- les fonctions, types, constructeurs et champs définis deux fois, les noms
  donnés deux fois dans un motif, et une fonction qui change un nom défini
  hors d'elle (E011) ;
- `?` ou `return` hors d'une fonction, `break` ou `continue` hors d'une
  boucle (E016) ;
- les façons d'écrire retirées dans Rythme 3.0 (E028) ;
- les lignes dont la valeur est perdue (E024), `_` utilisé comme valeur et
  les possibilités de motifs qui donnent des noms (E001) ;
- les noms locaux inutilisés (W001), les cas oubliés (W002), les fonctions
  intégrées masquées par une définition du premier niveau (W003), les cas qui
  ne peuvent jamais être atteints et les intervalles vides (W004), les
  fonctions inconnues après un point (W005), les intervalles qui se
  chevauchent (W010), les commandes écrites pour un shell (W014).

Le vérificateur connaît aussi la nature des valeurs quand elle est certaine :
les valeurs écrites dans le code, et ce que donnent à coup sûr les
opérateurs, les fonctions intégrées et les fonctions du programme. Il
signale, avant l'exécution, les opérations qui échoueraient à chaque fois
qu'elles s'exécutent, avec le code, le message et l'aide de l'erreur sur
laquelle le programme s'arrêterait : une mauvaise sorte de valeur pour un
opérateur, une condition, un intervalle, un indice ou une fonction intégrée
(E005), un champ qu'un enregistrement ou un constructeur n'a pas (E010), un
motif qui ne correspond jamais à la valeur (E006), `?` sur une valeur qui
n'est ni une Option ni un Result (E016), une valeur appelée comme une
fonction (E009), un `assert_eq` qui ne peut jamais réussir (E015), une
fonction donnée à une fonction intégrée avec un mauvais nombre de paramètres
(E004). Il prévient aussi des comparaisons toujours fausses ou toujours
vraies (W006), des tests qui ne peuvent jamais échouer (W007), des résultats
perdus de fonctions sans effet, comme `push(liste x)` seul sur sa ligne, des
erreurs perdues, comme `write_file(chemin texte)` seul sur sa ligne (W008), et des fonctions affichées au lieu de leur valeur, comme `print(f)`
(W009). Quand il n'est pas sûr, il ne dit rien : le reste (valeurs dont la
nature varie, indices hors limites, division par zéro...) est trouvé pendant
l'exécution.

```rythme
fn aire(largeur hauteur) = largeur * hauteru
fn principal()
  total = aire(2)
  print(totl)
end
fn x() = 1
x = 2
```

`rythme check 52-verifier.ry` :

```text
erreur[E003]: nom inconnu `hauteru`
 --> 52-verifier.ry:1:38
  |
1 | fn aire(largeur hauteur) = largeur * hauteru
  |                                      ^^^^^^^ non défini
  |
  = aide: vouliez-vous dire `hauteur` ?
  = en savoir plus : `rythme explain E003`

erreur[E004]: `aire` attend 2 arguments, mais en a reçu 1
 --> 52-verifier.ry:3:11
  |
3 |   total = aire(2)
  |           ^^^^^^^ 1 argument(s) ici
  |
1 | fn aire(largeur hauteur) = largeur * hauteru
  |    ---- définie ici
  |
  = aide: utilisation : `aire(largeur hauteur)`
  = en savoir plus : `rythme explain E004`

erreur[E003]: nom inconnu `totl`
 --> 52-verifier.ry:4:9
  |
4 |   print(totl)
  |         ^^^^ non défini
  |
  = aide: vouliez-vous dire `total` ?
  = en savoir plus : `rythme explain E003`

erreur[E011]: `x` est déjà défini
 --> 52-verifier.ry:7:1
  |
7 | x = 2
  | ^ défini à nouveau ici
  |
6 | fn x() = 1
  |    - défini une première fois ici
  |
  = aide: choisissez un autre nom pour l'un des deux
  = en savoir plus : `rythme explain E011`

avertissement[W001]: `total` n'est jamais utilisé
 --> 52-verifier.ry:3:3
  |
3 |   total = aire(2)
  |   ^^^^^
  |
  = aide: supprimez-le, ou nommez-le `_total` si c'est voulu

✗ 52-verifier.ry : 4 erreur(s)
```

Code de sortie : 1. Et les cinq avertissements :

```rythme
type Feu = Rouge | Orange | Vert
fn suivant(Rouge) = Vert
fn suivant(Vert) = Orange
fn etiquette(n) = match n
  _ -> "n'importe"
  0 -> "zéro"
end
fn deux_fois(x)
  inutile = x * 2
  x + x
end
len = 3
print([1 2].taille())
```

`rythme check 53-avertissements.ry` :

```text
avertissement[W002]: `suivant` ne traite pas tous les arguments possibles
 --> 53-avertissements.ry:2:4
  |
2 | fn suivant(Rouge) = Vert
  |    ^^^^^^^
  |
  = note: non traité : `Orange`
  = aide: ajoutez une définition pour ce cas, comme `fn suivant(Orange) = ...`

avertissement[W004]: ce cas ne peut jamais être atteint
 --> 53-avertissements.ry:6:3
  |
6 |   0 -> "zéro"
  |   ^
  |
5 |   _ -> "n'importe"
  |   - ce cas traite déjà tout
  |
  = aide: les cas sont essayés dans l'ordre : mettez `_` en dernier

avertissement[W001]: `inutile` n'est jamais utilisé
 --> 53-avertissements.ry:9:3
  |
9 |   inutile = x * 2
  |   ^^^^^^^
  |
  = aide: supprimez-le, ou nommez-le `_inutile` si c'est voulu

avertissement[W003]: `len` masque la fonction intégrée `len`
  --> 53-avertissements.ry:12:1
   |
12 | len = 3
   | ^^^
   |
   = aide: dans ce fichier, `len` désignera désormais votre définition ; choisissez un autre nom pour garder celle intégrée

avertissement[W005]: il n'existe pas de fonction nommée `taille`
  --> 53-avertissements.ry:13:13
   |
13 | print([1 2].taille())
   |             ^^^^^^ inconnue
   |
   = note: `valeur.taille(...)` appelle `taille(valeur ...)`, ou le champ `taille` d'un enregistrement
   = aide: en Rythme, cela s'appelle `len`

✓ 53-avertissements.ry : aucune erreur, 5 avertissement(s)
```

Code de sortie : 0.

Le vérificateur déduit aussi ce que doivent être les **paramètres de chaque
fonction**, d'après la façon dont son code les utilise : `cote * cote` a
besoin de nombres, `upper(t)` d'un texte, `p.nom` d'un enregistrement (ou
d'une valeur dont le constructeur a un champ `nom`), `if c` d'un Bool, un
`match` des natures de ses motifs, un appel à une autre fonction de ce dont
celle-ci a besoin. Il suit chaque chemin de la fonction : les branches d'un
`if` ou d'un `match`, et les définitions d'une fonction (une par cas),
additionnent leurs natures ; une opération après l'autre les restreint ; un
`?`, ou un appel qui peut terminer le programme (`exit`), garde ce qui est
connu à cet endroit. Un appel avec un argument d'une autre nature échoue à
chaque exécution : le vérificateur le signale, avec le code, le message et
l'aide de l'erreur sur laquelle la fonction s'arrêterait, l'endroit où elle
s'arrête dans la fonction, et ce dont la fonction a besoin. Rien n'est
signalé quand l'appel peut marcher : une fonction qui marche sur plusieurs
natures de valeurs (`deux_fois` ci-dessous, sur les nombres, les textes et
les listes), des définitions choisies par leurs motifs ou leurs gardes, la
récursivité, les fonctions jamais appelées. Ce dont ont besoin les fonctions
d'un autre fichier n'est pas déduit.

```rythme
fn aire(cote) = cote * cote
fn crier(t) = upper(t) + "!"
fn deux_fois(x) = x + x
print(aire(3) crier("salut") deux_fois("ab"))
print(aire("grand"))
print(crier(5))
```

`rythme check 54-parametres.ry` :

```text
erreur[E005]: impossible d'utiliser `*` avec Text et Text
 --> 54-parametres.ry:5:7
  |
5 | print(aire("grand"))
  |       ^^^^^^^^^^^^^ `aire` s'arrête sur cette erreur, à chaque fois
  |
1 | fn aire(cote) = cote * cote
  |                      - dans `aire` : Text "grand" * Text "grand"
  |
  = note: d'après la façon dont `aire` utilise `cote`, il doit être de type `Int` ou `Float`
  = en savoir plus : `rythme explain E005`

erreur[E005]: `upper` attend un texte comme argument 1, mais a reçu Int 5
 --> 54-parametres.ry:6:7
  |
6 | print(crier(5))
  |       ^^^^^^^^ `crier` s'arrête sur cette erreur, à chaque fois
  |
2 | fn crier(t) = upper(t) + "!"
  |                     - dans `crier` : mauvaise sorte de valeur
  |
  = note: d'après la façon dont `crier` utilise `t`, elle a besoin de : `fn crier(t: Text) -> Text`
  = aide: utilisation : `upper(text)`
  = en savoir plus : `rythme explain E005`

✗ 54-parametres.ry : 2 erreur(s)
```

Dans un éditeur, le survol d'une fonction montre ce que le vérificateur
déduit, sous forme de signature : `fn aire(cote: Int|Float) -> Int|Float`,
les natures que doit avoir chaque paramètre (séparées par `|`) et ce que
donne un appel, quand elles sont connues (voir
[7.5](#75-éditeurs-et-serveur-de-langage)).

### 5.6 Codes d'erreur et d'avertissement

Chaque erreur et chaque avertissement a un code. `rythme explain CODE` (ou
`rythme help CODE`, ou `:explain CODE` dans le mode interactif) donne une
explication détaillée avec des exemples ; le code peut s'écrire en
minuscules.

| Code | Nom | Quand |
|------|-----|-------|
| E001 | Erreur de syntaxe | le code ne suit pas la grammaire : une parenthèse ou un `then` manquant, des accolades pour un bloc (`if x { ... }`), un mot-clé d'un autre langage, des comparaisons enchaînées, `_` utilisé comme valeur, `{nom, ..autres}`, une expression trop longue ou imbriquée trop profondément... |
| E002 | Texte jamais fermé | un `"` ou une `{` dans un texte n'est jamais fermé |
| E003 | Nom inconnu | un nom ou un constructeur qui n'est pas défini à cet endroit, une valeur utilisée avant sa définition, ou un nom privé (`_nom`) d'un autre fichier |
| E004 | Mauvais nombre d'arguments | un appel ou un motif de constructeur avec trop ou trop peu de valeurs ; des définitions d'une même fonction avec des nombres de paramètres différents |
| E005 | Mauvaise sorte de valeur | une opération ou une fonction a reçu une sorte de valeur qu'elle n'accepte pas (`"a" * 2`, une condition qui n'est pas un Bool, des valeurs qu'on ne peut pas comparer...) |
| E006 | Aucun cas ne correspond | aucun cas d'un `match`, aucune définition d'une fonction, ou le motif d'une définition n'accepte pas la valeur |
| E007 | Indice hors limites | `liste[i]` ou `texte[i]` hors des positions valides |
| E008 | Division par zéro | `/`, `//` ou `%` par zéro, ou `0 ** -n` |
| E009 | Pas une fonction | on appelle une valeur qui n'est pas une fonction (`x(3)`, `None()`) |
| E010 | Champ inconnu | l'enregistrement ou la variante n'a pas de champ de ce nom |
| E011 | Déjà défini, ou changé depuis une fonction | une fonction, un type, un constructeur ou un champ défini deux fois au même endroit, ou une fonction qui change un nom défini hors d'elle |
| E012 | Nombre trop grand | plus donnée : les nombres entiers n'ont pas de limite de taille (un nombre de plus de 100000 chiffres est E023) |
| E013 | `unwrap` n'a pas trouvé de valeur | `unwrap` sur `None` ou `Err(...)` |
| E014 | Trop d'appels imbriqués | des appels imbriqués plus profondément que la pile ne le permet |
| E015 | Assertion échouée | `assert`, `assert_eq`, ou un test qui s'est terminé avec `false`, `Err(...)` ou `None` |
| E016 | Mauvaise utilisation de `?`, `return`, `break` ou `continue` | `?` ou `return` hors d'une fonction, `break` ou `continue` hors d'une boucle ([3.20](#320-quitter-une-boucle--break-et-continue)), ou `?` sur une valeur qui n'est ni une Option ni un Result |
| E017 | Problème de fichier | un fichier illisible ou introuvable, un dossier donné à la place d'un fichier, des fichiers qui s'utilisent en cercle, ou `input()` à la fin de l'entrée |
| E018 | Caractère inattendu | un caractère ou un nombre qui n'a pas de sens ici (`'`, `&`, `2x`, `...`, `++`, une séquence d'échappement inconnue, un sosie comme `×` ou un caractère invisible copié depuis un document) |
| E019 | `if` sans `else` | un `if` sans `else` dont la valeur est utilisée, ou dont la branche ne fait que calculer une valeur ([3.9](#39-if)) |
| E020 | Il manque `end` | une fonction (nommée ou anonyme), un `test`, un `match`, un `for`, un `while` ou un bloc `do` jamais fermé |
| E021 | Programme arrêté par `fail` | `fail(message)` a été appelé |
| E022 | Conversion impossible | `int(t)` ou `float(t)` sur un texte qui n'est pas un nombre |
| E023 | Valeur invalide | une valeur de la bonne sorte mais hors de ce qui est accepté (un nombre négatif d'éléments, `min` d'une liste vide, `sqrt(-1)`, un intervalle, une liste ou un texte trop grand, un nombre entier de plus de 100000 chiffres, un code de sortie hors de 0–255...) |
| E024 | Une valeur est perdue | une ligne calcule une valeur dont rien ne se sert |
| E025 | Problème de projet ou de paquet | un `rythme.toml` ou un `rythme.lock` illisible, une dépendance non installée, ou `rythme install` qui ne peut pas en obtenir une (voir [7.7](#77-projets-et-paquets)) |
| E026 | Regex invalide | une regex qui ne respecte pas une règle (une `(` jamais fermée, `*` sans rien à répéter, un `\q` inconnu...), ou un remplacement de `replace_all` avec un groupe qui n'existe pas |
| E027 | Un type écrit ne correspond pas | une valeur qui a sûrement un autre type que celui écrit pour elle (`total: Float = 0`, un argument, un résultat), ou un type écrit qui n'existe pas ([4.10](#410-types-écrits)) |
| E028 | Une façon d'écrire retirée dans Rythme 3.0 | une seconde façon d'écrire la même chose, venue de Ruby : `"#{x}"`, `unless`, un appel sans parenthèses (`print "salut"`), un bloc (`xs.map do \|x\| ... end`, `{ \|x\| ... }`) ; `rythme fix` les réécrit en `"{x}"`, `if not`, `print("salut")` et `fn(x) = ...` ([3.14](#314-fonctions-données-aux-appels)) |
| E029 | Une promesse non tenue | un `requires`, un `ensures`, un `invariant` ou le `where` d'un type est faux pendant l'exécution ([4.12](#412-promesses--requires-ensures-invariant-where)) |
| W001 | Nom inutilisé | un nom local est défini mais jamais utilisé, sa nouvelle valeur est perdue à la fin de la fonction, ou un fichier ne fait que définir des fonctions et n'appelle jamais son `main` |
| W002 | Cas oublié | un `match` ou une fonction à un paramètre ne traite pas toutes les valeurs possibles |
| W003 | Fonction intégrée masquée | une définition du premier niveau prend le nom d'une fonction intégrée |
| W004 | Cas jamais atteint | un cas ou une définition vient après un autre qui accepte tout ou les mêmes valeurs (ou après des intervalles qui contiennent ensemble tous ses nombres), ne peut jamais correspondre à la valeur, ou est un intervalle vide (`9..1`), aussi dans un `for` ; ou une fonction qui utilise `?` ne donne jamais le `Some` ou le `Ok` qu'on attend d'elle |
| W005 | Fonction inconnue après un point | `valeur.nom(...)` alors qu'aucune fonction ni aucun champ d'enregistrement ne porte ce nom |
| W006 | Comparaison toujours fausse | `==` ou `!=` entre des valeurs de natures qui ne sont jamais égales (`nombre == "3"`) |
| W007 | Test qui ne peut jamais échouer | un test qui ne fait que calculer ou afficher une valeur, sans jamais la comparer à ce qui est attendu |
| W008 | Résultat perdu | une ligne qui ne fait qu'appeler une fonction sans effet, comme `push(liste x)` : elle donne une nouvelle valeur, et ne change rien ; ou dont l'erreur (`write_file(chemin texte)`) ou la tâche est perdue ; ou qui nomme une fonction sans l'appeler |
| W009 | Fonction affichée | une fonction affichée dans un texte ou par `print` (`<fn nom>`) au lieu de ce qu'elle donne |
| W010 | Intervalles qui se chevauchent | un motif d'intervalle a des nombres en commun avec un intervalle d'un cas ou d'une définition placé avant lui : ils vont toujours au premier |
| W011 | Indice ou soustraction au lieu d'un appel | `montre [1]` ou `montre -1` est écrit là où `montre` est une fonction, mais le fichier donne une valeur à `montre` ailleurs : c'est un indice ou une soustraction, pas un appel ; écrivez `montre([1])` ([3.15](#315-les-appels-ont-toujours-des-parenthèses)) |
| W012 | Une espace entre des valeurs | hors d'une liste ou des arguments d'un appel, `x -1` soustrait, `xs [0]` est un indice et `f (x)` un appel, bien qu'ils ressemblent à deux valeurs ; dans une liste, `[f (x)]` donne une fonction et une valeur, et une espace sépare deux valeurs dans un crochet qui utilise des virgules (`[x -1, 2]` fait trois valeurs) ([3.16](#316-sans-virgules--une-espace-sépare-les-valeurs)) |
| W013 | Une ligne en dehors du `else` | un `if` sur plusieurs lignes sans son `end`, suivi d'une ligne décalée comme si elle était dans le `else` : cette ligne s'exécute dans tous les cas ; ajoutez `end`, ou alignez la ligne avec le `if` ([3.9](#39-if)) |
| W014 | Une commande écrite pour un shell | le texte donné à `run` ou à `ask` contient un signe que seul un shell comprend (`\|`, `>`, `&&`, `$HOME`...) : aucun shell ne le lit, c'est donc un simple texte ; l'aide écrit la commande avec un shell ([6](#6-bibliothèque-standard), *Autres programmes*) |

---

## 6. Bibliothèque standard

Les 336 fonctions intégrées sont toujours disponibles, sans `use`. Comme les
mots-clés, leurs noms sont en anglais. `rythme help builtins` les liste
toutes, une ligne chacune : l'essentiel d'abord, puis les autres par
catégorie ; `rythme help NOM` (ou `help(NOM)`
dans un programme, ou `:doc NOM` dans le mode interactif) affiche la
documentation de l'une d'elles, avec des exemples dont les valeurs sont
vérifiées par les tests de Rythme. Cette partie donne les conventions et ce
que contient chaque catégorie ; `rythme help NOM` est la référence pour le
détail de chaque fonction.

**Conventions.**

- La donnée vient en premier : `map(liste f)`, `split(texte separateur)`,
  `put(enregistrement nom valeur)`. C'est ce qui fait marcher `|>` :
  `liste |> map(f)` vaut `map(liste f)`.
- Les fonctions ne modifient jamais leurs arguments ; elles renvoient de
  nouvelles valeurs.
- Une fonction qui peut ne rien trouver renvoie une Option ; une fonction qui
  peut échouer pour des raisons extérieures au programme (un texte tapé par
  un utilisateur, un fichier) renvoie un Result. Les autres fonctions
  arrêtent le programme sur une entrée invalide : E005 pour une mauvaise
  sorte de valeur, E022 pour une conversion impossible, E023 pour une valeur
  hors de ce qui est accepté.
- Partout où une fonction est attendue, n'importe quelle fonction convient :
  une fonction nommée, anonyme, intégrée ou un constructeur
  (`map([1 2] Some)`). Les fonctions qui testent des éléments (`filter`,
  `any`, `all`, `find`, `count`, `partition`) demandent une fonction qui
  renvoie un Bool (E005).
- Les textes des valeurs `Err(...)` fabriquées par les fonctions intégrées
  (par exemple par `parse_int`) sont écrits dans la langue des messages.
- Les erreurs reçoivent une indication : le nom d'une fonction d'un autre
  langage donne son nom en Rythme (`charCodeAt` → `char_code`, `padStart` →
  `pad_left`, `takeWhile` → `take_while`, `stringify` → `to_json`...), et
  une valeur d'une sorte voisine renvoie vers la bonne fonction (un texte
  donné là où une liste est attendue : `chars` ; un enregistrement :
  `entries`, `keys` ou `values` ; une liste donnée à `put` ou `remove` :
  `set_at` ou `remove_at` ; une Option donnée à
  `flat_map` : `and_then`). Quand la nature des valeurs est certaine, ces
  erreurs sont trouvées avant l'exécution (voir
  [5.5](#55-la-vérification-avant-lexécution)).

**L'essentiel.** Une trentaine de fonctions suffisent à la plupart des
programmes, et `rythme help essentials` montre chacune avec un exemple, à
côté des quelques notions dont elles ont besoin : `print`, `input`,
`read_file` ; `text`, `int`, `float`, `parse_int`, `round` ; `len`, `upper`,
`lower`, `trim`, `split`, `join`, `contains`, `replace` ; `map`, `filter`,
`fold`, `sum`, `each`, `sort`, `reverse`, `first`, `get`, `count`, `find` ;
`unwrap_or` ; `assert_eq`. Les paragraphes suivants les décrivent avec le
reste de leur catégorie.

**Bases.** `print(valeurs...)` et `debug(valeur)` (voir
[2.13](#213-affichage-des-valeurs)), `text(valeur)` (la forme affichée, sous
forme de texte) et `text(nombre decimales)` (un nombre avec exactement ce
nombre de décimales, au plus 100 : `text(5 2)` vaut `"5.00"`),
`input(invite)` (lit une ligne au clavier ; à la fin de l'entrée, l'erreur
E017), `input_lines()` (toutes les lignes de l'entrée standard jusqu'à sa
fin, dans un Result : pour `rythme compter.ry < noms.txt`), `type_of(valeur)`, `help(valeur)`, `assert(condition message)`,
`assert_eq(obtenu attendu)`, `fail(message)`, `args()` (les mots donnés
après le nom du fichier sur la ligne de commande), `options()` (les mots de
`args()` lus comme des options, dans un Result : voir plus bas), `env(nom)` (une variable
d'environnement, sous forme d'Option), `exit(code)`, `time()` (les secondes
depuis 1970, un Float), `random()` (un Float dans [0, 1[), `random(a b)`
(un Int de a à b, inclus), `random(liste)` (un élément), `random_seed(n)`
(les mêmes tirages à chaque lancement : voir *Hasard et graines* plus bas).

**Nombres.** `abs`, `min` et `max` (plusieurs valeurs, ou une liste), `sqrt`,
`pow(x n)` (comme `**`), `floor`, `ceil` et `round(x)` (donnent un Int),
`round(x chiffres)` (donne un Float), `int(x)` (coupe les décimales ; lit un
texte ; `true` vaut 1), `float(x)`, `sin`, `cos`, `tan`, `asin`, `acos`,
`atan(x)` et `atan(y x)` (l'angle du point (x, y), de −π à π), `log(x)` et
`log(x base)`, `exp`, `is_even`, `is_odd`, `gcd` et `lcm` (le PGCD et le
PPCM de deux nombres entiers), et la constante `pi`.

**Texte.** `len`, `upper`, `lower`, `capitalize` (le premier caractère en
majuscule, ou en casse de titre quand Unicode en donne une : `ǆ` donne `ǅ`,
`ß` donne `Ss`), `trim`, `pad_left(x largeur remplissage)` et `pad_right` (pour
aligner des colonnes ; le remplissage est une espace par défaut),
`split(texte)` (aux espaces) et `split(texte separateur)` (un séparateur
vide découpe en caractères), `join(liste separateur)`, `contains`,
`starts_with`, `ends_with`, `replace(texte ancien nouveau)`, `chars`,
`lines`, `repeat(x n)`, `char_code(c)` et `char(code)` (un caractère et son
numéro Unicode), `is_digit`, `is_letter` et `is_space` (le texte, non vide,
n'est-il fait que de tels caractères ?), `parse_int(texte)` et
`parse_float(texte)` (des Results ; les espaces autour du nombre et les `_`
sont acceptés), `parse_json(texte)` (un Result : les objets JSON deviennent
des enregistrements, les tableaux des listes, `null` `None` ; une erreur
donne la ligne et la colonne) et `to_json(valeur indentation)` (le texte
JSON d'une valeur, sur une ligne, ou un élément par ligne décalé de
`indentation` espaces, au plus 16), `trim_start` et `trim_end` (les espaces
et retours à la ligne d'un seul côté), `words(texte)` (lettres et chiffres,
avec `'`, `’` ou `-` à l'intérieur d'un mot : `"aujourd'hui"`,
`"peut-être"`), `equals_ignore_case(a b)` (majuscules et minuscules
comptent comme égales, `ß` comme `SS`), et
`format_number(x decimales langue)` (milliers séparés, `decimales`
décimales si elles sont données, au plus 100, arrondies comme `round` ;
`langue` vaut `"en"` par défaut : `1,234.5` ; `"fr"` : `1 234,5`, avec une
espace ordinaire ; `"de"`, `"es"`, `"it"`, `"nl"`, `"pt"` : `1.234,5` ;
`"fr-CA"` compte comme `"fr"`).

**Regex.** Une regex (expression régulière) est un texte qui décrit des
morceaux de texte. `matches(texte regex)` (le texte *entier*
correspond-il ?), `find_first(texte regex)` (une Option),
`find_all(texte regex)` (chaque correspondance, de gauche à droite, sans
chevauchement ; une correspondance vide juste après la précédente est
sautée), `captures(texte regex)` (une Option d'une liste : la
correspondance entière, puis le texte de chaque groupe, `""` pour un groupe
qui n'y a pas pris part), `captures_all`, `named_captures(texte regex)`
(une Option d'un enregistrement, un champ par groupe `(?<nom>...)` ; E023
sans groupe nommé), `split_by(texte regex)` (une correspondance vide ne
coupe jamais) et `replace_all(texte regex nouveau)` (`nouveau` est un
texte où `$1`, `$<nom>`, `$0` et `$$` tiennent lieu d'un groupe, d'un groupe
nommé, de la correspondance entière et d'un `$`, ou une fonction qui reçoit
chaque correspondance et doit renvoyer un texte). Une regex est faite de
caractères, de `.` (n'importe quel caractère sauf `\n`), de classes
`[abc]`, `[a-z]`, `[^...]` (un `]` juste après `[` ou `[^` et un `-` à un
bout sont eux-mêmes), de `\d` (0 à 9), `\w` (une lettre, accents compris,
un chiffre ou `_`), `\s` (une espace, une tabulation ou un retour à la
ligne), de leurs contraires `\D`, `\W`, `\S`, de `\b` et `\B` (au bord
d'un mot, ou non), de `^` et `$` (le début et la fin du texte), de `\n`,
`\t`, `\r`, d'une barre oblique inverse devant un signe pour le signe
lui-même (`\.`), d'alternatives `a|b`, de groupes `(...)`, `(?:...)` (sans
capture) et `(?<nom>...)` (ou `(?P<nom>...)`), des répétitions `*`, `+`,
`?`, `{n}`, `{n}` et `{n,m}` (n et m jusqu'à 1000), qui prennent autant
qu'elles peuvent, ou aussi peu avec un `?` après elles (`*?`), et de `(?i)`
au début, pour ignorer la casse. Les règles habituelles choisissent entre
plusieurs correspondances : la plus à gauche, puis la première
alternative, puis la répétition la plus longue. Une recherche prend un temps
proportionnel à la longueur du texte fois la taille de la regex, quelles
qu'elles soient : le moteur suit tous les chemins à la fois au lieu de les
essayer l'un après l'autre (pas de « retour arrière catastrophique »), et
les recherches de `find_all`, `split_by` et `replace_all` sautent les
chemins dont une recherche précédente a montré qu'ils ne mènent nulle part :
trouver toutes les correspondances lit le plus souvent le texte environ une
fois ; pour la répétition d'une partie qui peut correspondre à un texte vide,
comme `(a*)*`, il peut choisir une autre fin que d'autres moteurs. Dans un
texte Rythme, la barre oblique inverse s'écrit deux fois et les accolades
`\{` et `\}` : `"\\d\{4\}"` est la regex `\d{4}` ; un signe entre
crochets n'a pas besoin de barre oblique : `"[.]"`, `"[(]"`. Une erreur
dans une regex arrête le programme avec E026, qui la montre dans la regex ;
quand la regex est écrite dans l'appel, elle est trouvée avant de lancer le
programme, à sa place dans le code.

**Listes.** `map`, `filter`, `reject(liste f)` (les éléments pour lesquels
f est fausse), `fold(liste depart f)`, `scan(liste depart f)` (chaque
résultat intermédiaire de `fold`), `each`, `each_with_index(liste f)`
(appelle `f(x i)`), `sum` (et `sum(liste f)`, la somme des `f(x)`),
`product`, `first` et `last` (une Option ; `first(liste n)` et
`last(liste n)` donnent les n premiers ou derniers éléments), `get(x cle)`, `push(liste x)`,
`set_at(liste i x)`, `insert_at(liste i x)` et `remove_at(liste i)`
(les positions négatives partent de la fin), `reverse`, `sort`,
`sort_by(liste cle)` (stable), `unique`, `shuffle`, `slice(x debut fin)`,
`take`, `drop`, `take_while(x f)` et `drop_while(x f)`, `step_by(x n)`
(un élément sur n), `chunks(x n)` (des morceaux de n éléments) et
`windows(x n)` (chaque groupe de n éléments voisins), `zip`, `enumerate`,
`any`, `all`, `find`, `count` (et `count(liste)`, le nombre d'éléments),
`index_of`, `min_by(liste cle)` et
`max_by(liste cle)`, `flatten`, `flat_map`, `partition`,
`group_by(liste cle)` (un enregistrement dont les noms de champs sont les
clés sous forme de textes), `is_empty`. Beaucoup acceptent aussi des textes
(`first`, `last`, `get`, `reverse`, `slice`, `take`, `drop`,
`take_while`, `drop_while`, `step_by`, `chunks`, `windows`, `index_of`), des
enregistrements (`len`, `contains`, `get`, `is_empty`) ou des Options et des
Results (`map`).

**Enregistrements.** `keys`, `values`, `entries` (une liste de
`[nom valeur]`) et `from_entries` (l'inverse), `contains(enregistrement nom)`,
`put(enregistrement nom valeur)`, `remove(enregistrement nom)`,
`map_values(enregistrement f)`.

**Dictionnaires et ensembles.** `dict()`, `dict(paires)` et
`dict(enregistrement)`, `set()` et `set(liste)` les construisent (voir
[2.15](#215-dict-et-set)). Les fonctions des listes et des enregistrements
marchent aussi sur eux : `len`, `is_empty`, `get(dico clé)` (une Option),
`contains(x clé)` (une clé d'un dictionnaire, un élément
d'un ensemble), `put(dico clé valeur)`, `push(ensemble x)`,
`remove(x clé)` (une clé d'un dictionnaire, un élément d'un ensemble),
`keys(dico)`, `values(x)` (les valeurs d'un dictionnaire, ou les éléments
d'un ensemble, sous forme de liste), `entries(dico)` (une liste de
`[clé valeur]`), `map_values(dico f)`, `filter(dico f)` et `reject(dico f)`
(f reçoit chaque clé et sa valeur), `filter(ensemble f)`,
`reject(ensemble f)`, `each(dico f)` (f reçoit chaque clé et sa valeur),
`each(ensemble f)`, `map(ensemble f)` (l'ensemble des résultats). Puis `union(a b)` (deux ensembles, ou deux dictionnaires : pour
une clé des deux, la valeur de `b` l'emporte), `intersection(a b)` et
`difference(a b)` (pour des dictionnaires, les paires de `a` dont la clé
est, ou n'est pas, dans `b`) et `is_subset(a b)` (deux ensembles).
`to_json` écrit un dictionnaire dont les clés sont toutes des textes, ou
toutes des symboles, comme un objet JSON, et un ensemble comme un tableau ; `dict(parse_json(texte)?)`
lit un objet comme un dictionnaire. Les autres fonctions des listes ne les
prennent pas : `values(x)` ou `entries(x)` donnent d'abord une liste.

```rythme
a = set([1 2 3])
b = set([2 3 4])
print(union(a b) intersection(a b) difference(a b) is_subset(set([2]) a))
print(push(a 0) remove(a 2) contains(a 2) values(a) map(a fn(x) = x % 2))
prix = dict([["pomme" 3] ["poire" 5] ["figue" 9]])
print(filter(prix fn(nom p) = p < 6) map_values(prix fn(p) = p * 2))
print(union(prix dict([["figue" 1] ["kiwi" 4]])))
compte = fold(split("a b a c b a") dict() fn(d m) = put(d m unwrap_or(get(d m) 0) + 1))
print(compte entries(compte))
print(to_json(compte) to_json(set([1 2])) dict(unwrap(parse_json("\{\"x\": 1}"))))
```

```text
set(1 2 3 4) set(2 3) set(1) true
set(0 1 2 3) set(1 3) true [1 2 3] set(0 1)
dict("poire" => 5 "pomme" => 3) dict("figue" => 18 "poire" => 10 "pomme" => 6)
dict("figue" => 1 "kiwi" => 4 "poire" => 5 "pomme" => 3)
dict("a" => 3 "b" => 2 "c" => 1) [["a" 3] ["b" 2] ["c" 1]]
{"a": 3, "b": 2, "c": 1} [1, 2] dict("x" => 1)
```

**Option et Result.** `unwrap`, `unwrap_or(x defaut)`, `is_some`,
`is_none`, `is_ok`, `is_err`, `and_then(x f)` (une étape de plus qui peut
échouer : `f` donne une Option ou un Result), `ok_or(option erreur)` (une
Option transformée en Result, prête pour `?`), `map_err(result f)`, et les
constructeurs `Some`, `None`, `Ok`, `Err`.

**Fichiers.** `read_file(chemin)` (`Ok(texte)` ou `Err(message)`),
`read(source)` (pareil pour un fichier, et `http_get` pour une adresse web
`http://` ou `https://` : un seul mot pour tout endroit d'où vient un texte,
comme en REBOL),
`write_file(chemin valeur)` (écrit la forme affichée en remplaçant le
contenu : `Ok(())` ou `Err(message)`), `append_file(chemin valeur)` (ajoute
à la fin, en créant le fichier si besoin), `file_exists(chemin)` (un Bool,
pour un fichier ou un dossier), `file_info(chemin)` (`Ok({is_folder size})`,
la taille en octets, 0 pour un dossier), `list_folder(chemin)` (les noms
contenus dans un dossier, dans l'ordre alphabétique), `create_folder(chemin)`
(avec les dossiers manquants autour ; `Ok(())` aussi quand il existe déjà),
`delete_file(chemin)` (un fichier, jamais un dossier : aucune fonction ne
supprime un dossier). Les chemins relatifs
partent du dossier actuel. Chaque erreur est un `Err(message)` qui nomme le
chemin : `"fichier introuvable : notes.txt"`, `"dossier introuvable :
photos"`, `"permission refusée : ..."`, un fichier donné à la place d'un
dossier ou l'inverse, un chemin vide.

`copy_file(source cible)` copie un fichier, ou un dossier avec tout ce qu'il
contient, et `move_file(source cible)` le déplace ou lui donne un autre nom,
aussi d'un disque à un autre. Un fichier qui existe déjà au nouvel endroit est
remplacé, comme avec `write_file` ; un dossier ne va que vers un nouvel endroit
(`Err` s'il y en a déjà un). Quand un déplacement échoue, le fichier est
toujours où il était. Une copie garde les droits du fichier, un fichier remplacé
garde les siens. `find_files(dossier motif)` donne les chemins des fichiers
d'un dossier et de tous les dossiers à l'intérieur, dans l'ordre alphabétique :
dans le motif, `*` remplace n'importe quels caractères et `?` un seul
(`"*.txt"`) ; un motif avec `/` porte sur tout le chemin, où `**` remplace
n'importe quels dossiers (`"2024/**/*.jpg"`). Les liens vers des dossiers ne
sont pas suivis. `read_bytes(chemin)` et `write_bytes(chemin octets)` lisent et
écrivent n'importe quel fichier, une image par exemple, comme une liste de
nombres entiers de 0 à 255. `current_folder()` est le dossier où le programme a
été lancé, et `temp_folder()` crée un nouveau dossier vide, que vous seul
pouvez ouvrir, pour des fichiers temporaires.

```rythme
unwrap(write_file("notes.txt" "bonjour"))
unwrap(create_folder("copies/2024"))
print(copy_file("notes.txt" "copies/2024/notes.txt"))
print(move_file("notes.txt" "copies/premier.txt"))
print(file_exists("notes.txt") find_files("copies" "*.txt"))
print(copy_file("absent.txt" "copie.txt"))
print(write_bytes("data.bin" [82 121 0 255]) read_bytes("data.bin"))
```

```text
Ok(())
Ok(())
false Ok(["copies/2024/notes.txt" "copies/premier.txt"])
Err("fichier introuvable : absent.txt")
Ok(()) Ok([82 121 0 255])
```

`join_path(parties)` joint une liste de textes avec `/`, que Linux, macOS et
Windows comprennent tous (avec `\` quand les parties utilisent seulement
`\`, comme les chemins Windows) ; un séparateur à la fin d'une partie n'est
pas répété, et les parties vides sont ignorées. Seule la première partie
peut partir d'une racine (`/`, `\`, ou un lecteur comme `C:`) : une partie
comme `"/etc"` après une autre est l'erreur E023, pour qu'un chemin ne sorte
jamais de son dossier par surprise. `split_path(chemin)` coupe un chemin à
chaque `/` ou `\`, quel que soit le système ; la racine d'un chemin absolu
(`/`, `C:\`, `\\` pour un chemin réseau) est sa première partie, et
`join_path` remet les parties ensemble.

`options()` lit les mots de `args()` (ou `options(mots)`, la liste donnée)
dans un enregistrement, dans un Result. `--nom=valeur` donne le champ `nom`
avec le texte `valeur` ; `--nom` et `-n` donnent `true` ; un `-` dans un nom
devient `_` (`--dry-run` donne `dry_run`) ; les autres mots, dans l'ordre,
sont dans le champ `args`, comme tous les mots après `--`. Un nombre négatif
comme `-5` est un mot. Une option donnée deux fois, un nom qui ne commence
pas par une lettre, un mot comme `-abc` (plusieurs lettres après un seul
`-`) et `--args` donnent `Err(message)`. Une option qui peut manquer se lit
avec `get(opts "nom")` (une Option) ou se teste avec `contains(opts "nom")`.

Dans le playground, toutes les fonctions des fichiers et dossiers et
`input_lines` donnent `Err("`read_file` n'est pas disponible dans le
navigateur : ...")`, et `file_exists` vaut toujours `false`.

**Autres programmes.** `run(commande options)` lance un autre programme, attend
sa fin et donne `Ok(ce qu'il a écrit)`, sans le dernier retour à la ligne, ou
`Err(message)` : quand il ne peut pas démarrer (`programme introuvable : ...`),
ou quand il finit avec un autre code que 0 (le message donne le code et la fin
de ce qu'il a écrit sur sa sortie d'erreur).

- La commande est un **texte**, coupé à ses espaces (`run("git log -3")` ; des
  guillemets gardent entier un mot avec des espaces), ou une **liste**, le
  programme puis chaque argument tel quel
  (`run(["python3" "dessin.py" "mes donnees.csv"])`). Prenez une liste quand un
  argument vient d'ailleurs.
- **Aucun shell ne lit la commande** : `|`, `>`, `*`, `&&` et `$HOME` sont de
  simples textes, et `rythme check` le dit (W014). Quand il faut un shell,
  nommez-le : `run(["sh" "-c" "ls | wc -l"])`.
- Un **fichier** dont le nom finit par `.py`, `.go`, `.rs`, `.sh`, `.js`, `.rb`
  ou `.ry` est lancé avec son langage, qui doit être installé :
  `run("dessin.py")`. Un fichier Rust est compilé une fois, puis gardé dans le
  dossier de cache de l'utilisateur ; il est compilé à nouveau quand un de ses
  fichiers, ou une variable qu'il lit, change.
- Les options sont un enregistrement : `input` (le texte que le programme lit,
  vide sinon), `folder` (le dossier où il tourne), `env` (des variables à
  ajouter), `seconds` (après ce temps, le programme et ceux qu'il a lancés sont
  arrêtés, et le résultat est un `Err`) et `live: true` (il écrit directement à
  l'écran, et le résultat est `Ok("")`). Une option qui n'existe pas est E023.

`ask(commande valeur options)` parle avec un programme de n'importe quel
langage : elle envoie la valeur en JSON sur son entrée standard, et donne
`Ok(valeur)` à partir du JSON qu'il affiche, ou un `Err` qui montre ce qu'il a
affiché à la place. Les options sont `folder`, `env` et `seconds`. Avec ce
fichier `moyenne.py`, `ask("moyenne.py" [2 4 6])` donne `Ok(4.0)` :

```python
import json, sys
xs = json.load(sys.stdin)
print(json.dumps(sum(xs) / len(xs)))
```

`rythme help other_languages` montre le même programme en Go, Rust, Shell et
JavaScript, et comment ces langages lancent un programme Rythme. Ici, l'autre
programme est en Rythme, pour que l'exemple marche partout :

```rythme
unwrap(write_file("double.ry" "xs = unwrap(parse_json(input()))\nprint(to_json(map(xs fn(x) = x * 2)))"))
print(ask("double.ry" [1 2 3]))
print(run("double.ry" {input: "[10]" seconds: 30}))
print(run("programme_absent --help"))
```

```text
Ok([2 4 6])
Ok("[20]")
Err("programme introuvable : `programme_absent` (est-il installé sur cet ordinateur ?)")
```

Dans le playground et dans le bac à sable, `run` et `ask` donnent un `Err`.

**Dates et heures.** Une date est un enregistrement `{year month day}`,
avec `hour`, `minute` et `second` pour un moment de la journée (un champ
absent vaut 0), et `offset`, le nombre de minutes d'avance de l'heure sur
UTC, quand il est connu. Les années vont de 1 à 9999, dans le calendrier
grégorien (une année bissextile tous les 4 ans, sauf tous les 100 ans, sauf
tous les 400 ans). `now()` (la date et l'heure locales avec leur `offset` :
d'après le fuseau horaire du système sous Linux et macOS, du navigateur dans
le bac à sable, 0 (UTC) ailleurs), `today()` (`{year month day}`),
`parse_date(texte)` (un Result ; ISO 8601 : `"2024-02-29"`, puis si besoin
`T` ou une espace et une heure `13:05` ou `13:05:00`, une fraction de
seconde, ignorée, et `Z` ou un décalage `+01:00`, `+0100` ou `+01`),
`format_date(date)` (le retour en ISO 8601, avec l'heure et le décalage
quand la date en a), `is_date(valeur)`, `add_days(date n)` et
`add_seconds(date n)` (l'heure et le décalage restent ; `add_seconds` donne
toujours une heure), `days_between(a b)` (les jours entiers de a à b,
arrondis vers zéro) et `seconds_between(a b)` (les décalages comptent),
`day_of_week(date)` (de 1 pour lundi à 7 pour dimanche, comme en ISO 8601),
`days_in_month(annee mois)`, `is_leap_year(annee)`. Un enregistrement qui
n'est pas une date (un champ inconnu ou absent, un nombre hors limites, un
30 février) arrête ces fonctions avec E023, qui dit ce qui ne va pas. Un
décalage est un nombre fixe : il n'y a pas de règles d'heure d'été, donc un
jour après un moment, c'est la même heure le lendemain.

**CSV.** Les tableaux des tableurs, tels que la RFC 4180 les décrit.
`csv_parse(texte separateur)` donne `Ok(lignes)`, chaque ligne une liste de
textes ; `csv_records(texte separateur)` lit la première ligne comme les
noms des colonnes et donne `Ok(enregistrements)`, un enregistrement pour
chaque autre ligne, avec un champ pour chaque colonne, dans leur ordre ;
`csv_format(lignes separateur)` écrit des lignes (des listes de champs, ou
des enregistrements : une première ligne nomme alors leurs champs) en un
texte, chaque ligne terminée par `\n`. Le séparateur est `","` sauf s'il est
donné : `";"` pour les tableurs en français, `"\t"` pour les tabulations ;
un séparateur qui n'est pas un seul caractère, ou qui est un guillemet ou un
retour à la ligne, est E023. La lecture suit la RFC : un champ entre
guillemets peut contenir des séparateurs, des retours à la ligne et des
guillemets écrits deux fois (`"dit ""bonjour"""`) ; les lignes finissent par
`\n` ou `\r\n` (gardés tels quels entre guillemets) ; la dernière ligne peut
ne pas avoir de retour à la ligne ; les lignes vides sont sautées (une ligne
avec seulement `""` est une ligne d'un champ vide) ; les espaces sont
gardés ; la marque que certains programmes écrivent au début d'un fichier
(BOM) est sautée. `csv_parse` garde les lignes de longueurs différentes.
Chaque champ est un texte : `parse_int` et `parse_float` donnent des
nombres. Un texte qui n'est pas du CSV valide donne `Err(message)`, avec la
ligne et la colonne de l'erreur : un guillemet jamais fermé, un guillemet au
milieu d'un champ qui ne commence pas par un guillemet, autre chose qu'un
séparateur ou la fin de la ligne après un guillemet fermant ; `csv_records`
donne aussi `Err` pour deux colonnes du même nom et pour une ligne qui n'a
pas autant de champs que l'en-tête. L'écriture ne met un champ entre
guillemets que s'il en a besoin (le séparateur, un guillemet ou un retour à
la ligne à l'intérieur, ou une ligne d'un seul champ vide) ; un champ est un
texte, un nombre ou un Bool (écrits comme `print` les écrit ; une autre
valeur est E005) ; les enregistrements doivent tous avoir les champs du
premier (E023). Ainsi `csv_parse(csv_format(lignes))` redonne
`Ok(lignes)` pour des lignes de textes, et
`csv_records(csv_format(enregistrements))` redonne les enregistrements.

*Des enregistrements plutôt que des dictionnaires :* les enregistrements de
`csv_records` gardent l'ordre des colonnes (un dictionnaire range ses clés
dans l'ordre), s'affichent comme une ligne du tableau, se lisent avec
`l.nom` et marchent avec `keys`, `values`, `get` et `csv_format`, comme les
objets de `parse_json`. Une colonne dont le nom n'est pas un nom Rythme se
lit avec `get(l "prénom usuel")` (une Option) ; `dict(enreg)` fait un
dictionnaire d'un enregistrement quand il en faut un.

```rythme
notes = "nom;note;remarque\nAda;18,5;\"très bien; continue\"\nAlan;17;\"dit \"\"bonjour\"\"\"\n"
lignes = unwrap(csv_records(notes ";"))
print(lignes[0])
print(lignes |> map(fn(l) = unwrap(parse_float(replace(l.note "," ".")))))
print(csv_parse("a,\"b\nc\",d\r\ne,f,g"))
tableau = [["article" "prix"] ["pain" 1.5] ["confiture, maison" 4]]
print(write_file("prix.csv" csv_format(tableau)))
print(read_file("prix.csv") |> and_then(csv_parse))
print(read_file("prix.csv"))
print(trim_end(csv_format([{x: 1 y: "a;b"} {x: 2 y: "c"}] ";")))
print(csv_parse("a,b\nc,d\"e"))
print(csv_records("a,b\n1"))
```

```text
{nom: "Ada" note: "18,5" remarque: "très bien; continue"}
[18.5 17.0]
Ok([["a" "b\nc" "d"] ["e" "f" "g"]])
Ok(())
Ok([["article" "prix"] ["pain" "1.5"] ["confiture, maison" "4"]])
Ok("article,prix\npain,1.5\n\"confiture, maison\",4\n")
x;y
1;"a;b"
2;c
Err("ligne 2, colonne 4 : un guillemet au milieu d'un champ : mettez tout le champ entre guillemets, et écrivez deux fois chaque guillemet qu'il contient (\"écran 5\"\"\")")
Err("ligne 2 : 1 champ(s), mais l'en-tête a 2 colonne(s)")
```

Dans le bac à sable, `csv_parse`, `csv_records` et `csv_format` marchent
comme partout ; seuls les fichiers manquent (`read_file` donne un `Err`).

**Hasard et graines.** `random` et `shuffle` tirent d'autres valeurs à
chaque lancement. `random_seed(n)` (un nombre entier) fait dépendre les
tirages qui suivent de `n` seulement : après `random_seed(n)`, les mêmes
appels donnent les mêmes valeurs, dans le même ordre, à chaque lancement et
sur chaque système, avec la même version de Rythme (une autre version peut
tirer d'autres valeurs : la promesse vaut pour une version).
`rythme run --seed N fichier.ry` fait de même pour tout le lancement, comme
si le programme commençait par `random_seed(N)` ; il se donne avant le
fichier, puisque ce qui suit le fichier est pour le programme. Sans l'un ni
l'autre, rien ne change : chaque lancement part de l'horloge. Dans un test,
appelez `random_seed` au début, pour que ses tirages ne dépendent pas des
tests d'avant. Les générateurs des tests de propriétés (`check_all`,
`sample`) ont leur propre graine, `rythme test --seed N` (voir
[4.8](#48-tests)), que `random_seed` ne change pas.

```rythme
random_seed(2024)
des = map(1..10 fn(_) = random(1 6))
print(des)
random_seed(2024)
print(map(1..10 fn(_) = random(1 6)) == des shuffle(["Ada" "Alan" "Grace"]) random(["pile" "face"]))
```

```text
[6 4 6 1 2 1 1 4 6 1]
true ["Ada" "Grace" "Alan"] face
```

**Tests de propriétés.** `check_all(propriete generateur cas)`,
`sample(generateur n)`, et les générateurs `ints(min max)`,
`floats(min max)`, `texts(max_length)`, `bools()`,
`lists_of(generateur max_length)`, `one_of(liste)` et `records_of(champs)`
(voir [4.8](#48-tests)). Un générateur est un enregistrement comme
`{generator: "ints" min: 1 max: 6}` ; un générateur mal fait arrête
`check_all` et `sample` avec E023.

**Apprentissage automatique.** Les vecteurs sont des listes de nombres,
les matrices des listes de lignes de même longueur : les fonctions de cette
catégorie les prennent telles quelles et donnent de nouvelles listes,
toujours de Floats (les nombres entiers de toute taille comptent comme des
nombres). `dot`, `norm`, `vector_add`, `vector_sub` et `vector_mul` (nombre
par nombre, sur deux vecteurs ou deux matrices de même forme),
`vector_scale(x k)`, `zip_with(xs ys f)` (une fonction des listes :
n'importe quelle `f` sur les paires), `matmul(a b)` (une matrice par une
matrice, ou par un vecteur, ce qui donne un vecteur), `transpose`,
`zeros(n)` et `zeros(lignes colonnes)`, `ones`, `identity_matrix(n)`,
`shape` (la longueur à chaque niveau : `[2 3]` pour 2 lignes de 3
nombres) ; `sigmoid`, `tanh`, `relu`, `softmax` ; `stats(xs)` (un
enregistrement `{count mean median std_dev min max}` ; `stats(xs).std_dev`
est l'écart type), `variance` (de toute la population : divisée par n), `percentile(xs p)`
(p de 0 à 100, entre les deux nombres les plus proches en proportion, comme
les tableurs), `argmax`, `argmin` (la première position du plus grand ou du
plus petit nombre), `normalize` (de 0.0 pour le plus petit à 1.0 pour le
plus grand). Les noms `mean`, `median` et `average` sont laissés aux
programmes, qui les définissent souvent : `stats(xs).mean` et
`percentile(xs 50)` les donnent. `random_normal(moyenne ecart)`,
`random_choice_weighted(xs poids)` et `train_test_split(xs part)` (un
enregistrement `{train test}`, après un mélange) suivent `random_seed`
comme `random`.

`derivative(f x)` et `gradient(f xs)` calculent des pentes par
différences centrées, (f(x + h) − f(x − h)) / 2h avec
h = 0,00001 × max(1, |x|). La même formule avec 2h estime l'erreur de la
première, et seuls les chiffres qu'elle et l'arrondi des valeurs de f
laissent sûrs sont gardés : environ 9 chiffres significatifs pour une
fonction régulière, de sorte que `derivative(fn(x) = x * x 3)` vaut `6.0`
et `derivative(exp 1)` vaut `2.718281829`. Les pentes sont numériques, pas
symboliques : f est appelée quatre fois par nombre, et une erreur de f
(`sqrt` sous 0) est la sienne.

```rythme
w = [[1 2] [3 4]]
print(matmul(w [1 1]) transpose(w) shape(w))
print(stats([2 4 4 4 5 5 7 9]))
print(softmax([1 2 3]) |> map(fn(p) = round(p 2)) argmax([0.1 0.7 0.2]))
print(derivative(fn(x) = x ** 3 2) gradient(fn([x y]) = x * y [3 4]))
```

```text
[3.0 7.0] [[1.0 3.0] [2.0 4.0]] [2 2]
{count: 8 mean: 5.0 median: 4.5 std_dev: 2.0 min: 2.0 max: 9.0}
[0.09 0.24 0.67] 1
12.0 [4.0 3.0]
```

Deux valeurs de formes différentes arrêtent le programme avec E023, et le
message nomme les deux formes ; un élément qui n'est pas un nombre est E005,
avec sa position. Aucune valeur ne fait planter ces fonctions : les listes
vides ou irrégulières sont des erreurs avec un message, `nan` n'est jamais
choisi par `argmax` ni `argmin`, et les listes imbriquées sur plus de 64
niveaux sont refusées.

```rythme
vector_add([1 2 3] [[1 2] [3 4]])
```

```text
erreur[E023]: `vector_add` a besoin de deux valeurs de même forme, mais a reçu un vecteur de 3 nombre(s) et une matrice 2×2
 --> sample.ry:1:1
  |
1 | vector_add([1 2 3] [[1 2] [3 4]])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = aide: `shape(x)` donne la forme d'un vecteur ou d'une matrice : [3] ou [2 3]
  = en savoir plus : `rythme explain E023`
```

**Graphiques en texte.** `plot(ys)` dessine les nombres d'une liste aux
positions 0, 1, 2..., et `plot(xs ys)` les points (x, y), sur une grille de
50 colonnes et 11 lignes, avec la plus grande valeur, celle du milieu et la
plus petite sur l'axe vertical et les extrêmes de x en dessous ;
`histogram(xs barres)` compte combien de nombres tombent dans chacun des
`barres` intervalles de même largeur (10 sinon) et dessine une barre
horizontale pour chacun, en huitièmes de colonne. Les deux donnent un texte,
à afficher avec `print` : le même dans un terminal, le playground et un
test, les mêmes nombres donnant toujours le même dessin. Les nombres qui ne
sont pas finis sont laissés de côté ; une liste sans aucun nombre fini est
E023.

```rythme
heights = [1.52 1.60 1.63 1.68 1.70 1.71 1.75 1.80 1.66 1.72]
print(histogram(heights 4))
print(plot(map(0..20 fn(i) = 10 / (i + 1))))
```

```text
1.52 – 1.59 │██████████ 1
1.59 – 1.66 │██████████████████████████████ 3
1.66 – 1.73 │████████████████████████████████████████ 4
1.73 –  1.8 │████████████████████ 2
  10 ┤•
     │
     │
     │
     │
5.24 ┤  •
     │
     │     •
     │       •  •
     │            •  • •  • •
0.48 ┤                         • • •  • •  • •  • •  • •
     └──────────────────────────────────────────────────
      0                                               20
```

**Le web.** `http_get(url en_tetes)`, `http_post(url corps en_tetes)` et
`http_request(methode url options)`, pour les autres méthodes (`"PUT"`,
`"PATCH"`, `"DELETE"`...) avec les options `{headers body}`,
donnent `Ok(texte de la réponse)`, ou `Err(message)` quand il n'y a pas de
réseau, que l'adresse est fausse, que le serveur répond par un code d'erreur
(le message commence par lui : `le serveur a répondu 404 : ...`), qu'il ne
répond pas en 30 secondes (10 pour se connecter), ou que la connexion
sécurisée échoue. `en_tetes` est un enregistrement (ou un dictionnaire) de
textes, comme `{"content-type": "application/json"}` ; `corps` est un texte,
souvent fait avec `to_json`. Seules les adresses `http://` et `https://`
sont acceptées, redirections comprises. Les requêtes sont faites par le
programme curl, présent sous Windows 10 et après, macOS et la plupart des
systèmes Linux (sinon, un `Err` dit comment l'installer) : l'adresse, les
en-têtes et le corps lui sont donnés sur son entrée standard, jamais sur sa
ligne de commande, pour qu'une clé d'API reste hors de la liste des
processus (un corps très long passe par un fichier temporaire que vous seul
pouvez lire). Gardez aussi les clés hors du code : lisez-les avec `env`. Dans
le playground et dans le bac à sable, elles donnent un `Err`.

```rythme
print(http_get("ftp://example.com/data.csv"))
print(http_request("DELETE" "example.com/notes/3"))
```

```text
Err("une adresse web commence par http:// ou https://, pas \"ftp://example.com/data.csv\"")
Err("une adresse web commence par http:// ou https://, pas \"example.com/notes/3\"")
```

**Un serveur web.** `serve(port handler)` écoute sur `127.0.0.1:port` (une
adresse comme `"0.0.0.0:8080"` écoute aussi pour les autres ordinateurs) et
répond à chaque requête par ce que `handler` donne pour elle, une requête à
la fois, jusqu'à Ctrl-C. La requête est un enregistrement
`{method path query headers body}` : `path` est décodé (`%20` est une
espace), `query` et `headers` sont des dictionnaires de textes (les noms des
en-têtes en minuscules), `body` est le texte envoyé (`""` sans corps). La
réponse est un texte (statut 200) ou un enregistrement `{status headers body}`
dont les champs peuvent manquer (200, aucun en-tête, `""`) ; un
`content-type` qui n'est pas donné est deviné d'après le corps : du HTML
s'il commence par `<`, du JSON par `{` ou `[`, du texte sinon. Chaque requête
est écrite sur la sortie d'erreur (`GET /salut 200`). Une requête qui n'est
pas du HTTP/1.x valide reçoit une réponse 400 (408 trop lente, 411 sans
`content-length`, 413 un corps de plus de 10 Mo, 431 un en-tête de plus de
64 Ko, 505 une autre version) et le serveur continue ; une erreur dans
`handler`, ou une réponse de la mauvaise forme, répond 500, puis arrête le
programme avec son erreur. `serve` donne `Err(message)` quand il ne peut
pas écouter (le port est déjà pris). Il n'est pas disponible dans le
playground, ni avec `--sandbox`. `handler` est une fonction ordinaire, qu'un
test appelle sans aucun serveur :

```rythme
fn reponse(requete) =
  match requete.path
    "/" -> "Bonjour !"
    _ -> {status: 404 body: "Rien à {requete.path}"}
  end
print(reponse({method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}))
print(reponse({method: "GET" path: "/x" query: dict([]) headers: dict([]) body: ""}))
```

```text
Bonjour !
{status: 404 body: "Rien à /x"}
```

**Le terminal.** Pour des menus et des jeux. `style(texte styles)` donne le
texte avec une couleur ou un style (`:red`, ou une liste comme
`[:bold :green]` ; couleurs `:black :red :green :yellow :blue :magenta :cyan
:white :gray`, fonds `:on_red`... et styles `:bold :dim :italic :underline
:reverse`). `clear_screen()`, `move_cursor(ligne colonne)` (comptées à
partir de 0 depuis le coin en haut à gauche), `hide_cursor()` et
`show_cursor()` écrivent leurs codes d'échappement ; `draw_screen(lignes)` écrit
une image entière d'un coup, depuis le coin en haut à gauche, chaque ligne
et le reste de l'écran effacés, sans clignotement. `terminal_size()` donne
`Ok({columns rows})`. `read_key()` attend une touche et la donne aussitôt,
sans Entrée et sans écho : `Ok(touche)`, où une touche est un texte pour un
caractère (`"a"`, `"é"`) et un symbole pour les autres (`:up :down :left
:right :enter :escape :backspace :tab :delete :insert :home :end :page_up
:page_down`, `:f1` à `:f12`, `:ctrl_a` à `:ctrl_z`). `read_key_timeout(ms)`
attend au plus `ms` millisecondes : `Ok(Some(touche))` ou `Ok(None)`, pour
un jeu qui continue entre les touches. Dès la première touche lue, le
terminal reste en mode brut ; `input` et `input_lines` le remettent comme
avant, comme la fin du programme et Ctrl-C (qui arrête toujours le
programme), qui montrent aussi le curseur à nouveau. Quand la sortie n'est
pas un terminal (un fichier, un autre programme, les tests, le playground),
`style` donne le texte tel quel, `clear_screen`, `move_cursor`,
`hide_cursor` et `show_cursor` n'écrivent rien, `draw_screen` affiche ses lignes,
et `terminal_size`, `read_key` et `read_key_timeout` donnent `Err(message)`.
`NO_COLOR` enlève les couleurs, `CLICOLOR_FORCE=1` les garde dans un
fichier ou un tube. L'exemple `snake` est un jeu entier.

```rythme
print(style("Perdu" [:bold :red]))
draw_screen(["+--+" "|@ |" "+--+"])
print(terminal_size())
```

```text
Perdu
+--+
|@ |
+--+
Err("la sortie du programme n'est pas un terminal (mais un fichier, un autre programme ou un test), elle n'a donc pas de taille")
```

**Encore de la bibliothèque.** Des fonctions qu'élèves et professionnels
attendent de Ruby, Python et Elixir, ajoutées après la 1.0 (l'inventaire qui
les a choisies est [`stdlib-audit.md`](stdlib-audit.md), en anglais) :

- texte : `center(x largeur remplissage)`, `format(valeur spec)` (les
  spécifications de format de Python :
  `[[remplissage]alignement][signe][#][0][largeur][,|_][.précision][type]`,
  avec les types `d`, `b`, `o`, `x`, `X`, `c`, `e`, `f`, `g`, `%` et `s` ;
  une spécification fausse est E023), `replace_first`,
  `occurrences(x élément)` (dans une liste, ou des morceaux d'un texte qui
  ne se chevauchent pas), `last_index_of`, `remove_prefix` et
  `remove_suffix`, `capitalize_words`, `snake_case`, `camel_case` et
  `kebab_case` (ils lisent les noms écrits dans chacun de ces styles),
  `swap_case`, `is_upper` et `is_lower`, `bytes` (UTF-8), `split_once` (une
  Option de `[avant après]`), `word_wrap(texte largeur)`, `edit_distance`
  (Levenshtein), `inspect(valeur)` (la forme de code d'une valeur, en texte)
  et `print_error(valeurs...)` (comme `print`, sur la sortie d'erreur) ;
- nombres : `constrain(x bas haut)` (le `clamp` de Ruby, pour toutes les
  valeurs comparables), `divmod(a b)` (`[a // b a % b]`),
  `binomial(n k)` (exact), `digits(n base)` (le plus significatif en
  premier), `to_base(n base)` et `from_base(texte base)` (bases 2 à 36,
  nombres de toute taille ; un Result), `is_nan`, `is_finite` ;
- listes : `find_index`, `update_at(liste i f)`, `rotate_by(x n)`,
  `intersperse`, `interleave`, `tally` (un dictionnaire de comptes ;
  `tally(map(xs f))` compte selon une clé), `most_common(liste n)`,
  `unique_by`, `sort_by_desc` (stable), `chunk_by` (des suites de voisins de même clé),
  `split_at`, `combinations`, `permutations`, `cartesian_product` (au plus
  10 millions d'éléments en tout, sinon E023), `unzip`,
  `iterate(départ n f)`, `unfold(départ f)` (f donne
  `Some([valeur suivant])` ou `None`) et `filter_map` ; `zip` prend deux
  listes ou plus ;
- enregistrements et dictionnaires : `dig(x chemin)` (une Option, à travers
  des enregistrements, dictionnaires et listes imbriqués),
  `merge_with(a b f)`, `invert`, `select_keys` et `reject_keys`,
  `map_keys`, `update(x clé défaut f)` ; ensembles :
  `symmetric_difference`, `is_disjoint` ;
- Option et Result : `unwrap_or_else(x f)` (f ne reçoit rien pour `None`,
  l'erreur pour `Err(e)`), `expect(x message)` (E013 avec le message),
  `all_ok(liste)` (une liste de Results faite un seul Result) ;
- dates : `add_months` (le jour reste dans le mois), `day_of_year`, et des
  motifs pour `format_date(date motif)` et `parse_date(texte motif)` :
  `%Y`, `%m`, `%d`, `%H`, `%M`, `%S`, `%y`, `%B`/`%b` et `%A`/`%a` (noms en
  anglais, quelle que soit la langue des messages), `%I` et `%p`, `%j`, `%z`
  et `%%` ;
- le web et les statistiques : `base64_encode`, `base64_decode`,
  `url_encode`, `url_decode` (le décodage donne un Result),
  `linspace(début fin n)`, `correlation` et `covariance`.

```rythme
print(format(3.14159 ".2f") format(1234567 ",") format(42 ">6") format(255 "#x") format(0.256 ".1%"))
print(center("menu" 10 "*") replace_first("a-b-c" "-" "+") occurrences("banana" "an") split_once("key=value" "="))
print(snake_case("HTTPServer") camel_case("user name") kebab_case("Hello World") capitalize_words("ada lovelace"))
print(to_base(255 2) from_base("ff" 16) digits(2024) divmod(17 5) binomial(52 5) constrain(15 0 10))
```

```text
3.14 1,234,567     42 0xff 25.6%
***menu*** a+b-c 2 Some(["key" "value"])
http_server userName hello-world Ada Lovelace
11111111 Ok(255) [2 0 2 4] [3 2] 2598960 10
```

```rythme
tokens = split("the cat and the dog and the bird")
print(tally(tokens) most_common(tokens 2))
print(reverse(sort([3 1 2])) sort_by_desc(tokens len) |> take(2) find_index(tokens fn(w) = len(w) > 3))
print(combinations([1 2 3] 2) cartesian_product([1 2] ["a" "b"]))
print(chunk_by([1 1 2 3 3] fn(x) = x) split_at([1 2 3 4] 1) rotate_by([1 2 3] 1) unzip([[1 "a"] [2 "b"]]))
print(iterate(1 6 fn(x) = x * 2) unfold(10 fn(n) = if n == 0 then None else Some([n n // 2])))
print(["1" "x" "3"] |> filter_map(fn(t) = if is_digit(t) then Some(int(t)) else None))
```

```text
dict("and" => 2 "bird" => 1 "cat" => 1 "dog" => 1 "the" => 3) [["the" 3] ["and" 2]]
[3 2 1] ["bird" "the"] Some(7)
[[1 2] [1 3] [2 3]] [[1 "a"] [1 "b"] [2 "a"] [2 "b"]]
[[1 1] [2] [3 3]] [[1] [2 3 4]] [2 3 1] [[1 2] ["a" "b"]]
[1 2 4 8 16 32] [10 5 2 1]
[1 3]
```

```rythme
data = {user: {name: "Ada" langs: ["fr" "en"]}}
print(dig(data ["user" "langs" 1]) dig(data ["user" "age"]))
counts = fold(["a" "b" "a"] {} fn(c w) = update(c w 1 fn(n) = n + 1))
print(counts merge_with(counts {a: 10 c: 1} fn(x y) = x + y) invert(counts))
print(select_keys({a: 1 b: 2} ["a"]) map_keys({a: 1} upper))
print(all_ok(map(["1" "2"] parse_int)) all_ok(map(["1" "x"] parse_int)) unwrap_or_else(None fn() = 0))
d = {year: 2024 month: 1 day: 31}
print(add_months(d 1) day_of_year(d) format_date(d "%A %d %B %Y") parse_date("29/02/2024" "%d/%m/%Y"))
print(base64_encode("Hi!") url_encode("a b&c") url_decode("caf%C3%A9"))
```

```text
Some("en") None
{a: 2 b: 1} {a: 12 b: 1 c: 1} dict(1 => "b" 2 => "a")
{a: 1} {A: 1}
Ok([1 2]) Err("\"x\" n'est pas un nombre entier") 0
{year: 2024 month: 2 day: 29} 31 Wednesday 31 January 2024 Ok({year: 2024 month: 2 day: 29})
SGkh a%20b%26c Ok("café")
```

**Ce que JavaScript a aussi.** Des fonctions que les développeurs JavaScript
trouvent dans `Math`, `Array`, `URL`, `URLSearchParams` et `crypto`, ajoutées
après la 1.0 ([`javascript.md`](javascript.md) passe en revue toute sa
bibliothèque standard, et `rythme help javascript` la résume) :

- nombres : `cbrt` (les nombres négatifs aussi), `hypot(x y)` (sans
  dépassement), `sinh`, `cosh`, `asinh`, `acosh` et `atanh` (hors de leur
  domaine, E023 comme `asin`) ;
- listes : `find_last` et `find_last_index` (des Options, comme `find` et
  `find_index`) ;
- temps : `sleep(secondes)` attend, puis le programme continue ;
- le web : `parse_url(texte)` donne `Ok({scheme, user, password, host, port,
  path, query, fragment})` (des textes tels qu'ils sont écrits, vides quand
  ils manquent, et `port` une Option) ou `Err(message)` ; `parse_query(texte)`
  lit une requête en un dictionnaire de textes décodés et n'échoue jamais ;
  `format_query(x)` écrit un enregistrement ou un dictionnaire comme une
  requête, une liste donnant son nom une fois par élément ; `sha256(texte)`
  est l'empreinte en hexadécimal, et `uuid()` un identifiant au hasard
  (version 4) fait des nombres de `random`, si bien que `random_seed` le rend
  reproductible : il n'est pas fait pour les secrets.

```rythme
print(cbrt(-27) hypot(3 4) round(atanh(0.5) 6) find_last([1 4 6 7] is_even) find_last_index([1 4 6 7] is_even))
match parse_url("https://example.com/search?q=caf%C3%A9&page=2#results")
  Ok(u) -> print(u.host u.port u.path parse_query(u.query) u.fragment)
  Err(e) -> print(e)
end
print(format_query({q: "café" page: 3}) slice(sha256("") 0 8) len(uuid()))
```

```text
-3.0 5.0 0.549306 Some(6) Some(2)
example.com None /search dict("page" => "2" "q" => "café") results
q=caf%C3%A9&page=3 e3b0c442 36
```

**Fenêtres : dessins, jeux et applications.** Un programme avec une
fenêtre s'écrit comme les autres, avec des valeurs et des fonctions, dans le
style d'Elm : un premier état, une fonction qui donne l'état suivant pour
chaque événement, et une fonction qui donne ce qu'il faut montrer. Nommez-la
`etape` (ou autrement qu'`update`, la fonction des dictionnaires).
`rythme help window` le résume, et
[`examples/window/`](../examples/window) contient un jeu et une application.

- `play(reglages init etape dessin)` ouvre une fenêtre et montre
  `dessin(etat)`, une liste de formes (les listes de formes peuvent
  s'imbriquer ; les dernières sont dessinées par-dessus), à chaque image.
  `etape(etat evenement)` reçoit `{tick: secondes keys: [...]}` à chaque
  image (avec les touches tenues enfoncées), `{key: "a"}` ou `{key: :left}`
  quand une touche est appuyée, `{key_up: k}`, `{click: {x y}}`,
  `{release: {x y}}` et `{move: {x y}}`. Les réglages sont
  `{width height title fps background}` (640 × 480 et 60 images par seconde
  par défaut).
- `app(reglages init etape vue)` ouvre une application de bureau :
  `vue(etat)` donne ses widgets, placés et dessinés par Rythme :
  `label(texte)`, `button(texte message)`, `text_field(valeur on_change
  on_enter)` (le message `on_change(nouveau texte)` à chaque touche, souvent
  un constructeur), `checkbox(texte coche message)`, `list_box(elements
  choisi on_select)` (le message `on_select(position)`), `row(widgets)` et
  `column(widgets)` (une liste de widgets est aussi une colonne). Un clic sur
  un widget, ou une touche dans le champ de texte qui a le clavier (Tab passe
  au suivant), envoie son message à `etape`.
- Les deux finissent par `Ok(dernier état)` quand la fenêtre est fermée ou
  que `etape` donne `:quit`, et par `Err(message)` quand aucune fenêtre ne
  peut s'ouvrir (pas d'écran, `--sandbox`, le playground, ou une version
  construite sans la fonctionnalité Cargo `window`).
- Les formes sont des enregistrements, faits par `rect(x y largeur hauteur
  couleur)`, `circle(x y rayon couleur)`, `line(x1 y1 x2 y2 couleur)`,
  `polygon(points couleur)` et `text_at(x y texte couleur taille)` (une
  police de 8 × 8 pixels intégrée à Rythme, agrandie ; accents des langues
  latines compris). `{..forme fill: false thickness: 3}` dessine un contour.
  Une couleur est un nom (`:red`, `:light_blue`, `:transparent`... : une
  couleur fausse donne la liste), un texte `"#ff8800"` ou `"#ff880080"`, ou
  un enregistrement `{r g b}`, avec `a` pour l'opacité.
- Sans fenêtre : avec `events: [...]` dans les réglages (`:tick` pour une
  image), `play` et `app` rejouent ces événements et donnent
  `Ok(dernier état)`, ce qui permet de tester un jeu ou une application.
  `render(largeur hauteur image)` dessine des formes, ou des widgets, dans
  une image `{width height pixels checksum}` ; `pixel(image x y)` donne la
  couleur d'un pixel, `save_png(image chemin)` écrit un fichier PNG, et
  `RYTHME_SCREENSHOT=image.png rythme jeu.ry` écrit la première image de
  `play` ou d'`app` sans ouvrir de fenêtre.
- Ces fonctions sont arrivées après la 1.0, avec des mots courants : un
  programme peut donner leurs noms (`label`, `row`, `line`, `play`...) à
  quelque chose à lui sans avertissement, et sa définition l'emporte.

![Pong, l'exemple examples/window/pong.ry](images/pong.png)
![Une liste de tâches, l'exemple examples/window/todo.ry](images/todo.png)

Le test d'une application et d'un jeu, et une image vérifiée pixel par
pixel :

```rythme
type Msg = Plus | Moins
fn etape(n message) = match message
  Plus -> n + 1
  Moins -> n - 1
end
fn vue(n) = [label("Compte : {n}") row([button("+" Plus) button("-" Moins)])]
# Les boutons de la ligne vont de y = 50 à 82 ; `+` de x = 16 à 60, `-` à partir de 70.
print(app({events: [{click: {x: 20 y: 60}} {click: {x: 20 y: 60}} {click: {x: 80 y: 60}}]} 0 etape vue))
fn chute(balle evenement) = match evenement
  {key: :escape} -> :quit
  {tick} -> {..balle y: balle.y + 100 * tick}
  _ -> balle
end
fn dessin(balle) = [rect(0 0 200 200 :navy) circle(100 balle.y 10 :yellow)]
print(play({width: 200 height: 200 events: [{tick: 0.5} :tick {key: :escape} :tick]} {y: 0.0} chute dessin))
image = render(200 200 dessin({y: 50}))
print(pixel(image 100 50) pixel(image 5 5) len(image.pixels))
```

```text
Ok(1)
Ok({y: 51.666666666666664})
Some("#fdd835") Some("#000080") 40000
```

**Noms retirés dans Rythme 2.0.** Jusqu'à Rythme 1.2, certaines fonctions
avaient un second nom, celui que Ruby ou REBOL leur donne (`upcase` pour
`upper`, `probe` pour `debug`). Rythme 2.0 garde un seul nom pour chaque
fonction : un programme qui utilise encore l'un de ces noms reçoit une
erreur qui nomme la fonction à utiliser (E003, ou E010 après une valeur), et
`rythme fix` l'écrit partout, sans risque, puisque chacun était exactement
cette fonction. Un programme peut donner ces noms à ses propres choses,
comme n'importe quel autre nom. `rythme help ruby` et `rythme help rebol`
montrent le reste de ce qui est pareil et de ce qui s'écrit autrement.

| Nom Ruby | Écrire | Nom Ruby | Écrire |
|---|---|---|---|
| `puts` | `print` | `clamp` | `constrain` |
| `to_s` | `text` | `swapcase` | `swap_case` |
| `to_i` | `int` | `ljust` | `pad_right` |
| `to_f` | `float` | `rjust` | `pad_left` |
| `even?` | `is_even` | `ord` | `char_code` |
| `odd?` | `is_odd` | `chr` | `char` |
| `length` | `len` | `delete_prefix` | `remove_prefix` |
| `size` | `len` | `delete_suffix` | `remove_suffix` |
| `upcase` | `upper` | `rindex` | `last_index_of` |
| `downcase` | `lower` | `positive?` | `x > 0` |
| `strip` | `trim` | `negative?` | `x < 0` |
| `include?` | `contains` | `zero?` | `x == 0` |
| `start_with?` | `starts_with` | `nan?` | `is_nan` |
| `end_with?` | `ends_with` | `finite?` | `is_finite` |
| `select` | `filter` | `detect` | `find` |
| `reduce` | `fold` | `collect` | `map` |
| `inject` | `fold` | `rotate` | `rotate_by` |
| `uniq` | `unique` | `combination` | `combinations` |
| `each_slice` | `chunks` | `permutation` | `permutations` |
| `each_cons` | `windows` | `transform_values` | `map_values` |
| `any?` | `any` | `transform_keys` | `map_keys` |
| `all?` | `all` | `each_pair` | `each` |
| `empty?` | `is_empty` | `to_h` | `dict` |
| `key?` | `contains` | `subset?` | `is_subset` |
| `lstrip` | `trim_start` | `disjoint?` | `is_disjoint` |
| `rstrip` | `trim_end` | `warn` | `print_error` |
| `casecmp?` | `equals_ignore_case` |  |  |

| Nom REBOL | Écrire | Nom REBOL | Écrire |
|---|---|---|---|
| `probe` | `debug` | `none?` | `is_none` |
| `found?` | `is_some` | `write` | `write_file` |
| `form` | `text` | `exists?` | `file_exists` |
| `mold` | `inspect` | `info?` | `file_info` |
| `rejoin` | `join` | `delete` | `delete_file` |
| `length?` | `len` | `make_dir` | `create_folder` |
| `uppercase` | `upper` | `enbase` | `base64_encode` |
| `lowercase` | `lower` | `debase` | `base64_decode` |
| `foreach` | `each` | `dehex` | `url_decode` |
| `map_each` | `map` | `wait` | `sleep` |
| `remove_each` | `reject` | `quit` | `exit` |

Les fonctions qui faisaient ce qu'une autre façon fait déjà ont été retirées aussi
(`rythme fix` écrit le nouveau code quand la forme de l'appel le rend exact) :

| Retiré | Écrire |
|---|---|
| `each_with_index` | `for [i x] in enumerate(xs) do ... end` |
| `has` | `contains` |
| `rest` | `drop(xs 1)` |
| `is_positive` | `x > 0` |
| `is_negative` | `x < 0` |
| `is_zero` | `x == 0` |
| `sort_desc` | `reverse(sort(xs))` |
| `count_by` | `tally(map(xs f))` |
| `std_dev` | `stats(xs).std_dev` |

Le code Ruby change aussi de forme : un appel de méthode devient un appel
ou une étape de `|>` ([3.6](#36-enchaînements-)), et un bloc une fonction
anonyme donnée entre les parenthèses
([3.14](#314-fonctions-données-aux-appels)) : `mots.uniq.size` vaut
`mots |> unique |> len`, et `mots.select { |w| w.size > 3 }` vaut
`filter(mots fn(w) = len(w) > 3)`.

```rythme
fruits = ["poire" "figue" "banane" "figue"]
print(fruits |> unique |> len)
print(filter(fruits fn(w) = len(w) > 5) reject(fruits fn(w) = contains(w "a")))
print(first(fruits 2) last(fruits 1) count(fruits) sum(fruits fn(w) = len(w)))
print(fold([1 2 3] 0 fn(acc x) = acc + x) sort_by([3 1 2] fn(x) = -x))
```

```text
3
["banane"] ["poire" "figue" "figue"]
["poire" "figue"] ["figue"] 4 21
6 [3 2 1]
```

```rythme
nombres = [3 1 4 1 5 9 2 6]
print(map(nombres fn(x) = x * 2))
print(filter(nombres is_even) fold(nombres 0 fn(acc x) = acc + x) sum(nombres))
print(sort(nombres) unique(nombres) sort_by(["poire" "figue" "banane"] len))
print(first(nombres) last([]) get([3 1 4] -1) take(nombres 3) drop(nombres 6))
print(find(nombres fn(x) = x > 4) any(nombres fn(x) = x > 8) count(nombres is_odd))
print(zip([1 2] ["a" "b"]) enumerate(["x" "y"]) group_by(["ane" "bec" "abeille"] fn(m) = m[0]))
print(split("a,b,c" ",") join(["a" "b"] "-") upper("été") replace("2024" "4" "5"))
print(len("été") chars("hé") trim("  salut  ") contains("bonjour" "jour") starts_with("rythme" "ry"))
print(parse_int("42") parse_int("4x") int("42") float("2.5") text(3.0))
print(abs(-3) min(3 1 2) max([4 8]) round(3.14159 2) floor(2.7) sqrt(16) 2 |> pow(10))
print(keys({a: 1 b: 2}) put({a: 1} "b" 2) remove({a: 1 b: 2} "a") contains({a: 1} "a"))
print(unwrap_or(get([] 0) "défaut") map(Some(2) fn(x) = x + 1) is_ok(Err("non")))
```

```text
[6 2 8 2 10 18 4 12]
[4 2 6] 31 31
[1 1 2 3 4 5 6 9] [3 1 4 5 9 2 6] ["poire" "figue" "banane"]
Some(3) None Some(4) [3 1 4] [2 6]
Some(5) true 5
[[1 "a"] [2 "b"]] [[0 "x"] [1 "y"]] {a: ["ane" "abeille"] b: ["bec"]}
["a" "b" "c"] a-b ÉTÉ 2025
3 ["h" "é"] salut true true
Ok(42) Err("\"4x\" n'est pas un nombre entier") 42 2.5 3.0
3 1 8 3.14 2 4.0 1024
["a" "b"] {a: 1 b: 2} {b: 2} true
défaut Some(3) false
```

```rythme
print(gcd(12 18) lcm(4 6) atan(-1 1) text(3.14159 2) text(5 2))
print(capitalize("élise") pad_left("7" 3 "0") pad_right("ab" 4 ".") char_code("A") char(66))
print(is_digit("42") is_letter("été") is_space(" \n") take_while("42 cm" is_digit))
print(scan([1 2 3] 0 fn(total x) = total + x) set_at([1 2 3] 0 9) insert_at([1 2] 1 7) remove_at([1 2 3] -1))
print(drop_while([1 3 4 5] is_odd) 0..10 |> step_by(5) chunks([1 2 3 4 5] 2) windows([1 2 3] 2))
personnes = [{nom: "Ada" age: 36} {nom: "Alan" age: 41}]
print(min_by(["ccc" "a" "bb"] len) max_by(personnes fn(p) = p.age).nom)
print(from_entries([["a" 1] ["b" 2]]) map_values({a: 1 b: 2} fn(x) = x * 10))
print(parse_int("42") |> and_then(fn(n) = if n > 0 then Ok(n) else Err("pas positif")))
print(ok_or(None "absent") map_err(Err("introuvable") fn(e) = "config : {e}"))
print(parse_json("[1, 2.5, null, \{\"ok\": true\}]") to_json({nom: "Ada" etiquettes: ["x"] age: None}))
```

```text
6 12 -0.7853981633974483 3.14 5.00
Élise 007 ab.. 65 B
true true true 42
[1 3 6] [9 2 3] [1 7 2] [1 2]
[4 5] [0 5 10] [[1 2] [3 4] [5]] [[1 2] [2 3]]
a Alan
{a: 1 b: 2} {a: 10 b: 20}
Ok(42)
Err("absent") Err("config : introuvable")
Ok([1 2.5 None {ok: true}]) {"nom": "Ada", "etiquettes": ["x"], "age": null}
```

Un nom venu d'un autre langage et une valeur de la mauvaise sorte reçoivent
une indication, ici avant que le programme ne s'exécute :

```rythme
mot = "bonjour"
print(charCodeAt(mot[0]))
print(map(mot upper))
```

```text
erreur[E003]: nom inconnu `charCodeAt`
 --> 62-indices.ry:2:7
  |
2 | print(charCodeAt(mot[0]))
  |       ^^^^^^^^^^ non défini
  |
  = aide: en Rythme, cela s'appelle `char_code`
  = en savoir plus : `rythme explain E003`

erreur[E005]: `map` attend une liste, un ensemble, une Option ou un Result comme argument 1, mais a reçu une valeur de type Text
 --> 62-indices.ry:3:11
  |
3 | print(map(mot upper))
  |           ^^^ mauvaise sorte de valeur
  |
  = aide: utilisation : `map(list f)`
  = aide: un texte n'est pas une liste : `chars(texte)` donne la liste de ses caractères
  = en savoir plus : `rythme explain E005`
```

```rythme
fn ecrire_puis_lire(chemin)
  write_file(chemin "ligne 1\nligne 2")?
  contenu = read_file(chemin)?
  Ok(lines(contenu))
end
print(ecrire_puis_lire("notes.txt"))
print(read_file("absent.txt"))
print(file_exists("notes.txt") args())
```

`rythme 61-fichiers.ry Ada 36` :

```text
Ok(["ligne 1" "ligne 2"])
Err("fichier introuvable : absent.txt")
true ["Ada" "36"]
```

```rythme
fn sauvegarder(nom)
  create_folder(join_path(["sauvegarde" "2024"]))?
  write_file(join_path(["sauvegarde" "2024" nom]) "gardé")?
  list_folder("sauvegarde/2024")
end
print(sauvegarder("notes.txt"))
print(file_info("sauvegarde/2024/notes.txt") file_info("sauvegarde"))
print(delete_file("sauvegarde/2024/notes.txt") delete_file("sauvegarde"))
print(split_path("C:\\Users\\ada\\notes.txt") split_path("/home/ada/") |> join_path)
print(options(["--dry-run" "--nom=Ada" "notes.txt"]))
print(options(["-abc"]))
print(input_lines())
```

```text
Ok(["notes.txt"])
Ok({is_folder: false size: 6}) Ok({is_folder: true size: 0})
Ok(()) Err("sauvegarde est un dossier : `delete_file` supprime seulement des fichiers, jamais des dossiers")
["C:\\" "Users" "ada" "notes.txt"] /home/ada
Ok({args: ["notes.txt"] dry_run: true nom: "Ada"})
Err("`-abc` n'est pas une option que Rythme comprend : écrivez `--abc` pour un nom long, ou `-a -b` pour plusieurs options d'une lettre")
Ok([])
```

```rythme
depart = unwrap(parse_date("2024-02-28T22:30:00+01:00"))
print(depart)
print(add_days(depart 1) |> format_date add_seconds(depart 5400) |> format_date)
print(days_between({year: 2024 month: 1 day: 1} {year: 2025 month: 1 day: 1}) days_in_month(2023 2) is_leap_year(1900))
print(day_of_week({year: 2024 month: 2 day: 29}) seconds_between(depart {year: 2024 month: 2 day: 28 hour: 21 minute: 30 offset: 0}))
print(parse_date("2023-02-29"))
```

```text
{year: 2024 month: 2 day: 28 hour: 22 minute: 30 second: 0 offset: 60}
2024-02-29T22:30:00+01:00 2024-02-29T00:00:00+01:00
366 28 false
4 0
Err("\"2023-02-29\" n'est pas une date valide : le jour doit aller de 1 à 28 en février 2023, pas 29 (2023 n'est pas une année bissextile)")
```

Une date qui n'existe pas est expliquée :

```rythme
echeance = {year: 2023 month: 2 day: 29}
print(add_days(echeance 7))
```

```text
erreur[E023]: `add_days` a besoin d'une date valide : le jour doit aller de 1 à 28 en février 2023, pas 29 (2023 n'est pas une année bissextile)
 --> 65-dates.ry:2:7
  |
2 | print(add_days(echeance 7))
  |       ^^^^^^^^^^^^^^^^^^^^ pas une date valide
  |
  = aide: une date est un enregistrement comme `{year: 2024 month: 2 day: 29}`, avec `hour`, `minute`, `second` et `offset` (minutes d'avance sur UTC) si besoin
  = en savoir plus : `rythme explain E023`
```

Chercher et découper avec des regex, et des nombres écrits pour les humains :

```rythme
journal = "2024-02-29 ERROR disk full\n2024-03-01 INFO ok\n2024-03-02 ERROR fan"
errors = lines(journal) |> filter(fn(line) = matches(line ".* ERROR .*"))
print(errors |> map(fn(line) = unwrap(find_first(line "[0-9-]+"))))
print(find_all("3 cats, 12 dogs and 1 fish" "\\d+") split_by("a, b;c" "[,;] *"))
print(captures("v2.14" "v(\\d+)\\.(\\d+)") named_captures("2024-02" "(?<year>\\d+)-(?<month>\\d+)"))
print(replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1") replace_all("hello world" "\\b\\w" upper))
print(matches("AB-12" "[A-Z]\{2\}-[0-9]+") matches("ab-12" "(?i)[A-Z]\{2\}-[0-9]+") find_all("x<b>y</b>" "<.+?>"))
print(format_number(1234567.891 2) format_number(1234567.891 2 "fr") format_number(-42000) pad_left(format_number(3.5 2) 8))
print(words("Hello, world! It's well-known.") trim_start("  hi  ") trim_end("  hi  ") equals_ignore_case("Été" "ÉTÉ"))
```

```text
["2024-02-29" "2024-03-02"]
["3" "12" "1"] ["a" "b" "c"]
Some(["v2.14" "2" "14"]) Some({year: "2024" month: "02"})
2024-02-29 Hello World
true true ["<b>" "</b>"]
1,234,567.89 1 234 567,89 -42,000     3.50
["Hello" "world" "It's" "well-known"] hi     hi true
```

Une erreur dans une regex écrite dans le code est montrée avant de lancer le
programme :

```rythme
code = "AB-12"
print(matches(code "[A-Z]+-([0-9]+"))
```

```text
erreur[E026]: regex invalide : cette `(` n'est jamais fermée
 --> 67-regex.ry:2:28
  |
2 | print(matches(code "[A-Z]+-([0-9]+"))
  |                            ^ ouverte ici
  |
  = aide: ajoutez une `)` là où le groupe finit ; pour le signe `(` lui-même, écrivez `[(]`
  = en savoir plus : `rythme explain E026`
```

Quand il n'y a plus rien à lire (la saisie au clavier a été fermée par
Ctrl-D, ou le texte envoyé au programme est terminé ; ici, l'entrée est
vide), `input` arrête le programme avec E017, pour qu'un programme qui
redemande sans cesse ne tourne pas indéfiniment :

```rythme
print("Votre nom ?")
nom = input()
print("Bonjour, {nom} !")
```

```text
Votre nom ?
erreur[E017]: `input` a atteint la fin de l'entrée
 --> 63-saisie.ry:2:7
  |
2 | nom = input()
  |       ^^^^^^^ plus aucune ligne à lire
  |
  = note: la saisie au clavier a été fermée (Ctrl-D), ou le texte envoyé au programme est terminé
  = aide: pour lire toutes les lignes jusqu'à la fin, utilisez `input_lines()` : elle donne `Ok(liste des lignes)`
  = en savoir plus : `rythme explain E017`
```

---

## 7. Outils

### 7.1 La ligne de commande

```text
rythme [--lang en|fr|es|de|pt|zh|it|ja] [--no-color] [COMMANDE] [ARGUMENTS...]
```

| Commande | Autres noms | Ce qu'elle fait |
|----------|-------------|-----------------|
| *(aucune)* | `repl` | le mode interactif (voir [7.2](#72-le-mode-interactif-repl)) |
| `FICHIER [ARGS...]` | `run [--seed N] [--watch] FICHIER [ARGS...]`, `lancer` | vérifie puis exécute le programme ; `ARGS` est donné à `args()` ; avec `--seed N` (un nombre entier, avant le fichier), `random` et `shuffle` tirent les mêmes valeurs à chaque lancement, comme après `random_seed(N)` ; avec `--watch`, il est relancé à chaque changement (voir plus bas). Sans fichier, dans un projet : son programme (voir [7.7](#77-projets-et-paquets)), et de même pour `test`, `check`, `fmt` et `doc` |
| `check FICHIER...` | `verifier`, `vérifier` | vérifie chaque programme sans l'exécuter (voir [5.5](#55-la-vérification-avant-lexécution)) |
| `verify [--format json] FICHIER...` | `prouver` | dit quelles promesses sont prouvées (voir [7.13](#713-ce-qui-est-prouvé--rythme-verify)) |
| `profile [--seed N] [--sandbox] [--format json] FICHIER [ARGS...]` | `profiler` | lance le programme, puis dit où son temps est passé (voir [7.14](#714-où-passe-le-temps--rythme-profile)) |
| `bench [--runs N] [--native] [--against ANCIEN.json] [--format json] [FICHIER...] [-- ARGS...]` | `mesurer` | mesure le temps que prennent des programmes, et les compare (voir [7.16](#716-combien-de-temps-prennent-des-programmes--rythme-bench)) |
| `test CHEMIN... [--filter TEXTE] [--seed N] [--watch] [-- ARGS...]` | `tester` | lance les tests de fichiers et de dossiers (voir [4.8](#48-tests)) |
| `fmt [--check] FICHIER...` | `format`, `formater` | donne au code sa mise en forme officielle ; aussi un dossier, ou `-` pour l'entrée standard (voir [7.4](#74-la-mise-en-forme--rythme-fmt)) |
| `doc [--html] [--out FICHIER] FICHIER...` | `documenter` | écrit la documentation de fichiers ou de dossiers, en Markdown ou sous forme de page web (voir [7.6](#76-la-documentation--rythme-doc)) |
| `new NOM` | `nouveau` | crée le dossier d'un nouveau projet (voir [7.7](#77-projets-et-paquets)) |
| `install` | `installer` | télécharge les dépendances du projet et écrit `rythme.lock` (voir [7.7](#77-projets-et-paquets)) |
| `search [MOTS...]` | `chercher`, `rechercher` | trouve des paquets sur le registre (voir [7.11](#711-les-paquets-et-le-registre)) |
| `info NOM` | `infos` | ce que le registre dit d'un paquet (voir [7.11](#711-les-paquets-et-le-registre)) |
| `add NOM[@INTERVALLE]...` | `ajouter` | ajoute des paquets du registre à `rythme.toml`, puis les installe (voir [7.11](#711-les-paquets-et-le-registre)) |
| `update [NOM...]` | `mettre-a-jour` | la version la plus récente de l'intervalle de chaque dépendance, dans `rythme.lock` (voir [7.11](#711-les-paquets-et-le-registre)) |
| `publish [--dry-run] [--verify FICHIER...]` | `publier` | vérifie un paquet, puis l'envoie au registre ; `--dry-run` montre seulement ce qu'il envoie (voir [7.11](#711-les-paquets-et-le-registre)) |
| `yank NOM@VERSION [--undo]` | `retirer` | retire une version du registre, ou la rétablit (voir [7.11](#711-les-paquets-et-le-registre)) |
| `audit` | `controler` | vérifie que les paquets installés sont ceux que leurs auteurs ont signés (voir [7.11](#711-les-paquets-et-le-registre)) |
| `login`, `logout` | | garde le jeton d'API du registre, lu sur l'entrée standard, ou l'oublie (voir [7.11](#711-les-paquets-et-le-registre)) |
| `build [FICHIER] [-o SORTIE] [--for SYSTÈME]` | `construire` | fait un exécutable qui lance le programme sur un ordinateur sans Rythme (voir [7.12](#712-un-programme-à-donner--rythme-build)) |
| `targets` | `cibles` | les systèmes pour lesquels `build` fait des programmes, et quoi écrire pour chacun (voir [7.12](#712-un-programme-à-donner--rythme-build)) |
| `exercise [list \| start NOM \| check FICHIER]` | `exercises`, `exercice`, `exercices` | les exercices intégrés (voir plus bas) |
| `steps FICHIER [EXPRESSION] [--max N] [--width N]` | `etapes`, `étapes` | montre l'évaluation étape par étape (voir [7.8](#78-étape-par-étape--rythme-etapes)) |
| `-e CODE [ARGS...]` | `eval CODE [ARGS...]` | exécute le code donné en argument, et affiche la valeur de sa dernière expression sauf si c'est `()` ; `ARGS` est donné à `args()` |
| `debug FICHIER [ARGS...]` | `deboguer`, `déboguer` | lance le programme avec le débogueur : points d'arrêt, ligne par ligne, valeurs (voir [7.9](#79-le-débogueur--rythme-debug)) |
| `fix [--dry-run] [--all] [--format json] FICHIER...` | `corriger` | applique les corrections sûres des problèmes trouvés, jusqu'à ce qu'il n'en reste plus (voir [7.10](#710-rythme-et-les-assistants-dia)) |
| `mcp` | | le serveur Model Context Protocol, lancé par un assistant d'IA (voir [7.10](#710-rythme-et-les-assistants-dia)) |
| `lsp` | | le serveur de langage, lancé par un éditeur (voir [7.5](#75-éditeurs-et-serveur-de-langage)) |
| `dap` | | le débogueur pour les éditeurs, avec le Debug Adapter Protocol (voir [7.9](#79-le-débogueur--rythme-debug)) |
| `help [NOM] [--all]` | `aide`, `--help`, `-h` | une aide courte pour débuter (les commandes et sujets pour commencer), avec `--all` chaque commande et chaque sujet, ou l'aide d'un sujet, d'une fonction intégrée ou d'un code d'erreur |
| `explain [CODE]` | `expliquer` | l'explication d'un code d'erreur ou d'avertissement ; sans code, la liste des codes |
| `learn [LEÇON]` | `apprendre`, `tutorial`, `tutoriel` | le cours, 14 petites leçons : chacune montre quelques lignes, puis en demande quelques-unes, les exécute et les corrige aussitôt (`rythme learn 5` commence à la leçon 5) ; sans terminal, il affiche les leçons avec leurs réponses |
| `version` | `--version`, `-V` | affiche `rythme 5.11.0` |
| `version --verbose` | | aussi le système, les langues, les nombres de fonctions intégrées et de codes, et la version de la sortie JSON |
| `completions SHELL` | | un script de complétion pour `bash`, `zsh`, `fish` ou `powershell` (voir plus bas) |
| `man` | | la page de manuel de la commande, en roff : `rythme man > rythme.1` |
| `upgrade` | | la commande qui installe la dernière version, devinée d'après l'endroit où Rythme est installé (rien n'est téléchargé) |

**Aide, complétion et page de manuel.** Chaque commande répond à `--help`
(ou `-h`) par son utilisation, ses options et ses codes de sortie, dans la
langue des messages : `rythme test --help`. Pour `run`, `steps`, `debug` et
`-e`, `--help` ne compte qu'avant le fichier : après, les mots sont ceux du
programme. `rythme run -` (ou `rythme -`) lance le programme lu sur l'entrée
standard, dont `input` trouve alors la fin (aussi avec `--format json`).
`rythme check DOSSIER` vérifie
chaque fichier `.ry` d'un dossier et de ses sous-dossiers (sauf les cachés),
comme `rythme fmt`. `rythme completions bash` (ou `zsh`, `fish`,
`powershell`) écrit un script qui complète les commandes, leurs options, les
sujets de `rythme help`, les codes de `rythme explain`, les langues de
`--lang` et les fichiers `.ry` ; installez-le une fois :

```text
rythme completions bash > ~/.local/share/bash-completion/completions/rythme
rythme completions zsh > "${fpath[1]}/_rythme"
rythme completions fish > ~/.config/fish/completions/rythme.fish
rythme completions powershell >> $PROFILE
rythme man > ~/.local/share/man/man1/rythme.1
```

**Relancer à chaque changement.** `rythme run --watch jeu.ry` lance le
programme, puis le relance chaque fois qu'un fichier `.ry` qu'il utilise
change : enregistrez le fichier dans votre éditeur, et regardez le résultat.
Une ligne entre deux lancements nomme le fichier qui a changé. Un programme
encore en cours (un serveur, une fenêtre) est d'abord arrêté. Les fichiers sont
regardés deux fois par seconde ; Ctrl+C arrête. Il faut un fichier, pas `-`, et
l'option ne va pas avec `--format json`. `rythme test --watch` fait de même pour
les tests ([4.8](#48-tests)).

**Pour les programmes et les assistants d'IA.** `check`, `run`, `test`,
`fix`, `explain`, `help`, `search` et `info` acceptent `--format json` : un seul document JSON
au lieu des messages pour les personnes ; `run` et `test` acceptent
`--sandbox` ; `rythme help llms` affiche tout le langage en un texte (voir
[7.10](#710-rythme-et-les-assistants-dia)).

**Trouver le fichier.** Un premier argument qui n'est pas une commande est
pris pour un fichier quand il finit par `.ry` ou qu'il désigne un fichier
existant ; si `nom` n'existe pas mais que `nom.ry` existe, c'est `nom.ry` qui
est utilisé. Un fichier qui ne finit pas par `.ry` s'exécute après un
avertissement. Un fichier introuvable est E017, un dossier aussi (le message
nomme des fichiers qu'il contient), ainsi qu'un fichier qui n'est pas du
texte en UTF-8. Tout le reste est une commande inconnue, avec une
suggestion.

**Options.** `--lang` et `--no-color` se placent avant la commande ou après
elle (`rythme help start --lang en`), mais avant le fichier d'un programme
lancé : tout ce qui suit son nom va au programme (pour `rythme test`, ce
qui vient après `--`). `--lang` accepte toute
valeur qui commence par le code d'une langue, `en`, `fr`, `es`, `de`, `pt`,
`zh`, `it` ou `ja` (`--lang es`, `--lang=en`, `--lang pt_BR`) ; une autre valeur, ou
`--lang` sans valeur, est signalée, avec le code de sortie 2.

**Langues des messages.** Chaque message, sujet d'aide, explication d'un code
et page de `rythme learn` existe en anglais, en français, en espagnol
(`--lang es`), en allemand (`--lang de`), en portugais du Brésil
(`--lang pt`), en chinois simplifié (`--lang zh`), en italien (`--lang it`) et en japonais (`--lang ja`) ; les mots-clés, les noms des fonctions intégrées et les
commandes restent les mêmes dans toutes les langues. Les fichiers écrits par
`rythme new` et les exercices de `rythme exercise` suivent aussi la langue. Les textes des
autres langues sont rangés dans des catalogues (`macros/i18n/`) ; CONTRIBUTING.md
explique comment en ajouter une. En chinois, en italien et en japonais, le code de l'aide reste écrit
comme en anglais (seuls ses commentaires sont traduits), et les `^` sous une
erreur restent alignés : les caractères chinois et japonais prennent deux colonnes du
terminal, dans le code comme dans les messages.

**Exercices.** `rythme exercise` (ou `rythme exercise list`) liste les 36
exercices gradués intégrés au programme (les fichiers de
[`docs/exercises/`](exercises/README.fr.md)). `start NOM` écrit l'exercice
désigné par son numéro (`7`) ou son nom de fichier (`07-recursivite`,
`recursivite`) dans le dossier actuel, dans la langue des messages (chaque
langue nomme les fichiers avec ses mots, comme `07-rekursion` en allemand :
chacun de ces noms trouve l'exercice) ; il ne
remplace jamais un fichier existant (code de sortie 1). `check FICHIER` lance
les tests du fichier comme `rythme test`, puis explique quoi faire ensuite ;
`FICHIER` peut aussi être le numéro d'un exercice commencé dans le dossier
actuel. Son code de sortie est 0 quand tous les tests passent et que les tests
de l'exercice n'ont pas été modifiés, 1 sinon. Une action ou un exercice
inconnu donne le code de sortie 2.

**Sujets d'aide.** `rythme help SUJET` accepte `start`, `essentials`, `syntax`,
`functions`, `lists`, `text`, `records`, `dicts`, `types`, `match`, `errors`,
`functional`, `tests`, `exercises`, `modules`, `system`, `other_languages`,
`projects`, `packages`, `dates`, `regex`, `csv`, `random`, `ml`, `server`,
`terminal`, `window`, `repl`, `fmt`, `doc`, `steps`, `debug`, `editors`, `python`, `javascript`, `ruby`, `rebol` et
`builtins`, des mots de tous les jours (`boucle`, `fichier`, `json`, `nombre`,
`si`, `question`...), ainsi que des noms français ou alternatifs : `syntaxe`, `fonctions`, `listes`, `texte`,
`enregistrements`, `motifs`, `erreurs`, `fonctionnel`, `boucles`, `exercices`,
`fichiers`, `système`, `dossiers`, `chemins`, `projets`, `paquets`,
`interactif`, `formater`, `documentation`, `etapes`, `lsp`, `vscode`,
`éditeurs`, `blocs`, `symboles`, `bibliothèque`..., des noms espagnols :
`sintaxis`, `funciones`, `listas`, `registros`, `tipos`, `patrones`,
`errores`, `pruebas`, `ejercicios`, `proyectos`, `fechas`, `pasos`..., des
noms allemands : `funktionen`, `listen`, `typen`, `muster`, `fehler`,
`übungen`, `projekte`, `datum`, `schritte`..., des noms portugais : `sintaxe`,
`funções`, `listas`, `tipos`, `padrões`, `erros`, `testes`, `exercícios`,
`projetos`, `datas`, `passos`..., des noms chinois : `语法`, `函数`, `列表`,
`文本`, `记录`, `字典`, `类型`, `模式`, `错误`, `测试`, `练习`, `项目`, `日期`..., des
noms italiens : `sintassi`, `funzioni`, `liste`, `testo`, `tipi`, `errori`,
`esercizi`, `progetti`, `pacchetti`, `passi`..., et des noms japonais : `構文`,
`関数`, `リスト`, `テキスト`, `型`, `エラー`, `テスト`, `練習問題`, `プロジェクト`, `日付`...

**Codes de sortie.**

| Code | Signification |
|------|---------------|
| 0 | succès ; `check` sans erreur (avertissements permis) ; tous les tests réussis, ou aucun test ; `fmt --check` avec tous les fichiers déjà en forme |
| 1 | une erreur dans le programme (syntaxe, vérification ou exécution), un test échoué, un fichier introuvable, ou des fichiers à mettre en forme pour `fmt --check` |
| 2 | une mauvaise utilisation de la commande : commande ou option inconnue, nom de fichier manquant, langue, sujet d'aide ou code d'erreur inconnu |
| 0 à 255 | le code donné à `exit(code)` par le programme |
| 101 | une erreur interne de Rythme (un bug, à signaler) |

**Environnement.**

- `RYTHME_LANG` : la langue des messages (`en...`, `fr...`, `es...`,
  `de...`, `pt...` ou `zh...`). Sans elle, la première variable non vide parmi
  `LC_ALL`, `LC_MESSAGES`, `LANG` et `LANGUAGE` décide : la langue dont le code
  la commence (`LANG=es_ES.UTF-8`, `LANG=de_DE.UTF-8`, `LANG=pt_BR.UTF-8`,
  `LANG=zh_CN.UTF-8`), l'anglais sinon.
  `--lang` l'emporte sur toutes.
- `NO_COLOR` : quand elle est définie (avec n'importe quelle valeur), les
  messages sont sans couleurs ; `--no-color` fait de même. Les couleurs ne
  sont utilisées que quand la sortie d'erreur est un terminal (sous Windows,
  seulement dans les terminaux connus pour les accepter).
- `RYTHME_SANDBOX=1` : toutes les commandes lancent les programmes dans le bac
  à sable, comme avec `--sandbox` (voir
  [7.10](#710-rythme-et-les-assistants-dia)).
- `HOME` (`USERPROFILE` sous Windows) : là où le mode interactif garde son
  historique, et où `rythme install` garde les paquets (`~/.rythme/packages`).
- `RYTHME_HOME` : un autre dossier pour les paquets (`RYTHME_HOME/packages`),
  les jetons d'API de `rythme login` (`RYTHME_HOME/credentials.toml`), la
  copie d'un index des paquets (`RYTHME_HOME/index`) et le compilateur de
  `rythme build --native` (`RYTHME_HOME/native`).
- `RYTHME_NATIVE` : le chemin d'un autre compilateur pour
  `rythme build --native` (voir [7.12](#712-un-programme-à-donner--rythme-build)).
- `RYTHME_REGISTRY` : le registre des paquets, `https://...` (voir
  [7.11](#711-les-paquets-et-le-registre)) ; `registry = "..."` dans `rythme.toml` l'emporte sur elle.
- `RYTHME_TOKEN` : le jeton d'API du registre, à la place de celui de
  `rythme login`.
- `RYTHME_INDEX` : un index des paquets à la place d'un registre, une adresse
  ou un dossier (voir [7.11](#711-les-paquets-et-le-registre)) ; `index = "..."` dans `rythme.toml`
  l'emporte sur elle, et `RYTHME_REGISTRY` sur les deux.

**Sorties.** Ce que le programme affiche (`print`, l'invite de `input`, les
résultats de `check`, de `test` et de `fmt`) va sur la sortie standard ; les
messages d'erreur et d'avertissement et `debug` vont sur la sortie d'erreur.

```text
$ rythme version
rythme 5.11.0
$ rythme -e '[1 2 3] |> map(fn(x) = x * x)'
[1 4 9]
$ rythme -e 'print("bonjour")'
bonjour
$ rythme -e 'print(args())' Ada 36
["Ada" "36"]
$ rythme chek 01.ry
commande ou fichier inconnu `chek`
vouliez-vous dire `rythme check` ?
voir `rythme help`
$ rythme help lenght
Aucune aide trouvée pour `lenght`.
en Rythme, cela s'appelle `len`
Voyez la liste des sujets avec `rythme help`.
$ rythme --lang ru bonjour.ry
langue inconnue `ru` : écrivez `--lang` et l'une de en, fr, es, de, pt, zh, it, ja, comme `rythme --lang fr bonjour.ry`
```

Les trois dernières se terminent avec le code 2 (la dernière est écrite dans
la langue du système).

### 7.2 Le mode interactif (REPL)

`rythme` sans argument lance le mode interactif. L'invite est `ry> `, et
`..> ` tant qu'une saisie n'est pas finie. Chaque saisie est vérifiée et
exécutée comme un petit fichier ; la valeur de sa dernière expression est
affichée sous forme code (sauf si c'est `()`). Les définitions sont gardées
d'une saisie à l'autre.

Différences avec un fichier :

- on peut redéfinir une fonction, et donner un nom à autre chose (pas de
  E011 pour cela) ;
- une `fn` seule, avec le même nom et le même nombre de paramètres que la
  fonction définie par la saisie précédente, lui ajoute une définition (un
  cas) ;
- le vérificateur ne signale pas les cas oubliés des fonctions (W002) ;
- les chemins de `use` et de `:load` partent du dossier actuel ;
- un `use` tapé à nouveau relit le fichier s'il a changé (ou un fichier qu'il
  utilise) ; si la nouvelle version a une erreur, l'ancienne est gardée.

Une saisie qui n'est pas finie (une parenthèse ouverte, un bloc sans `end`,
un texte non fermé...) continue à la ligne suivante ; deux lignes vides de
suite l'exécutent quand même, et à la fin de l'entrée (Ctrl-D) une saisie
restée inachevée est vérifiée, pour que son erreur soit affichée. Une ligne
qui commence par `|>` ou par `.nom` continue la saisie précédente : on peut
donc taper (ou coller) un enchaînement étape par étape. Ctrl-C annule la saisie en cours, Ctrl-D fait
quitter. La touche Tab complète les noms, les mots-clés et les commandes.
L'historique est gardé dans `~/.rythme_history`. Taper `help` (ou `aide`)
affiche l'aide du mode interactif ; `exit`, `quit` (ou `quitter`) fait
quitter.

| Commande | Autres noms | Ce qu'elle fait |
|----------|-------------|-----------------|
| `:help` | `:h`, `:?`, `:aide` | l'aide du mode interactif |
| `:quit` | `:q`, `:exit`, `:quitter` | quitter |
| `:doc NOM` | | la documentation d'un nom défini, d'une fonction intégrée ou d'un sujet |
| `:load FICHIER` | `:charger` | charger (à nouveau) un fichier et l'exécuter (`.ry` est ajouté si besoin) |
| `:reset` | | tout oublier |
| `:lang en\|fr\|es\|de\|pt\|zh` | `:langue` | changer la langue des messages |
| `:learn` | `:apprendre` | le cours |
| `:explain CODE` | `:expliquer` | expliquer un code d'erreur |
| `:names` | `:noms` | les noms définis jusqu'ici |
| `:steps EXPRESSION` | `:etapes`, `:étapes` | montre l'évaluation de l'expression étape par étape (voir [7.8](#78-étape-par-étape--rythme-etapes)) |

Une session (les saisies apparaissent après les invites) :

```text
Rythme 5.11.0 — :help pour l'aide, :quit pour quitter
ry> 1 + 2
3
ry> nom = "Ada"
ry> "Bonjour, {nom}"
"Bonjour, Ada"
ry> nom = "Grace"
ry> fn fib(0) = 0
ry> fn fib(1) = 1
(`fib` a maintenant 2 définitions, essayées dans l'ordre ; :reset pour recommencer)
ry> fn fib(n) = fib(n - 1) + fib(n - 2)
(`fib` a maintenant 3 définitions, essayées dans l'ordre ; :reset pour recommencer)
ry> fib(20)
6765
ry> fn saluer(qui)
..>   message = "Bonjour, {qui} !"
..>   message
..> end
ry> saluer(nom)
"Bonjour, Grace !"
ry> [1 2 3]
[1 2 3]
ry> |> map(fn(x) = x * 10)
[10 20 30]
ry> :names
fib  nom  saluer
ry> :load geometrie
geometrie.ry ne s'exécute qu'une fois
geometrie.ry chargé
ry> aire_rectangle(2, 5)
10
ry> :reset
Tout a été oublié.
ry> fib(3)
erreur[E003]: nom inconnu `fib`
 --> <repl>:1:1
  |
1 | fib(3)
  | ^^^ non défini
  |
  = aide: définissez-le avant de l'utiliser : `fib = ...` ou `fn fib(...) = ...`
  = en savoir plus : `rythme explain E003`
```

### 7.3 Le playground web

Le [site](https://maxlestage.github.io/Rythme/) propose un playground (un bac
à sable en ligne) qui fait tourner le vrai interpréteur, compilé en
WebAssembly, dans le navigateur : le même langage, les mêmes messages et la
même aide, sans rien installer. Il a des boutons pour lancer (aussi
Ctrl+Entrée), vérifier et tester (aussi Ctrl+Maj+Entrée) le code, un bouton
**Formater** (aussi Maj+Alt+F) qui donne au code la mise en forme de
`rythme fmt` (voir [7.4](#74-la-mise-en-forme--rythme-fmt) ; un code qui a
une erreur est laissé tel quel, et l'erreur est affichée), un bouton
**Étapes** qui montre l'évaluation étape par étape comme `rythme etapes`
(voir [7.8](#78-étape-par-étape--rythme-etapes)), un bouton pour
arrêter un programme qui ne s'arrête pas, le choix entre français et anglais,
un menu d'exemples, et un panneau d'aide (sujets, recherche, et explication
d'un code d'erreur en cliquant dessus).

Différences avec la commande `rythme` : les fichiers ne peuvent être ni lus
ni écrits, aucun autre programme ne peut être lancé et aucune adresse web lue
(`read_file`, `write_file`, `run`, `http_get`... renvoient `Err(...)`),
`input()` renvoie un texte vide, `args()` est vide, `env(nom)` vaut `None`,
`exit(code)` arrête le programme avec l'erreur E021, et les appels imbriqués
s'arrêtent à 600 (les appels terminaux n'ont pas de limite).

### 7.4 La mise en forme : `rythme fmt`

```text
rythme fmt [--check] FICHIER_OU_DOSSIER...
rythme fmt [--check] -
```

`rythme fmt` donne au code la mise en forme officielle de Rythme, pour que
tous les programmes se ressemblent. Il ne change que la disposition (les
espaces, les lignes vides, les retours à la ligne, les `;`, la virgule après
le dernier élément d'une liste écrite sur plusieurs lignes), jamais ce que
fait le programme : le résultat est relu, et doit donner le même programme
avec les mêmes commentaires, sinon le fichier est laissé tel quel.

- `rythme fmt bonjour.ry` réécrit le fichier (`bonjour` suffit quand
  `bonjour.ry` existe, comme avec `rythme run`) et écrit
  `mis en forme : bonjour.ry`. Un dossier désigne tous les fichiers `.ry`
  qu'il contient, ainsi que ses sous-dossiers, sauf les dossiers cachés comme
  `.git`. On peut donner plusieurs fichiers et dossiers ; un bilan suit.
- `--check` ne change rien : il liste les fichiers à mettre en forme et se
  termine avec le code 1 s'il y en a, pour l'intégration continue.
- `-` lit le code sur l'entrée standard et écrit le résultat sur la sortie
  standard.
- Un fichier qui a une erreur de syntaxe est laissé tel quel, et l'erreur est
  affichée (code de sortie 1).
- `format` et `formater` sont d'autres noms de `fmt`, `--verifier` de
  `--check`.

Le style, décrit par `rythme help fmt` : deux espaces par niveau ; des
espaces autour des opérateurs, de `=`, de `->` et de `|>`, aucun dans les
parenthèses et crochets ni autour de `..` ; un enchaînement écrit sur
plusieurs lignes a une étape par ligne, et un type écrit sur plusieurs lignes
une variante par ligne ; une liste ou un enregistrement écrit sur plusieurs
lignes finit par une virgule ; une instruction par ligne, et `end` sur sa
propre ligne ; une ligne vide autour d'une définition écrite sur plusieurs
lignes, et jamais deux lignes vides de suite ; chaque commentaire est gardé,
et les commentaires en fin de lignes consécutives sont alignés ; une
fonction anonyme écrite sur une ligne reste sur une ligne
(`xs |> map(fn(x) = x * 2)`), et sur plusieurs lignes ses instructions vont
un niveau plus loin que la ligne de `fn`. Là où le langage laisse le choix, les retours à la ligne sont gardés, et les lignes
longues sont gardées telles quelles.

Avec `brouillon.ry` :

```rythme
type Forme = Cercle(rayon)|Rect(largeur,hauteur)
fn aire(f)=match f
    Cercle(r)->pi*r*r
    Rect(l,h)->l*h
  end
prix=[12,5,30]
total=prix|>filter(fn(p)=p>10)
  |>sum
print( total ) ; print(aire(Rect(2,3)))
```

`rythme fmt - < brouillon.ry` écrit :

```text
type Forme = Cercle(rayon) | Rect(largeur hauteur)

fn aire(f) = match f
  Cercle(r) -> pi * r * r
  Rect(l h) -> l * h
end

prix = [12 5 30]

total = prix
  |> filter(fn(p) = p > 10)
  |> sum

print(total)
print(aire(Rect(2 3)))
```

Dans un dossier qui contient `brouillon.ry` et un `propre.ry` déjà en forme :

```text
$ rythme fmt --check .
à mettre en forme : ./brouillon.ry
✗ 1 fichier(s) à mettre en forme, 1 déjà en forme ; `rythme fmt` (sans --check) les met en forme
$ rythme fmt .
mis en forme : ./brouillon.ry
1 fichier(s) mis en forme, 1 déjà en forme
$ rythme fmt --check .
✓ 2 fichier(s) déjà en forme
```

La première commande se termine avec le code 1, les autres avec le code 0.

### 7.5 Éditeurs et serveur de langage

`rythme lsp` est un serveur de langage (le Language Server Protocol, sur
l'entrée et la sortie standard) : un éditeur le lance tout seul et obtient,
pour les fichiers `.ry`, les problèmes pendant la frappe (toutes les erreurs
et tous les avertissements de `rythme check`, y compris ceux des fichiers
donnés à `use`), la documentation au survol (les fonctions intégrées avec un
exemple, les mots-clés, vos fonctions et vos types avec leurs commentaires
`##`, la signature que le vérificateur déduit pour une fonction, comme
`fn aire(cote: Int|Float) -> Int|Float`, l'explication d'un code d'erreur), la complétion, les paramètres d'un
appel, aller à la définition, les références, renommer, le plan du fichier,
les corrections rapides des fautes de frappe, la mise en forme comme
`rythme fmt`, les types dont le vérificateur est sûr à côté des noms (comme
`noms: List(Text)` ou `moitie(x: Int|Float)`), des couleurs qui suivent ce qu'est chaque nom (jetons
sémantiques), *Lancer* et *Lancer le test* au-dessus du code (« code
lenses »), les noms de tous les fichiers de l'espace de travail, le pliage et
l'agrandissement de la sélection. Les messages sont dans la langue de l'éditeur, sauf si un
réglage de l'éditeur, `--lang` (`rythme --lang fr lsp`) ou `RYTHME_LANG` la
choisit. Lancé à la main dans un terminal, il dit à quoi il sert ;
`rythme lsp --help` affiche le même texte que `rythme help editors`.

- **VS Code** : l'extension dans [`editors/vscode`](../editors/vscode) ajoute
  les couleurs, l'indentation, des extraits de code et le serveur de langage,
  avec des commandes pour lancer le fichier, lancer ses tests ou expliquer un
  code d'erreur, et les réglages `rythme.path` (le programme) et
  `rythme.language`.
- **Les autres éditeurs** (Neovim, Helix, Zed, Emacs, Sublime Text,
  Kate...) : tout éditeur qui parle le Language Server Protocol peut lancer
  `rythme lsp` ; [`editors/README.fr.md`](../editors/README.fr.md) donne la
  configuration pour chacun.

### 7.6 La documentation : `rythme doc`

```text
rythme doc [--html] [--out FICHIER] FICHIER_OU_DOSSIER...
```

`rythme doc` écrit la documentation de programmes à partir de leurs
commentaires `##` (voir [1.2](#12-commentaires)), de leurs types et des
définitions de leurs fonctions. Rien n'est exécuté.

- `rythme doc geometrie.ry` écrit du Markdown sur la sortie standard
  (`geometrie` suffit quand `geometrie.ry` existe). Un dossier représente
  tous les fichiers `.ry` qu'il contient, ainsi que ceux de ses
  sous-dossiers, les dossiers cachés mis à part ; on peut donner plusieurs
  fichiers et dossiers.
- Un fichier est documenté avec les fichiers qu'il utilise (`use geometrie`,
  `use formes/cercle as cercle`, `use "geometrie.ry"`), chacun une seule
  fois : la documentation d'un programme comprend celle de ses modules.
- `--html` écrit à la place une seule page web, avec l'allure du site,
  claire ou sombre comme le système. Elle n'a besoin de rien d'autre (pas de
  script, pas d'autre fichier) : on peut l'ouvrir depuis le disque ou la
  mettre sur n'importe quel serveur web.
- `--out FICHIER` (`-o`) écrit dans un fichier et le dit ; un nom qui finit
  par `.html` donne la page web.
- `documenter` est un autre nom de `doc` ; les titres (*Fonctions*,
  *Valeurs*...) sont dans la langue des messages.
- Un fichier illisible, ou qui a une erreur de syntaxe, est signalé et
  laissé de côté ; les autres sont documentés, et le code de sortie est 1.

Pour chaque fichier viennent : sa description, les lignes `##` du début du
fichier quand une ligne vide les sépare de ce qui suit ; les fichiers qu'il
utilise, sous forme de liens (avec le nom donné par `as` quand ce n'est pas
celui du fichier) ; ses types ; ses fonctions, avec la première
ligne de **chaque** définition (motifs et conditions `if` compris) ; ses
valeurs (avec leur définition quand elle tient sur une ligne) ; et les noms
de ses tests. Les noms qui commencent par `_` sont laissés de côté, comme
des détails de leur fichier.

Dans un commentaire, un nom entre accents graves, comme `` `aire` `` ou
`` `len(liste)` ``, devient un lien vers sa documentation ; un constructeur
mène à son type ; dans un fichier qui a `use geometrie`,
`` `geometrie.aire` `` mène à `aire` dans `geometrie.ry` ; les fonctions
intégrées citées ainsi sont expliquées à la fin. Une ligne `##` vide commence un nouveau paragraphe, et les lignes qui
commencent par `- ` forment une liste. En Markdown, le code est dans des
blocs `~~~rythme`, et les liens utilisent les ancres que GitHub donne aux
titres.

Avec `geometrie.ry` :

```rythme
## Des formes et leurs aires.

## Une forme à dessiner.
type Forme = Cercle(rayon) | Rect(largeur hauteur)

## L'aire d'une forme : pour un `Cercle`, `pi` fois le carré
## de son rayon. Pour compter des formes, utilisez `len`.
fn aire(Cercle(r)) = pi * _carre(r)
fn aire(Rect(l h)) = l * h

## Le nombre de côtés d'un carré.
cotes = 4

fn _carre(x) = x * x

test "aire d'un carré" = aire(Rect(2 2)) == 4
```

`rythme doc geometrie.ry` écrit :

```text
# geometrie.ry

Des formes et leurs aires.

## Types

### Forme

~~~rythme
type Forme = Cercle(rayon) | Rect(largeur hauteur)
~~~

Une forme à dessiner.

## Fonctions

### aire

~~~rythme
fn aire(Cercle(r))
fn aire(Rect(l h))
~~~

L'aire d'une forme : pour un [`Cercle`](#forme), `pi` fois le carré
de son rayon. Pour compter des formes, utilisez [`len`](#len).

## Valeurs

### cotes

~~~rythme
cotes = 4
~~~

Le nombre de côtés d'un carré.

## Tests

- aire d'un carré

## Fonctions intégrées citées

### len

~~~rythme
len(x)
~~~

Longueur d'un texte (en caractères), d'une liste, d'un enregistrement, d'un dictionnaire ou d'un ensemble.

Exemple :

~~~rythme
len("été")                 # 3
len([1 2])                # 2
~~~
```

`rythme doc --html . --out doc.html` écrit la même chose pour tous les
fichiers du dossier, en une seule page, avec un sommaire.

### 7.7 Projets et paquets

Un **projet** est un dossier avec un fichier `rythme.toml`, son code dans
`src/` et ses tests dans `tests/`. Un projet peut utiliser d'autres projets,
ses **dépendances**, depuis git ou depuis un dossier : ce sont des
**paquets**.

**Créer un projet.** `rythme new NOM` crée le dossier `NOM` avec un petit
programme qui marche déjà :

```text
$ rythme new bonjour
Projet `bonjour` créé :
  bonjour/rythme.toml
  bonjour/src/main.ry
  bonjour/src/salutation.ry
  bonjour/tests/salutation_test.ry
  bonjour/README.md
  bonjour/.gitignore
  bonjour/AGENTS.md
Ensuite : `cd bonjour`, puis `rythme run` pour le lancer et `rythme test` pour le tester (voir `rythme help projects`)
$ cd bonjour
$ rythme run
Bonjour, le monde !
$ rythme test
Exécution de 1 test(s)
  ✓ bonjour
1 test(s) : 1 réussi(s), 0 échoué(s)
```

Le nom d'un projet est un nom Rythme en minuscules (lettres, chiffres et
`_`, pas un mot-clé), car il sert dans `use` : `rythme new mon-app` est
E025, avec l'aide `essayez rythme new mon_app` (code de sortie 2). Un
dossier qui existe déjà et n'est pas vide n'est jamais touché (code de
sortie 1). Les fichiers sont écrits dans la langue des messages
(`src/greeting.ry` en anglais, `src/saludo.ry` en espagnol, `src/gruss.ry`
en allemand, `src/saudacao.ry` en portugais ; en chinois, en italien et en
japonais, les noms restent ceux de l'anglais et les textes sont dans la langue
des messages).

**`rythme.toml`.** Chaque valeur est un texte entre guillemets ; `#`
commence un commentaire.

```toml
name = "bonjour"          # obligatoire : le nom du paquet
version = "0.1.0"         # obligatoire : trois nombres, majeure.mineure.correctif
entry = "src/main.ry"     # le programme ; celui-ci quand il n'est pas donné
rythme = "4.1"            # le plus ancien Rythme qui peut le lancer, si on veut le dire

[dependencies]
mathlib = { git = "https://github.com/quelqu-un/mathlib", tag = "v1.0.0" }
geometrie = { git = "https://github.com/quelqu-un/geometrie", commit = "4d868c2" }
outils = { path = "../outils" }
graphiques = { version = "^1.2.0" }
```

Une dépendance venant de git donne son adresse et une version fixe : un
`tag` ou un `commit` (au moins 4 chiffres hexadécimaux). Une dépendance
venant d'un dossier donne son `path`, relatif au projet. Une dépendance
venant du registre donne un intervalle de versions (voir
[7.11](#711-les-paquets-et-le-registre)). Le nom avant `=` est le nom utilisé dans
`use`. `rythme` est la plus ancienne version de Rythme qui peut lancer le
projet (`"4.1"`, `"5.0"`) : une version plus ancienne le dit, et ne lance rien
(la 4.0 ne connaît pas cette clé, et le dit). Les clés `description`, `license`, `repository`, `keywords`,
`authors`, `registry` et `index` sont pour le registre (voir
[7.11](#711-les-paquets-et-le-registre)). C'est une petite partie de TOML, lue par
Rythme lui-même : des textes avec `"` (avec `\"`, `\\`, `\n`, `\t`) ou `'`,
des tables et des listes de textes sur une ligne. Toute autre clé, section (`[package]` compris)
ou sorte de valeur est E025, montrée à sa place dans `rythme.toml`, avec une
suggestion quand une clé proche existe :

```text
erreur[E025]: clé inconnue `tga`
 --> rythme.toml:6:32
  |
6 | outils = { path = "../outils", tga = "x" }
  |                                ^^^
  |
  = note: les clés ici sont `version`, `git`, `tag`, `commit`, `path`
  = aide: vouliez-vous dire `tag` ?
  = en savoir plus : `rythme explain E025`
```

**`rythme install`.** Dans le dossier du projet (ou l'un de ses dossiers),
`rythme install` télécharge chaque dépendance venant de git, puis les
dépendances de chaque dépendance, et écrit `rythme.lock` :

```text
$ rythme install
Installation des dépendances de `bonjour`
  ✓ mathlib 1.0.0 : tag v1.0.0, commit 4d868c2 (téléchargé)
  ✓ outils 0.2.0 : dossier ../outils
2 paquet(s) prêt(s)
```

- Le téléchargement utilise le programme `git` (`git clone`, puis le commit
  du tag ou du commit). Sans lui, `rythme install` s'arrête avec E025 et dit
  où le trouver ; les dépendances venant d'un dossier n'en ont pas besoin.
- Chaque paquet venant de git (et chaque version venant du registre) est gardé dans son propre dossier sous
  `RYTHME_HOME/packages` (`~/.rythme/packages` par défaut), nommé d'après
  son adresse et sa version, et partagé par tous les projets de
  l'ordinateur. Un paquet déjà là n'est pas téléchargé à nouveau.
- Chaque dépendance doit elle-même être un projet, avec son `rythme.toml`.
- `rythme.lock` garde, pour chaque paquet venant de git, son adresse, son
  tag (ou le commit demandé), et le **commit exact** installé (pour un
  paquet du registre : sa version exacte et sa somme de contrôle, voir
  [7.11](#711-les-paquets-et-le-registre)). Gardez-le
  avec le projet : `rythme install` sur un autre ordinateur installe alors
  les mêmes commits, même si un tag a été déplacé. Quand `rythme.toml`
  demande une autre version, `rythme install` la prend et met `rythme.lock`
  à jour ; pour prendre le nouveau commit d'un tag déplacé, supprimez
  `rythme.lock`.
- Un tag ou un commit qui n'existe pas, une adresse que git ne peut pas
  atteindre, un dossier qui n'existe pas : E025, avec ce que git a dit, la
  ligne de `rythme.toml`, et le tag le plus proche quand il y en a un.

**Utiliser un paquet.** `use NOM/FICHIER` est le fichier `src/FICHIER.ry`
du paquet `NOM`, et s'utilise par la dernière partie du chemin, comme tout
`use` (voir [4.9](#49-modules--use)) :

```rythme
# src/main.ry
use mathlib/vecteurs      # le fichier src/vecteurs.ry de mathlib
use mathlib               # le programme de mathlib : l'`entry` de son rythme.toml
use bonjour/salutation    # un fichier du projet lui-même (`bonjour`), utile dans tests/
print(vecteurs.ajouter({x: 1 y: 2} {x: 3 y: 4}))
```

- Les paquets sont trouvés par le `rythme.toml` le plus proche au-dessus du
  fichier qui contient le `use` : dans un paquet, ce sont ses propres
  dépendances qui servent.
- Un fichier à côté de celui qui contient le `use` passe en premier : `use
  mathlib/vecteurs` est d'abord `mathlib/vecteurs.ry` dans le dossier du
  fichier.
- Les noms privés (`_nom`) d'un paquet restent privés, et ses fichiers sont
  vérifiés comme les autres.
- Un paquet qui n'est pas installé est E025, sur le `use`, avec l'aide de
  lancer `rythme install` ; un fichier que le paquet n'a pas est E017, avec
  le fichier le plus proche. Un `use` qui ne désigne rien dans un projet dit
  quels paquets il peut atteindre.
- Le serveur de langage connaît aussi les paquets : pas de faux problème sur
  `use mathlib/vecteurs`, complétion des noms de paquets après `use `, et de
  leurs fichiers après `use mathlib/`.

**Les commandes sans fichier.** Dans le dossier d'un projet ou dans l'un de
ses dossiers, les commandes prennent les fichiers du projet quand aucun
fichier n'est donné :

| Commande | Travaille sur |
|----------|---------------|
| `rythme run` | le programme, `entry` de `rythme.toml` ; `rythme run -- ARGS...` lui donne des arguments |
| `rythme test` | chaque fichier de `src/` et de `tests/` (et de leurs dossiers) qui a des tests, l'un après l'autre, chacun avec son nom, puis un bilan, comme `rythme test DOSSIER` (`--filter`, `--seed`, `--watch` et `--` marchent de même) ; le programme quand aucun n'en a |
| `rythme check` | le programme, puis chaque fichier de `src/` et de `tests/` |
| `rythme fmt` | les dossiers `src/` et `tests/` (`rythme fmt --check` aussi) |
| `rythme doc` | le dossier `src/` (`--html`, `--out` marchent comme d'habitude) |

Hors d'un projet, un fichier manquant reste une erreur d'utilisation (code
de sortie 2). Un fichier donné par son nom n'a jamais besoin de
`rythme.toml`, même dans un projet.

### 7.8 Étape par étape : `rythme etapes`

```text
rythme etapes FICHIER [EXPRESSION] [--max N] [--width N]
```

`rythme etapes` (en anglais `rythme steps`) montre comment un programme
calcule ses valeurs, une étape à la fois, pour apprendre et enseigner. Il
suit le **modèle par substitution** : un appel est remplacé par le corps de
sa fonction, où les valeurs des arguments sont écrites à la place des
paramètres, jusqu'à ce qu'il ne reste que le résultat.

- Sans `EXPRESSION`, chaque définition (`nom = ...`) et expression du niveau
  principal du fichier est montrée, dans l'ordre, après la définition de ses
  fonctions et de ses types, comme quand le fichier s'exécute. Avec
  `EXPRESSION` (`rythme etapes fib.ry "fib(5)"`), les définitions du fichier
  sont faites sans être montrées, ses expressions sont sautées (sauf
  celles qui changent un nom du premier niveau, comme une boucle, qui
  s'exécutent sans être montrées, comme pour `rythme test` : voir
  [4.8](#48-tests)), et seule l'expression est montrée.
- La première ligne est l'expression telle qu'elle est écrite (les pipes sont
  montrés comme les appels qu'ils font) ; chaque ligne suivante, après `→`,
  est l'expression après une étape de plus, écrite comme `rythme fmt` écrit
  le code.
- Une étape est **un appel ou une opération**, dans l'ordre d'évaluation de
  l'interpréteur (voir [3](#3-expressions)). Le corps d'une fonction appelée
  est montré déjà simplifié autant que possible sans appeler une autre
  fonction : les opérations sur des valeurs connues sont faites, la branche
  de `if` et le cas de `match` sont choisis. Un nom du programme est remplacé
  par sa valeur quand elle est nécessaire. Les fonctions intégrées, et les
  fonctions d'autres fichiers, donnent leur résultat en une étape.
- Le code qui avance pas à pas, une ligne du premier niveau ou une fonction
  qui **fait une boucle, donne une nouvelle valeur à un nom ou utilise
  `return`**, n'est pas une expression qui se simplifie : il est suivi ligne
  par ligne. Après `•` vient chaque tour d'une boucle, avec les valeurs de ses
  noms (pour un `while`, sa condition et ce qu'elle donne), ou l'appel d'une
  telle fonction ; dessous, plus à droite, ce que font ses lignes, déjà
  simplifiées comme le corps d'une fonction : les étapes de leurs appels, la
  nouvelle valeur d'un nom (`→ total = 5`), `→ return 8`, `break` ou
  `continue`. Un tour sans rien
  dessous n'a rien fait. Un tel code dans une autre expression
  (`f(do ... end)`), dans une fonction donnée à une fonction intégrée comme
  `map`, ou dans des appels à plus de 12 niveaux de profondeur donne son
  résultat en une étape.
- Ce que le programme affiche apparaît entre les étapes, là où cela se
  produit ; une erreur arrête l'évaluation avec le même message que quand le
  programme s'exécute.
- `--max N` montre au plus `N` étapes de chaque expression (200 par
  défaut) : ensuite, `...` dit que le reste est calculé sans être montré
  (pour une boucle, combien de tours), et la dernière ligne est le résultat.
  Un tour compte pour une étape. `--width N` coupe les lignes de plus de
  `N` caractères (100 par défaut, 20 au moins) avec `…` ; une étape est
  montrée sur 24 lignes au plus. Un calcul qui ne finit jamais est arrêté
  après 10 000 000 d'étapes, et un calcul imbriqué sur plus de 10 000
  niveaux (1 200 dans le playground) est arrêté aussi, avec un message.

La même chose existe dans le mode interactif avec `:etapes EXPRESSION` (voir
[7.2](#72-le-mode-interactif-repl)) et dans le playground avec le bouton
**Étapes** (voir [7.3](#73-le-playground-web)). Par exemple, avec ce
programme :

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)
fn describe(n)
  kind = if n % 2 == 0 then "pair" else "impair"
  "{n} est {kind}"
end
print(fib(3))
t = total([10 20 30])
print(describe(t // 4))
[1 2 3] |> map(fn(x) = x * t)
```

`rythme etapes` montre :

```text
print(fib(3))
  → print(fib(2) + fib(1))
  → print(fib(1) + fib(0) + fib(1))
  → print(1 + fib(0) + fib(1))
  → print(1 + 0 + fib(1))
  → print(1 + fib(1))
  → print(1 + 1)
  → print(2)
2
  → ()

t = total([10 20 30])
  → 10 + total([20 30])
  → 10 + (20 + total([30]))
  → 10 + (20 + (30 + total([])))
  → 10 + (20 + (30 + 0))
  → 10 + (20 + 30)
  → 10 + 50
  → 60

print(describe(t // 4))
  → print(describe(60 // 4))
  → print(describe(15))
  → print("15 est impair")
15 est impair
  → ()

map([1 2 3] fn(x) = x * t)
  → [60 120 180]
```

Une boucle, avec des noms qui changent :

```rythme
total = 0
for x in [3 8 5] do
  if x > 4 then total += x
end
n = 6
while n > 1 do n = n // 2
fn first_even(xs)
  for x in xs do
    if x % 2 == 0 then return x
  end
end
print(first_even([3 8 5]) + total)
```

`rythme etapes` montre :

```text
total = 0

for x in [3 8 5] do
  if x > 4 then total += x
end
  • x = 3
  • x = 8
    → total = 8
  • x = 5
    → total = 13
  → ()

n = 6

while n > 1 do n = n // 2
  • 6 > 1 → true
    → n = 3
  • 3 > 1 → true
    → n = 1
  • 1 > 1 → false
  → ()

print(first_even([3 8 5]) + total)
  • first_even([3 8 5])
    • x = 3
    • x = 8
      → return 8
  → print(8 + total)
  → print(8 + 13)
  → print(21)
21
  → ()
```

### 7.9 Le débogueur : `rythme debug`

```text
rythme debug FICHIER [ARGS...]
rythme dap
```

`rythme debug` lance un programme et le **met en pause** où vous le
demandez, pour regarder les valeurs de ses noms pendant qu'il tourne. Il lit
des commandes à l'invite `(debug)` ; `help` les liste. Rien ne tourne avant
`run` (ou `step`, qui fait une pause à la première ligne) : on peut donc
d'abord poser des points d'arrêt.

| Commande | Courte | Ce qu'elle fait |
|----------|--------|-----------------|
| `break LIGNE`, `break FICHIER:LIGNE`, `break FONCTION` | `b` | un point d'arrêt sur une ligne du programme (ou d'un fichier qu'il utilise avec `use`), ou au début de chaque appel d'une fonction ; une ligne sans code déplace le point d'arrêt à la ligne suivante qui en a |
| `delete [N]`, `breakpoints` | `d` | enlève le point d'arrêt `N` (tous sans `N`) ; les liste |
| `run` | `r` | lance le programme ; après sa fin, le relance (les fichiers sont relus) |
| `continue` | `c` | continue jusqu'au prochain point d'arrêt |
| `next` | `n` | va à l'endroit suivant de cet appel ou de celui qui l'a fait, sans pause dans les fonctions qu'il appelle |
| `step` | `s` | va à l'endroit suivant, aussi dans les fonctions appelées |
| `finish` | `f` | continue jusqu'à ce que cet appel donne son résultat, et le montre |
| `where` | `w` | les appels en cours, le plus profond d'abord, avec leurs arguments et l'endroit où ils sont |
| `frame N` | | choisit l'appel `N` de `where` pour `print`, `locals` et `list` |
| `print EXPRESSION` | `p` | la valeur d'une expression, calculée dans l'appel choisi, avec ses noms |
| `locals` | `l` | les noms visibles dans l'appel choisi et leurs valeurs (au niveau principal : les noms du programme) |
| `list` | | les lignes autour de la ligne courante |
| `quit` | `q` | arrête le programme et le débogueur (la fin de l'entrée aussi) |

Une ligne vide répète `next`, `step`, `finish` ou `continue`.

- **Où il fait une pause.** Le programme peut faire une pause avant chaque
  instruction d'un bloc, au début de chaque corps de fonction (sa première
  instruction quand c'est un bloc), avant la branche de `if` et le cas de
  `match` choisis, et avant chaque expression ou définition du niveau
  principal, dans chaque fichier du programme. Une pause montre l'endroit,
  l'appel avec ses arguments (`fact(n = 2)`) et la **profondeur** : le
  nombre d'appels des fonctions du programme en cours, avec combien sont la
  même fonction quand elle s'appelle elle-même. Les endroits d'une même
  ligne d'un même appel ne font qu'une pause. Un paramètre que chaque
  définition écrit comme un motif est montré par le motif de la définition
  qui s'exécute : `total([x ..rest] = [10 20], acc = 0)`.
- **Appels terminaux.** Un appel en position terminale prend la place du
  cadre de la fonction qui l'appelle (voir
  [4.6](#46-récursion-et-appels-terminaux)) : la pause le dit, et `where`
  montre l'appel remplacé et l'endroit où le premier a été fait. `next` y
  entre donc, puisque l'appelant n'est plus là. Les fonctions intégrées qui
  appellent les vôtres (`map`, `filter`, `fold`...) apparaissent aussi dans
  `where`.
- **Des valeurs seulement.** `print` évalue n'importe quelle expression, avec
  les noms locaux de l'appel choisi et les noms de son fichier, mais
  seulement avec des valeurs : les fonctions intégrées qui affichent, lisent
  l'entrée, écrivent ou suppriment des fichiers, arrêtent le programme ou
  tirent au hasard y sont refusées, et un calcul est arrêté après un million
  d'appels. Regarder ne change jamais le programme.
- **Les erreurs.** Quand une erreur arrête le programme, le débogueur fait une
  pause là où elle s'est produite, avant le message, pour que `where`,
  `locals` et `print` montrent les valeurs qui y ont mené ; `continue` montre
  ensuite le message.
- **Le coût.** Les endroits où le programme peut faire une pause ne sont
  ajoutés qu'au code d'un programme lancé par `rythme debug` ou `rythme dap` :
  sans le débogueur, les programmes tournent à la même vitesse (les mesures
  de `bench/` diffèrent d'environ 1 % au plus).

Avec ce programme, `fact.ry` :

```rythme
fn fact(0) = 1
fn fact(n) = n * fact(n - 1)

fn total([] acc) = acc
fn total([x ..rest] acc) = total(rest acc + x)

print(fact(3))
print(total([10 20] 0))
```

une session :

```text
$ rythme debug fact.ry
Débogage de fact.ry. Faites une pause quelque part avec `break 12` ou `break fonction`, puis `run` ; `help` liste les commandes.
(debug) break 2
point d'arrêt 1 à fact.ry:2
(debug) run
● point d'arrêt 1
→ fact.ry:2  fact(n = 3) · profondeur 1
  2 | fn fact(n) = n * fact(n - 1)
(debug) continue
● point d'arrêt 1
→ fact.ry:2  fact(n = 2) · profondeur 2 (2 appels de `fact` en cours)
  2 | fn fact(n) = n * fact(n - 1)
(debug) where
→ #0 fact(n = 2)  fact.ry:2
  #1 fact(n = 3)  fact.ry:2
  #2 niveau principal  fact.ry:7
`fact` s'appelle lui-même : 2 appels en cours
(debug) print n * 10
20
(debug) delete 1
point d'arrêt 1 enlevé
(debug) finish
`fact` a donné 2
→ fact.ry:2  fact(n = 3) · profondeur 1
  2 | fn fact(n) = n * fact(n - 1)
(debug) break total
point d'arrêt 2 au début de `total`
(debug) continue
6
● point d'arrêt 2 : `total` commence
→ fact.ry:5  total([x ..rest] = [10 20], acc = 0) · profondeur 1
  5 | fn total([x ..rest] acc) = total(rest acc + x)
(debug) next
● point d'arrêt 2 : `total` commence
→ fact.ry:5  total([x ..rest] = [20], acc = 10) · profondeur 1
  (un appel terminal : il a pris la place du cadre de `total`)
  5 | fn total([x ..rest] acc) = total(rest acc + x)
(debug) locals
  x = 20
  rest = []
  acc = 10
(debug) delete
tous les points d'arrêt sont enlevés
(debug) continue
30
Le programme est terminé. `run` le relance, `quit` quitte.
(debug) quit
débogueur arrêté
```

**Dans un éditeur.** `rythme dap` est le même débogueur pour les éditeurs :
il parle le [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/)
sur son entrée et sa sortie standard. L'extension VS Code
([`editors/vscode`](../editors/vscode)) l'utilise pour le type de débogueur
`rythme` : points d'arrêt dans la marge (sur des lignes et des fonctions),
*Exécuter → Démarrer le débogage* (`F5`) sur un fichier `.ry` sans aucun
`launch.json`, la pile des appels, les valeurs des noms (listes,
enregistrements, variantes et dictionnaires s'ouvrent), les expressions
espionnées et la console de débogage (avec la même règle : des valeurs
seulement), pas à pas principal, détaillé, sortant, continuer, pause. Une
configuration de lancement a `program`, et peut avoir `args`, `cwd` et
`stopOnEntry`. Sous `rythme dap`, ce que le programme affiche va dans la
console de débogage, et `input` trouve la fin de l'entrée (l'entrée standard
porte le protocole).

### 7.10 Rythme et les assistants d'IA

Les assistants d'IA et les agents de programmation ont été
entraînés avant que Rythme existe. Rythme leur donne de quoi l'apprendre vite, l'écrire, et corriger leurs
propres erreurs en boucle, sans personne entre les deux : tout le langage en
un texte, une sortie pour les programmes, des corrections exactes, et un
serveur qu'ils peuvent appeler.

**Le langage en un texte.** `rythme help llms` affiche
[`docs/llms-full.txt`](llms-full.txt) : les règles qui diffèrent de Python,
JavaScript et Ruby, la syntaxe par l'exemple (chaque exemple avec ce qu'il
affiche), chaque fonction intégrée sur une ligne, les mots-clés, un tableau
des habitudes des autres langages avec la manière de Rythme, chaque code
d'erreur, et les commandes de la boucle. `rythme help llms.txt` affiche
[`docs/llms.txt`](llms.txt), son index au format
[llms.txt](https://llmstxt.org). Les deux sont produits à partir des sources
(la table des fonctions intégrées, les mots-clés, les explications des codes)
et un test échoue quand les fichiers de `docs/` ne sont pas à jour ; ils sont
toujours en anglais. Donnez le premier à un assistant avant de lui demander
d'écrire du Rythme.

**Une sortie pour les programmes : `--format json`.** `rythme check`, `run`,
`test`, `fix`, `verify`, `explain` et `help` acceptent `--format json`
(n'importe où après la commande, avant le fichier pour `run`). Ils affichent alors un seul document JSON sur la sortie
standard, au lieu des messages pour les personnes, qui restent le défaut :

```sh
$ rythme check --format json somme.ry
```

```json
{"version": 1, "command": "check", "rythme": "5.11.0", "language": "fr",
 "ok": false, "exit_code": 1,
 "files": [{"file": "somme.ry", "ok": false, "errors": 1, "warnings": 0}],
 "summary": {"files": 1, "errors": 1, "warnings": 0, "fixable": 0},
 "diagnostics": [{
   "code": "E003", "severity": "error", "message": "nom inconnu `totl`",
   "file": "somme.ry",
   "range": {"start": {"line": 2, "column": 7, "offset": 29},
             "end": {"line": 2, "column": 11, "offset": 33}},
   "label": "non défini", "labels": [], "notes": [],
   "help": ["vouliez-vous dire `total` ?"],
   "fixes": [{"title": "Remplacer par `total`", "safe": false,
              "edits": [{"file": "somme.ry", "range": {"...": "..."}, "new_text": "total"}]}],
   "trace": [], "explain": "rythme explain E003"}]}
```

- Chaque **diagnostic** a son `code` stable (`null` pour les rares messages
  sans code), sa gravité `severity` (`"error"` ou `"warning"`), le message
  `message`, l'étiquette `label` écrite sous le code et les autres endroits
  (`labels`), les notes `notes`, l'aide `help` (quoi écrire, souvent avec du
  code), les appels `trace` d'une erreur à l'exécution (le plus récent
  d'abord) et les corrections `fixes`. Un **intervalle** `range` a un début
  `start` et une fin `end` (non comprise), chacun avec une ligne `line` et
  une colonne `column` comptées à partir de 1 (en caractères, comme dans les
  messages) et une position `offset` en octets à partir de 0.
- Une **correction** est une liste de modifications `edits` (`range` et
  `new_text`) à appliquer ensemble. Une correction sûre (`safe`) donne
  exactement le programme voulu (`&&` → `and`, `a ? b : c` →
  `if a then b else c`, un `use` manquant) ; sinon c'est une proposition
  probable, comme un nom mal écrit.
- `run` ajoute `stdout`, `stderr` (ce que `debug` a écrit) et `seconds`, et
  son `exit_code` est celui du programme (le code de `exit(code)` aussi).
  `test` donne chaque test avec `passed` et son échec `failure`, un résumé
  `summary` avec `passed`, `failed`, `filtered_out` et `broken_files`, et la
  graine `seed`. `explain` donne le titre `title` et l'explication
  `explanation` d'un code (de tous les codes sans code donné) ; `help` donne
  chaque fonction intégrée (`signature`, `doc`, `example`, ses noms Ruby
  `aliases`, `min_args`, `max_args`), mot-clé, sujet et code, ou l'un d'eux
  (`rythme help map --format json`).
- Les messages sont dans la langue des messages (`--lang`) ; les clés, les
  codes et les valeurs comme `"error"` ne changent jamais.
  `"version": 1` : dans cette version, des champs peuvent seulement être
  ajoutés, jamais retirés ni changés de sens ; un lecteur doit donc ignorer
  les champs qu'il ne connaît pas.
  Avec plusieurs fichiers, `check` donne une seule fois un problème d'un
  fichier que d'autres utilisent, dans `diagnostics` et dans `summary` ; chaque
  élément de `files` compte tout ce qui y a été trouvé.
  [`docs/rythme-output.schema.json`](rythme-output.schema.json) est le
  schéma JSON de chaque document, et les tests vérifient chaque document
  avec lui.
- Les codes de sortie sont ceux de la commande (voir 7.1) : 0 quand le code
  n'a pas d'erreur (avertissements permis) ou que chaque test réussit, 1
  sinon, 2 pour une mauvaise utilisation de la commande (avec alors un
  message pour les personnes sur la sortie d'erreur, et pas de JSON), ou le
  code de `exit(code)` pour `run`.

**`rythme fix`.** `rythme fix FICHIER...` (dans un projet : chaque fichier
du projet) applique les corrections sûres, vérifie à nouveau le fichier et
continue jusqu'à ce qu'il n'y ait plus rien à corriger, car une erreur de
syntaxe peut en cacher une autre. Il affiche chaque correction appliquée,
puis ce qui reste. `--dry-run` affiche les changements sous forme de diff
unifié sans rien écrire (code de sortie 1 quand quelque chose changerait,
pour les scripts), `--all` applique aussi les propositions, et `--format
json` donne les corrections appliquées (`applied`), le `diff` et les
diagnostics qui restent. Le relancer ne change rien. Les mêmes corrections
sont les corrections rapides du serveur de langage.

```text
$ cat habitudes.ry
let x = 3
print(x > 2 && x < 9)
print(x > 2 ? "grand" : "petit")
$ rythme fix habitudes.ry
  ✓ Supprimer `let`
  ✓ Remplacer par `and`
  ✓ Remplacer par `if x > 2 then "grand" else "petit"`
habitudes.ry : 3 correction(s) appliquée(s)
$ cat habitudes.ry
x = 3
print(x > 2 and x < 9)
print(if x > 2 then "grand" else "petit")
```

**Le bac à sable.** `rythme run --sandbox` et `rythme test --sandbox` (ou la
variable `RYTHME_SANDBOX=1`, pour toutes les commandes) lancent un programme
qui ne doit pas toucher à l'ordinateur, par exemple un programme que vous
n'avez pas lu :

- les fichiers et dossiers (`read_file`, `write_file`, `find_files`,
  `temp_folder`...), le web (`http_get`, `http_request`, `read` d'une adresse,
  `serve`...), les autres programmes (`run`, `ask`), les fenêtres et les
  touches donnent un `Err` qui le dit ;
- `file_exists` donne `false`, et `env` donne `None` ;
- `use` ne lit que les fichiers qui finissent par `.ry` ;
- une `async fn` reste aussi dans le bac à sable.

Le programme lit toujours son entrée standard et ses arguments. Le bac à sable
ne limite ni son temps ni sa mémoire : Ctrl+C l'arrête.

**Dans un projet.** `rythme new` écrit aussi un `AGENTS.md` qui dit à un assistant d'IA comment travailler
dans le projet : lire `rythme help llms`, puis boucler sur `rythme check
--format json`, `rythme fix`, `rythme test --format json` et `rythme run
--format json`, qui marchent tous à la racine du projet sans nom de fichier.
Il est en anglais, la langue que ces outils lisent le mieux.

**Le serveur pour les assistants d'IA : `rythme mcp`.** `rythme mcp` est un
serveur du [Model Context Protocol](https://modelcontextprotocol.io) : un
assistant le démarre et lui parle en JSON-RPC, un message par ligne sur son
entrée et sa sortie standard (le transport *stdio* ; versions 2025-06-18,
2025-03-26 et 2024-11-05 du protocole). Ses outils :

| Outil | Ce qu'il fait |
|-------|---------------|
| `run` | vérifie et lance `code` (ou un fichier `file`, dont le nom finit par `.ry`) dans le bac à sable, avec une entrée `stdin`, des arguments `args`, une graine `seed` et une limite `timeout_seconds` ; donne le document de `rythme run --format json` |
| `check` | le document de `rythme check --format json` |
| `test` | le document de `rythme test --format json`, avec un filtre `filter` |
| `fix` | le code corrigé, puis le document de `rythme fix --format json` (`all` pour les propositions aussi) |
| `format` | le code avec sa mise en forme officielle |
| `explain` | l'explication d'un code |
| `help` | une fonction intégrée, un mot-clé, un code ou un sujet (tous sans `name`) |
| `steps` | l'évaluation d'une expression `expression` étape par étape |
| `reference` | tout le langage (`docs/llms-full.txt`) |

`docs/llms-full.txt` et `docs/llms.txt` sont aussi des ressources
(`rythme://docs/llms-full.txt`). Les outils qui lancent du code relancent
`rythme` à chaque appel, dans le bac à sable, et l'arrêtent après 10
secondes (le `timeout_seconds` de l'appel, 60 au plus) ou, sous Linux,
au-delà de 512 Mo de mémoire : un programme qui ne finit jamais ne bloque
jamais l'assistant. Les messages sont dans la langue du serveur :
`rythme --lang fr mcp`.

Pour l'ajouter à **Cursor**, un `.cursor/mcp.json` (ou un `.mcp.json` à la
racine d'un projet, pour les assistants qui le lisent) :

```json
{
  "mcpServers": {
    "rythme": { "command": "rythme", "args": ["--lang", "fr", "mcp"] }
  }
}
```

**VS Code** (GitHub Copilot) lit `.vscode/mcp.json` :

```json
{
  "servers": {
    "rythme": { "type": "stdio", "command": "rythme", "args": ["mcp"] }
  }
}
```

Si `rythme` n'est pas dans le `PATH` de l'assistant, donnez son chemin
complet comme `command`.

**Contribuer avec un agent.** [`AGENTS.md`](../AGENTS.md), à la racine du
dépôt, dit aux agents des contributeurs comment construire et tester Rythme
et quelles sont ses conventions.

<a id="711-lindex-des-paquets"></a>

### 7.11 Les paquets et le registre

Un **registre** trouve et partage des paquets par leur nom, à côté des
dépendances venant d'un dépôt git ou d'un dossier (voir
[7.7](#77-projets-et-paquets)). C'est un serveur, dont le code est dans
[`registry/`](../registry) de ce dépôt : ses pages montrent chaque paquet,
et c'est là que se créent les comptes et leurs jetons d'API.

**Il n'y a pas de registre public pour l'instant.** Une dépendance venant de
git ou d'un dossier n'en a pas besoin. Pour utiliser un registre, le vôtre
par exemple, donnez son adresse : `registry = "https://..."` en haut de
`rythme.toml`, ou la variable `RYTHME_REGISTRY`. Dans cette partie,
`https://packages.example.org` représente cette adresse. Sans elle, les
commandes qui demandent un registre le disent (E025), avec ce qui marche :

```text
$ rythme add mathlib
erreur[E025]: il n'y a pas de registre public des paquets pour l'instant
  = note: ni `rythme.toml` ni la variable RYTHME_REGISTRY ne choisit un registre
  = aide: sans registre, un paquet vient de git ou d'un dossier, dans `rythme.toml` :
      [dependencies]
      mathlib = { git = "https://github.com/quelqu-un/mathlib", tag = "v1.0.0" }
      outils = { path = "../outils" }
  = aide: pour utiliser un registre, écrivez `registry = "https://packages.example.org"` en haut de `rythme.toml`, avec son adresse, ou définissez la variable RYTHME_REGISTRY (voir `rythme help packages`)
  = en savoir plus : `rythme explain E025`
```

Avec un registre :

```text
$ rythme search vecteurs
mathlib 1.2.0   Vecteurs, matrices et quelques nombres
1 paquet(s) trouvé(s) pour `vecteurs` dans https://packages.example.org
Plus sur l'un d'eux : `rythme info mathlib` ; l'ajouter à un projet : `rythme add mathlib`
$ rythme add mathlib
Installation des dépendances de `bonjour`
  ✓ mathlib 1.2.0 : ^1.2.0 depuis le registre (téléchargé)
1 paquet(s) prêt(s)
Ajouté `mathlib = { version = "^1.2.0" }` à rythme.toml (1.2.0)
  mathlib: Vecteurs, matrices et quelques nombres
  utilisez-le avec `use mathlib/FICHIER` (voir `rythme info mathlib`)
```

| Commande | Ce qu'elle fait |
|----------|-----------------|
| `search [MOTS...] [--format json]` | les paquets dont le nom, la description ou les mots-clés contiennent chaque mot, les plus récemment publiés d'abord (sans mots, les 100 plus récents) |
| `info NOM [--format json]` | la description, le dépôt, la licence, les mots-clés, les auteurs, les propriétaires et les versions d'un paquet (les retirées signalées), et sa page |
| `add NOM[@INTERVALLE]...` | ajoute `NOM = { version = "^1.2.0" }` (la version la plus récente) ou l'intervalle donné (`mathlib@1.1` est `^1.1`, `mathlib@=1.1.0` exactement) à la fin de `[dependencies]`, puis installe ; le reste de `rythme.toml` reste tel quel, et si l'installation échoue il est laissé tel quel. Une dépendance du même nom est remplacée |
| `update [NOM...]` | reprend les dépendances (toutes, ou celles nommées) sans `rythme.lock` : la version la plus récente de l'intervalle de chaque paquet du registre, et le commit actuel de chaque tag de git ; puis liste ce qui a changé. `rythme.toml` ne change pas |
| `login` | lit un jeton d'API sur l'entrée standard et le garde pour le registre |
| `logout` | oublie le jeton d'API du registre |
| `publish [--dry-run]` | vérifie le paquet du dossier courant, fait son archive, montre ses fichiers, puis l'envoie ; `--dry-run` n'envoie rien |
| `yank NOM@VERSION [--undo]` | retire une version (`--undo` la rétablit) ; propriétaires seulement |
| `audit` | vérifie que les paquets installés ici sont ceux que leurs auteurs ont signés |

`rythme install` et `rythme update` marchent comme en
[7.7](#77-projets-et-paquets) ; une dépendance du registre est affichée
`^1.2.0 depuis le registre`. `search` et `info` prennent aussi `--update`,
qui ne compte qu'avec un index des paquets (plus bas). `search`, `info`,
`add`, `update`, `publish` et `yank` ont aussi des noms français :
`chercher`, `infos`, `ajouter`, `mettre-a-jour`, `publier`, `retirer`.

**Versions.** Une dépendance du registre donne un intervalle de versions de
la [gestion sémantique de versions](https://semver.org/lang/fr/), avec les
sens de Cargo et de npm :

```toml
[dependencies]
mathlib = { version = "^1.2.0" }    # 1.2.0 ou plus récente, sous 2.0.0 (aussi écrit "1.2.0")
geometrie = { version = "~0.3.1" }  # 0.3.1 ou plus récente, sous 0.4.0
outils = { version = "=1.0.0" }     # exactement 1.0.0
graphiques = { version = ">=1.2.0, <1.5.0" }
```

`^0.3.1` s'arrête sous 0.4.0 et `^0.0.3` ne prend que 0.0.3 : avant 1.0, le
deuxième nombre compte comme le premier. `*` prend n'importe quelle version,
`1.*` n'importe quelle 1.x.y. Une pré-version (`1.0.0-beta.2`) n'est prise
que par un intervalle qui nomme une pré-version des trois mêmes nombres.
`rythme install` installe la version de `rythme.lock` tant qu'elle est dans
l'intervalle, et sinon la version la plus récente de l'intervalle qui n'est
pas retirée ; `rythme update` prend toujours la plus récente. Un intervalle
illisible, ou auquel aucune version ne va, est E025, avec les versions qui
existent.

**Installer.** Pour chaque version, Rythme télécharge son archive (un
`.tar.gz`) avec le programme `curl`, et vérifie que son SHA-256 est la somme
de contrôle que donne le registre (et celle de `rythme.lock`, quand il a la
version). Il liste les entrées de l'archive avec le programme `tar` avant de
l'ouvrir : seulement des fichiers simples et des dossiers, dont les chemins
restent dans le dossier (pas de `/` au début, pas de `..`) ; puis il l'ouvre
dans un nouveau dossier, vérifie à nouveau ce qui a été écrit, et donne à ce
dossier son nom sous `RYTHME_HOME/packages` (`~/.rythme/packages`), d'après
le registre, la version et sa somme de contrôle. Une version déjà là n'est
pas téléchargée à nouveau, et rien d'un paquet ne tourne quand il est
installé. Une archive avec une autre somme de contrôle, ou avec une entrée
refusée, n'installe rien (E025).

**`rythme.lock`.** Un paquet du registre est verrouillé par sa version, le
registre et la somme de contrôle de son archive :

```toml
[[package]]
name = "mathlib"
version = "1.2.0"
registry = "https://packages.example.org"
checksum = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
```

Avec `rythme.lock` et les paquets déjà téléchargés, `rythme install` n'a
besoin ni du registre ni du réseau. Une version de `rythme.lock` est
installée même si elle a été retirée depuis ; si le registre donne pour elle
une autre somme de contrôle que `rythme.lock`, rien n'est installé. Les
paquets qu'utilise un paquet du registre prennent leurs versions dans le
`rythme.lock` du projet qui l'utilise. Les entrées que les versions
précédentes de Rythme écrivaient pour un index des paquets (avec `index`,
`git` et `commit`) se lisent toujours.

**Quel registre.** Dans cet ordre : `registry = "..."` en haut de
`rythme.toml`, puis la variable `RYTHME_REGISTRY` ; il n'y en a pas par
défaut. Son adresse utilise `https://` (`http://` seulement sur cet
ordinateur : `127.0.0.1` ou `localhost`). Quand ni l'un ni l'autre n'en
donne, `rythme install` prend encore les versions de `rythme.lock` sur le
registre qu'il nomme. Un projet qui donne `index = "..."`, ou la variable
`RYTHME_INDEX` quand `RYTHME_REGISTRY` n'est pas définie, utilise à la place
un index des paquets (plus bas).

**`rythme.toml` pour le registre.** Ces clés, en haut, décrivent un paquet ;
`rythme publish` demande les deux premières :

| Clé | Valeur |
|-----|--------|
| `description` | à quoi sert le paquet, en une phrase (au plus 200 caractères) |
| `license` | sa licence, comme `"MIT"` ou `"Apache-2.0"` |
| `repository` | l'adresse de son dépôt git, montrée sur sa page |
| `keywords` | au plus cinq mots en minuscules, comme `["maths", "vecteurs"]` |
| `authors` | comme `["Ada Lovelace <ada@example.com>"]` |
| `registry` | le registre du projet |
| `index` | un index des paquets pour le projet, à la place d'un registre |

**Jetons d'API.** Créez un compte sur le registre, puis un jeton d'API sur
la page de son compte. `rythme login` lit le jeton sur son entrée standard
(collé dans le terminal, qui ne l'affiche pas, ou `rythme login < jeton.txt`),
jamais sur sa ligne de commande, que le shell garde dans son historique. Il
est gardé dans `RYTHME_HOME/credentials.toml` (`~/.rythme/credentials.toml`),
une ligne par registre, un fichier que seul son propriétaire peut lire :

```toml
# The API tokens of `rythme login`, one per registry. Keep this file private.
"https://packages.example.org" = "..."
```

`rythme logout` retire le jeton du registre. La variable `RYTHME_TOKEN`
donne un jeton à la place (pour l'intégration continue).

**Publier une version.** Dans le dossier du paquet, `rythme publish`
vérifie, et liste chaque problème avec la façon de le corriger :

- `rythme.toml` : une version de la gestion sémantique de versions,
  `description` et `license`, les mots-clés, et aucune dépendance venant
  d'un dossier (les dépendances du registre et de git conviennent) ;
- `rythme check` et `rythme test` passent ;
- un jeton d'API est là (pas avec `--dry-run`).

Puis il fait l'archive avec `tar -czf` : `rythme.toml`, chaque fichier `.ry`
(hors des dossiers cachés), et `README`, `LICENSE` (ou `LICENCE`, `COPYING`)
et `CHANGELOG` à la racine, quelle que soit leur extension ; rien d'autre
(pas de `rythme.lock`, pas de liens). Il montre chaque fichier avec sa
taille, la taille de l'archive et sa somme de contrôle, puis l'envoie (`PUT
/api/v1/packages/NOM/VERSION`). Avec `--dry-run`, il s'arrête après les avoir
montrés. Code de sortie 0 quand le paquet est publié (ou prêt, avec
`--dry-run`), 1 sinon.

```text
$ rythme publish --dry-run
Vérification de `formes` 0.1.0 avant de le publier sur https://packages.example.org
Lancement de `rythme check`
✓ src/main.ry : aucun problème trouvé
✓ src/salutation.ry : aucun problème trouvé
✓ tests/salutation_test.ry : aucun problème trouvé
Lancement de `rythme test`
Exécution de 1 test(s)
  ✓ bonjour
1 test(s) : 1 réussi(s), 0 échoué(s) (2 ms)

L'archive formes-0.1.0.tar.gz : 5 fichier(s), 646 octets
  README.md (344 octets)
  rythme.toml (115 octets)
  src/main.ry (111 octets)
  src/salutation.ry (67 octets)
  tests/salutation_test.ry (149 octets)
  somme de contrôle : sha256:b170db784801207e20bb9911a97c48a1e8b26023c449c88a0577260b4d3590d0
Rien n'a été envoyé (--dry-run) : `rythme publish` l'envoie à https://packages.example.org
```

**Votre signature.** `rythme publish` signe le paquet avec une clé qui reste
chez vous : `RYTHME_HOME/signing.key` (`~/.rythme/signing.key`), faite la
première fois, un fichier que seul son propriétaire peut lire, ou la variable
`RYTHME_SIGNING_KEY`, avec le texte de ce fichier, pour l'intégration continue.
La signature est un fichier de plus dans l'archive, `rythme.sig`, et porte sur
tous les autres (`--dry-run` ne signe rien).

```text
  signée avec votre clé : ed25519:4b1f0c...
```

`rythme install` la vérifie, écrit `signé` sur la ligne du paquet, et
`rythme.lock` garde la clé (`key = "ed25519:..."`) : une version suivante avec
une autre clé, ou sans signature, est refusée (E025), qui que ce soit qui
l'envoie, même le registre. La première installation fait confiance au
registre ; les suivantes, seulement à l'auteur. **Gardez une copie de
`signing.key` en lieu sûr** : sans elle, les projets qui utilisent vos paquets
refusent vos prochaines versions, tant que chacun n'a pas supprimé l'entrée du
paquet dans son `rythme.lock`. Les personnes qui publient un paquet ensemble
partagent une clé. Un paquet sans signature s'installe comme avant.

`rythme audit` regarde les paquets déjà installés : chacun est-il signé avec la
clé de `rythme.lock`, et un fichier a-t-il changé depuis ? Pour un paquet venant
de git, ses fichiers doivent être ceux du commit. La commande ne télécharge rien
et ne lance rien ; son code est 1 quand un paquet n'est pas ce que dit
`rythme.lock` : elle convient à l'intégration continue.

```text
$ rythme audit
✓ mathlib 1.2.0 : signé par son auteur, ed25519:4b1f0c...
✗ shapes 0.1.1 : ses fichiers ne sont pas ceux que son auteur a signés
    /home/ada/.rythme/packages/shapes-1f2e/0.1.1
```

Une version publiée ne change jamais : pour en corriger une, publiez une
nouvelle version. Chaque refus du registre est E025, avec ce que dit le
registre et la façon d'en sortir :

| Réponse | Pourquoi |
|---------|----------|
| 401 | pas de jeton d'API, ou un jeton faux ou révoqué : relancez `rythme login` |
| 403 | le paquet appartient à d'autres comptes : choisissez un autre `name` |
| 409 | la version est déjà publiée : augmentez `version` |
| 413 | l'archive dépasse 10 Mo (64 Mo une fois décompressée) |
| 422 | le registre refuse `rythme.toml` (ce qu'il dit est affiché) |
| 429 | trop de requêtes : attendez une minute |
| 503 | le registre ne peut pas joindre son stockage : réessayez dans un moment |

`rythme yank NOM@VERSION` retire une version : elle n'est plus jamais
choisie, mais un projet dont le `rythme.lock` l'a l'installe encore.
`rythme yank NOM@VERSION --undo` la rétablit. Seuls les propriétaires du
paquet peuvent faire l'un ou l'autre.

**Sécurité.** Tout ce qui vient du registre est vérifié avant d'être
utilisé : les noms de paquets sont des noms Rythme (donc `rythme info ../x`
est refusé avant toute requête) ; le registre n'est joint qu'en https, curl
reçoit l'adresse, les en-têtes et le jeton sur son entrée standard, jamais
sur sa ligne de commande ; chaque archive doit avoir la somme de contrôle du
registre et de `rythme.lock`, ses entrées sont des fichiers simples et des
dossiers qui restent dans leur dossier, et le `rythme.toml` de la version
doit avoir le nom et la version que donne le registre ; les textes du
registre sont affichés sans caractères de contrôle ; et rien d'un paquet ne
tourne quand il est installé ou ajouté (seul `rythme publish` lance
`rythme check` et `rythme test`, sur votre propre paquet). Sans `curl` ou
`tar` (tous deux fournis avec Windows 10, macOS et Linux), le message le dit.

**Pour les programmes.** `search` et `info` acceptent `--format json` : un
document (`"command": "search"` ou `"info"`, voir
[`rythme-output.schema.json`](rythme-output.schema.json)) avec `ok`,
`exit_code`, le `registry` (son adresse ; `index` est alors `null`), les
`packages` trouvés (ou le `package`, avec ses `owners` et ses `versions`,
dont le `commit` est `null`), et les `diagnostics`.

**Un index des paquets à la place.** Avant le registre, les paquets se
trouvaient dans un **index des paquets** : un dépôt git (ou un dossier) avec
un fichier par paquet, `packages/NOM.toml`, dans le TOML de `rythme.toml`.
Un projet peut toujours en utiliser un, comme avant : `index = "..."` en
haut de `rythme.toml` (une adresse, ou un dossier relatif au projet), ou la
variable `RYTHME_INDEX`. Une adresse utilise `https://`, `ssh://` (ou
`git@hôte:chemin`) ou `file://` ; un dossier qui contient un dossier
`packages` est lu tel quel, ce qui convient à un index partagé dans une
école ou une équipe.

```toml
name = "mathlib"
description = "Vecteurs, matrices et quelques nombres"
repository = "https://github.com/quelqu-un/mathlib"
license = "MIT"
keywords = ["maths", "vecteurs"]
authors = ["Quelqu'un <quelqu-un@example.com>"]

[[version]]
version = "1.2.0"
tag = "v1.2.0"
commit = "4d868c2b0f6c1e1a8d7b8f5d3c2a1b0e9f8d7c6b"
checksum = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
```

`yanked = "pourquoi"` dans un `[[version]]` la retire. Un paquet d'un index
est une dépendance venant de git au commit de l'index, dont les fichiers
doivent avoir sa somme de contrôle : `sha256:` suivi du SHA-256 de, pour
chaque fichier du commit dans l'ordre des octets de son chemin, son mode
(`100644`), une espace, son chemin et un octet nul, puis sa taille en
octets, un octet nul et son contenu (pour un sous-module : son commit et un
octet nul). Il est verrouillé avec sa version, l'index, son adresse, son
tag, son commit et cette somme. Rythme garde une copie d'un index git dans
`RYTHME_HOME/index` et la lit sans réseau : `search` et `info` lisent la
copie (`--update` prend la plus récente), `add` et `update` prennent d'abord
la plus récente ; sans réseau, la copie présente est utilisée, avec un
avertissement.

Avec un index, `rythme publish` vérifie ce qu'il vérifiait avant le
registre (`description`, `license` et `repository` ; le paquet à la racine
de son dépôt git, sans rien à valider ; le tag de la version sur le commit
courant, et dans le `repository` ; le nom et la version dans l'index), puis
affiche l'entrée à ajouter à l'index par une pull request : Rythme n'envoie
rien. `rythme publish --verify FICHIER...` vérifie des entrées d'un index,
pour les vérifications de ses pull requests : chaque clé connue, le nom du
fichier, et pour chaque version que le commit est dans le dépôt, que le tag
est ce commit, que les fichiers ont la somme de contrôle, et que son
`rythme.toml` a ce nom, cette version et aucune dépendance venant d'un
dossier.

### 7.12 Un programme à donner : `rythme build`

`rythme build` fait d'un programme un seul fichier exécutable, qui se lance
sur un ordinateur sans Rythme : donnez-le, il démarre comme n'importe quel
autre programme.

```rythme
nom = if len(args()) > 0 then args()[0] else "le monde"
print("Bonjour, {nom} !")
```

```text
$ rythme build salut.ry
salut est construit pour linux-x86_64 : 1 fichier(s) Rythme, 10.7 Mo.
Il se lance sans Rythme : ./salut
$ ./salut Ada
Bonjour, Ada !
```

- Le programme est d'abord vérifié, comme par `rythme check` : un programme
  avec des erreurs n'est pas construit, et ses erreurs s'affichent comme
  d'habitude. Ses avertissements s'affichent alors, et plus quand il tourne.
- Le fichier contient le programme et chaque fichier qu'il utilise : les
  fichiers de `use` et, dans un projet (voir [7.7](#77-projets-et-paquets)),
  les fichiers de son `src/` et de ses paquets installés. `rythme build`
  sans fichier, à la racine d'un projet, construit son programme, au nom du
  projet (le `.gitignore` de `rythme new` le laisse hors de git).
- Les fichiers que le programme lit (`read_file("data/stock.csv")`...) ne
  sont pas à l'intérieur : donnez-les avec lui. Comme avec `rythme run`, un
  chemin relatif est cherché dans le dossier actuel, celui où le programme
  est lancé, pas dans le dossier du programme.
- Chaque mot donné au programme est le sien : `./salut --help` donne
  `["--help"]` à `args()`, et `options()` les lit comme après
  `rythme salut.ry`. Sa sortie, ses erreurs et son code de sortie sont ceux
  de `rythme run`.
- `-o SORTIE` choisit le fichier à écrire ; par défaut, le nom du fichier
  sans `.ry`, dans le dossier actuel (avec `.exe` pour Windows). Un dossier,
  un tube ou un périphérique est refusé, jamais remplacé.
- `--for SYSTÈME` construit pour un autre système : `linux-x86_64`,
  `linux-arm64`, `macos-arm64`, `macos-x86_64`, `windows-x86_64`,
  `windows-arm64`, ou `wasm` (voir plus bas). Rythme
  télécharge le `rythme` prêt à l'emploi de ce système, de sa propre
  version, depuis le dossier qu'utilisent les installeurs, vérifie sa somme
  SHA-256 et l'extrait avec `tar` (`unzip` pour Windows quand `tar` ne sait
  pas) ; `RYTHME_DOWNLOAD_URL` remplace ce dossier. Un `rythme` plus ancien
  que `rythme build` est refusé : il lirait les arguments du programme comme
  ses commandes. Sans `--for`, le programme est pour cet ordinateur.
  `rythme targets` montre ces systèmes, et quoi écrire pour chacun.
- `--native` fait du **code machine**, pour cet ordinateur seulement (pas avec `--for`). Le programme affiche exactement la
  même chose et s'arrête avec les mêmes erreurs ; il est 3 à 9 fois plus
  rapide quand il calcule, et pas plus rapide quand il travaille sur des
  textes. Rien d'autre n'est à installer : la première fois, Rythme
  télécharge son compilateur (15 Mo) depuis le même dossier que `--for`,
  vérifie sa somme de contrôle et le garde dans `~/.rythme/native/` (ou
  `RYTHME_HOME`) ; `RYTHME_NATIVE` donne le chemin d'un autre. Une très
  grande fonction qui s'appelle elle-même peut être refusée, avec sa ligne,
  et rien n'est alors écrit : sans `--native`, `rythme build` en fait aussi
  un programme.
- `--for wasm` fait un seul fichier `.wasm`, pour tous les systèmes. Ce qui
  le lance lui donne les dossiers qu'il peut utiliser, et rien d'autre : avec
  [wasmtime](https://wasmtime.dev), `wasmtime --dir . salut.wasm Ada` donne
  le dossier actuel. Le programme calcule, affiche, lit son entrée et ses
  fichiers comme ailleurs. Il n'a ni réseau, ni `run`, ni fenêtre, ni touches
  une par une (ces fonctions donnent un `Err`, ou une erreur, qui le dit), et
  pas de fils : une tâche (`async fn`) va jusqu'au bout quand on l'appelle ;
  une tâche sans fin bloque donc le programme, même avec `await_for`. Les
  fonctions que le langage appelle (`map`...) s'emboîtent environ 200 fois,
  et non des milliers de fois.
- Pour macOS, le programme est signé à nouveau (ad hoc,
  `codesign --force -s -`) quand `codesign` est là, c'est-à-dire quand il
  est construit sur un Mac. Construit sur un autre système, il peut avoir
  besoin de cette commande sur le Mac avant de démarrer :
  `codesign --force -s - salut`.
- Comment ça marche : le fichier est une copie de `rythme`, suivie des
  fichiers Rythme et d'une fin fixe que `rythme` cherche au démarrage. Le
  programme lit ses fichiers là : il n'en écrit aucun sur le disque.

---

### 7.13 Ce qui est prouvé : `rythme verify`

`rythme verify fichier.ry` regarde les promesses d'un programme
([4.12](#412-promesses--requires-ensures-invariant-where)) sans le lancer, et
dit ce que l'on sait de chacune, pour **toutes** les valeurs, pas seulement pour
celles d'un test. Pour ce fichier, `moitie.ry` :

```rythme
fn moitie(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
x = int(input())
print(moitie(4))
print(moitie(x))
```

`rythme verify moitie.ry` :

```text
rythme verify moitie.ry        rythme 5.11.0 · sha256:b78a32058903

Contracts           PARTIAL      2 PROVED, 1 CHECKED
Division by zero    PROVED       2 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         NOT PROVED   ce que fait `input` n'est pas connu ici

moitie.ry:3  ensures result * 2 == n  PROVED   par les règles des entiers
    en s'appuyant sur : n: Int; requires n % 2 == 0
moitie.ry:7  requires n % 2 == 0      PROVED   par les règles des entiers
moitie.ry:8  requires n % 2 == 0      CHECKED  cela dépend d'une valeur inconnue ici

S'appuie sur ceci, sans l'avoir prouvé : les règles des entiers, le compilateur, la machine virtuelle (TESTED) ; les types écrits dans le code
Laisse de côté : les autres erreurs qui arrêtent un programme, son temps et sa mémoire

Overall: NOT FULLY VERIFIED
```

| Mot | Ce qu'il veut dire |
|-----|--------------------|
| `PROVED` | vraie chaque fois que le programme passe là, pour toutes les valeurs, si ce sur quoi elle s'appuie est vrai |
| `CHECKED` | on ne sait pas : regardée pendant l'exécution, qui s'arrête si elle est fausse |
| `BROKEN` | un cas où elle est fausse a été trouvé ; il est montré |
| `NOT PROVED` | on ne sait pas, et rien ne la regarde : seulement pour `Termination`, le programme finit-il toujours ? |

Elle regarde aussi les divisions (le diviseur n'est-il jamais 0 ?) et les indices
(`xs[i]`, `d[k]` : `i` est-il toujours dans la liste, ou la clé dans le dictionnaire ?), et les `unwrap(x)` et `expect(x ...)`
(y a-t-il toujours une valeur ?). Ceux qui ne sont pas prouvés sont montrés.

- Ce qu'elle comprend : les entiers, `+`, `-`, `*`, `//`, `%`, les comparaisons,
  `and`, `or`, `not`, `if`, `match`, les boucles, les appels, les longueurs des
  listes et des textes, `abs`, `min`, `max`. Le reste n'est pas faux : il est
  `CHECKED`.
- Et les nombres à virgule, par leur ordre : après `if x > 0.0`, `1 / x` ne divise pas par 0 ;
  le produit de deux nombres qui ne sont pas sous 0 n'est pas sous 0. Les règles sont celles de la machine, qui
  arrondit : `a + b > a` n'est pas prouvé pour un `b` au-dessus de 0, car `1e20 + 1.0` vaut `1e20`, mais
  `a + b >= a` l'est. Quand un calcul donne `nan`, la comparaison d'une promesse arrête le programme
  avec sa propre erreur (E005).
- Elle suit aussi les éléments des listes, à travers `all`, `map`, `filter`,
  `push`, `+`, `take`, `drop`, `sort`, `reverse`, `unique`, `slice`, `sum` et
  `xs[i] = v`. Écrivez ce qui est vrai de chaque élément avec `all`.
- Et les champs des enregistrements (`{..p x: 3}`, `p.x += 1`), et les clés des
  dictionnaires : après `if contains(d k)`, ou dans `for k v in d`, `d[k]` est là.
- Et les textes, par leur longueur, à travers `+`, `"{...}"`, `take`, `drop`,
  `t[i]`, `trim`, `repeat`, `pad_left`... : après `if t != ""`, `t[0]` est là.
- Et les Option et les Result : après `if is_some(x)`, `if x != None` ou
  `Some(v) ->`, il y a une valeur. `first(xs)` en a une quand `len(xs) > 0`,
  `get(xs i)` quand `i` est dans la liste, `get(d k)` quand la clé est là.
- Et les types à plusieurs cas : dans un `match`, chaque cas sait que ceux d'avant
  n'ont pas pris la valeur, et `s` a le même cas et les mêmes champs la deuxième
  fois. Après tous les cas du type, il ne reste rien.
- Et les fonctions données à d'autres : dans `map(xs moitie)`, `xs |> filter(pair)`,
  `fold(xs 0 ajoute)` ou `deux_fois(moitie 3)`, le `requires` de `moitie` est jugé pour les
  valeurs qu'elle reçoit. Une fonction gardée dans une liste, ou donnée à du code qui
  n'est pas suivi, est `CHECKED`.
- Écrivez les types des paramètres : `n: Int`. Sans eux, `n` peut être n'importe
  quoi, et presque rien ne se prouve.
- `requires` est jugé à chaque appel, `ensures` une fois dans la fonction, à partir
  de ses seuls `requires`.
- Dans une boucle, elle trouve seule ce que chaque tour garde, quand c'est simple : un nombre
  qui ne passe jamais sous 0 ou sous sa première valeur, un autre qui ne dépasse pas `len(xs)`,
  deux qui changent ensemble, la longueur que prend une liste, et ce que `ensures all(result ...)` dit d'elle.
  Le rapport dit `CHECKED` quand cela ne suffit pas : écrivez le reste avec `invariant`.
- Une preuve peut s'appuyer sur quelque chose : un type écrit, ou une promesse que
  le programme vérifie avant d'arriver là. Le rapport nomme chacune.
- Rien du programme n'est lancé, sauf ses fonctions qui ne font que calculer, sur
  quelques centaines de petites valeurs, pour chercher une promesse `BROKEN`.

Pour une liste, `all` le dit :

```rythme
fn moyenne(xs: List(Int)) -> Int
  requires len(xs) > 0
  requires all(xs fn(x) = x >= 0)
  ensures result >= 0
  sum(xs) // len(xs)
end
fn positifs(xs: List(Int)) -> List(Int)
  ensures all(result fn(x) = x > 0)
  gardes = []
  for x in xs do
    if x > 0 then gardes = push(gardes x)
  end
  gardes
end
print(moyenne([4 6]) positifs([3 -1 2]))
```

Ici tout est `PROVED`, y compris que le programme finit. Avec des nombres à virgule :

```rythme
fn total(prix: List(Float) remise: Float) -> Float
  requires all(prix fn(p) = p >= 0.0)
  requires remise >= 0.0 and remise <= 1.0
  ensures result >= 0.0
  somme = 0.0
  for p in prix do somme += p
  somme * (1.0 - remise)
end
fn de(faces: Int) -> Int
  requires faces > 0
  ensures result >= 1 and result <= faces
  floor(random() * faces) + 1
end
print(total([2.5 4.0] 0.5) de(6) <= 6)
```

Pour un enregistrement
ou un dictionnaire, les noms des champs et les types suffisent :

```rythme
fn depot(compte: {solde: Int} montant: Int)
  requires montant > 0
  ensures result.solde > compte.solde
  {..compte solde: compte.solde + montant}
end
fn comptes(mots: List(Text)) -> Dict(Text Int)
  trouves = dict()
  for m in mots do
    if contains(trouves m) then trouves[m] += 1 else trouves[m] = 1
  end
  trouves
end
print(depot({solde: 5} 3) comptes(["a" "b" "a"]))
```

Pour un texte et une Option :

```rythme
fn initiales(prenom: Text nom: Text) -> Text
  requires prenom != "" and nom != ""
  ensures len(result) == 2
  prenom[0] + nom[0]
end
fn plus_grand(xs: List(Int)) -> Option(Int)
  ensures is_some(result) == (len(xs) > 0)
  meilleur = first(xs)
  for x in xs do
    invariant is_some(meilleur) == (len(xs) > 0)
    if meilleur != None and x > unwrap(meilleur) then meilleur = Some(x)
  end
  meilleur
end
print(initiales("Ada" "Lovelace") plus_grand([3 8 5]) unwrap(plus_grand([2])))
```

Pour un type à plusieurs cas, et des fonctions données à d'autres :

```rythme
type Forme = Point | Carre(cote: Int) | Groupe(formes: List(Forme))
fn moitie(n: Int) -> Int
  requires n > 0
  ensures result >= 0
  n // 2
end
fn taille(f: Forme) -> Int
  ensures result >= 0
  match f
    Point -> 0
    Carre(n) if n > 0 -> n
    Carre(n) -> 0 - n
    Groupe(formes) -> fold(formes 0 fn(total x) = total + taille(x))
  end
end
print(map([4 6] moitie) taille(Groupe([Carre(3) Point])))
```

Ici aussi, tout est `PROVED` : `taille` ne s'appelle que sur les parties de `f`, donc elle finit.

`Termination` est `PROVED` quand chaque fonction qui s'appelle elle-même, ou qui en
appelle d'autres qui reviennent à elle, et chaque `while`, se rapproche de sa fin à
chaque fois : un entier qui n'est pas sous 0 diminue, une liste raccourcit, ou l'appel
porte sur une partie de la valeur, comme une branche d'un arbre. Un `for` finit toujours. Écrivez la condition pour
que cela se voie : `if n <= 1 then ...` plutôt que `if n == 0 then ...`, qui ne finit
jamais pour `-1`.

La dernière ligne est `FULLY VERIFIED` quand tout est `PROVED`, `BROKEN` quand une
promesse est fausse, et `NOT FULLY VERIFIED` sinon, ce qui n'est pas une faute : le
code de sortie est 1 seulement pour `BROKEN`, ou quand le fichier a des erreurs. Le
rapport ne parle ni des autres erreurs qui peuvent arrêter un programme, ni de
son temps, ni de sa mémoire. Il croit le compilateur, la machine virtuelle et ses
propres règles, qui sont testés, pas prouvés.

`--format json` donne le même rapport à un programme. Le nom français de la
commande est `rythme prouver`.

### 7.14 Où passe le temps : `rythme profile`

`rythme profile fichier.ry` (`rythme profiler`) lance un programme, puis dit où son
temps est passé. Pour ce fichier, `premiers.ry` :

```rythme
fn est_premier(n)
  for d in 2..n - 1 do
    if n % d == 0 then return false
  end
  true
end

fn premiers(limite)
  trouves = []
  for n in 2..limite do
    if est_premier(n) then trouves = push(trouves n)
  end
  trouves
end

print(len(premiers(5000)))
```

`rythme profile premiers.ry` :

```text
669

Temps du programme : 74.62 ms

  fonction     appels  temps propre        avec ses appels
  est_premier   4 999      73.65 ms  99 %         73.65 ms   99 %  premiers.ry:1
  premiers          1       0.66 ms   1 %         74.50 ms  100 %  premiers.ry:8

  ligne           appels     temps
  premiers.ry:16       3  74.62 ms  100 %  print(len(premiers(5000)))
  premiers.ry:11   5 668  74.27 ms  100 %  if est_premier(n) then trouves = push(trouves n)
  premiers.ry:2        0  73.34 ms   98 %  for d in 2..n - 1 do
```

- **appels** : combien de fois la fonction a été appelée. C'est compté, pas estimé.
- **temps propre** : passé dans la fonction elle-même ; les fonctions sont dans cet
  ordre, et la première est celle à améliorer.
- **avec ses appels** : le même, avec tout ce qu'elle appelle.
- Une **ligne** montre le temps de tout ce qui part d'elle : les appels qui y sont
  écrits, ou les tours de sa boucle.

Ici, `est_premier` essaie tous les diviseurs : `if d * d > n then return true` en haut
de sa boucle rend le programme plus de dix fois plus rapide.

Le programme fait ce qu'il fait avec `rythme run` : même affichage, même code de
sortie, même erreur ; ses arguments suivent le fichier. Le rapport est sur la sortie
d'erreur : `rythme profile fichier.ry > resultat.txt` ne garde que le résultat. `--seed N`
et `--sandbox` marchent comme avec `run`. Le programme est plus lent pendant qu'il est
suivi ; le temps de ce travail n'est pas compté. Ce qui prend moins d'un demi pour cent
du temps n'est pas dans le texte, mais il est dans `--format json`, dont les temps sont en
secondes.

Ce que font les fonctions `async` dans leurs tâches n'est pas suivi : le temps passé à
les attendre est celui d'`await`.

### 7.15 Rythme dans une application

Une application Android, iPhone ou Mac, ou un programme en C, peut ouvrir un
programme Rythme et appeler ses fonctions ; les valeurs voyagent en JSON. Sa
page dit comment, avec un exemple en Kotlin et en Swift : [embed.fr.md](embed.fr.md).

### 7.16 Combien de temps prennent des programmes : `rythme bench`

`rythme bench a.ry b.ry` lance chaque programme plusieurs fois et montre leurs
temps. Chaque ligne après la première dit ce qu'elle vaut face à la première :

```
  programme      temps                entre
  boucle.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry     19.87 ms  19.50 ms – 20.66 ms  2.1 fois plus rapide

30 lancements de chacun, démarrage compris. Le temps est la médiane ; 8 lancements sur 10 sont dans l'intervalle.
```

- Le temps est celui de `rythme run`, du démarrage à la fin. Les programmes
  tournent une fois avant la mesure, puis à tour de rôle : un ordinateur occupé
  les ralentit ainsi tous. Leur entrée est vide et ce qu'ils affichent n'est
  pas montré ; s'ils n'affichent pas la même chose, le rapport le dit.
- `entre` va du dixième au quatre-vingt-dixième lancement sur cent. Quand ces
  intervalles se rejoignent, le rapport dit `pas de différence nette`.
- `--runs N` fixe le nombre de lancements (1 à 10000). Sans cette option, il y
  en a de 5 à 30 : aucun nouveau tour ne commence après environ 3 secondes par
  programme.
- `--native` mesure aussi le code machine que `rythme build --native` fait de
  chaque programme, sur sa propre ligne.
- Les mots après `--` sont les arguments de chaque programme. Sans fichier, à
  la racine d'un projet, `bench` mesure le programme du projet.
- `--format json` donne le rapport en JSON
  ([schéma](rythme-output.schema.json)), avec le temps de chaque lancement.
  `--against ANCIEN.json` compare avec un tel rapport, gardé avant : chaque
  ligne dit ce que le programme vaut face à lui-même.

Le code de sortie est 0, ou 1 quand un programme s'arrête sur une erreur (elle
est montrée, et rien n'est mesuré) ou est nettement plus lent que dans le
rapport donné à `--against` ; 2 pour des options fausses.

## Annexe A. Grammaire

Cette grammaire, en EBNF, décrit la syntaxe acceptée par l'interpréteur.
`{ x }` signifie zéro ou plusieurs `x`, `[ x ]` un `x` facultatif. `NL` est
un retour à la ligne ou un `;` (plusieurs de suite comptent pour un). Dans
`( )`, `[ ]` et `{ }`, `NL` est ignoré, sauf dans un bloc imbriqué ; ailleurs,
les règles de continuation de
[1.9](#19-retours-à-la-ligne--et-lignes-de-continuation) s'appliquent. Une
virgule finale est permise dans toute liste séparée par des virgules.

```text
program      = { NL } { item ( NL | EOF ) } ;
item         = type_def | test_def | use_def | statement ;
statement    = fn_def | binding | change | jump | expression ;

binding      = pattern_atom [ ":" type ] "=" expression ;
change       = NAME ( "+=" | "-=" | "*=" | "/=" ) expression
             | NAME part { part } ( "=" | "+=" | "-=" | "*=" | "/=" ) expression ;
part         = "." MEMBER | "[" expression "]" ;       (* 4.2 *)
jump         = "break" | "continue" ;                  (* dans une boucle seulement, 3.20 *)
fn_def       = "fn" NAME [ "?" ] "(" [ parameters ] ")" [ "->" type ]
               [ "if" expression ] body ;
parameters   = parameter { "," parameter } ;
parameter    = pattern [ ":" type ]
             | NAME [ ":" type ] "=" expression ;      (* les derniers, 4.5 *)
body         = "=" expression
             | NL { promise NL } block_end ;
promise      = ( "requires" | "ensures" | "invariant" ) expression ;   (* 4.12 *)
block_end    = { statement NL } [ statement ] "end" ;
type_def     = "type" CTOR [ "(" NAME { "," NAME } ")" ] "=" [ "|" ] variant { "|" variant }
               [ "where" expression ] ;                 (* après le seul variant, 4.12 *)
variant      = CTOR [ "(" [ field { "," field } ] ")" ] ;
field        = NAME [ ":" type ] ;
test_def     = "test" PLAIN_TEXT body ;
use_def      = "use" PLAIN_TEXT ;

expression   = or_expr ;
or_expr      = and_expr { "or" and_expr } ;
and_expr     = not_expr { "and" not_expr } ;
not_expr     = "not" not_expr | comparison ;
comparison   = pipe [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) pipe ] ;
pipe         = range { "|>" step } ;
step         = primary { "." MEMBER } [ "(" [ arguments ] ")" ] { postfix } ;
range        = sum [ ".." sum ] ;
sum          = product { ( "+" | "-" ) product } ;
product      = unary { ( "*" | "/" | "//" | "%" ) unary } ;
unary        = "-" unary | power ;
power        = primary { postfix } [ "**" unary ] ;
postfix      = "(" [ arguments ] ")" | "[" expression "]" | "?"
             | "." MEMBER ;                         (* 3.8 *)
arguments    = expression { "," expression } ;

primary      = INT | FLOAT | TEXT | SYMBOL | "true" | "false" | NAME | CTOR
             | "(" ")" | "(" expression ")"
             | "[" [ list_item { "," list_item } ] "]"
             | "{" [ record_item { "," record_item } ] "}"
             | "fn" "(" [ parameters ] ")" [ "->" type ] body
             | "if" expression "then" expression [ "else" expression ]
             | "if" expression "then" ( binding | change | jump )   (* comme instruction *)
               [ "else" ( expression | binding | change | jump ) ]
             | "if" expression "then" lignes
               { "else" "if" expression "then" lignes } [ "else" lignes ] "end"
             | "match" expression NL case { NL case } NL "end"
             | "for" for_param { for_param } "in" expression "do" loop_body
             | "while" expression "do" loop_body
             | "return" [ expression ]
             | "do" block_end ;
loop_body    = block_end
             | statement ;            (* sur la ligne de "do", sans "end" *)
lignes       = NL { statement NL } ;
list_item    = [ ".." ] expression ;
record_item  = ".." expression | KEY ":" expression | NAME ;
case         = pattern [ "if" expression ] "->" ( expression | binding | change | jump ) ;
for_param    = pattern_atom [ ":" type ] ;

patterns     = pattern { "," pattern } ;
pattern      = pattern_atom { "|" pattern_atom } ;
pattern_atom = "_" | NAME
             | CTOR [ "(" [ patterns ] ")" ]
             | [ "-" ] INT | [ "-" ] FLOAT | PLAIN_TEXT | SYMBOL | "true" | "false"
             | "(" ")" | "(" pattern ")"
             | "[" [ list_patterns ] "]"
             | "{" [ field_pattern { "," field_pattern } ] "}" ;
list_patterns = ".." [ NAME ] [ "," ]
             | pattern [ "," [ list_patterns ] ] ;
field_pattern = KEY ":" pattern | NAME | ".." ;

type         = CTOR [ "(" type { "," type } ")" ] | NAME "." CTOR
             | NAME | "[" type "]"
             | "{" [ KEY ":" type { "," KEY ":" type } ] "}"
             | "fn" "(" [ type { "," type } ] ")" "->" type ;   (* 4.10 *)

MEMBER       = NAME [ "?" ] | CTOR | mot-clé | mot réservé ;
SYMBOL       = ":" NAME [ "?" ] ;
KEY          = MEMBER | PLAIN_TEXT ;
```

Remarques :

- `binding` : quand une instruction commence par `(`, `[`, `{` ou un
  constructeur suivi de `(`, et que la parenthèse, le crochet ou l'accolade
  qui le ferme est suivi de `=`, la partie gauche est lue comme un motif.
  Sinon, l'instruction est lue comme une expression et, si `=` suit, cette
  expression est transformée en motif : seuls un nom, `_`, un constructeur
  sans champs et un littéral y sont acceptés (sinon E001, avec une
  indication pour `f(x) = ...`), ou un nom suivi de parties, qui est un
  `change` (`xs[0] = ...`, `e.x = ...`).
- `jump` : rien ne peut suivre `break` ou `continue` sur la même ligne. Dans
  un fichier qui se sert du mot comme nom, c'est ce nom.
- `promise` : seulement en haut du corps d'une `fn` (`requires`, `ensures`) ou d'un
  `for` ou d'un `while` sur plusieurs lignes (`invariant`), et quand le fichier
  n'a pas de nom qui donne un autre sens à la ligne.
- `field_pattern` : `..` suivi d'un nom (`{nom, ..autres}`) est E001.
- `NAME [ "?" ]` : un seul nom seulement quand le `?` touche le nom et que
  les règles de [1.4](#14-noms) le disent ; sinon le `?` est l'opérateur
  `postfix`. Un `NAME` suivi d'un `?` qui fait partie du nom (`majeur?`) est
  aussi un `primary`.
- Les formes retirées dans Rythme 3.0 (`#{` dans un texte,
  `unless ... then`, un appel sans parenthèses, un bloc `do |x| ... end` ou
  `{ |x| ... }` après un appel) ne font
  pas partie de la grammaire : l'interpréteur les reconnaît seulement pour
  signaler E028 et le code à écrire à la place
  ([5.6](#56-codes-derreur-et-davertissement)).
- `SYMBOL` : `:` suivi directement d'un nom, sauf le `:` qui suit un nom de
  champ après `{` ou `,` ([2.14](#214-symbol)), et le `:` qui suit un nom
  juste après `(` (`fn f(x:Int)`, un type) ; un `?` collé au nom fait partie du symbole
  (`:pair?`), jamais l'opérateur `postfix`.
- `binding` avec un type : une instruction qui commence par un NAME suivi
  de `:` est un nom avec son type, et `=` doit suivre le type ; après un
  motif entre crochets, `:` peut aussi venir avant `=`.
- `fn_def`, `"fn"` dans `primary` : `->` après les paramètres n'est lu comme
  le type du résultat que si `=`, un retour à la ligne ou (pour `fn_def`)
  `if` suit le type ; sinon c'est E001 (`fn(x) -> x * 2` : les fonctions
  utilisent `=`).
- Dans `match`, la valeur examinée doit finir sur la ligne de `match`, et les
  cas peuvent être séparés par des lignes vides ; `end` peut suivre le dernier
  cas sur la même ligne. Dans les blocs, `end` peut suivre la dernière
  instruction sur la même ligne.
- `then` et `else` peuvent être précédés de retours à la ligne ; les retours
  à la ligne sont sautés après `then`, `else`, `->`, `=` et chaque opérateur
  binaire.
- Dans `step`, `x |> e.f(a)` appelle `e.f`, le champ `f` de
  l'enregistrement `e` ou la fonction `f` du module `e`, avec `x` suivi de
  `a` (voir [3.6](#36-enchaînements-)).
- `"." MEMBER` lit un champ d'un enregistrement ou d'une variante, ou une
  définition d'un module donné par `use` ; un appel qui le suit appelle ce
  qu'il lit ([3.8](#38-champs-et-appels-de-méthode)).
- Parenthèses, blocs et autres constructions s'imbriquent sur au plus 256
  niveaux, et une expression a au plus 1000 niveaux de profondeur, chaque
  opérateur, appel, indice et champ comptant pour un (E001, voir
  [l'annexe B](#annexe-b-limites-de-limplémentation)).

## Annexe B. Limites de l'implémentation

| Limite | Valeur | Erreur |
|--------|--------|--------|
| chiffres d'un nombre entier (Int), dans le code, comme résultat ou lu par `int` | 100 000 | E023 |
| éléments d'une liste (construite par un intervalle, `+`, `..xs`, `repeat`, `flatten`, `flat_map`, `chars`) | 50 000 000 | E023 |
| longueur d'un texte (construit par `+`, `{...}`, `join`, `replace`, `repeat`, `pad_left`, `pad_right`) | 100 000 000 octets en UTF-8 | E023 |
| imbrication des parenthèses, crochets, blocs et autres constructions dans le code | 256 niveaux | E001 |
| profondeur d'une expression : chaque opérateur, appel, indice ou champ compte pour un niveau, donc `1 + 1 + ...` contient au plus 1000 nombres | 1000 niveaux | E001 |
| textes imbriqués dans des `{...}` de textes | 32 niveaux | E001 |
| appels imbriqués (non terminaux) | plus de 600 000 avec `rythme` (un peu moins par des fonctions comme `map`), 600 dans le playground | E014 |
| étapes de `rythme etapes` : montrées pour chaque expression ; en tout ; profondeur d'une expression en cours d'évaluation | 200 (`--max`) ; 10 000 000 ; 10 000 niveaux, 1 200 dans le playground | — |
| chiffres de `round(x chiffres)` | ramenés entre −15 et 15 | — |
| décimales de `text(x decimales)` | de 0 à 100 | E023 |
| indentation de `to_json(valeur indentation)` | de 0 à 16 espaces | E023 |
| codes de sortie | de 0 à 255 | E023 |

Les appels terminaux et les fonctions de listes (`map`, `fold`, `sort`...) ne
comptent pas comme des appels imbriqués, et `parse_json` et `to_json` lisent
et écrivent des données imbriquées sur des centaines de milliers de niveaux
(indentées par `to_json(valeur indentation)`, de telles données seraient
trop grandes : E023).
