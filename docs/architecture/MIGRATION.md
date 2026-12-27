# De 4.x à 5.0 : le découpage, étape par étape

**Les étapes 1, 2, 3 et 6 sont faites** : `rythme-base`, `rythme-syntax` et `rythme-vm` existent, et `rythme` les utilise. Deux autres crates existent déjà,
`rythme-ir` et `rythme-native`, parce qu'elles ne sont faites que de code neuf (étapes 4 et 7) ; les étapes 4, 5 et 7 se finiront dans des versions 5.x. La règle de chaque étape :

1. **toute la suite de tests passe**, avant et après ;
2. le programme `rythme` se comporte comme la 4.0.2 publiée (`tests/compat.rs`) ;
3. l'étape se défait seule, par `git revert`, sans toucher aux suivantes.

Une **crate** est une bibliothèque Rust, un **workspace** un groupe de crates construites ensemble. Rust
refuse les cycles entre crates : tout le travail est de couper les cycles, pas de déplacer des fichiers.

## Les crates

Sept suffisent pour commencer, et elles existent toutes, façade comprise.

| Crate | Contient | État |
|---|---|---|
| `rythme-macros` | `t!`, et les traductions | existe |
| `rythme-base` | langue, noms, fichiers sources, messages, sortie | **existe** dans `crates/rythme-base`, utilisée par `rythme` |
| `rythme-syntax` | mots, phrases, AST, corrections, mise en forme, entiers | **existe** dans `crates/rythme-syntax`, utilisée par `rythme` |
| `rythme-ir` | types (`Ty`), HIR, MIR, leur vérification, les optimisations | **existe** dans `crates/rythme-ir`, sans utilisateur ; `Ty` est encore dans `rythme` |
| `rythme-vm` | valeurs, fonctions du langage, vérificateur, aide, VM | **existe** dans `crates/rythme-vm`, utilisée par `rythme` |
| `rythme-native` | Cranelift, et lui seul | **commencée** dans `crates/rythme-native`, sans utilisateur, dans un workspace à part |
| `rythme` | la **façade** : les mêmes chemins qu'aujourd'hui, plus les commandes et les outils | existe |

Chacune n'utilise que celles qui sont au-dessus d'elle dans le tableau. **Une exception pour l'instant** :
`rythme-ir` lit l'AST de `rythme`, par un chemin local, dans un seul fichier (`src/syntax.rs`). Elle ne peut
donc pas être publiée (`publish = false`), et `rythme` ne peut pas encore l'utiliser : ce serait un cycle.

**Pourquoi le vérificateur reste avec la VM.** C'est la surprise de la carte. `check`, `types` et `kinds`
lisent les valeurs et les fonctions ; la VM lit `kinds`, `types` et `check` pour écrire **le même message**
avant et pendant l'exécution. Les séparer demande 5 coupures de plus (24 au lieu de 19, compté avec
`tools/carte.py`), et rien n'en a besoin.

### Celles du cahier des charges qui ne valent pas la peine au début

Le cahier des charges (4) en nomme une cinquantaine, et demande lui-même de ne pas les créer d'un coup (18).
Une crate de plus coûte : un numéro de version, une publication, une page, et tout ce qui devait rester
interne devient public. Elle rapporte si **quelqu'un l'utilise sans le reste**, ou si elle isole une grosse
dépendance.

