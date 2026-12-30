# Les tests de Rythme

Ce qui vérifie Rythme aujourd'hui (4.0.2), et ce que demande la partie 10 du
[cahier des charges](RYTHME_5_SPEC.md) pour la 5. Trois états : **existe**, **partiel**, **à faire**.

La **suite** est l'ensemble des tests. L'**intégration continue** (CI) est ce qui la lance à chaque
changement, sur des machines distantes (`.github/workflows/ci.yml`).

## Lancer les tests

```sh
cargo test                                   # tout, comme l'intégration continue
cargo test --test language                   # un seul fichier de tests/
cargo test --release --test compat           # la compatibilité avec la 4.0.2
cargo fmt --check                            # la mise en forme du code Rust
cargo clippy --all-targets -- -D warnings    # les défauts courants du code Rust
bench/run.sh                                 # la vitesse (et le résultat) des 15 programmes de bench/
```

Des recherches plus longues, à la main, après un changement du lexer, du parser ou de l'exécution :

```sh
RYTHME_FUZZ_CASES=1000000 cargo test --release --test fuzz -- --ignored
RYTHME_LSP_FUZZ_CASES=20000 cargo test --release --test lsp_fuzz
```

## Ce qui existe

1 006 tests : 901 dans les fichiers de `tests/`, 105 à l'intérieur du code (`src/` et ses trois crates). Compté avec
`grep -c '#\[test\]'` ; un seul de ces tests lance parfois des centaines de programmes.

Presque tous lancent **le vrai programme `rythme`**, comme le ferait un utilisateur, et regardent ce qu'il
affiche. C'est un choix solide pour la 5 : ces tests ne dépendent pas de l'intérieur de Rythme. On peut
découper le code en plusieurs crates (des paquets Rust) sans les réécrire.

| Sujet | Fichiers de `tests/` |
|---|---|
| Le langage | `spec` ([la spécification](language/SPECIFICATION.md)), `language`, `simple`, `ruby`, `dicts`, `tasks`, `dates`, `regex`, `csv`, `ml`, `interp`, `regressions` |
| La vérification et les types | `checker`, `types`, `written_types`, `type_parameters`, `warnings` |
| Les messages et les langues | `mistakes`, `hints`, `names`, `kinds`, `i18n`, `catalogs` |
| Les promesses et leurs preuves | `promises`, `verify` (des programmes au hasard cherchent une preuve fausse) |
| Les fonctions intégrées | `stdlib` : chaque exemple de la documentation est vrai |
| Les fichiers, projets et paquets | `modules`, `projects`, `index`, `registry` |
| Les commandes | `cli`, `testing`, `doc`, `format`, `steps`, `debug`, `machine` (`--format json` et `fix`), `build`, `exercises`, `course`, `install` |
| Les éditeurs et assistants | `lsp`, `mcp`, `llms` |
| Le système et le web | `system`, `terminal`, `window`, `screens`, `http`, `server` |
| Rythme dans un autre programme | `embedding` |
| Les documents | `examples`, `manual` : ce que montrent les exemples est ce qui s'affiche |
| Au hasard | `fuzz`, `lsp_fuzz`, `properties`, `hardening` |
| La compatibilité | `compat`, avec `tests/compat/` : [COMPATIBILITY.md](COMPATIBILITY.md) |

Le registre, le site et les extensions des éditeurs ont leurs propres tests, dans leurs dossiers.

## Face au cahier des charges

### 10.1 Tests de chaque partie

**Partiel.** Il demande que chaque crate ait les siens.

