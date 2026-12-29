# Le compilateur : du texte aux instructions

Première partie : ce que fait Rythme 4.1, lu dans le code. Seconde partie : la HIR et la MIR, dans la
crate `crates/rythme-ir`. Elles **existent et sont vérifiées**, mais seule `rythme-native`, une autre crate à part, s'en sert (`rythme build --native`) : la
commande `rythme` ne dépend d'aucune des deux, et la VM reçoit toujours ses instructions de `compile.rs`.

## Aujourd'hui, étape par étape

| Étape | Fichier | Reçoit | Donne |
|---|---|---|---|
| 1. les mots | `crates/rythme-syntax/src/lexer.rs`, `lex` | le texte, le numéro du fichier | `Lexed` : les mots, leur place, les commentaires `##` |
| 2. les phrases | `crates/rythme-syntax/src/parser.rs`, `parse` | `Lexed` | `Vec<Item>`, l'**AST** (`crates/rythme-syntax/src/ast.rs`) |
| 3. les autres fichiers | `src/driver.rs`, `crates/rythme-syntax/src/modules.rs` | les `use` | les modules chargés ; `geometry.area` devient un seul nom |
| 4. la vérification | `crates/rythme-vm/src/check.rs`, `crates/rythme-vm/src/types.rs` | l'AST, les noms déjà connus | des erreurs et des avertissements |
| 5. les noms numérotés | `crates/rythme-vm/src/compile.rs` | l'AST, une fonction à la fois | l'arbre `Node` : la forme intermédiaire d'aujourd'hui |
| 6. les instructions | `crates/rythme-vm/src/vm/gen.rs` | `Node` | `Chunk` : la liste d'instructions de la fonction |
| 7. l'exécution | `crates/rythme-vm/src/vm/run.rs`, `crates/rythme-vm/src/interp.rs` | `Chunk` | le résultat |

Les étapes 1 à 4 se font pour tout le programme avant d'exécuter la première ligne : une faute de nom au
bas du fichier empêche le haut d'afficher quoi que ce soit. Les étapes 5 et 6 se font ensuite : toutes
les fonctions d'un fichier d'abord, puis chaque ligne hors d'une fonction juste avant qu'elle ne tourne
(`Interp::exec_items`).

### Les mots et les phrases

Le parser est écrit à la main, par **descente récursive** : une fonction Rust par forme du langage, qui
appelle les autres. Il peut relire un fichier jusqu'à quatre fois pour décider où finissent les `if`
sans `end` (`IfEnds`), et garde alors l'erreur qui va le plus loin. Une expression ne peut pas dépasser
1 000 niveaux.

L'AST garde le programme presque tel qu'il est écrit. Deux détails comptent pour la suite :

- `total += x` y est déjà `total = total + x` (un `Let` et un `Binary`). Et rien n'y dit si `total = ...`
  crée un nom ou change un nom existant : `compile.rs` le décide plus tard.
- ses éléments n'ont **pas de numéro**. Les outils les retrouvent par leur place dans le texte (`Span`).

### Les types

`check.rs` déduit les types (`types::Ty`) et ne dit une erreur que s'il est **certain**. Les types
trouvés servent aux messages, à `hover` et aux signatures (`check::analyze_all`), puis **sont oubliés** :
ni `compile.rs` ni la VM ne les reçoivent. La VM regarde donc le type de chaque valeur à chaque
opération. C'est la première chose qu'une HIR peut améliorer.

### Entre l'AST et la VM : l'arbre `Node`

Une forme intermédiaire **existe** donc, contrairement à ce que laisse penser le cahier des charges.
`compile::Node` ressemble à l'AST, mais :

- un nom local est un numéro (`Local(1)`), un nom pris à la fonction qui entoure aussi (`Captured(0)`) ;
- `total = ...` est devenu `Set` (nouveau), `Assign` (il existe) ou `SetGlobal` (nom du programme) ;
- `and` et `or` sont à part, car ils ne calculent pas toujours leur droite.

C'est une HIR **partielle** : elle n'a ni types, ni vue d'ensemble (une fonction à la fois), et elle est
jetée dès que les instructions sont faites.

### Les noms

| Nom | Comment il est trouvé |
|---|---|
| local | un numéro de case, choisi par `Compiler::resolve` ; le bloc le plus proche d'abord |
| pris à une fonction qui entoure | copié dans la fonction quand elle est créée (`captures`) |
| d'une fonction locale voisine | `Sibling` : les fonctions écrites l'une après l'autre se voient |
| du programme | cherché dans la table `Globals` à l'exécution, avec une mémoire à l'endroit de l'appel (`GlobalSite`) |
| d'un autre fichier | gardé sous un nom préparé, comme `#3.area` ; un nom privé, comme `#p2._x` (`Sym::stored`) |