| Crates | Pourquoi attendre |
|---|---|
| `source`, `span`, `symbol`, `diagnostic`, `core`, `i18n` | toujours ensemble : `rythme-base` |
| `lexer`, `parser`, `ast`, `fmt` | l'un ne sert pas sans l'autre : `rythme-syntax` |
| `hir`, `mir`, `verify`, `opt` | changeront ensemble pendant des mois : `rythme-ir` |
| `resolve`, `types`, `check`, `effects` | voir ci-dessus ; `resolve` naît dans `rythme-ir` |
| `interpreter` | **rien à y mettre** : l'ancien interpréteur n'existe plus |
| `bytecode`, `vm`, `runtime`, `stdlib`, `async` | la VM et les fonctions du langage s'appellent dans les deux sens : `rythme-vm` |
| `gc` | **rien à y mettre** : les valeurs sont comptées, sans cycle possible |
| `codegen` | l'interface `Backend` tient en quelques lignes, dans `rythme-ir` |
| `codegen-wasm` | WebAssembly fonctionne avec la VM ; Cranelift n'en produit pas |
| `linker`, `target`, `ffi` | quand le natif existe |
| `project`, `manifest`, `package`, `registry`, `lockfile` | un seul lecteur : la commande |
| `security`, `sandbox` | une règle à appliquer partout, pas une crate à côté |
| `testing`, `fuzz`, `profiler`, `debug`, `dap` | des outils de la commande |
| `lsp`, `mcp`, `doc`, `cli` | n'ont qu'un utilisateur : la commande |
| `compiler`, `sdk` | c'est la façade `rythme` |

## Le point de départ

La 4.1 est publiée et fusionnée : c'est elle que l'on découpe. Avant chaque étape :

```bash
python3 tools/carte.py                    # les cycles et les liens à couper, à ce jour
cargo test && cargo clippy --all-targets  # tout est vert
bench/run.sh > avant.txt                  # la vitesse de référence, sur cette machine
```

