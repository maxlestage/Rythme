# L'architecture de Rythme : vue d'ensemble

État mesuré sur Rythme 4.0.2. La 4.1 est **en cours** ailleurs (`break`, `continue`, valeurs par défaut,
`p.x = 3`, `run`, `ask`...) : elle change des fichiers cités ici, pas le chemin décrit.

La cible est le [cahier des charges](../RYTHME_5_SPEC.md). Trois mots disent l'état de chaque chose :
**existe**, **partiel**, **à faire**.

| Document | Ce qu'il dit |
|---|---|
| celui-ci | les grandes parties, et la carte mesurée des modules |
| [COMPILER.md](COMPILER.md) | du texte aux instructions : aujourd'hui, puis la HIR et la MIR proposées |
| [VM.md](VM.md) | ce qui exécute les instructions |
| [NATIVE.md](NATIVE.md) | le code machine : un premier pas, dans une crate à part |
| [MIGRATION.md](MIGRATION.md) | l'ordre des travaux, étape par étape |

## Les mots

- **Crate** : une bibliothèque Rust, compilée à part. **Module** : un fichier de `src/` et son dossier.
- **AST** : l'arbre du programme tel qu'il est écrit.
- **VM** (machine virtuelle) : un programme qui exécute des instructions simples, faites pour lui.
- **Code machine**, ou **natif** : des instructions exécutées par le processeur lui-même.
- **Façade** : une crate qui ne fait que montrer, sous un seul nom, ce que d'autres contiennent.

## Le chemin d'un programme

```text
 fichier .ry
    │  src/driver.rs lit le fichier et ceux de ses `use`
    ▼
 lexer.rs ──► parser.rs ──► ast.rs ──► modules.rs        (existe)
 des mots      des phrases    l'arbre    les noms des autres fichiers
    │
    ▼
 check.rs + types.rs                                     (existe)
 erreurs et avertissements ; les types trouvés ne vont pas plus loin
    │
    ▼
 compile.rs ──► vm/gen.rs ──► vm/run.rs                  (existe)
 noms numérotés  instructions   exécution, avec interp.rs, value.rs, builtins.rs
```

Tout ce qui exécute un programme passe par ce seul chemin : `rythme run`, `test`, le mode interactif, le
débogueur, le playground et Facile. Une exception, voulue : `rythme steps` (`src/steps.rs`) parcourt
lui-même l'arbre pour montrer chaque étape à un élève. `tests/steps.rs` vérifie qu'il trouve les mêmes
résultats.

## Ce qui est séparé, ce qui ne l'est pas

Le cahier des charges parle d'un monolithe. C'est vrai pour le cœur, pas pour le dépôt :

| Paquet Rust | Rôle | Lien avec le cœur |
|---|---|---|
| `rythme` (racine) | tout : langage, VM, commandes, serveur de langage | — |
| `macros/` | `t!`, qui met chaque message dans les huit langues | utilisé par le cœur |
| `playground/` | le langage dans une page web (WebAssembly) | utilise le cœur |
| `site/` et `site/client/` | le site | utilisent le cœur |
| `registry/` | le registre de paquets | utilise le cœur, à une version publiée |
| `editors/zed/` | l'extension d'un éditeur | aucun |

`playground/`, `site/`, `registry/`, `editors/zed/` et `crates/rythme-native/` ont chacun leur `Cargo.lock` et leurs réglages. Facile, dans un autre dépôt, utilise le cœur par Git.

## Là où le cahier des charges et le code diffèrent