Un nom est un entier (`Sym`, `crates/rythme-base/src/symbol.rs`) : comparer deux noms ne lit pas leur texte.

**La même question est résolue trois fois** : par `check.rs`, par `compile.rs` et par `lsp/index.rs`,
chacun avec ses règles écrites à part. Chaque nouveauté du langage (la 4.1 en avait plusieurs) doit donc être
écrite trois fois, à l'identique. C'est le meilleur argument pour une HIR.

### Les places et les messages

- **`Span`** (`crates/rythme-base/src/source.rs`) : le numéro du fichier, l'octet de début, l'octet de fin. Il suit chaque
  mot, chaque élément de l'AST, chaque `Node`, et chaque instruction (`Chunk::spans`, deux places par
  instruction). Le texte des fichiers est dans une table du fil d'exécution (*thread*) en cours.
- **`Diagnostic`** (`crates/rythme-base/src/diagnostic.rs`) : une erreur, avant ou pendant l'exécution, toujours du même
  type : code, message, place, places secondaires, aides, corrections, appels en cours. Une étape qui
  peut échouer rend `Fallible<T>`, soit `Result<T, Box<Diagnostic>>`.
- Le message est **traduit et mis en forme à sa création**, par `t!`. Il n'existe pas sous une forme
  neutre que l'on traduirait à la fin.
- L'affichage est à un seul endroit : `Driver::report`, puis `diagnostic::show`. `--format json` et
  l'éditeur lisent la même structure.

Rien n'est à changer là. Une règle seulement pour la suite : **HIR et MIR gardent les `Span`**, sinon le
programme natif ne pourrait plus montrer où est l'erreur.

## `rythme-ir` : deux formes, une seule réponse à chaque question

```text
 AST ──► HIR ──► MIR ──► instructions de la VM (à faire)
      noms      ordre   └► code machine (NATIVE.md)
      types     exact
```

- **HIR** (*high-level*, « haute ») : encore un arbre, encore les mots de Rythme. Chaque nom est un
  numéro, chaque expression a un type, et `=` dit s'il crée ou s'il change.
- **MIR** (*mid-level*, « moyenne ») : plus d'arbre. Des **blocs** d'instructions simples, et des sauts
  entre les blocs. Une boucle est un bloc qui revient à un autre.
- **SSA** : la règle de la MIR. Chaque valeur est calculée à **un seul** endroit et ne change plus.
  `total += x` ne change pas `total` : il calcule une nouvelle valeur, `v8`, à partir de l'ancienne, `v4`.
  Savoir d'où vient une valeur devient immédiat, et c'est ce que demande un optimiseur.

| Fichier de `crates/rythme-ir/src` | Fait |
|---|---|
| `syntax.rs` | tout ce qui est pris à `rythme` : l'AST, les places, les noms, les types. Le seul à changer quand `rythme-syntax` existera |
| `hir.rs`, `mir.rs` | les types Rust des deux formes, commentés un par un : c'est là qu'il faut les lire |
| `resolve.rs` | AST → HIR : les noms |
| `types.rs` | les types certains, avec **les mêmes règles** pour la HIR et la MIR |
| `lower.rs` | HIR → MIR |
| `pass.rs` | les passes : elles simplifient la MIR |
| `verify.rs` | relit chaque forme et refuse celle qui est cassée |
| `show.rs` | le texte des deux formes |

Pour voir les formes d'un programme :

```bash
cargo run -p rythme-ir --example dump -- fichier.ry                   # tout
cargo run -p rythme-ir --example dump -- fichier.ry mir               # hir, mir ou passes
cargo run -p rythme-ir --example dump -- fichier.ry passes fold dead  # seulement ces passes
```

Ce que la crate ne sait pas dire est refusé (`Unsupported(quoi, où)`), jamais approché. Pour la 4.1,
aucun programme accepté par le vérificateur n'est refusé.

### La HIR

1. **Un type est certain ou vaut `Any`.** Un programme sans types écrits reste accepté et reste exact.
   `Never` : aucune valeur n'arrive ici (`return x`). `Int` veut dire « entier », petit ou grand.
2. **`x.f(a)` reste `Method`** : on ne sait qu'à l'exécution si `f` est un champ ou une fonction. La HIR
   dit à côté quelle fonction `f` désigne ici.
