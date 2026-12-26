# De 4.x à 5.0 : le découpage, étape par étape

Rien n'est déplacé aujourd'hui : ceci est un plan. Deux crates nouvelles existent déjà, `rythme-ir` et
`rythme-native`, parce qu'elles ne sont faites que de code neuf (étapes 4 et 7). La règle de chaque étape :

1. **toute la suite de tests passe**, avant et après ;
2. le programme `rythme` se comporte comme la 4.0.2 publiée (`tests/compat.rs`) ;
3. l'étape se défait seule, par `git revert`, sans toucher aux suivantes.

Une **crate** est une bibliothèque Rust, un **workspace** un groupe de crates construites ensemble. Rust
refuse les cycles entre crates : tout le travail est de couper les cycles, pas de déplacer des fichiers.

## Les crates

Sept suffisent pour commencer, dont deux existent.

| Crate | Contient | État |
|---|---|---|
| `rythme-macros` | `t!`, et les traductions | existe |
| `rythme-base` | langue, noms, fichiers sources, messages, sortie | à faire ; **essayé**, voir plus bas |
| `rythme-syntax` | mots, phrases, AST, corrections, mise en forme, entiers | à faire |
| `rythme-ir` | types (`Ty`), HIR, MIR, leur vérification, les optimisations | **existe** dans `crates/rythme-ir`, sans utilisateur ; `Ty` est encore dans `rythme` |
| `rythme-vm` | valeurs, fonctions du langage, vérificateur, aide, VM | à faire |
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

**Déjà fait** : le `Cargo.toml` de la racine déclare un workspace, `members = ["crates/*"]`. Vérifié : `cargo build`
et `cargo test` à la racine ne construisent toujours que `rythme`, avec les mêmes dépendances ; `cargo package`
donne le même paquet, sans trace du workspace ; le playground, le site, le registre et l'extension Zed se
vérifient seuls (`cargo check`). Une tâche de plus dans `ci.yml` teste `crates/`.

Il faut **fusionner la 4.1 d'abord**. Elle modifie le parser, le vérificateur, `compile.rs` et la VM ; déplacer
ces fichiers en même temps donnerait des conflits partout. Ensuite :

```bash
python3 tools/carte.py                    # les cycles et les liens à couper, à ce jour
cargo test && cargo clippy --all-targets  # tout est vert
bench/run.sh > avant.txt                  # la vitesse de référence, sur cette machine
```

