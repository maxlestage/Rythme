# L'architecture de Rythme : vue d'ensemble

État mesuré sur Rythme 4.0.2 ; la carte des modules, plus bas, sur la 4.1.

La cible est le [cahier des charges](../RYTHME_5_SPEC.md). Trois mots disent l'état de chaque chose :
**existe**, **partiel**, **à faire**.

| Document | Ce qu'il dit |
|---|---|
| celui-ci | les grandes parties, et la carte mesurée des modules |
| [COMPILER.md](COMPILER.md) | du texte aux instructions : aujourd'hui, puis la HIR et la MIR proposées |
| [VM.md](VM.md) | ce qui exécute les instructions |
| [NATIVE.md](NATIVE.md) | le code machine, dans une crate à part |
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
| `embed/` | le langage dans une application : C, Java et Kotlin, Swift ([embed.fr.md](../embed.fr.md)) | utilise le cœur |
| `site/` et `site/client/` | le site | utilisent le cœur |
| `registry/` | le registre de paquets | utilise le cœur, à une version publiée |
| `editors/zed/` | l'extension d'un éditeur | aucun |

`playground/`, `embed/`, `site/`, `registry/`, `editors/zed/` et `crates/rythme-native/` ont chacun leur `Cargo.lock` et leurs réglages. Facile, dans un autre dépôt, utilise le cœur par Git.

## Là où le cahier des charges et le code diffèrent