3. **`async`, la documentation et le texte de la fonction** restent dans `def`, l'AST d'origine : `help(f)`,
   le débogueur et l'aide en ont besoin.
4. **Un nom du programme (`Global`) dit ce qu'il est sûrement** : une fonction de ce fichier que rien ne
   remplace, une fonction du langage que rien ne remplace, ou une valeur à lire au moment de s'en servir. Un
   appel n'est direct que dans les deux premiers cas, et avec un nombre d'arguments possible.
5. **Chaque ligne hors d'une fonction est à part** : elle ne partage que des noms du programme avec les autres.

### La MIR

1. **Des paramètres de bloc**, au lieu des « phi » des livres : un bloc dit ce qu'il attend, chaque saut le
   donne. C'est aussi la forme de Cranelift : la traduction est directe.
2. **Une erreur n'est pas un saut.** Presque tout peut échouer en Rythme (`a + b` avec un texte). Écrire un
   saut à chaque fois doublerait la MIR. La règle : une instruction dont `effect` vaut `Fails` ou `Acts`
   peut quitter la fonction avec une erreur. Le natif ne l'écrit pas non plus tant que rien ne
   rattrape une erreur : le runtime la montre et arrête le programme.
3. **`effect` décide de ce qu'un optimiseur a le droit de faire** :

| `effect` | Exemple | Inutile, peut-elle partir ? |
|---|---|---|
| `None` | une constante, `a == b`, `a + b` si l'un est sûrement un `Float` et l'autre un nombre | oui |
| `Reads` | lire un nom du programme qui a sûrement une valeur | oui, mais elle ne passe pas devant ce qui agit |
| `Fails` | `a + b`, `xs[i]`, un texte peut-être trop long | **non** : l'erreur disparaîtrait |
| `Acts` | un appel, donner une valeur à un nom du programme, un tour de boucle | **non** |

Même `Int + Int` est `Fails` : le résultat peut dépasser la taille permise.
4. **Un motif devient des questions** (`Test`) suivies de sauts. Prendre une partie d'une valeur (`Part`,
   `Rest`, `Field`) ne vérifie plus rien : il faut que la question ait été posée avant, sur le chemin.
5. **`x.f` et `x.f(a)`** sont écrits en entier : la question « a-t-il ce champ ? », puis les deux chemins. La
   fonction est trouvée avant le calcul des arguments, comme dans la VM.

### La vérification

`verify` relit chaque forme après chaque étape et **après chaque passe**, dans les tests et les constructions
de développement. Une forme refusée est toujours une faute du compilateur, jamais du programme.

| Forme | Vérifié |
|---|---|
| les deux | les numéros existent ; un nom du programme dit « sûrement donné » l'est, par une ligne d'avant ou par une question |
| HIR | chaque nom local a une valeur avant d'être lu ; `new` crée vraiment ; chaque fonction est créée à un seul endroit ; les fonctions d'un groupe prennent les mêmes valeurs ; `break` est dans une boucle ; les types, calculés à nouveau, sont les mêmes |
| MIR | chaque valeur est calculée une fois, et lue seulement là où elle existe sûrement, quel que soit le chemin ; chaque saut donne le bon nombre de valeurs ; chaque appel direct, le bon nombre d'arguments |
| MIR, les types | aucun type n'en dit plus que ce qui est certain ; ce qu'un `for` parcourt est sûrement une liste |
| MIR, les erreurs | ce qui peut échouer a une place dans le texte ; une partie est prise après sa question |
| une passe | rien de ce qui peut échouer ou agir n'est perdu, ajouté, déplacé, ni privé de sa place. Une opération qui peut échouer **reste écrite**, ou devient la constante qu'elle donne toujours |

Ce n'est pas une preuve que le programme est bien traduit : la vérification voit une forme cassée, pas une
forme juste qui dirait autre chose. C'est le rôle des tests, ci-dessous.

### Les passes

Quatre, simples. Aucune ne change un résultat, une erreur, ni sa place. `pass::module` les lance toutes
jusqu'à ce que plus rien ne change ; `pass::run` lance celles que l'on choisit, **même une seule**.

| Passe | Fait |
|---|---|
| `fold` | calcule ce qui est connu (`4 * 10 + 2`), sauf si c'est une erreur ou un grand nombre ; choisit le côté d'un `if` connu |
| `copies` | un paramètre de bloc qui reçoit toujours la même valeur est cette valeur |
| `dead` | enlève ce que personne ne lit, si `effect` le permet. Un appel ou une opération qui peut échouer n'est jamais mort |
| `jumps` | réunit deux blocs qui se suivent toujours, saute par-dessus un bloc vide |

