# Le code natif

**Un premier pas existe**, dans `crates/rythme-native` : il transforme une partie de Rythme (nombres,
textes, listes, fonctions, boucles) en un vrai programme de code machine pour Linux x86_64. Tout le reste du langage
est **refusé clairement**, avec la ligne en cause.

**`rythme` ne s'en sert pas.** `rythme build` fait toujours une copie de `rythme` suivie du code source
(`src/standalone.rs`). Rien ne doit donc être annoncé comme natif aux utilisateurs.

```text
cd crates/rythme-native
cargo run --release -- build fichier.ry -o programme     # un programme pour Linux x86_64
cargo run --release -- object fichier.ry --target aarch64-apple-ios -o fichier.o     # seulement le code machine
```

## Ce qui marche

| | Détail |
|---|---|
| nombres | entiers sans limite (64 bits, puis grands entiers tout seuls), `Float` |
| valeurs | `Bool`, `()`, symboles, textes, textes à trous `"{x}"` |
| opérations | toutes celles de ces valeurs ; `and`, `or`, `not` |
| noms | locaux et du fichier, qui changent (`=`, `+=`) |
| choix | `if`, `match`, plusieurs définitions, conditions (`fn f(x) if ...`), motifs simples et intervalles |
| boucles | `while`, `for` sur `a..b`, une liste ou un texte, `break`, `continue`, `return` au milieu |
| fonctions | récursion, appels terminaux **sans limite**, valeurs par défaut (calculées à chaque appel) |
| listes | `[a ..xs b]`, `xs[i]` et `xs[-1]`, `+`, `==`, `<`, intervalles, motifs `[x ..reste]`, listes de listes |
| changements | `xs[i] = v`, `xs[i] += v`, `xs[i][j] = v` : sur place quand la liste n'a qu'un propriétaire, sinon une copie |
| fonctions en valeur | seulement quand elles sont **connues à la construction** (voir plus bas) |
| fonctions du langage | les 33 de la liste qui suit |
| fichiers | plusieurs (`use`), quand chacun n'appelle que ses fonctions |
| erreurs | le même message, la même place, la même liste des appels, le même code de retour que `rythme`, en huit langues |

Les 33 fonctions du langage :

- `print`, `args`, `int`, `float` ;
- `len`, `count`, `sum`, `product`, `is_empty`, `contains`, `join` ;
- `push`, `set_at`, `insert_at`, `remove_at`, `sort`, `unique`, `zip`, `enumerate`, `flatten`, `reverse`, `take`,
  `drop`, `slice`, `step_by` ;
- celles qui reçoivent une fonction : `map`, `filter`, `reject`, `fold`, `scan`, `each`, `any`, `all`, et aussi
  `count(xs f)` et `sum(xs f)`. Elles deviennent des boucles : aucune fonction n'est fabriquée.

Rythme n'a pas de `reduce` : c'est `fold(liste départ f)`.

**Une fonction en valeur est connue** quand la construction sait laquelle c'est : `map(xs fn(x) = x * k)`,
`map(xs double)`, `f = fn(x) = x + k` puis `f(1)` dans la même fonction, une fonction écrite dans une autre, ou un nom du
fichier qui ne reçoit qu'une seule fonction (`double = fn(x) = x * 2`). Les valeurs prises autour (`k`) deviennent des
paramètres de plus.

## Ce qui est refusé

```text
a.ry:3:6: not supported in machine code yet: a record
`rythme a.ry` runs it; nothing was written
```

Les refus sont faits **avant d'écrire un fichier**, et seulement pour le code que le programme peut atteindre :

- les records, les `type`, les dictionnaires, les ensembles, `None`, `Some`, `Ok`, `?`, les tâches ;
- toutes les autres fonctions du langage : `sqrt`, `repeat`, `last`, `split`, `input`... ;
- une fonction en valeur qui n'est pas connue à la construction : dans une liste, affichée, rendue par une fonction, donnée
  à une fonction du programme (`appliquer(f x)`), ou un nom qui en reçoit deux ;
