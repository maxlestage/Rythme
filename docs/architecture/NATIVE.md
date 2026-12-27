# Le code natif

**Un premier pas existe**, dans `crates/rythme-native` : il transforme un petit Rythme (nombres, textes,
fonctions, boucles, `print`) en un vrai programme de code machine pour Linux x86_64. Tout le reste du langage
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
| boucles | `while`, `for` sur `a..b`, `return` au milieu |
| fonctions | récursion, appels terminaux **sans limite** |
| fonctions du langage | **`print` seulement** |
| fichiers | plusieurs (`use`), quand chacun n'appelle que ses fonctions |
| erreurs | le même message, la même place, la même liste des appels, le même code de retour que `rythme`, en huit langues |

`break` existe dans la MIR, mais le langage ne l'écrit pas : rien à tester avant la 4.1.

## Ce qui est refusé

```text
a.ry:3:6: not supported in machine code yet: a list
`rythme a.ry` runs it; nothing was written
```

Les refus sont faits **avant d'écrire un fichier**, et seulement pour le code que le programme peut atteindre :

- les listes (un intervalle hors d'un `for` en est une), les records, les `type`, `Some`, `Ok`, `?` ;
- toutes les autres fonctions du langage : `len`, `sqrt`, `input`... ;
- les fonctions écrites dans une autre, passées en valeur, ou d'un autre fichier ;
- un nom du fichier qui est aussi celui d'une fonction du langage (`last = 0`) : avant cette ligne, il vaut la fonction ;
- une fonction qui s'appelle elle-même (pas en dernier) et qui tient plus de 40 valeurs à la fois (voir E014 plus bas) ;
- un morceau de code qui tient un très grand nombre de valeurs à la fois (`print` avec des milliers d'arguments calculés) :
  le compilateur y prendrait toute la mémoire.

Sur les 729 programmes de `tests/compat/programs` et de `bench/` : **102 donnent la même chose** que `rythme`
(dont 14 qui s'arrêtent sur une erreur), 85 sont refusés par `rythme` lui-même avec le même message, **542 ne sont
pas encore acceptés** : 194 à cause d'une liste, 55 d'un record, 22 d'une fonction écrite dans une autre.

Le fichier de sortie doit être nouveau, ou un fichier ordinaire. Un dossier, un lien, un `/dev/...` ou un fichier du
programme sont refusés. Le programme est écrit à côté puis renommé : entier, ou pas du tout.

## Comment c'est fait

```text
 fichier.ry ─► HIR ─► MIR ─► facts ─► counts ─► Backend (Cranelift) ─► programme.o ─┐
                                                                                    ├─► cc ─► programme
               rythme, sans ses commandes, compilé par Rust ──────────► runtime.a ──┘
```

**AOT** (*ahead of time*, « à l'avance ») : le code machine est fait sur la machine du développeur. Le JIT (pendant
que le programme tourne) n'est pas permis aux applications ordinaires d'iOS.

**Le runtime** est la partie écrite en Rust que le code machine appelle. **L'éditeur de liens** réunit les deux ;
c'est celui du système, lancé par `cc`. S'il manque, la commande le dit et explique comment l'installer.

| Fichier | Ce qu'il fait |
|---|---|
| `src/facts.rs` | refuse ce qui n'est pas accepté ; trouve ce qui est certain dans tout le programme |
| `src/counts.rs` | dit où un grand nombre ou un texte gagne ou perd un propriétaire ; relit son propre plan à chaque fois |
| `src/lib.rs` | l'interface `Backend` : aucun type de Cranelift n'en sort |
| `src/cranelift.rs` | le seul fichier qui connaît Cranelift |
| `src/link.rs` | `cc`, et l'écriture du programme |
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

### Les erreurs

Le plan d'avant disait : chaque appel rend un état et un résultat. Ce n'est pas nécessaire aujourd'hui : dans ce qui
est accepté, rien ne rattrape une erreur. Le runtime montre donc l'erreur et arrête le programme. Il retrouve la
liste des appels en lisant la pile, avec une table faite à la compilation. **Un programme sans erreur ne paie rien.**

Le jour où une erreur devra être rattrapée (une tâche, une application qui appelle Rythme), il faudra revoir ce point.

### Les appels

- **Appels terminaux** : la convention d'appel `tail` de Cranelift. 30 millions d'appels de suite dans les tests.
- **Trop d'appels (E014)** : chaque fonction reçoit le nombre d'appels encore permis. L'erreur arrive à
  917 504 appels, le nombre écrit dans `src/main.rs`. La VM s'arrête souvent **avant** : aussi quand sa propre pile
  est pleine, et chaque appel y prend plus ou moins de place selon le Rust qui l'a construite. La 4.0.2 publiée
  (Rust 1.100) s'arrête à 682 793 ; construite avec Rust 1.97, à 917 504. Les tests ne comparent donc pas ce nombre ; un test à part vérifie 917 504.
- `rythme` limite aussi les valeurs tenues par les appels en cours. Pour une fonction très large, cette limite viendrait
  avant l'autre : elle est refusée si elle s'appelle elle-même.

## Ce qui diffère de `rythme`

| Différence | Pourquoi |
|---|---|
| les avertissements sont montrés à la construction, pas à chaque lancement | il n'y a plus de vérificateur dans le programme |
| un intervalle de 50 millions de nombres ne prend pas de mémoire dans un `for` | la liste n'est jamais faite |
| le nombre d'appels avant E014, selon la construction de `rythme` | voir plus haut : il change déjà d'un `rythme` à l'autre |
| si le système refuse la mémoire de la pile, E014 arrive plus tôt | la pile demandée dépend du programme |
| **le programme contient le texte de ses fichiers** | les messages montrent la ligne en cause ; `rythme build` fait de même |

## Comparer le natif et la VM

`cargo test --release`, dans `crates/rythme-native`. Le `rythme` à comparer est celui de `RYTHME_VM`, ou celui du dépôt.
Sont comparés à l'octet près : la sortie, les messages (sauf le nombre d'appels d'E014), le code de retour.

| Test | Résultat |
|---|---|
| `tests/compare.rs` : `tests/compat/programs` et `bench/` | 102 pareils, 0 différent |
| `tests/compare.rs` : 25 programmes de la crate, en anglais et en français | 50 pareils, 0 différent |
| `tests/random.rs` : 400 programmes tirés au hasard, toujours les mêmes | 0 différent |
| `tests/random_deep.rs` : 400 autres, faits pour l'ordre d'évaluation, les appels croisés et profonds, les noms cachés | 0 différent |
| `tests/random.rs`, une fois, sur 8 500 autres programmes | 6 634 comparés, 0 différent ; `rythme` refuse les autres, ou les trouve trop longs (31) |
| `tests/command.rs` : refus, sortie, `cc` absent, mémoire qui ne grandit pas, plans abîmés | tout passe |

Les programmes au hasard ont trouvé deux vrais défauts pendant l'écriture : un `for` qui passe la limite des 64 bits, et
`a or f(x)` quand `f` ne rend pas un `Bool`. C'est `TESTED`, pas `PROVED` : rien ne dit qu'il n'en reste pas.

Règle gardée : aucune différence sur `+ - * /` et la comparaison des `Float`. L'optimiseur ne réunit pas `a * b + c`.

## La vitesse

Meilleur de 7 lancements, démarrage compris, face à `rythme` 4.0.2. Processeur à 2,3 GHz, machine partagée : regarder
l'ordre de grandeur. À refaire avec `cargo run --release --example speed`.

| Programme | `rythme` | Code machine | |
|---|---|---|---|
| `fib(32)` (`bench/fib.ry`) | 163 ms | 22 ms | **7 fois** |
| `fib(38)` | 2,9 s | 0,36 s | **8 fois** |
| `while`, 30 millions de tours, entiers | 650 ms | 98 ms | **6 à 7 fois** |
| `for` de 20 millions, un nom du fichier | 0,98 s | 19 ms | **50 fois** |
| appels terminaux, `Float` | 2,1 s | 76 ms | **26 fois** |
| un million de petits textes | 150 ms | 150 ms | **pas de gain** |

Ce que cela dit :

- **Les `Float` au genre certain gagnent beaucoup ; les entiers moins.** Un paramètre entier garde deux mots et un test à
  chaque opération, parce que rien ne prouve qu'il reste petit. C'est la prochaine chose à améliorer pour `fib`.
- **Ce qui passe par le runtime ne gagne rien.** Un programme fait surtout de textes ou de listes n'ira pas plus vite.
- Fabriquer un programme prend 0,3 s, surtout l'éditeur de liens. Le résultat pèse 9,3 Mo (`rythme` : 14,5 Mo) :
  presque tout est le runtime, qui garde toutes les fonctions du langage et les huit langues.

## Les autres systèmes

`object` fait un fichier au bon format pour Linux, macOS et Windows (x86_64 et ARM64), iOS ARM64 et Android ARM64. **C'est
« se compile », pas « marche »** : aucun de ces fichiers n'a été lié ni lancé. Cranelift refuse Android ARMv7 et
WebAssembly ; la commande le dit.

## Plateforme par plateforme

« Accepté » : `cargo check --lib --no-default-features --target ...` passe avec Rust 1.97, depuis Linux. Rien de
plus : ni lancé, ni publié. L'état complet est dans [PLATFORMS.md](../PLATFORMS.md).

| Cible | Le runtime | Le code machine | Il manque |
|---|---|---|---|
| **Linux x86_64** | accepté | **exécuté et testé** | rien pour ce que la crate accepte |
| Linux ARM64, macOS, Windows (x86_64 et ARM64) | accepté | objet fait | l'édition de liens, le runtime en `.a`, les tests sur place |
| iOS ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARMv7 | accepté | **impossible** avec Cranelift | la VM seulement |
| WebAssembly | accepté, publié (site) | à part | rester sur la VM en WebAssembly |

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

1. **Les listes** : le premier refus, de loin. Avec elles, les compteurs de `counts.rs` serviront vraiment, pour le
   changement sur place.
2. Les fonctions du langage qui ne prennent que des nombres et des textes (`len`, `sqrt`, `int`...) : peu de travail,
   elles s'appellent comme `print`.
3. Prouver que plus d'entiers restent petits, pour les garder dans un seul registre.
4. Records, `type`, fonctions en valeur, `map` et les autres ; `tests/compat/` en entier.
5. Linux ARM64, puis macOS et Windows, chacun testé sur sa machine avant d'être annoncé.
6. Un runtime plus petit, quand la VM sera une crate à part ([MIGRATION.md](MIGRATION.md)).
7. Les tâches : `async fn` relit les fichiers du programme aujourd'hui (`crates/rythme-vm/src/tasks.rs`). `help(f)` a besoin de la
   documentation de la fonction.
8. Mobile, après l'essai avec la VM seule.

`--backend native` dans `rythme` attend au moins l'étape 4. Recommandation : garder la VM comme réponse normale, car
**un débutant sans outils de développement ne peut pas fabriquer un programme natif** : il faut un éditeur de liens.