Elles enlèvent peu aux programmes du dépôt : 91 484 instructions avant, 89 786 après. Leur but est une MIR
propre, pas encore la vitesse.

### Ce que les tests montrent

| Test de `crates/rythme-ir/tests` | Résultat |
|---|---|
| `corpus` : tous les `.ry` du dépôt | sur 1 271, le vérificateur de Rythme en refuse 111, exprès ; tous les autres deviennent une HIR et une MIR justes (8 153 corps), et le restent après chaque passe, seule ou avec les autres |
| `names` : les noms trouvés, comparés à `compile.rs` | les mêmes, pour 2 406 fonctions et celles écrites dedans, valeurs par défaut comprises |
| `run` : la MIR et la VM donnent-elles la même chose ? Affichage, valeurs, erreur, message, place | oui, pour 1 112 programmes du dépôt (195 finissent par une erreur) et pour les programmes au hasard |
| `fold` : les calculs de la passe, comparés à la VM | les mêmes, pour 4 368 opérations sur des valeurs extrêmes |
| `text` : les textes attendus de quelques programmes | `tests/golden/` ; `RYTHME_IR_WRITE=1` les écrit à nouveau |
| `broken` : des formes cassées exprès | chacune est refusée, avec la bonne raison |

Les nombres sont ceux du 27 décembre 2026. Les programmes au hasard ont été lancés une fois en grand, avec la
vérification après chaque passe, sans aucun écart :

- 60 000 petits programmes tirés, 12 088 acceptés par le vérificateur et comparés ;
- 30 000 programmes qui changent des parties de listes, d'enregistrements et de dictionnaires, tous comparés ;
- 2 000 programmes plus longs, avec des boucles, `break`, `continue` et des valeurs par défaut : 1 814 comparés
  (les trois quarts finissent par une erreur), 140 refusés par le vérificateur, le reste trop long.

**Trois limites.** La MIR est lancée par un petit évaluateur de test, lent, qui demande à la VM ses fonctions et
ses messages d'erreur : il compare le compilateur, pas une seconde bibliothèque. Les programmes avec `async`
(8 dans le dépôt) et ceux qui sont trop longs pour les tests (40) deviennent une MIR vérifiée, mais leur
résultat n'est **pas** comparé. Ceux qui ouvrent une fenêtre non plus.

### Les nouveautés de la 4.1

`break`, `continue`, les valeurs par défaut et `p.x = 3` sont lus dans l'AST et comparés à la VM comme le reste :
affichage, ordre des calculs, message et place des erreurs.

- **`break` et `continue`** sont des sauts : vers la fin de la boucle, ou vers le tour suivant.
- **Une valeur par défaut** : la fonction a **une entrée de plus** par argument que l'on peut omettre (`starts`).
  Cette entrée calcule la valeur, à chaque appel, en voyant les paramètres d'avant, puis continue comme un appel
  complet. `verify` refuse une valeur par défaut qui lit un paramètre d'après, ou un `continue` sans boucle.
- **`grille[y].x += 1`** : une seule instruction, `Change`, avec tout le chemin. Le nom est lu d'abord, puis les
  positions, puis la valeur. Tout est vérifié avant de changer : après une erreur, rien n'a changé.

### Ce qui a changé par rapport à la proposition

- `Stop` (un arrêt du débogueur, avec les noms visibles) **n'existe pas encore** dans la MIR. Il faudra
  l'ajouter avant que la VM ne passe par elle.
- `Switch` n'existe pas : un `match` est une suite de questions, essayées dans l'ordre. Choisir d'un coup selon le
  constructeur sera une passe, si une mesure le demande.
- `Replace` (changer une liste sur place) est devenu `Change`. La MIR ne dit pas encore qui tient une valeur
  pour la dernière fois.
- Les lignes hors d'une fonction ont chacune leur corps, au lieu d'un seul pour tout le fichier.

## Un exemple, du texte à la VM

```text
fn addition(xs)
  total = 0
  for x in xs do
    total += x
  end
  total
end
```

**La HIR.** Chaque nom a son numéro. `new` crée, `set` change : c'est la question que l'AST laissait ouverte.

```text
fn addition(xs#0)
  new total#1 = 0
  for x#2 in xs#0
    set total#1 = (total#1 + x#2)
  total#1
```

**La MIR, après les passes.** À droite, la place dans le texte, puis le type s'il est certain. `v8:total` :
la valeur 8, l'une de celles du nom `total`.