| Partie | État |
|---|---|
| lexer, parser, noms, types, messages, `fmt`, paquets | testés, mais de l'extérieur, en lançant des programmes |
| machine virtuelle | 2 tests à l'intérieur (`crates/rythme-vm/src/vm/mod.rs`), et tous les programmes |
| HIR, MIR, optimiseur | ont leurs tests dans `crates/rythme-ir` ([COMPILER.md](architecture/COMPILER.md#ce-que-les-tests-montrent)) ; `rythme` ne s'en sert pas encore |
| code natif | de même, dans `crates/rythme-native` ([NATIVE.md](architecture/NATIVE.md#comparer-le-natif-et-la-vm)) |
| FFI (appeler du C) | rien à tester : cela n'existe pas |

Recommandation : ne pas réécrire de l'intérieur ce qui est déjà vérifié de l'extérieur. Écrire des tests
internes pour ce qui est **nouveau** et qu'un programme ne montre pas : la forme de la HIR, celle de la MIR,
un bytecode refusé.

### 10.2 Compatibilité

**Existe.** `rythme-compat` : 740 programmes, 7 projets et le web, comparés à la 4.0.2 publiée et, pour ce qu'elle a ajouté, à la 4.1.0. Les
« programmes réels » sont ce qu'il y a de plus mince : 5, écrits pour la suite, et les 38 exemples. Des
programmes écrits par d'autres, avec leur accord, vaudraient mieux.

### 10.3 Même résultat par plusieurs chemins

**Partiel.** Le test sait comparer plusieurs façons d'exécuter un programme : sortie, erreurs, code de sortie.
Il n'y a aujourd'hui qu'une machine virtuelle, lancée de deux façons (`rythme run`, et le programme fait par
`rythme build`). Le cahier des charges parle aussi d'un interpréteur : l'ancien n'existe plus, et il ne faut
pas le refaire pour ce test. Le code natif (`rythme build --native`) a sa propre comparaison, dans sa
crate ; le chemin à venir est la VM nourrie par la MIR.

Ce qui manque : donner aux deux chemins des programmes **tirés au hasard**. `tests/fuzz.rs` sait déjà en
fabriquer ; il ne compare rien, faute d'un second chemin.

### 10.4 Programmes au hasard (fuzzing)

Un test au hasard fabrique des milliers de programmes, souvent faux, et vérifie que Rythme ne plante jamais.

| Objectif | État | Où |
|---|---|---|
| lexer, parser, vérification, exécution : ni plantage, ni blocage | existe | `tests/fuzz.rs` |
| chaque message montre un vrai endroit du code | existe | `tests/fuzz.rs` |
| le serveur pour éditeurs | existe | `tests/lsp_fuzz.rs` |
| les types trouvés par la vérification sont ceux des valeurs | existe | `tests/types.rs` |
| `rythme.toml` et fichiers de l'index mal écrits | existe | `tests/properties.rs` |
| un bytecode mal formé | sans objet aujourd'hui | Rythme n'en lit jamais dans un fichier. À faire si la 5 en garde un sur le disque |
| les optimisations ne changent rien | à faire | avec l'optimiseur, par la comparaison du point 10.3 |

Ces programmes sont tirés avec une graine fixe : la même suite donne toujours les mêmes. La longue recherche
n'est lancée par personne automatiquement. Recommandation : une fois par semaine, avec une graine nouvelle.

### 10.5 Vitesse

**Partiel.** 15 programmes et des mesures de référence : [reference-4.0.2.md](../bench/reference-4.0.2.md), qui
dit ce qui manque. Aucun test n'échoue quand Rythme ralentit.

### 10.6 Plusieurs plateformes

**Partiel.** La suite tourne sur Linux x86_64, macOS ARM64 et Windows x86_64. Les autres cibles du cahier des
charges ne sont pas testées : [PLATFORMS.md](PLATFORMS.md) dit lesquelles et dans quel ordre s'en occuper.

### 10.7 Objectifs de qualité

| Objectif | Aujourd'hui |
|---|---|
| exigences critiques couvertes à 100 % | non mesurable : la liste des exigences critiques n'est pas écrite |
| compatibilité 4.x à 100 % | **atteint** par le code actuel ; seulement ce que la suite regarde |
| aucun plantage non maîtrisé | aucun connu ; les tests au hasard le cherchent, ils ne le prouvent pas |
| aucune dépendance vulnérable critique | à faire : rien ne le vérifie dans la CI de Rythme |
| 100 % des tests des cibles stables | la CI les lance sur trois cibles, sur les cinq qui sont publiées |
| interfaces publiques documentées à 100 % | fonctions intégrées : oui, chaque ligne de la table `BUILTINS` a son texte et son exemple. Code Rust : non vérifié |
| aucune régression non expliquée | **outil en place** : chaque différence demande une raison écrite dans `accepted.txt` |

Un pourcentage de code couvert n'est pas mesuré. Le cahier des charges a raison de ne pas en faire un but.

## Quel test écrire

| Vous changez | Vous écrivez |
|---|---|
| une erreur corrigée | un test dans `tests/regressions.rs`, avec le programme qui échouait |
| une fonction nouvelle | l'exemple de sa documentation (il est lancé), et ses cas limites dans `tests/stdlib.rs` |
| une construction du langage | `tests/language.rs`, le manuel, et son erreur la plus probable dans `tests/mistakes.rs` |
| un message | sa traduction ; `tests/i18n.rs` dira ce qui manque |
| une nouvelle façon d'exécuter | une ligne dans `ENGINES` de `tests/compat.rs` |
| rien de visible (code déplacé) | rien : toute la suite, `compat` comprise, doit passer sans une ligne changée |

Avant une version 4.x : `cargo test`, puis relire **chaque** ligne ajoutée à `tests/compat/accepted.txt`.
C'est la liste exacte de ce qui change pour les utilisateurs.