La carte n'a que deux groupes de modules en cycle, dont un de 38 modules, et **19 liens à couper**. La liste
exacte est dans [OVERVIEW.md](OVERVIEW.md#la-carte). Les étapes ci-dessous les nomment tous.

## Étape 1. `rythme-base`

| | |
|---|---|
| Part | `lang`, `symbol`, `source`, `diagnostic`, `io` ; les traductions vont dans `macros/i18n/` |
| À couper d'abord | `io` → `builtins::date` : l'heure et le décalage horaire restent dans la crate d'en haut, montrés par le même chemin `rythme::io` |
| Vérifier | la suite, l'intérieur et l'extérieur du dépôt (voir « Vérifier ») |
| Défaire | `git revert` : les chemins `rythme::...` n'ont pas changé, personne ne s'en aperçoit |

La façade garde les anciens chemins en deux lignes :

```rust
#[macro_use]
extern crate rythme_base;
pub use rythme_base::{diagnostic, lang, source, symbol, t};
```

**Cette étape a été essayée en entier**, sur une copie du dépôt (avec `buffer` en plus, qui n'utilise
personne) :

| Vérifié sur la copie | Résultat |
|---|---|
| `cargo test --workspace` (853 tests, sans compter `compat`), `cargo clippy --workspace --all-targets` | tout passe, aucun avertissement |
| la suite `compat` | identique à la 4.0.2 pour les 708 programmes et les 7 projets |
| Facile, toutes ses crates et leurs tests (`cargo check --workspace --all-targets`) | compile **sans changer une ligne** ; ses tests n'ont pas été lancés |
| playground en WebAssembly, site, client du site | compilent sans changement |
| registre | **non vérifié** : il utilise une version publiée, fixée par son `Cargo.lock` |
| `cargo package --workspace` | les trois paquets se fabriquent et se compilent seuls, traductions comprises |
| `bench/run.sh` | mêmes sorties pour les 15 programmes ; vitesse égale, au bruit de la machine près (7 programmes remesurés trois fois : 1 % d'écart au plus au-dessus de 0,1 s) |

Quatre pièges trouvés, avec leur réponse (le dernier avec `rythme-ir`) :

1. **Les traductions.** `t!` les cherche dans `src/i18n/` de la crate que l'on compile, sinon à côté de
   `macros/`. Une crate publiée seule ne trouverait rien. Dans `macros/i18n/`, elles sont publiées avec la
   macro, et toutes les crates les trouvent.
2. **`tests/i18n.rs` lit une liste de dossiers.** Il faut y ajouter chaque nouvelle crate, sinon ses messages ne
   sont plus vérifiés, et **aucun test ne le dit**.
3. **`cargo test` à la racine ne teste que la racine.** Il faut `default-members` dans `Cargo.toml` :

```toml
[workspace]
members = ["macros", "crates/*"]
default-members = [".", "macros", "crates/*"]
exclude = ["playground", "site", "registry", "editors/zed"]
```

`playground/`, `site/`, `registry/` et `editors/zed/` restent dehors : ils ont leurs réglages de construction et
leur `Cargo.lock`.

4. **`default-members` attendra cette étape.** Aujourd'hui il ferait construire `rythme-ir` à qui veut
   seulement `rythme`. La CI le teste à part (`cargo test --workspace --exclude rythme`).

## Étape 2. Libérer la syntaxe, sans rien déplacer

Douze liens partent du lexer, du parser et de leurs voisins vers le haut. Ils se coupent **dans la crate
actuelle**, un par un, chacun dans son propre changement :

| Lien | Coupure |
|---|---|
| `fix`, `hints`, `mistakes`, `parser`, `suggest` → `builtins` (5) | ils veulent seulement savoir si un nom est celui d'une fonction du langage. Une liste de noms triée dans `removed.rs`, et un test qui la compare à `BUILTINS` ; `removed` et `is_format_spec` descendent aussi |
| `ast` → `value` | `cmp_int_float` et `fmt_float` ne parlent que de nombres : dans `bigint.rs` |
| `bigint` → `interp` | deux messages d'erreur sur des nombres : dans `bigint.rs` |
| `bigint`, `parser` → `value` (2) | `bigint` rend « petit ou grand » par un type à lui, que `Value` sait lire |
| `lexer`, `mistakes` → `check::quotes_help` (2) | une phrase : dans `suggest.rs` |
| `format` → `driver::read_source` | dans `source.rs` ; la commande `rythme fmt`, qui est dans le même fichier, reste en haut |

| | |
|---|---|
| Vérifier | la carte : plus aucune ligne de `rythme-syntax` dans « À couper » ; la suite ; `bench/run.sh`, à cause de `bigint` |
| Défaire | chaque coupure seule |

Elles rendent le code plus clair, même si le découpage s'arrête là.

## Étape 3. `rythme-syntax`

| | |
|---|---|
| Part | `ast`, `bigint`, `lexer`, `parser`, `removed`, `suggest`, `hints`, `mistakes`, `fix`, `format`, `modules` |
| À couper d'abord | l'étape 2 ; les éléments `pub(crate)` que les autres lisent deviennent `pub`, sous `#[doc(hidden)]` |
| Vérifier | `cargo test`, `rythme fmt --check` sur `examples/`, les programmes au hasard |
| Défaire | `git revert` |

Un déplacement et un changement ne vont **jamais** dans le même commit : `git mv` seul, puis le reste. Sinon
l'histoire des fichiers est perdue, et personne ne peut relire.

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

## Étape 6. `rythme-vm`

À faire **juste avant le natif**, qui doit lier la VM et ses fonctions sans les commandes. Pas avant : aucune
autre étape n'en a besoin.

| Lien à couper | Coupure |
|---|---|
| `interp`, `vm`, `builtins` → `debug` (3) | la VM appelle un trait, `Watcher` (« un appel commence », « un tour de boucle »), que le débogueur remplit. `has_effect` et `effect_refused` descendent avec les fonctions |
| `tasks` → `driver` | celui qui lance le programme donne la fonction qui prépare une tâche. Sert aussi au natif, qui n'a pas de sources à relire |
| `help` → `cli::usage`, `exercise` (2) | l'aide des commandes descend dans `help` |

| | |
|---|---|
| Part | `buffer`, `dict`, `value`, `types`, `kinds`, `check`, `compile`, `vm`, `interp`, `tasks`, `window`, `builtins`, `help`, `sha256` |
| Vérifier | la suite ; Miri (`cargo +nightly miri test --lib vm`, dans la nouvelle crate) ; `bench/run.sh` ; la taille du module WebAssembly |
| Défaire | `git revert` |

Un piège : Facile et le playground créent l'interpréteur eux-mêmes (`Interp::new()`), sans la commande. Une
coupure qui demande de « brancher » quelque chose au démarrage **casserait `help(f)` chez eux sans erreur de
compilation**. C'est pourquoi `help` part avec la VM, au lieu d'être branchée.

## Étape 7. `rythme-native`

Voir [NATIVE.md](NATIVE.md). Une crate en option, qui peut disparaître sans rien changer au reste.

**Déjà fait** : `crates/rythme-native`, pour une petite partie du langage. Elle a son propre workspace et son propre
`Cargo.lock`, et la racine l'exclut : Cranelift n'entre jamais dans la construction de `rythme`. En attendant l'étape 6,
son runtime est tout `rythme` sans ses commandes. *À faire* : le reste du langage, puis l'option dans `rythme`.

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

`carte.py` suit `src/` à la racine. À l'étape 1, il faudra lui donner aussi `crates/*/src`.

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
