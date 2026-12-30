# Le code natif

`rythme build --native fichier.ry` fait d'un programme un vrai programme de **code machine**, pour l'ordinateur où il est
construit : Linux et macOS, x86_64 et ARM64, et Windows x86_64. Les 675 programmes de référence que `rythme` accepte donnent
**exactement la même chose**, à l'octet près.

**La réponse normale reste la machine virtuelle** : `rythme fichier.ry` et `rythme build` ne changent pas. `--native` est une
option, pour un programme qui calcule beaucoup.

```text
$ rythme build --native fib.ry
fib est construit pour linux-x86_64 (code machine) : 1 fichier(s) Rythme, 10.6 Mo.
$ ./fib
```

Il ne demande **aucun outil** : ni compilateur C, ni éditeur de liens. La première fois, `rythme` télécharge le sien,
`rythme-native` (15 Mo), depuis le dossier des installeurs, vérifie sa somme SHA-256 et le garde dans `native/VERSION/`,
à côté des autres fichiers de `rythme`.

Dans le dépôt, sans rien télécharger :

```text
cd crates/rythme-native
cargo run --release -- build fichier.ry -o programme     # un programme pour ce système
cargo run --release -- object fichier.ry --target aarch64-apple-ios -o fichier.o     # seulement le code machine
```

## Ce qui marche

Tout Rythme :

| | Détail |
|---|---|
| valeurs | entiers sans limite, `Float`, `Bool`, `()`, symboles, textes, listes, fiches, dictionnaires, ensembles, valeurs d'un `type`, `Option`, `Result` |
| changements | `xs[i] = v`, `r.x += 1`, `d["a"][0] = v` : sur place quand rien d'autre ne tient la valeur, sinon une copie |
| choix | `if`, `match`, plusieurs définitions, conditions, tous les motifs |
| boucles | `while`, `for` sur tout ce qui se parcourt, `break`, `continue`, `return` au milieu |
| fonctions | récursion, appels terminaux **sans limite**, valeurs par défaut, fonctions en valeur, données, rendues, gardées dans une liste |
| promesses | `requires`, `ensures`, `invariant`, `decreases`, `where`, vérifiées comme avec `rythme` |
| fonctions du langage | toutes, avec `help`, `check_all`, et `serve`, `play`, `app` |
| tâches | `async fn`, `await`, les délais, l'annulation, les canaux : chaque tâche lance le code machine |
| fichiers | plusieurs (`use`), et leurs fonctions et leurs types |
| erreurs | le même message, la même place, la même liste des appels, le même code de retour que `rythme`, en huit langues |

## Ce qui est refusé

Depuis la 5.7, **aucun programme de référence**. Il reste deux refus, rares, faits avant d'écrire un fichier et avec la ligne en
cause : une fonction qui s'appelle elle-même et tient des milliers de valeurs à la fois (voir E014 plus bas), et un morceau
de code si grand que le compilateur y prendrait toute la mémoire. `rythme build`, sans `--native`, en fait un programme.

Le fichier de sortie doit être nouveau, ou un fichier ordinaire. Un dossier, un lien, un `/dev/...` ou un fichier du
programme sont refusés. Le programme est écrit à côté puis renommé : entier, ou pas du tout.

## Comment c'est fait

```text
 fichier.ry ─► HIR ─► MIR ─► functions ─► facts ─► counts ─► Backend (Cranelift) ─► objet ─► link ─┐
                                                                                             ├─► programme
               rythme, sans ses commandes, compilé par Rust ───────────► runtime ─────────────────┘
```

**AOT** (*ahead of time*, « à l'avance ») : le code machine est fait sur la machine du développeur. Le JIT (pendant
que le programme tourne) n'est pas permis aux applications ordinaires d'iOS.

**Le runtime** est la partie écrite en Rust que le code machine appelle. C'est un programme entier, construit une fois et
porté par `rythme-native`. Un programme natif est **une copie du runtime, suivie de son code machine**. Au démarrage, le
runtime trouve ce code à la fin de son propre fichier, le met en mémoire, corrige ses adresses, puis interdit d'y écrire
avant de le lancer. C'est pour cela qu'aucun éditeur de liens n'est nécessaire.