- une fonction qui s'appelle elle-même en passant par `map`, `filter`... ;
- une fonction d'un autre fichier : `use` marche quand le fichier est lancé, pas encore quand on appelle ses fonctions ;
- un nom du fichier qui est aussi celui d'une fonction du langage (`last = 0`) : avant cette ligne, il vaut la fonction ;
- une fonction qui s'appelle elle-même (pas en dernier) et qui tient plus de 40 valeurs à la fois (voir E014 plus bas) ;
- un morceau de code qui tient un très grand nombre de valeurs à la fois (`print` avec des milliers d'arguments calculés) :
  le compilateur y prendrait toute la mémoire.

**Les promesses de la 5.0** (`requires`, `ensures`, `invariant`, `where`) sont refusées aussi, par `rythme-ir`, qui ne les a pas
encore : partout dans le fichier, même dans une fonction que rien n'atteint. Elles ne sont **jamais oubliées en silence** :
un programme sans ses promesses serait un autre programme.

Sur les 729 programmes de `tests/compat/programs` et de `bench/` : **164 donnent la même chose** que `rythme`
(dont 25 qui s'arrêtent sur une erreur), 84 sont refusés par `rythme` lui-même avec le même message, **481 ne sont
pas encore acceptés** : 80 à cause d'un record, 11 de `dict`, 10 de `set`, 9 de `is_even`, 7 de `split`... Un programme
est compté pour son premier refus seulement ; après les records, les causes sont très dispersées.

Dans `bench/lab` : `appels`, `entiers`, `matrices` et `vide` se construisent. `crible` attend `repeat` ; `mots` attend `dict`.

Le fichier de sortie doit être nouveau, ou un fichier ordinaire. Un dossier, un lien, un `/dev/...` ou un fichier du
programme sont refusés. Le programme est écrit à côté puis renommé : entier, ou pas du tout.

## Comment c'est fait

```text
 fichier.ry ─► HIR ─► MIR ─► functions ─► facts ─► counts ─► Backend (Cranelift) ─► programme.o ─┐
                                                                                    ├─► cc ─► programme
               rythme, sans ses commandes, compilé par Rust ──────────► runtime.a ──┘
```

**AOT** (*ahead of time*, « à l'avance ») : le code machine est fait sur la machine du développeur. Le JIT (pendant
que le programme tourne) n'est pas permis aux applications ordinaires d'iOS.

**Le runtime** est la partie écrite en Rust que le code machine appelle. **L'éditeur de liens** réunit les deux ;
c'est celui du système, lancé par `cc`. S'il manque, la commande le dit et explique comment l'installer.

| Fichier | Ce qu'il fait |
|---|---|
| `src/functions.rs` | rend directes les fonctions connues ; fait des boucles de `map`, `filter`, `fold`... |
| `src/facts.rs` | refuse ce qui n'est pas accepté ; trouve ce qui est certain dans tout le programme |
| `src/counts.rs` | dit où un grand nombre, un texte ou une liste gagne ou perd un propriétaire ; relit son propre plan à chaque fois |
| `src/lib.rs` | l'interface `Backend` : aucun type de Cranelift n'en sort |
| `src/cranelift.rs` | le seul fichier qui connaît Cranelift |
| `src/link.rs` | `cc`, et l'écriture du programme |
| `runtime/src/list.rs` | les listes : copier, ajouter, changer, comparer, libérer |
| `runtime/` | ce que le code machine appelle ; les seuls `unsafe` de la crate, chacun expliqué |

Les deux règles de départ tiennent :

1. **Cranelift vit dans une seule crate**, avec son propre workspace et son propre `Cargo.lock`. `rythme`, Facile, le
   playground et le registre ne le compilent pas. La crate dépend de 57 autres ; elle demande Rust 1.98.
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

Un entier n'est « petit pour sûr » que s'il est écrit dans le programme ou s'il compte une boucle. Partout ailleurs,
`a + b` regarde les deux genres, ajoute, regarde si le processeur signale un débordement, et sinon appelle le runtime.
Un nombre faux est donc impossible par oubli : c'est le chemin lent qui est appelé.

Les grands entiers, les textes, `print` et **tous les messages d'erreur** sont le code de `rythme` lui-même. Rien n'est
récrit.

### Les listes

Les éléments sont dans une **rangée** : un compteur de propriétaires, le nombre de places écrites, le nombre de places
prévues, puis 16 octets par élément. Une liste est un morceau d'une rangée : sa première place, sa longueur, l'adresse de
la rangée. `drop(xs 1)` ne copie donc rien.

- `xs += [x]` écrit dans la place libre qui suit, comme la VM : ajouter un million d'éléments reste rapide, et
  `[x]` n'est jamais fabriquée.
- `xs[i] = v` écrit sur place si la rangée n'a qu'un propriétaire. Sinon la liste est copiée d'abord : l'autre nom ne voit rien.
- Lire `xs[i]`, avancer dans un `for`, ajouter un élément et changer un nombre sur place sont faits **par le code
  machine**. Les autres cas (une copie, `sort`, une erreur...) passent par le runtime.
- Le runtime garde les mêmes règles de croissance et de partage que `src/buffer.rs`.
- Une erreur ne change rien avant de s'arrêter, et son message est fait par le code de `rythme`.

**La mémoire est comptée.** Avec la variable `RYTHME_NATIVE_COUNT`, le programme écrit à la fin combien de valeurs sont
encore en mémoire. Les tests l'exigent pour chaque programme comparé : **0** après une fin normale. Après une erreur, le
programme s'arrête sans tout rendre : il reste ce que tenaient les appels en cours et les noms du fichier. Un test vérifie que
ce reste est le même après 30 ou 30 000 tours.

### Les erreurs

Le plan d'avant disait : chaque appel rend un état et un résultat. Ce n'est pas nécessaire aujourd'hui : dans ce qui
est accepté, rien ne rattrape une erreur. Le runtime montre donc l'erreur et arrête le programme. Il retrouve la
liste des appels en lisant la pile, avec une table faite à la compilation. **Un programme sans erreur ne paie rien.**

Le jour où une erreur devra être rattrapée (une tâche, une application qui appelle Rythme), il faudra revoir ce point.

### Les appels

- **Appels terminaux** : la convention d'appel `tail` de Cranelift. 30 millions d'appels de suite dans les tests.
- **Trop d'appels (E014)** : chaque fonction reçoit le nombre d'appels encore permis. L'erreur arrive à
  917 504 appels, le nombre écrit dans `src/main.rs`. La VM s'arrête souvent **avant** : aussi quand sa propre pile
  est pleine, et chaque appel y prend plus ou moins de place selon le Rust qui l'a construite et selon la fonction. La 4.1
  construite avec Rust 1.101 s'arrête à 674 945 pour une petite fonction, à 515 090 pour une plus grande. Les tests ne comparent donc pas ce nombre ; un test à part vérifie 917 504.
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
| **le programme contient le texte de ses fichiers** | les messages montrent la ligne en cause ; `rythme build` fait de même |

## Comparer le natif et la VM

`cargo test --release`, dans `crates/rythme-native`. Le `rythme` à comparer est celui de `RYTHME_VM`, ou celui du dépôt.
Sont comparés à l'octet près : la sortie, les messages (sauf le nombre d'appels d'E014), le code de retour.

| Test | Résultat |
|---|---|
| `tests/compare.rs` : `tests/compat/programs` et `bench/` | 164 pareils, 0 différent |
| `tests/compare.rs` : 71 programmes de la crate, en anglais et en français | 142 pareils, 0 différent |
| `tests/random.rs` : 400 programmes tirés au hasard, toujours les mêmes | 0 différent |
| `tests/random_deep.rs` : 400 autres, faits pour l'ordre d'évaluation, les appels croisés et profonds, `break`, `continue`, les valeurs par défaut | 0 différent ; un est une récursion sans fin qui affiche |
| `tests/random_lists.rs` : 400 autres, faits de listes, de changements, de motifs et de fonctions données | 0 différent |
| `tests/random_lists.rs`, une fois, sur 24 500 programmes, dont 17 500 avec les vérifications du runtime | 24 330 comparés, 0 différent ; `rythme` en refuse 99, 69 sont trop longs, 2 trop profonds |
| `tests/random_deep.rs`, une fois, sur 10 500 programmes | 9 201 comparés, 0 différent |
| `tests/random.rs`, une fois, sur 3 500 programmes | 2 769 comparés, 0 différent |
| `tests/command.rs` : refus, sortie, `cc` absent, mémoire, plans abîmés (plus de 800, tous vus) | tout passe |

Avant ces nombres, les programmes au hasard ont trouvé trois défauts, corrigés, chacun avec un programme qui le garde :
`slice`, `insert_at` ou `zip` relisaient toute la liste, et une boucle ne finissait pas ; le compilateur s'arrêtait sur un
`a[0]` jamais atteint où `a` n'est jamais une liste ; une erreur dans certains appels arrêtait le programme sans son message.
Ils étaient rares : un programme sur plusieurs milliers. C'est `TESTED`, pas `PROVED` : rien ne dit qu'il ne reste aucun défaut.

Règle gardée : aucune différence sur `+ - * /` et la comparaison des `Float`. L'optimiseur ne réunit pas `a * b + c`.

## La vitesse

Mesures du 27 décembre 2026, démarrage compris, face à `rythme` 4.1.0 construit sur la même machine : 4 processeurs Intel
Xeon à 2,3 GHz, 15 Go, Linux, Rust 1.101. Machine partagée : regarder l'ordre de grandeur.

**Trois lancements de chaque**, sur des programmes faits de listes :

| Programme | `rythme` (ms) | Code machine (ms) | |
|---|---|---|---|
| crible jusqu'à 5 000 000, `marks[j] = false` | 1 170, 1 637, 1 243 | 226, 174, 167 | **7 fois** |
| tri fusion de 500 000 nombres, écrit en Rythme | 2 022, 2 005, 2 006 | 283, 286, 281 | **7 fois** |
| tri rapide de 200 000 nombres, avec `filter` et des motifs | 535, 537, 536 | 114, 114, 115 | **5 fois** |
| somme d'une liste d'un million, 20 fois avec `for`, 20 fois avec `sum` | 428, 397, 405 | 47, 47, 46 | **9 fois** |
| `bench/lab/entiers` (300 000) | 1 356, 1 268, 1 323 | 133, 139, 178 | **9 fois** |
| `bench/lab/matrices` (150) | 215, 208, 213 | 23, 22, 23 | **9 fois** |
| `bench/lab/appels` (32) | 235, 205, 163 | 20, 19, 19 | **10 fois** |

Meilleur de 7 lancements, à refaire avec `cargo run --release --example speed` :

| Programme | `rythme` | Code machine | |
|---|---|---|---|
| `fib(32)` (`bench/fib.ry`) | 161 ms | 18 ms | **9 fois** |
| `fib(38)` | 2,9 s | 0,29 s | **10 fois** |
| `while`, 30 millions de tours, entiers | 652 ms | 82 ms | **8 fois** |
| `for` de 20 millions, un nom du fichier | 1,2 s | 16 ms | **70 fois** |
| appels terminaux, `Float` | 2,2 s | 75 ms | **30 fois** |
| un million de petits textes | 141 ms | 164 ms | **plus lent** |

Ce que cela dit :

- **Les listes de nombres gagnent 5 à 9 fois**, parce que lire, ajouter et changer sont dans le code machine.
- **Les `Float` au genre certain gagnent le plus ; les entiers moins.** Un paramètre entier garde deux mots et un test à
  chaque opération, parce que rien ne prouve qu'il reste petit.
- **Ce qui passe par le runtime ne gagne rien**, comme les textes. `sort`, `unique`, `product` et `join` copient d'abord la
  liste vers les valeurs de `rythme` : sur une liste de très longues listes, `sort` et `unique` peuvent être plus lents que la VM.
- Fabriquer un programme prend environ 0,3 s, surtout l'éditeur de liens. Le résultat pèse 9,8 Mo (`rythme` : 15,1 Mo) :
  presque tout est le runtime, qui garde toutes les fonctions du langage et les huit langues.

## Les autres systèmes

`object` fait un fichier au bon format pour Linux, macOS et Windows (x86_64 et ARM64), iOS ARM64 et Android ARM64. **C'est
« se compile », pas « marche »** : aucun de ces fichiers n'a été lié ni lancé. Cranelift refuse Android ARMv7 et
WebAssembly ; la commande le dit.

## Plateforme par plateforme

« Accepté » : `cargo check --lib --target ...` passe sur `runtime/` avec Rust 1.101, depuis Linux. Rien de plus : ni
lancé, ni publié. Les listes demandent un processeur 64 bits : ailleurs, le runtime refuse de se compiler. L'état complet est dans [PLATFORMS.md](../PLATFORMS.md).

| Cible | Le runtime | Le code machine | Il manque |
|---|---|---|---|
| **Linux x86_64** | accepté | **exécuté et testé** | rien pour ce que la crate accepte |
| Linux ARM64, macOS, Windows (x86_64 et ARM64) | accepté | objet fait | l'édition de liens, le runtime en `.a`, les tests sur place |
| iOS ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARMv7 | refusé (32 bits) ; la VM, elle, est acceptée | **impossible** avec Cranelift | la VM seulement |
| WebAssembly | refusé (32 bits) ; la VM, elle, est publiée (site) | à part | rester sur la VM en WebAssembly |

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

1. **Les records** : le premier refus. Ils suivront le chemin des listes.
2. Les fonctions du langage qui manquent (`repeat`, `last`, `split`, `sqrt`...) : peu de travail pour chacune.
3. Prouver que plus d'entiers restent petits, pour les garder dans un seul registre.
4. `type`, `dict`, `set`, les fonctions qui ne sont pas connues à la construction ; `tests/compat/` en entier.
5. Linux ARM64, puis macOS et Windows, chacun testé sur sa machine avant d'être annoncé.
6. Un runtime plus petit, quand la VM sera une crate à part ([MIGRATION.md](MIGRATION.md)).
7. Les tâches : `async fn` relit les fichiers du programme aujourd'hui (`crates/rythme-vm/src/tasks.rs`). `help(f)` a besoin de la
   documentation de la fonction.
8. Mobile, après l'essai avec la VM seule.

`--backend native` dans `rythme` attend au moins l'étape 4. Recommandation : garder la VM comme réponse normale, car
**un débutant sans outils de développement ne peut pas fabriquer un programme natif** : il faut un éditeur de liens.