| Il dit | Le code | Conséquence |
|---|---|---|
| « un interpréteur Rust et une VM » (3.1, 10.3) | il n'y a plus d'interpréteur séparé. `src/interp.rs` tient les noms, les appels et les limites ; `src/vm/run.rs` exécute tout | comparer « interpréteur / VM / natif » devient « 4.0.2 publiée / VM / natif » |
| HIR à créer | une HIR **partielle** existe dans `src/compile.rs`, fabriquée puis jetée, fonction par fonction | on part d'elle, pas de zéro |
| `.rybc`, un bytecode versionné (12) | **à faire**. Les instructions ne se gardent pas dans un fichier ([VM.md](VM.md#ce-qui-manque-pour-un-fichier-rybc)) | après la MIR, pas avant |
| environ 50 crates (4) | un cœur de 52 modules, dont 38 se tiennent en **un seul cycle** | 7 crates au plus pour commencer ([MIGRATION.md](MIGRATION.md#les-crates)) |
| `rythme build` | existe, mais fait une copie de `rythme` suivie du code source (`src/standalone.rs`) | ce n'est pas du natif, et il faut continuer à le dire |

## Lire la carte

Un **cycle** : A utilise B, et B utilise A, directement ou en passant par d'autres. Rust l'accepte entre
modules, jamais entre crates. C'est donc la seule question qui compte pour découper.

Trois choses à retenir :

1. **38 modules sur 52 forment un seul cycle.** Aucun ne peut partir aujourd'hui avec ses voisins.
2. **Peu de liens en sont la cause.** Si l'on range les modules dans les crates visées, 19 liens sur 421
   vont dans le mauvais sens (tableau « À couper »). Cinq vont vers `builtins`, seulement pour savoir si
   un nom est celui d'une fonction du langage.
3. **Les plus gros modules sont au milieu** : `builtins` et `check` font à eux deux plus du quart du code.

Les tableaux sont calculés. Ne pas les corriger à la main :

```bash
python3 tools/carte.py --ecrire docs/architecture/OVERVIEW.md     # les remettre à jour
python3 tools/carte.py --verifier docs/architecture/OVERVIEW.md   # échoue s'ils ne le sont plus
python3 tools/carte.py --qui builtins                             # un module en détail
```

`find src -name '*.rs' | xargs cat | wc -l` donne 161 847 lignes ; 76 862 sont les traductions de
`src/i18n/`, que la carte ne compte pas.

## La carte

<!-- carte : début (python3 tools/carte.py) -->
52 modules, 105 fichiers, 84349 lignes (dont 1812 de tests dans `src/`), 421 liens entre modules. Hors de WebAssembly : 10596 lignes. `main.rs`, `lib.rs` et les catalogues de `i18n/` ne sont pas comptés.

**Les modules.** « Utilise » et « utilisé par » : nombre de modules (hors tests). « Cycle » : le numéro du groupe ci-dessous. « `pub(crate)` » : ce qui n'est plus visible si le module part seul dans une crate.

| Module | Lignes | dont tests | Utilise | Utilisé par | Cycle | `pub(crate)` | WebAssembly | Crate visée |
|---|---:|---:|---:|---:|:-:|---:|---|---|
| `lang` | 393 |  | 0 | 39 |  |  | 18 lignes en moins | rythme-base |
| `diagnostic` | 383 |  | 3 | 28 | 1 |  | entier | rythme-base |
| `io` | 271 |  | 2 | 20 | 1 |  | 4 lignes en moins | rythme-base |
| `source` | 144 |  | 0 | 32 |  |  | entier | rythme-base |
| `symbol` | 137 |  | 0 | 21 |  |  | entier | rythme-base |
| `parser` | 4393 |  | 13 | 11 | 1 | 8 | entier | rythme-syntax |
| `format` | 2527 | 163 | 10 | 5 | 1 | 2 | entier | rythme-syntax |
| `mistakes` | 1513 |  | 9 | 5 | 1 |  | entier | rythme-syntax |
| `hints` | 1282 |  | 9 | 7 | 1 |  | entier | rythme-syntax |
| `lexer` | 1103 |  | 10 | 17 | 1 |  | entier | rythme-syntax |
| `fix` | 948 | 17 | 10 | 5 | 1 |  | entier | rythme-syntax |
| `bigint` | 812 | 72 | 6 | 8 | 1 |  | entier | rythme-syntax |
| `suggest` | 642 |  | 4 | 21 | 1 |  | entier | rythme-syntax |
| `ast` | 563 |  | 4 | 22 | 1 |  | entier | rythme-syntax |
| `modules` | 189 |  | 3 | 4 | 1 |  | entier | rythme-syntax |
| `removed` | 78 |  | 4 | 3 | 1 |  | entier | rythme-syntax |
| `builtins` | 14905 | 430 | 18 | 22 | 1 | 37 | entier | rythme-vm |
| `check` | 9310 |  | 16 | 7 | 1 | 3 | entier | rythme-vm |
| `help` | 6035 |  | 10 | 9 | 1 |  | 4 lignes en moins | rythme-vm |
| `vm` | 3940 | 271 | 11 | 2 | 1 | 8 | entier | rythme-vm |
| `interp` | 1992 |  | 20 | 17 | 1 | 62 | entier | rythme-vm |
| `types` | 1912 |  | 3 | 5 | 1 |  | entier | rythme-vm |
| `window` | 1896 | 265 | 2 | 2 | 1 |  | 164 lignes en moins | rythme-vm |
| `value` | 1496 | 109 | 8 | 20 | 1 | 4 | entier | rythme-vm |
| `compile` | 972 |  | 6 | 6 | 1 |  | entier | rythme-vm |
| `tasks` | 617 |  | 10 | 3 | 1 | 2 | 216 lignes en moins | rythme-vm |
| `kinds` | 553 |  | 7 | 3 | 1 |  | entier | rythme-vm |
| `dict` | 528 |  | 1 | 4 | 1 | 2 | entier | rythme-vm |
| `buffer` | 468 | 35 | 0 | 1 |  |  | entier | rythme-vm |
| `sha256` | 140 | 26 | 0 | 6 |  |  | entier | rythme-vm |
| `lsp` | 5772 | 171 | 19 | 5 | 1 |  | **absent** | rythme |
| `steps` | 2933 |  | 17 | 1 |  |  | 2 lignes en moins | rythme |
| `debug` | 1990 |  | 16 | 3 | 1 | 7 | 4 lignes en moins | rythme |
| `project` | 1483 | 13 | 14 | 10 | 1 | 13 | entier | rythme |
| `packages` | 1374 |  | 11 | 0 |  |  | **absent** | rythme |
| `driver` | 1059 |  | 20 | 15 | 1 | 2 | entier | rythme |
| `manifest` | 930 |  | 10 | 6 | 1 | 3 | entier | rythme |
| `doc` | 903 | 46 | 12 | 0 |  |  | entier | rythme |
| `cli` | 890 |  | 9 | 2 | 1 |  | **absent** | rythme |
| `registry` | 864 | 25 | 8 | 3 | 1 | 2 | 2 lignes en moins | rythme |
| `index` | 858 | 24 | 8 | 4 | 1 | 1 | entier | rythme |
| `machine` | 742 |  | 12 | 3 | 1 |  | **absent** | rythme |
| `standalone` | 705 | 34 | 8 | 1 | 1 |  | entier | rythme |
| `testing` | 613 |  | 11 | 2 | 1 |  | entier | rythme |
| `mcp` | 552 |  | 7 | 0 |  |  | **absent** | rythme |
| `llms` | 540 |  | 4 | 1 |  |  | entier | rythme |
| `repl` | 468 | 38 | 15 | 1 | 2 | 1 | **absent** | rythme |
| `semver` | 401 | 60 | 0 | 5 |  |  | entier | rythme |
| `learn` | 384 |  | 11 | 1 | 2 |  | **absent** | rythme |
| `exercise` | 370 |  | 6 | 1 | 1 |  | entier | rythme |
| `javascript` | 199 | 13 | 0 | 0 |  |  | entier | rythme |
| `tools` | 177 |  | 4 | 2 | 1 | 2 | entier | rythme |

**Les cycles.** Des modules d'un même groupe ne peuvent pas aller dans des crates différentes.

1. 38 modules : `ast`, `bigint`, `builtins`, `check`, `cli`, `compile`, `debug`, `diagnostic`, `dict`, `driver`, `exercise`, `fix`, `format`, `help`, `hints`, `index`, `interp`, `io`, `kinds`, `lexer`, `lsp`, `machine`, `manifest`, `mistakes`, `modules`, `parser`, `project`, `registry`, `removed`, `standalone`, `suggest`, `tasks`, `testing`, `tools`, `types`, `value`, `vm`, `window`
2. 2 modules : `learn`, `repl`

Cycles directs (A utilise B, et B utilise A) : 40.

`ast` ↔ `bigint`, `ast` ↔ `value`, `bigint` ↔ `interp`, `bigint` ↔ `value`, `builtins` ↔ `debug`, `builtins` ↔ `help`, `builtins` ↔ `interp`, `builtins` ↔ `io`, `builtins` ↔ `suggest`, `builtins` ↔ `tasks`, `builtins` ↔ `types`, `builtins` ↔ `value`, `check` ↔ `interp`, `check` ↔ `mistakes`, `cli` ↔ `help`, `compile` ↔ `value`, `compile` ↔ `vm`, `debug` ↔ `interp`, `dict` ↔ `value`, `driver` ↔ `manifest`, `driver` ↔ `project`, `driver` ↔ `standalone`, `driver` ↔ `tasks`, `driver` ↔ `testing`, `fix` ↔ `hints`, `fix` ↔ `lexer`, `fix` ↔ `parser`, `hints` ↔ `lexer`, `hints` ↔ `suggest`, `index` ↔ `manifest`, `index` ↔ `project`, `interp` ↔ `tasks`, `interp` ↔ `vm`, `learn` ↔ `repl`, `manifest` ↔ `project`, `manifest` ↔ `registry`, `mistakes` ↔ `parser`, `mistakes` ↔ `suggest`, `project` ↔ `registry`, `project` ↔ `tools`.

**À couper.** Les liens qui vont d'une crate visée vers une crate plus haute : tant qu'il en reste, les crates du plan ne compilent pas séparément.

| De | Vers | Ce qui est utilisé |
|---|---|---|
| `io` (rythme-base) | `builtins` (rythme-vm) | `date` |
| `ast` (rythme-syntax) | `value` (rythme-vm) | `cmp_int_float`, `fmt_float` |
| `bigint` (rythme-syntax) | `interp` (rythme-vm) | `div_zero`, `zero_to_negative_power` |
| `bigint` (rythme-syntax) | `value` (rythme-vm) | `Value` |
| `fix` (rythme-syntax) | `builtins` (rythme-vm) | `lookup`, `removed` |
| `format` (rythme-syntax) | `driver` (rythme) | `read_source` |
| `hints` (rythme-syntax) | `builtins` (rythme-vm) | `is_format_spec`, `lookup` |
| `lexer` (rythme-syntax) | `check` (rythme-vm) | `quotes_help` |
| `mistakes` (rythme-syntax) | `builtins` (rythme-vm) | `lookup` |
| `mistakes` (rythme-syntax) | `check` (rythme-vm) | `quotes_help` |
| `parser` (rythme-syntax) | `builtins` (rythme-vm) | `lookup`, `removed` |
| `parser` (rythme-syntax) | `value` (rythme-vm) | `Value` |
| `suggest` (rythme-syntax) | `builtins` (rythme-vm) | `removed` |
| `builtins` (rythme-vm) | `debug` (rythme) | `has_effect` |
| `help` (rythme-vm) | `cli` (rythme) | `usage` |
| `help` (rythme-vm) | `exercise` (rythme) | `fixed_texts` |
| `interp` (rythme-vm) | `debug` (rythme) | `Session`, `call`, `effect_refused`, `error`, `has_effect`, `returned`, `stop` |
| `tasks` (rythme-vm) | `driver` (rythme) | `Definitions`, `Driver` |
| `vm` (rythme-vm) | `debug` (rythme) | `turn` |

**Méthodes écrites loin de leur type.** Rust n'accepte `impl T` que dans la crate de `T`.

- `vm` : `impl Interp` (type de `interp`)
<!-- carte : fin -->