| Fichier | Ce qu'il fait |
|---|---|
| `src/functions.rs` | rend directes les fonctions connues ; fait des boucles de `map`, `filter`, `fold`... |
| `src/facts.rs` | refuse ce qui n'est pas accepté ; trouve ce qui est certain dans tout le programme |
| `src/kinds.rs` | les genres : entre quelles bornes reste un entier, ce que contient une liste |
| `src/inline.rs` | les petites fonctions de calcul, écrites où elles sont appelées |
| `src/ways.rs` | ce que disent les `if` déjà passés : sous `if i < n`, `i` est plus petit que `n` |
| `src/counts.rs` | dit où un grand nombre, un texte ou une liste gagne ou perd un propriétaire ; relit son propre plan à chaque fois |
| `src/lib.rs` | l'interface `Backend` : aucun type de Cranelift n'en sort |
| `src/cranelift.rs` | le seul fichier qui connaît Cranelift |
| `src/link.rs` | réunit les morceaux de l'objet et écrit le programme |
| `runtime/src/load.rs` | le démarrage : le code machine, de la fin du fichier à la mémoire |
| `runtime/src/list.rs`, `map.rs` | les listes, les fiches et les valeurs des types ; les dictionnaires et les ensembles |
| `runtime/src/quick.rs`, `numbers.rs` | les fonctions du langage les plus courantes, sans copie de ce qu'elles reçoivent |
| `runtime/src/given.rs` | celles qui en reçoivent une autre (`sort_by`, `find`, `update`...) : elles appellent le code machine directement |
| `runtime/src/bridge.rs`, `calls.rs` | le passage vers les valeurs de `rythme` et retour, pour toutes les autres |
| `runtime/src/tasks.rs` | les tâches : ce qui leur est envoyé, leurs noms à elles, leur fin |
| `runtime/src/failure.rs` | une erreur, et où elle est rattrapée |
| `runtime/src/written.rs` | une fonction comme elle est écrite, pour `help` |
| `runtime/src/alloc.rs` | la mémoire des petites valeurs |

Les deux règles de départ tiennent :

1. **Cranelift vit dans une seule crate**, avec son propre workspace et son propre `Cargo.lock`. `rythme`, Facile, le
   playground et le registre ne le compilent pas. La crate demande Rust 1.98.
2. Une seule interface :

```rust
pub trait Backend {
    /// Un fichier objet pour `target`, à réunir avec le runtime.
    fn object(&self, program: &Program, target: &Target, options: Options) -> Result<Vec<u8>, Refused>;
}
```

### Les valeurs

Une valeur est deux mots : ce qu'elle est, et ses bits. Quand son genre est certain, elle voyage seule dans un
registre du processeur. `facts` regarde tout le programme : si une fonction ne reçoit que des `Float`, son
paramètre est un `Float`.

**Les entiers.** Un `Int` n'a pas de limite, mais presque tous tiennent dans 64 bits. Depuis la 5.9, `facts` calcule entre
quelles bornes reste chaque nombre : `x % 10` est entre 0 et 9, `len(xs)` a un maximum, et `if i < n` borne `i` là où il est
vrai. Si le résultat tient sûrement dans 64 bits, `a + b` est **une seule instruction**. Sinon, elle regarde les deux genres,
ajoute, regarde si le processeur signale un débordement, et appelle alors le runtime. Un nombre faux est donc impossible par
oubli : c'est le chemin lent qui est appelé.

Reste `i += 1` dans une boucle dont rien ne borne le nombre de tours. Ajouter 1 024 à la fois au plus, en partant de 2⁶² au plus,
demande des mois de calcul avant de dépasser 64 bits. Ces nombres gardent donc un seul registre, et l'addition vérifie quand
même : au bout de ces mois, le programme s'arrêterait avec un message, jamais avec un nombre faux.

Dans une boucle `for i in 1..n`, `n` a aussi une limite, même si rien ne le dit : une plage de plus de 50 millions de nombres est
refusée. Un `while j <= n` à l'intérieur en profite.

**Une fonction en deux versions.** Rien ne dit que `fib(int(args()[0]))` reçoit un petit nombre. La fonction est alors faite
deux fois : une pour toute valeur, une pour les entiers de 64 bits. L'appel regarde ce qu'il donne, et choisit. Dans la seconde,
tout ce qui précède s'applique : `fib(n - 1)` y va tout droit.

Les grands entiers, les textes, `print` et **tous les messages d'erreur** sont le code de `rythme` lui-même. Rien n'est
récrit.

**Une boucle en deux copies.** Dans `x = 3 * x + 1`, rien ne dit que `x` garde 64 bits. Le code est alors écrit deux fois dans la
même fonction. La première copie fait comme si aucun calcul ne débordait : ses nombres tiennent dans un registre. Au premier
résultat trop grand, elle passe à la seconde, juste avant ce calcul, avec toutes ses valeurs ; la seconde le refait avec un nombre
long, et finit la fonction. Ce qui est compté l'est de la même façon dans les deux, donc rien n'est perdu au passage. Une fonction n'a
ses deux copies que si une boucle y gagne ; celles des tâches n'en ont pas (`Facts::quick`, `Copies`).