| Il dit | Le code | Conséquence |
|---|---|---|
| « un interpréteur Rust et une VM » (3.1, 10.3) | il n'y a plus d'interpréteur séparé. `crates/rythme-vm/src/interp.rs` tient les noms, les appels et les limites ; `crates/rythme-vm/src/vm/run.rs` exécute tout | comparer « interpréteur / VM / natif » devient « 4.0.2 publiée / VM / natif » |
| HIR à créer | une HIR **partielle** existe dans `crates/rythme-vm/src/compile.rs`, fabriquée puis jetée, fonction par fonction | on part d'elle, pas de zéro |
| `.rybc`, un bytecode versionné (12) | **à faire**. Les instructions ne se gardent pas dans un fichier ([VM.md](VM.md#ce-qui-manque-pour-un-fichier-rybc)) | après la MIR, pas avant |
| environ 50 crates (4) | un cœur qui était de 52 modules, dont 38 en **un seul cycle** ; 15 y sont encore, ceux de la VM | 7 crates au plus pour commencer ([MIGRATION.md](MIGRATION.md#les-crates)) |
| `rythme build` | fait une copie de `rythme` suivie du code source (`src/standalone.rs`) ; avec `--native`, depuis la 5.6, un programme de code machine (`src/native.rs`) | la copie n'est pas du natif, et il faut continuer à le dire |

## Lire la carte

Un **cycle** : A utilise B, et B utilise A, directement ou en passant par d'autres. Rust l'accepte entre
modules, jamais entre crates. C'est donc la seule question qui compte pour découper.

Trois choses à retenir :

1. **Le grand cycle a été défait.** 38 modules sur 52 n'en faisaient qu'un, à cause de 22 liens sur 421. Il en
   reste quatre petits, et chacun tient dans une seule des crates visées.
2. **Le tableau « À couper » est vide, et doit le rester.** Une ligne qui y revient empêche le découpage.
3. **Les plus gros modules sont au milieu** : `builtins` et `check` font à eux deux plus du quart du code.

Les tableaux sont calculés. Ne pas les corriger à la main :

```bash
python3 tools/carte.py --ecrire docs/architecture/OVERVIEW.md     # les remettre à jour
python3 tools/carte.py --verifier docs/architecture/OVERVIEW.md   # échoue s'ils ne le sont plus
python3 tools/carte.py --qui builtins                             # un module en détail
```

`find src -name '*.rs' | xargs cat | wc -l` donne 161 847 lignes ; 76 862 sont les traductions de
`macros/i18n/`, que la carte ne compte pas.

## La carte

<!-- carte : début (python3 tools/carte.py) -->
65 modules, 139 fichiers, 102734 lignes (dont 2286 de tests dans `src/`), 507 liens entre modules. Hors de WebAssembly : 19372 lignes. `main.rs`, `lib.rs` et les catalogues de `i18n/` ne sont pas comptés.

**Les modules.** « Utilise » et « utilisé par » : nombre de modules (hors tests). « Cycle » : le numéro du groupe ci-dessous. « `pub(crate)` » : ce qui n'est plus visible si le module part seul dans une crate.

| Module | Lignes | dont tests | Utilise | Utilisé par | Cycle | `pub(crate)` | WebAssembly | Crate visée |
|---|---:|---:|---:|---:|:-:|---:|---|---|
| `lang` | 393 |  | 0 | 47 |  |  | 18 lignes en moins | rythme-base |
| `diagnostic` | 383 |  | 3 | 33 |  |  | entier | rythme-base |
| `io` | 321 |  | 1 | 26 |  |  | 4 lignes en moins | rythme-base |
| `source` | 144 |  | 0 | 37 |  |  | entier | rythme-base |
| `symbol` | 137 |  | 0 | 23 |  |  | entier | rythme-base |
| `parser` | 4694 |  | 12 | 13 | 3 |  | entier | rythme-syntax |
| `format` | 2395 | 197 | 7 | 4 |  |  | entier | rythme-syntax |
| `mistakes` | 1578 |  | 8 | 6 | 3 |  | entier | rythme-syntax |
| `hints` | 1266 |  | 11 | 7 | 3 |  | entier | rythme-syntax |
| `lexer` | 1111 |  | 9 | 18 | 3 |  | entier | rythme-syntax |
| `fix` | 972 | 17 | 11 | 5 | 3 |  | entier | rythme-syntax |
| `ast` | 802 |  | 3 | 24 |  |  | entier | rythme-syntax |
| `bigint` | 760 | 72 | 3 | 9 |  |  | entier | rythme-syntax |
| `suggest` | 661 |  | 4 | 21 | 3 |  | entier | rythme-syntax |
| `names` | 348 |  | 0 | 4 |  |  | entier | rythme-syntax |
| `modules` | 229 |  | 5 | 4 |  |  | entier | rythme-syntax |
| `removed` | 225 |  | 4 | 6 |  |  | entier | rythme-syntax |
| `format_spec` | 110 |  | 3 | 2 |  |  | entier | rythme-syntax |
| `builtins` | 16574 | 546 | 22 | 24 | 1 | 1 | entier | rythme-vm |
| `check` | 10028 |  | 18 | 6 | 1 |  | entier | rythme-vm |
| `help` | 6823 |  | 9 | 9 | 1 |  | 8 lignes en moins | rythme-vm |
| `vm` | 6041 | 358 | 12 | 4 | 1 |  | entier | rythme-vm |
| `interp` | 2209 |  | 22 | 20 | 1 |  | entier | rythme-vm |
| `types` | 1972 |  | 3 | 5 | 1 |  | entier | rythme-vm |
| `tasks` | 1927 |  | 10 | 5 | 1 |  | 123 lignes en moins | rythme-vm |
| `window` | 1896 | 265 | 2 | 2 | 1 |  | 164 lignes en moins | rythme-vm |
| `value` | 1521 | 111 | 8 | 21 | 1 |  | entier | rythme-vm |
| `compile` | 1253 |  | 7 | 8 | 1 |  | entier | rythme-vm |
| `dict` | 628 |  | 1 | 4 | 1 |  | entier | rythme-vm |
| `kinds` | 553 |  | 7 | 4 | 1 |  | entier | rythme-vm |
| `commands` | 485 |  | 1 | 2 |  |  | **absent** | rythme-vm |
| `buffer` | 468 | 35 | 0 | 1 |  |  | entier | rythme-vm |
| `processes` | 234 |  | 1 | 2 | 1 |  | entier | rythme-vm |
| `sha256` | 140 | 26 | 0 | 7 |  |  | entier | rythme-vm |
| `whole` | 98 |  | 6 | 2 | 1 |  | entier | rythme-vm |
| `folders` | 42 |  | 0 | 9 |  |  | entier | rythme-vm |
| `watcher` | 34 |  | 5 | 3 | 1 |  | entier | rythme-vm |
| `verify` | 7807 | 161 | 14 | 0 |  |  | **absent** | rythme |
| `lsp` | 5888 | 173 | 19 | 8 | 2 |  | **absent** | rythme |
| `steps` | 3141 |  | 19 | 1 |  |  | 2 lignes en moins | rythme |
| `debug` | 1965 | 43 | 17 | 0 |  |  | 4 lignes en moins | rythme |
| `project` | 1457 | 13 | 15 | 12 | 2 | 12 | entier | rythme |
| `packages` | 1374 |  | 12 | 0 |  |  | **absent** | rythme |
| `driver` | 1117 |  | 20 | 19 | 2 | 2 | entier | rythme |
| `manifest` | 969 |  | 10 | 6 | 2 | 3 | entier | rythme |
| `doc` | 905 | 46 | 12 | 0 |  |  | entier | rythme |
| `registry` | 864 | 25 | 9 | 3 | 2 | 2 | 2 lignes en moins | rythme |
| `index` | 858 | 24 | 9 | 4 | 2 | 1 | entier | rythme |
| `machine` | 754 |  | 12 | 6 |  | 6 | **absent** | rythme |
| `standalone` | 665 | 34 | 11 | 2 | 2 | 1 | entier | rythme |
| `testing` | 621 |  | 12 | 2 | 2 |  | entier | rythme |
| `llms` | 571 |  | 4 | 1 |  |  | entier | rythme |
| `mcp` | 563 |  | 9 | 0 |  |  | **absent** | rythme |
| `profile` | 488 |  | 12 | 1 |  |  | **absent** | rythme |
| `repl` | 468 | 38 | 15 | 1 | 4 | 1 | **absent** | rythme |
| `cli` | 457 |  | 10 | 1 |  |  | **absent** | rythme |
| `semver` | 401 | 60 | 0 | 5 |  |  | entier | rythme |
| `learn` | 390 |  | 11 | 1 | 4 |  | **absent** | rythme |
| `bench` | 373 | 29 | 10 | 0 |  |  | **absent** | rythme |
| `exercise` | 370 |  | 6 | 0 |  |  | entier | rythme |
| `javascript` | 208 | 13 | 0 | 0 |  |  | entier | rythme |
| `fmt` | 206 |  | 6 | 2 |  | 2 | entier | rythme |
| `tools` | 177 |  | 5 | 2 |  | 2 | entier | rythme |
| `watch` | 141 |  | 4 | 1 | 2 | 4 | entier | rythme |
| `native` | 81 |  | 6 | 2 | 2 |  | entier | rythme |

**Les cycles.** Des modules d'un même groupe ne peuvent pas aller dans des crates différentes.

1. 15 modules : `builtins`, `check`, `compile`, `dict`, `help`, `interp`, `kinds`, `processes`, `tasks`, `types`, `value`, `vm`, `watcher`, `whole`, `window`
2. 10 modules : `driver`, `index`, `lsp`, `manifest`, `native`, `project`, `registry`, `standalone`, `testing`, `watch`
3. 6 modules : `fix`, `hints`, `lexer`, `mistakes`, `parser`, `suggest`
4. 2 modules : `learn`, `repl`

Cycles directs (A utilise B, et B utilise A) : 32.

`builtins` ↔ `help`, `builtins` ↔ `interp`, `builtins` ↔ `processes`, `builtins` ↔ `tasks`, `builtins` ↔ `types`, `builtins` ↔ `value`, `check` ↔ `interp`, `compile` ↔ `value`, `compile` ↔ `vm`, `dict` ↔ `value`, `driver` ↔ `manifest`, `driver` ↔ `project`, `driver` ↔ `standalone`, `driver` ↔ `testing`, `fix` ↔ `hints`, `fix` ↔ `lexer`, `fix` ↔ `parser`, `hints` ↔ `lexer`, `hints` ↔ `suggest`, `index` ↔ `manifest`, `index` ↔ `project`, `interp` ↔ `tasks`, `interp` ↔ `vm`, `interp` ↔ `watcher`, `interp` ↔ `whole`, `learn` ↔ `repl`, `manifest` ↔ `project`, `manifest` ↔ `registry`, `mistakes` ↔ `parser`, `mistakes` ↔ `suggest`, `native` ↔ `standalone`, `project` ↔ `registry`.

**À couper.** Les liens qui vont d'une crate visée vers une crate plus haute : tant qu'il en reste, les crates du plan ne compilent pas séparément.

| De | Vers | Ce qui est utilisé |
|---|---|---|

**Méthodes écrites loin de leur type.** Rust n'accepte `impl T` que dans la crate de `T`.

- `vm` : `impl Interp` (type de `interp`)
<!-- carte : fin -->