La carte dit quels modules se tiennent en cycle, et **les liens à couper** (il n'y en a plus). La liste
exacte est dans [OVERVIEW.md](OVERVIEW.md#la-carte). Les étapes ci-dessous les nomment tous.

## Étape 1. `rythme-base` : faite

| | |
|---|---|
| Parti | `lang`, `symbol`, `source`, `diagnostic`, `io` ; les traductions sont dans `macros/i18n/` |
| Coupé d'abord | `io` → `builtins::date` : le petit calcul de calendrier que les deux utilisent est maintenant dans `io` |
| Défaire | `git revert` : les chemins `rythme::...` n'ont pas changé, personne ne s'en aperçoit |

La façade garde les anciens chemins en trois lignes, dans `src/lib.rs` :

```rust
#[macro_use]
extern crate rythme_base;
pub use rythme_base::{diagnostic, io, lang, source, symbol, t};
```

| Vérifié | Résultat |
|---|---|
| toute la suite (`cargo test --release` : 927 tests), `cargo clippy --all-targets` | tout passe, aucun avertissement |
| la suite `compat` | la 4.0.2, avec les 11 différences voulues de la 4.1, et rien d'autre |
| Facile, toutes ses crates et leurs tests (`cargo check --workspace --all-targets`) | compile **sans changer une ligne** ; ses tests n'ont pas été lancés |
| playground en WebAssembly, site, client du site | compilent sans changement |
| registre | **non vérifié** : il utilise une version publiée, fixée par son `Cargo.lock` |
| `bench/run.sh` | mêmes sorties pour les 15 programmes ; vitesse égale, au bruit de la machine près |

Trois pièges, à retenir pour les étapes suivantes :

1. **Les traductions.** `t!` les cherchait dans la crate que l'on compile : une crate publiée seule n'aurait rien
   trouvé. Elles sont maintenant à côté de la macro, dans `macros/i18n/`, et toutes les crates les trouvent.
2. **Des tests lisent le code de Rythme** : voir l'étape 3. La carte a sa liste de crates (`SORTIES`, dans
   `tools/carte.py`).
3. **`cargo test` à la racine ne teste que la racine**, sauf les crates nommées dans `default-members`, dans
   `Cargo.toml`. `rythme-ir` n'y est pas encore : `rythme` ne l'utilise pas, et la CI la teste à part.

`playground/`, `site/`, `registry/`, `editors/zed/` et `crates/rythme-native/` restent dehors : ils ont leurs réglages
de construction et leur `Cargo.lock`.

## Étape 2. Libérer la syntaxe : faite

Treize liens partaient du lexer, du parser et de leurs voisins vers le haut. Ils ont été coupés dans la crate
d'alors, avant tout déplacement :

| Lien | Coupure |
|---|---|
| `fix`, `hints`, `mistakes`, `parser`, `suggest` → `builtins` | ils voulaient seulement savoir si un nom est celui d'une fonction du langage : `names.rs` a la liste, et un test la compare au vrai tableau. Les noms retirés en 2.0 sont dans `removed.rs` |
| `hints` → la lecture des formats (`">8.2f"`) | dans `format_spec.rs` ; ce qui écrit les nombres reste avec les fonctions |
| `ast` → `value` | la comparaison exacte d'un entier et d'un nombre à virgule, et l'écriture de celui-ci : dans `bigint.rs` |
| `bigint`, `parser` → `value`, `interp` | les opérations sur des **valeurs** sont dans `whole.rs`, avec la VM ; `bigint.rs` ne connaît que des nombres |
| `hints`, `lexer`, `mistakes` → `check` | deux phrases d'aide : dans `suggest.rs` |
| `format` → `driver` | la commande `rythme fmt` est dans `src/fmt.rs` ; `format.rs` ne lit aucun fichier |

Le grand cycle est passé de 38 à 29 modules.

## Étape 3. `rythme-syntax` : faite

| | |
|---|---|
| Parti | `ast`, `bigint`, `lexer`, `parser`, `names`, `removed`, `suggest`, `hints`, `mistakes`, `fix`, `format`, `format_spec`, `modules` |
| Changé | ce qui était `pub(crate)` dans ces fichiers est `pub` ; la crate dit elle-même qu'elle ne promet rien |
| Défaire | `git revert` : les chemins `rythme::...` sont les mêmes |

**Un chemin a changé** à l'étape 2 : `rythme::bigint::value` et ses quatre voisines sont dans `rythme::whole`. Ni Facile,
ni le site, ni le playground ne s'en servaient.

| Vérifié, étapes 2 et 3 ensemble | Résultat |
|---|---|
| toute la suite (928 tests, comparaison avec la 4.0.2 comprise), `cargo clippy --all-targets` | tout passe, aucun avertissement |
| Facile (`cargo check --workspace --all-targets`), site, client du site, playground en WebAssembly | compilent **sans changer une ligne** |
| `bench/run.sh`, face à la 4.1.0 | mêmes sorties pour les 15 programmes ; entre 5 % plus vite et 3 % plus lent, le bruit de la machine |

Un piège de plus, à retenir : trois tests lisent **le code de Rythme** (messages à traduire, codes d'erreur
expliqués, programmes à mettre en forme). Avec une liste de dossiers écrite à la main, ils cessaient de regarder une
partie du code **sans le dire**. `sources()`, dans `tests/common/mod.rs`, trouve maintenant toutes les crates.

## Étape 4. `rythme-ir` : la HIR

Du code neuf, donc aucun déplacement risqué. Ce que la crate contient est dans [COMPILER.md](COMPILER.md).

**Fait en avance, le point 2**, et la MIR avec ses passes. Les étapes 1 à 3 n'étaient pas nécessaires pour écrire
la crate ; elles le sont pour que `rythme` s'en serve.

1. *À faire.* `Ty` descend dans `rythme-ir`. Ses deux méthodes qui lisent une valeur (`Ty::of_value`, `Ty::contains`) restent
   avec les valeurs, et deviennent des **fonctions** : Rust n'accepte pas une méthode de `Ty` hors de la crate de
   `Ty`. Les types des fonctions du langage (`types/stdlib.rs`, qui lit `Expected`) restent en haut aussi.
2. **Fait.** L'AST devient une HIR, avec ses noms résolus. Personne ne l'utilise encore ; `tests/names.rs` compare,
   pour les fonctions de tous les programmes du dépôt, les noms trouvés avec ceux de `compile.rs`.
3. *À faire.* `compile.rs` lit la HIR au lieu de l'AST. `vm/gen.rs` **ne change pas** : mêmes instructions, à vérifier une
   par une avec `Chunk`.
4. *À faire.* Le vérificateur, puis l'éditeur (`lsp/index.rs`), lisent les mêmes noms. Trois règles deviennent une.

| | |
|---|---|
| À couper d'abord | rien de plus |
| Vérifier | instructions identiques avant et après ; la suite ; `tests/compat.rs` |
| Défaire | les points 1 et 2 ne changent rien au programme ; 3 et 4 se défont séparément |

## Étape 5. La MIR, à côté de l'ancien chemin

**Fait en avance** : la MIR elle-même. Les tests la lancent avec un évaluateur lent et comparent à la VM : aucun
écart sur les programmes comparés. **À faire** : la traduire en instructions de la VM, avec les réunions
d'instructions de `vm/gen.rs` et les arrêts du débogueur, qu'elle n'a pas encore.

La MIR fabrique à son tour les instructions de la VM. Les deux chemins vivent ensemble, choisis par une option
**interne** (une variable lue par les tests, pas une option de la commande).

| | |
|---|---|
| Vérifier | une ligne de plus dans `ENGINES` de `tests/compat.rs` ; les programmes au hasard, des deux côtés ; `bench/run.sh` |
| Passer au nouveau chemin | seulement si tout est identique **et** qu'aucun programme de `bench/` n'est plus lent de façon mesurable |
| Défaire | remettre l'ancien chemin par défaut : une ligne |

Ce n'est pas une formalité : dans la maquette, une boucle simple est plus rapide, mais une boucle avec un `if`
est plus lente ([COMPILER.md](COMPILER.md#ce-que-la-maquette-a-montré)). L'ancien chemin reste une version de
plus, puis il est supprimé : deux compilateurs à entretenir, c'est chaque nouveauté écrite deux fois.

## Étape 6. `rythme-vm` : faite

Le natif doit lier la VM et ses fonctions **sans les commandes** : c'est la raison de cette étape. Elle ne dépend
pas des étapes 4 et 5, et a été faite avant elles.

| Lien | Coupure |
|---|---|
| `interp`, `vm` → `debug` | la VM parle à un `Watcher` (`crates/rythme-vm/src/watcher.rs`) : « un tour de boucle », « un appel commence », « une erreur ». Elle ne sait pas que c'est un débogueur |
| `builtins`, `interp` → `debug`, pour la liste des fonctions qui ont un effet | dans `builtins/effects.rs` |
| `tasks` → `driver` | celui qui lance le programme donne la fonction qui le recharge pour une tâche (`Program::load`). Le natif, qui n'a pas de sources à relire, donnera la sienne |
| `help` → `cli` | ce qu'est chaque commande : `commands.rs`, que l'aide, la complétion et le manuel lisent |
| `help` → `exercise` | seul un test en avait besoin : il lit les deux |
| `builtins` → `project`, `standalone` | le dossier de cache, et effacer un dossier : `folders.rs` |
| `builtins` → `processes` | `processes` part avec la VM |

| | |
|---|---|
| Parti | `buffer`, `dict`, `value`, `whole`, `types`, `kinds`, `check`, `compile`, `vm`, `interp`, `watcher`, `tasks`, `window`, `builtins`, `folders`, `processes`, `commands`, `help`, `sha256` |
| Vérifié | la suite (930 tests) ; Miri, sans faute (`cargo +nightly miri test -p rythme-vm --lib vm`) ; les instructions exécutées par 8 programmes de `bench/`, à moins de 1 % de la 4.1.0 ; Facile, sans changer une ligne |
| Taille | le programme : + 1 %. Le module que le site envoie : + 0,3 %. Le playground seul, avec toutes les langues dedans : + 7 % |
| Défaire | `git revert` |

Ces 7 % : les textes anglais sont aussi les clés des traductions. Dans deux crates, l'éditeur de liens de
WebAssembly garde les deux copies. Le site charge ses traductions à part : il n'est pas concerné.

Un piège : Facile et le playground créent l'interpréteur eux-mêmes (`Interp::new()`), sans la commande. Une
coupure qui demande de « brancher » quelque chose au démarrage **casserait `help(f)` chez eux sans erreur de
compilation**. C'est pourquoi `help` part avec la VM, au lieu d'être branchée.

## Étape 7. `rythme-native`

Voir [NATIVE.md](NATIVE.md). Une crate en option, qui peut disparaître sans rien changer au reste.

**Déjà fait** : `crates/rythme-native`, pour une petite partie du langage. Elle a son propre workspace et son propre
`Cargo.lock`, et la racine l'exclut : Cranelift n'entre jamais dans la construction de `rythme`. Son runtime
est encore tout `rythme` sans ses commandes ; depuis l'étape 6, il peut n'être que `rythme-vm`. *À faire* : cela, le reste
du langage, les promesses (refusées aujourd'hui, jamais oubliées), puis l'option dans `rythme`.

## Vérifier, à chaque étape

Tout ce qui est **dans** le dépôt :

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test --release --test compat
python3 tools/carte.py --verifier docs/architecture/OVERVIEW.md
bench/run.sh
```

Tout ce qui l'utilise **de l'extérieur** :

```bash
(cd playground && cargo check --target wasm32-unknown-unknown)
(cd site && cargo check && cargo check -p rythme-site-client --features catalogs)
(cd site && cargo check -p rythme-site-client --features playground --target wasm32-unknown-unknown)
```

Et Facile, dans une copie, avec ceci à la fin de son `Cargo.toml` :

```toml
[patch."https://github.com/maxlestage/Rythme"]
rythme = { path = "/chemin/vers/la/branche" }
```

puis `cargo check --workspace --all-targets`, et ses tests.

## Les chemins publics à garder

Relevés par `grep -rhoE 'rythme::[a-z_]+'` dans Facile (0.8), et de même dans `playground/`, `site/` et
`registry/`. **Ces chemins doivent compiler après chaque étape.**

| Chemin | Utilisé par |
|---|---|
| `rythme::value` : `Value`, `Record`, `Shape`, `List`, `Text`, `Few` | Facile, playground |
| `rythme::interp` : `Interp`, `Mode`, `TestCase`, `set_stack_budget`, `set_max_depth` | Facile, playground, site |
| `rythme::source` : `Span`, `add`, `get`, `location` | Facile |
| `rythme::diagnostic` : `Diagnostic`, `Fallible`, `keep_shown`, `take_kept`, `terminal_supports_color` | Facile, registre |
| `rythme::builtins` : `Builtin`, `BuiltinFn`, `Category`, `lookup`, `is_web_address`, `BUILTINS`, `ESSENTIALS`, `is_essential` | Facile, site |
| `rythme::io` : `capture`, `take_captured`, `out_line`, `err_line` | Facile, playground, site |
| `rythme::lang`, `rythme::t!`, `rythme::VERSION` | tous |
| `rythme::driver` : `Driver`, `Module` | Facile, playground, site |
| `rythme::symbol`, `ast`, `lexer`, `parser`, `format`, `fix`, `suggest`, `testing`, `tasks` | Facile (une à quelques fois chacun) ; `ast` et `format` : le playground aussi |
| `rythme::steps`, `exercise`, `help`, `javascript` | site, playground |
| `rythme::semver`, `sha256`, `manifest` | registre |

Trois points fragiles, que le nom du chemin ne montre pas :

- **Facile écrit `Builtin { name, sig, min, max, ... }` en entier** pour ajouter ses fonctions. Un champ de plus ou
  de moins casse Facile. `Builtin` ne change pas.
- **Le vérificateur apprend les fonctions de Facile en lisant l'interpréteur** (`Knowledge::from_interp`). Une
  liste fixe des fonctions du langage ne peut donc pas remplacer cette lecture.
- **Les fonctionnalités (*features*)** `window` et `runtime-catalogs` gardent leur nom dans `rythme`, qui les passe
  à la bonne crate.

Le paquet `rythme` **reste à la racine** : Facile le trouve par Git et par son nom, l'installation et la
publication aussi.

Sur crates.io, `cargo publish` demandera d'envoyer toutes les crates, dans l'ordre, au même numéro. C'est un
coût à chaque version, donc une raison de plus d'en avoir peu.