**Une petite fonction, écrite sur place.** `fn norm(x y) = x * x + y * y` ne fait que calculer : rien, à part son résultat, ne montre
qu'elle a été appelée. Son code est alors écrit là où elle est appelée, avec le cas courant seulement. Dans tout autre cas (un nombre
qui déborde, une division par zéro, une promesse non tenue), il s'arrête, et l'appel habituel refait tout depuis le début : c'est lui
qui trouve le nombre long, ou l'erreur avec la liste des appels (`inline.rs`).

### Les listes

Les éléments sont dans une **rangée** : un compteur de propriétaires, le nombre de places écrites, le nombre de places
prévues, puis les éléments. Depuis la 5.9, plus de quatre entiers, `Float` ou `Bool` forment une rangée **compacte** : 8 octets
par nombre, un par `Bool`. Les autres prennent 16 octets par élément. Écrire un texte dans une rangée compacte l'élargit, sur
place : aucun nom de la liste ne le voit. Une liste est un morceau d'une rangée : sa première place, sa longueur, l'adresse de
la rangée. `drop(xs 1)` ne copie donc rien.

- `xs += [x]` écrit dans la place libre qui suit, comme la VM : ajouter un million d'éléments reste rapide, et
  `[x]` n'est jamais fabriquée.
- `xs[i] = v` écrit sur place si la rangée n'a qu'un propriétaire. Sinon la liste est copiée d'abord : l'autre nom ne voit rien.
- Lire `xs[i]`, avancer dans un `for`, ajouter un élément et changer un nombre sur place sont faits **par le code
  machine**. Les autres cas (une copie, `sort`, une erreur...) passent par le runtime.
- Le runtime garde les mêmes règles de croissance et de partage que `src/buffer.rs`.
- Une erreur ne change rien avant de s'arrêter, et son message est fait par le code de `rythme`.

Une fiche et une valeur d'un `type` sont faites de même, avec leur forme (les noms des champs) ou leur constructeur. Un
dictionnaire et un ensemble sont l'arbre de `rythme` (`crates/rythme-vm/src/dict.rs`), qui tient des valeurs du code machine.

Une boucle qui lit toujours la même liste de nombres ou de `Bool` cherche **une seule fois** où elle est : l'adresse du premier
élément, et la distance entre deux. C'est juste tant que la boucle tient la liste : une rangée ne bouge que si rien d'autre ne la
tient, et celle qui s'élargit laisse ses nombres où ils étaient. `ways.rs` trouve les boucles, et la plus grande où la liste ne
change pas.

### Les fonctions du langage

Il y en a 336, et aucune n'est récrite pour le plaisir :

- les plus courantes (`push`, `sort`, `join`, `min`, `get`, `update`, `zip`...) travaillent directement sur les valeurs du code
  machine, dans leurs cas habituels ;
- toutes les autres, et **toutes les erreurs**, sont le code de `rythme`, qui reçoit une copie de ses arguments. Une valeur
  partagée n'est copiée qu'une fois, et revient telle quelle.

C'est cette copie qui peut rendre une fonction plus lente ici que dans la VM : voir [la vitesse](#la-vitesse).

**La mémoire est comptée.** Avec la variable `RYTHME_NATIVE_COUNT`, le programme écrit à la fin combien de valeurs sont
encore en mémoire. Les tests l'exigent pour chaque programme comparé : **0** après une fin normale. Après une erreur, le
programme s'arrête sans tout rendre : il reste ce que tenaient les appels en cours et les noms du fichier. Un test vérifie que
ce reste est le même après 30 ou 30 000 tours.

### Les erreurs

Le runtime montre l'erreur et arrête le programme. Il retrouve la liste des appels en lisant la pile, avec une table faite à
la compilation. **Un programme sans erreur ne paie rien.**

Une erreur est **rattrapée** à trois endroits : la fin d'une tâche (`await` la montre à son tour), un essai de `check_all`, une
demande faite à `serve`, `play` ou `app`. La pile est alors remontée par Rust jusque-là (`catch_unwind`) ; le code machine n'a
rien à y rendre lui-même. Les valeurs que tenaient les appels coupés restent en mémoire : quelques-unes, une fois, car l'erreur
arrête ensuite le programme, sauf dans une tâche dont l'erreur est gardée.

Ce moteur, qui sait remonter la pile, n'est donné qu'aux programmes qui en ont besoin : `rythme-native` en porte deux, et les
autres gardent le plus rapide.

### Les tâches