```text
b0(v0:xs)
  v1:total = const 0                         ; 2:11 Int
  v2 = items v0:xs 1                         ; 3:12 List
  v3 = const 0                               ; 3:3 Int
  goto b1(v1:total v3)
b1(v4:total v5)                              ; ? Int
  next v2 v5 b2() done b3()
b2(v6:x v7)                                  ; ? Int
  v8:total = v4:total + v6:x                 ; 4:11
  turn                                       ; 3:3
  goto b1(v8:total v7)
b3()
  return v4:total
```

`b1` commence un tour, avec `total` et la position ; `b2` reçoit `x` et la position suivante. `v4` vaut `v1` au
premier tour, `v8` aux suivants : c'est tout ce que dit la SSA.

**Les instructions de la VM.** À gauche, celles de Rythme 4.0.2. À droite, celles qu'une **maquette**, hors du
dépôt, tirait de la MIR. Cette traduction n'est pas dans `rythme-ir` : elle est à faire.

```text
4.0.2                                    depuis la MIR
 0  Const { dst: 1, k: 0 }                0  Const { dst: 1, k: 0 }
 1  Move { dst: 2, src: 0 }               1  Take { dst: 3, src: 0 }
 2  ForPrep { list: 2, names: 1 }         2  ForPrep { list: 3, names: 1 }
 3  Const { dst: 3, k: 1 }                3  Const { dst: 4, k: 1 }
 4  ForNext { list: 2, dst: 4, to: 8 }    4  ForNext { list: 3, dst: 2, to: 7 }
 5  Add { dst: 1, a: 1, b: 4 }            5  Add { dst: 1, a: 1, b: 2 }
 6  Const { dst: 6, k: 2 }                6  Loop { to: 4 }
 7  Loop { to: 4 }                        7  Return { src: 1 }
 8  Const { dst: 5, k: 3 }
 9  Return { src: 1 }
```

Les lignes 6 et 8 de gauche rangent un `()` que personne ne lit : la valeur du corps, puis celle du `for`. La MIR
les voit et les enlève. `Take` remplace `Move` : la liste est lue pour la dernière fois, il n'y a rien à
copier.

### Ce que la maquette a montré

La maquette était un petit programme d'essai, hors du dépôt. Elle ne traduisait vers la VM qu'une partie du
langage : les nombres, les noms, `=`, `+=`, les opérateurs, `if` et `for`. Son code tournait dans la VM de
4.0.2, sans la changer.

**Même résultat** que le code d'aujourd'hui pour six listes, messages et places compris : vide, entiers et
nombres à virgule, dépassement de 64 bits, `1 + true` (E005), `3` au lieu d'une liste (E005), deux
millions d'éléments.

**La vitesse n'est pas gagnée d'avance.** Meilleur de 15 appels, 2 millions d'éléments, 7
lancements sur une machine partagée :

| Fonction | 4.0.2 | depuis la MIR |
|---|---:|---:|
| `addition`, ci-dessus | 24 à 28 ms | 19 à 23 ms |
| le plus grand, avec `if x > best` dans la boucle | 40 à 46 ms | 44 à 52 ms |

La seconde est **plus lente**. `vm/gen.rs` réunit « comparer puis sauter » en une instruction (`JumpCmp`) et
la maquette ne le fait pas ; elle range aussi des valeurs que personne ne lit au retour d'un `if`. Donc :

> Le nouveau chemin doit savoir faire **toutes** les réunions d'instructions de `vm/gen.rs` avant de le
> remplacer. Tant que ce n'est pas mesuré sur tout `bench/`, l'ancien reste celui du programme publié.

## Ce qui est à faire, en bref

| Élément | État |
|---|---|
| AST, vérificateur, messages, places | existe |
| HIR, avec les noms et les types certains | existe dans `rythme-ir`, vérifiée ; seule `rythme-native` s'en sert, pas `rythme` |
| MIR en SSA, sa vérification, son texte, quatre passes | existe dans `rythme-ir`, vérifiée ; seule `rythme-native` s'en sert, pas `rythme` |
| noms résolus une fois pour tous | partiel : trois fois dans `rythme`, une quatrième dans `rythme-ir`, comparée à celle de `compile.rs` |
| types donnés à la suite du compilateur | partiel : la HIR et la MIR les ont ; ce qu'un appel donne reste inconnu (`Any`) |
| MIR → instructions de la VM, les arrêts du débogueur | à faire |
| MIR → code machine | existe dans `rythme-native`, pour presque tout le langage : [NATIVE.md](NATIVE.md) |

L'ordre des travaux est dans [MIGRATION.md](MIGRATION.md).