Comme avec `rythme`, chaque tâche a son fil et ses propres valeurs : ce qu'on lui donne est **copié**, sauf ce que personne ne
peut changer. Les noms du fichier que lit une tâche sont copiés quand elle démarre, et seulement ceux-là, trouvés à la
compilation. Une fonction envoyée à une tâche, puis revenue, reste égale (`==`) à elle-même.

### Les appels

- **Appels terminaux** : la convention d'appel `tail` de Cranelift. 30 millions d'appels de suite dans les tests.
- **Trop d'appels (E014)** : chaque fonction reçoit le nombre d'appels encore permis. L'erreur arrive à
  983 040 appels, comme avec `rythme` : 960 Mio (`src/main.rs`), à 1 Kio par appel. Un test le vérifie. Jusqu'à la
  5.3, la VM s'arrêtait souvent avant, quand sa propre pile était pleine : ses appels n'y prennent plus de place.
  Les tests qui comparent les deux ne comparent pas ce nombre : un appel fait à travers `map` en prend encore.
- `rythme` limite aussi les valeurs tenues par les appels en cours. Pour une fonction très large, cette limite viendrait
  avant l'autre : elle est refusée si elle s'appelle elle-même.

## Ce qui diffère de `rythme`

| Différence | Pourquoi |
|---|---|
| les avertissements sont montrés à la construction, pas à chaque lancement | il n'y a plus de vérificateur dans le programme |
| une récursion sans fin qui affiche écrit plus de lignes avant E014 | la même raison que la ligne du nombre d'appels |
| un intervalle de 50 millions de nombres ne prend pas de mémoire dans un `for` | la liste n'est jamais faite |
| le nombre d'appels avant E014, selon la construction de `rythme` | voir plus haut : il change déjà d'un `rythme` à l'autre |
| si le système refuse la mémoire de la pile, E014 arrive plus tôt | la pile demandée dépend du programme |
| E014 aussi : le nombre d'appels et l'endroit exact, quand une fonction du langage en appelle une du programme | ces appels n'ont pas la même taille ici |
| l'aide de E003 (« vouliez-vous dire... ») ne connaît que les noms du programme | la liste des autres n'est pas dans le programme |
| **le programme contient le texte de ses fichiers** | les messages montrent la ligne en cause ; `rythme build` fait de même |

## Comparer le natif et la VM

`cargo test --release`, dans `crates/rythme-native`. Le `rythme` à comparer est celui de `RYTHME_VM`, ou celui du dépôt.
Sont comparés à l'octet près : la sortie, les messages (sauf le nombre d'appels d'E014), le code de retour.

| Test | Résultat |
|---|---|
| `tests/compare.rs` : `tests/compat/programs` et `bench/`, 761 programmes | 675 pareils, 0 différent ; 86 sont refusés par `rythme` lui-même, avec le même message |
| `tests/compare.rs` : les programmes de la crate, 324 comparaisons en anglais et en français | 324 pareils, 0 différent |
| `tests/random.rs`, `random_bounds.rs`, `random_deep.rs`, `random_lists.rs`, `random_records.rs`, `random_functions.rs`, `random_growth.rs`, `random_tasks.rs` : 300 à 400 programmes tirés au hasard chacun, toujours les mêmes | 0 différent |
| les mêmes, une fois, sur 12 000 autres programmes pour la 5.6, après 38 500 pour les versions d'avant ; 2 400 autres avec des tâches pour la 5.7 ; 56 000 pour la 5.9 | 0 différent, une fois les défauts trouvés corrigés |
| `tests/command.rs` : refus, sortie, aucun outil sur la machine, mémoire, plans abîmés (plus de 800, tous vus) | tout passe |

Tous passent dans la CI, à chaque envoi, sur Linux x86_64 et ARM64, macOS ARM64 et x86_64, Windows x86_64.

Les programmes au hasard ont trouvé des défauts avant chaque publication, tous corrigés, chacun avec un programme qui le
garde. C'est `TESTED`, pas `PROVED` : rien ne dit qu'il n'en reste aucun.

Règle gardée : aucune différence sur `+ - * /` et la comparaison des `Float`. L'optimiseur ne réunit pas `a * b + c`.

## La vitesse

Mesures du 30 décembre 2026, démarrage compris, face à `rythme` 5.10.0 construit sur la même machine : 4 processeurs Intel
Xeon à 2,3 GHz, 15 Go, Linux, Rust 1.101. Machine partagée : regarder l'ordre de grandeur. Face à Rust, C et Go :
[BENCHMARKS.md](../BENCHMARKS.md).

Meilleur de 7 lancements, à refaire avec `cargo run --release --example speed` :

| Programme | `rythme` | Code machine | |
|---|---|---|---|
| `fib(38)` | 1,7 s | 0,22 s | **8 fois** |
| `while`, 30 millions de tours, entiers | 254 ms | 24 ms | **11 fois** |
| `for` de 20 millions, un nom du fichier | 0,76 s | 17 ms | **45 fois** |
| appels terminaux, `Float` | 1,0 s | 73 ms | **14 fois** |
| crible jusqu'à 5 000 000, `marks[j] = false` | 0,73 s | 42 ms | **17 fois** |
| tri fusion de 500 000 nombres, écrit en Rythme | 1,7 s | 0,15 s | **12 fois** |
| somme d'une liste d'un million, 40 fois | 271 ms | 23 ms | **12 fois** |
| un million de petits textes | 129 ms | 94 ms | 1,4 fois |

Les programmes de `bench/`, plus proches de ce que l'on écrit (médiane de 9, avec `rythme bench --native`) :

| Programme | Combien de fois plus rapide |
|---|---|
| `count`, `local` | 10 à 12 |
| `closures`, `append`, `sieve`, `match`, `fib` | 4 à 6 |
| `bst`, `sort`, `pipeline` | 3 |
| `records` | 2 |
| `ml`, `textbuild`, `text`, `regex` | **la même vitesse**, ou presque |

Ce que cela dit :

- **Le calcul gagne 8 à 17 fois**, plus encore dans une boucle `for` simple. Hors d'une boucle, un entier que rien ne borne garde deux
  mots et un test à chaque opération.
- **Les textes ne gagnent rien** : ce travail est dans les fonctions du langage, déjà en code machine dans `rythme`.
- **Une fonction rare sur une très grande valeur peut être plus lente** que dans la VM, à cause de la copie : jusqu'à 4 ou 5 fois
  pour `bytes` d'un long texte, `text`, `inspect` ou `map_keys` d'un grand dictionnaire. 708 appels, sur des listes de 5 000 éléments,
  ont été mesurés un par un ; les fonctions courantes qui perdaient (`min`, `sort`, `join`, `index_of`...) n'y passent plus.
- Construire un programme prend quelques centièmes de seconde. Il pèse 10,6 Mo : presque tout est le runtime, qui garde toutes les
  fonctions du langage et les huit langues.

## Plateforme par plateforme

L'état complet, avec la VM, est dans [PLATFORMS.md](../PLATFORMS.md). Chaque système construit **pour lui-même** :
`--native` avec `--for` est refusé.

| Cible | État | Il manque |
|---|---|---|
| **Linux x86_64, Linux ARM64** | **publié**, testé dans la CI | |
| **macOS ARM64, macOS x86_64** | **publié**, testé dans la CI | |
| **Windows x86_64** | **publié**, testé dans la CI | |
| iOS ARM64, Android ARM64 | seulement un fichier objet (`object`), jamais lancé | tout ce qui suit |
| Android ARMv7 | **impossible** avec Cranelift ; la VM, elle, est acceptée | la VM seulement |
| WebAssembly | à part : Cranelift n'en produit pas ; la VM, elle, est publiée (site) | rester sur la VM en WebAssembly |

### iOS

1. Une bibliothèque statique (`.a`) : le runtime, plus le code du programme.
2. Une petite interface en C (`rythme_start`, `rythme_call`, `rythme_free`), que Swift sait appeler.
3. Les outils d'Apple, sur un Mac, pour lier, signer et publier. **Rythme ne les remplacera pas.**
4. Pas de JIT.
5. Ce que le système refuse à une application : lancer un autre programme (`run`, `ask` de la 4.1), par exemple.

### Android

1. Une bibliothèque partagée (`.so`), avec les outils natifs d'Android (NDK).
2. La même interface en C, et une couche **JNI** : la façon dont Java et Kotlin appellent du code machine.
3. Le paquet (APK ou AAB) est fait par les outils d'Android.
4. ARM64 seulement. ARMv7 (« si retenu », dit le cahier des charges) : **recommandation, ne pas le retenir** en
   5.0. Le natif y est impossible avec Cranelift ; la VM y serait possible, mais c'est une cible de plus à tester
   ([PLATFORMS.md](../PLATFORMS.md#android)).

**Le chemin le plus court vers le mobile n'est pas le natif.** La VM seule, liée dans une application, n'a
besoin ni de JIT ni de Cranelift, et son code est déjà accepté pour ces cibles. L'interface en C, elle, est
la même dans les deux cas : c'est par elle qu'il faut commencer.

## La suite

1. Les fonctions du langage qui copient encore ce qu'elles reçoivent.
2. Mobile, après l'essai avec la VM seule.
