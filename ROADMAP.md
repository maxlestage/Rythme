# Feuille de route

*In English: the way to Rythme 5.0, phase by phase, with what really exists today. The roadmap to 1.0,
finished, is [below](#roadmap-to-rythme-10), in English, with the [ideas after 1.0](#after-10).*

Rythme 5.0 est une **évolution** de Rythme 4.x, jamais une réécriture. La cible est écrite dans le
[cahier des charges](docs/RYTHME_5_SPEC.md). Cette page dit où l'on en est **vraiment**, mesuré sur
Rythme 4.0.2.

- **existe** : dans le programme publié, avec des tests ;
- **partiel** : une partie est là, ou un autre moyen rend le service ;
- **en cours** : écrit en ce moment, pas publié ;
- **à faire** : rien, ou seulement une idée.

« 4.1 » veut dire : prévu dans la 4.1, **en cours**.

## En bref

| Phase | Priorité | Estimation du cahier des charges | État |
|---|---|---|---|
| [0. Audit et fondations](#phase-0--audit-et-fondations) | P0 | 3 à 5 semaines | en cours |
| [1. Architecture du compilateur](#phase-1--architecture-du-compilateur) | P0 | 5 à 8 semaines | à faire, sur une base bien découpée |
| [2. Compilation native](#phase-2--compilation-native) | P0 | 8 à 12 semaines | à faire |
| [3. Langage avancé](#phase-3--langage-avancé) | P1 | 8 à 14 semaines | partiel : génériques et tâches existent |
| [4. Écosystème et paquets](#phase-4--écosystème-et-paquets) | P1 | 6 à 10 semaines | partiel : tout sauf le registre public, les signatures et l'audit |
| [5. Universel](#phase-5--universel) | P1 | 10 à 16 semaines | partiel : bureau et navigateur ; rien sur mobile |
| [6. Studio et IA](#phase-6--studio-et-ia) | P2 | 8 à 12 semaines | partiel : les services existent, pas l'application |
| [7. Stabilisation](#phase-7--stabilisation) | — | 6 à 10 semaines | à faire |

Total du cahier des charges : 54 à 87 semaines l'une après l'autre. Ce sont **ses** estimations, pas des
dates ; aucune n'a été vérifiée ici.

## Ce que le cahier des charges ne sait pas encore

| Il dit | En réalité (4.0.2) |
|---|---|
| 328 fonctions natives | **319**. 328 est le nombre d'avant la 2.0, resté dans le README et le manuel ([détail](docs/STDLIB.md#les-vrais-nombres)) |
| 18 mots-clés, huit langues | exact |
| Async/Await est une nouvelle capacité | existe depuis la 1.1 ([détail](docs/runtime/ASYNC.md)) |
| Les génériques sont à ajouter | types à paramètres et variables de type existent ([détail](docs/language/TYPES.md)) |
| Trois chemins d'exécution : interpréteur, VM, natif | **un seul** exécute les programmes : la machine virtuelle. L'ancien interpréteur a été remplacé ; `rythme steps` a son propre évaluateur, pour montrer les étapes |
| `rythme build --target` | l'option existe, elle s'appelle `--for` ([détail](docs/PLATFORMS.md#la-commande)) |
| `rythme.toml` avec `[project]`, `[language]`, `[build]` | le format est plat (`name = "..."` en haut) ; 4.0 **refuse** toute clé ou section inconnue (E025) dès qu'elle lit ce fichier, ce que `rythme run fichier.ry` ne fait pas toujours |
| Les exemples de `trait`, `where`, `async fn`, `permissions` | refusés par la syntaxe d'aujourd'hui ; une forme à la façon de Rythme est proposée dans chaque document |

**La sécurité passe avant la suite.** L'audit de `--sandbox` est fait ; ses
corrections sortent avec la 4.1, avant toute autre chose. Le document
[SECURITY.md](docs/SECURITY.md) sera complet avec elle.

## Ce qu'apporte la 4.1 (en cours)

Elle prépare la 5.0 sans rien casser :

- **langage** : `break` et `continue`, valeurs par défaut des paramètres, `p.x = 3` et `xs[0] = 9` ;
- **bibliothèque** : lancer d'autres programmes (`run`, `ask`), copier, déplacer et chercher des
  fichiers, octets, `http_request` ;
- **outils** : `rythme run --watch` (`rythme test --watch` existe déjà).

Elle ne contient ni types nouveaux, ni permissions, ni architecture. Chaque construction qu'elle ajoute
devra passer par la nouvelle représentation du programme (phase 1) : la terminer **avant** de figer
celle-ci évite de la refaire.

## Phase 0 — Audit et fondations

Livrable : Rythme 4.x entièrement documenté et protégé par des tests.

| Livrable | État | Aujourd'hui |
|---|---|---|
| Inventaire des fonctionnalités | existe | manuel complet en deux langues ; cette page et les documents d'état |
| Cartographie du code | existe | [OVERVIEW.md](docs/architecture/OVERVIEW.md) : les 52 modules et leurs liens, calculés par `tools/carte.py` |
| Inventaire des fonctions natives | existe | 319 : la liste est tirée du code (`rythme help --format json`) ; le rangement est dans [STDLIB.md](docs/STDLIB.md) |
| Spécification du langage 4.x | partiel | le manuel ([reference.fr.md](docs/reference.fr.md), grammaire en annexe A) sert de spécification ; il n'est pas écrit comme une norme |
| Tests de compatibilité de référence | existe | 708 programmes et 7 projets comparés à la 4.0.2 : [COMPATIBILITY.md](docs/COMPATIBILITY.md), [TESTING.md](docs/TESTING.md) |
| Mesures de référence | existe | 15 programmes, démarrage, gros programmes, mémoire : [reference-4.0.2.md](bench/reference-4.0.2.md) |
| Interfaces entre composants | partiel | les liens à couper et les chemins publics à garder sont écrits ([MIGRATION.md](docs/architecture/MIGRATION.md)) ; rien n'est coupé dans le code |
| Plan vers un workspace Cargo | existe | [MIGRATION.md](docs/architecture/MIGRATION.md) ; la première étape a été essayée sur une copie |
| Format de la HIR et de la MIR | existe, comme proposition | [COMPILER.md](docs/architecture/COMPILER.md) |

## Phase 1 — Architecture du compilateur

Livrable : un compilateur indépendant de ce qui exécute le programme.

HIR et MIR sont deux formes intermédiaires du programme, entre le texte et les instructions : la première
proche du langage, la seconde proche de la machine.

| Livrable | État | Aujourd'hui |
|---|---|---|
| Extraction du lexer, du parser, de l'AST | partiel | trois fichiers séparés (`src/lexer.rs`, `parser.rs`, `ast.rs`), mais une seule crate |
| HIR | partiel | `src/compile.rs` prépare l'arbre : noms locaux numérotés, fonctions préparées. Ni types, ni appels résolus |
| MIR | à faire | |
| Identifiants stables | partiel | noms numérotés (`src/symbol.rs`), codes d'erreur stables |
| Diagnostics centralisés | existe | `src/diagnostic.rs`, 28 erreurs et 13 avertissements |
| Vérification des IR | partiel | `Chunk::check` valide les instructions de la VM |
| Bytecode produit depuis la MIR | à faire | il est produit depuis l'arbre (`src/vm/gen.rs`) |
| VM préservée | existe | à garder comme référence de chaque comparaison |

## Phase 2 — Compilation native

Livrable : les premiers exécutables natifs.

| Livrable | État | Aujourd'hui |
|---|---|---|
| Interface de backend, Cranelift, fonctions, appels, symboles de debug, liaison | à faire | |
| Gestion des erreurs, runtime natif | à faire | les messages doivent rester les mêmes que ceux de la VM |
| Optimisations communes | partiel | seulement dans la VM : instructions combinées, appels directs, valeurs changées sur place quand personne d'autre ne les tient |
| Linux, Windows, macOS | à faire | `rythme build` donne un seul fichier, mais c'est la VM suivie du code source |
| Tests différentiels VM/natif | à faire | les outils de la phase 0 en sont la base |

## Phase 3 — Langage avancé

Livrable : un langage plus puissant, toujours simple. Détails : [TYPES.md](docs/language/TYPES.md) et
[ASYNC.md](docs/runtime/ASYNC.md).

| Livrable | État | Aujourd'hui |
|---|---|---|
| Génériques avancés | partiel | variables de type, types à paramètres |
| Contraintes de types | partiel | trouvées seules, pas écrites |
| Traits, types associés | à faire | forme proposée |
| Analyse des effets | partiel | le code sait quelles fonctions touchent au dehors (`Outside`, `src/builtins.rs`) ; W008 s'en sert |
| Async/Await | existe | |
| Runtime concurrent | partiel | 2 à 8 fils ; une tâche qui attend occupe un fil |
| Gestion structurée des tâches | partiel | ni annulation, ni délai |
| Channels | à faire | |
| Gestion mémoire optimisée | partiel | partage et ajout sur place existent ; pas d'analyse des durées de vie |
| Macros déclaratives | à faire | recommandation : seulement si un vrai besoin résiste aux fonctions |
| Système d'erreurs amélioré | partiel | erreurs typées possibles (`Result(Text Erreur)`, `map_err`) ; pas de chaîne de causes toute faite |

## Phase 4 — Écosystème et paquets

Livrable : des paquets utilisables par des développeurs extérieurs.

| Livrable | État | Aujourd'hui |
|---|---|---|
| Architecture du gestionnaire | existe | `new`, `add`, `install`, `update`, `search`, `info`, `publish`, `yank`, `login` |
| Registre public officiel | à faire | le serveur existe (`registry/`), avec ses tests ; **aucun n'est ouvert** |
| Registres privés | existe | `registry = "..."` ou `RYTHME_REGISTRY` |
| Publication sécurisée | partiel | jeton, HTTPS, vérification avant l'envoi ; pas de signature |
| Dépendances transitives | existe | avec `rythme.lock` |
| Audit, signatures, SBOM | à faire | [SECURITY.md](docs/SECURITY.md) |
| Constructions reproductibles | partiel | `rythme build` donne deux fois le même fichier ; `rythme` lui-même : jamais vérifié |
| Bibliothèque standard améliorée | partiel | 319 fonctions ; 4.1 : dix de plus ; [STDLIB.md](docs/STDLIB.md) |
| Intégration PAQUETS facultative | à faire | à garder facultative : Rythme n'en dépend pas |

## Phase 5 — Universel

Livrable : Rythme sur six plateformes. Détails : [PLATFORMS.md](docs/PLATFORMS.md).

| Livrable | État | Aujourd'hui |
|---|---|---|
| Backend WASM stabilisé | partiel | la VM compilée en WebAssembly sert au playground ; un programme n'est pas compilé en WebAssembly |
| Profils WASI | à faire | la bibliothèque est acceptée, la commande non |
| Runtime Windows | existe | x86_64, testé à chaque changement |
| Runtime Linux ARM64 | partiel | publié, **jamais testé** |
| Runtime macOS ARM64 | existe | testé à chaque changement |
| Android, iOS, Swift, Kotlin, SDK mobile | à faire | le code Rust est accepté pour ces cibles, sans les fenêtres ; rien n'est construit |
| Tests sur appareils physiques | à faire | demande des appareils et, pour Apple, un compte payant |

## Phase 6 — Studio et IA

Livrable : un environnement de développement complet. **Après le compilateur et la compatibilité**, comme
le demande le cahier des charges.

| Livrable | État | Aujourd'hui |
|---|---|---|
| IDE officiel | à faire | extensions VS Code et Zed, réglages pour Neovim, Helix, Emacs ; `rythme lsp` et `rythme dap` font le travail qu'un Studio réutilisera |
| Débogueur graphique | partiel | dans VS Code, par `rythme dap` |
| Visualisation HIR/MIR | à faire | |
| Profileur | à faire | |
| Rythme Flow | partiel | `rythme steps` montre le calcul pas à pas, en texte |
| Assistant IA | partiel | `rythme mcp` donne les outils à un assistant ; aucun n'est intégré |
| Génération des tests | à faire | `check_all` produit des valeurs, pas des tests |
| Playground amélioré | partiel | étapes, tests, partage, hors ligne, téléphone : déjà là |
| Expérience mobile | partiel | le site et le playground, essayés aux tailles de téléphone |
| Documentation interactive | partiel | `rythme learn`, visite guidée du site, 36 exercices |

## Phase 7 — Stabilisation

Tout est à faire : audit de sécurité externe, tests complets de compatibilité, de vitesse, de charge et
sur toutes les plateformes, documentation finale, ABI (la façon dont le code natif s'appelle), bytecode
et bibliothèque standard figés, puis publication.

## Critères de sortie de la 5.0

La section 16 du cahier des charges, à cocher. Une case ne se coche que si la vérification est
**automatique ou écrite**, et refaite sur la version qui sera publiée. Aucune ne l'est aujourd'hui.

| Fait | Domaine | Critère | Comment le vérifier | Aujourd'hui |
|---|---|---|---|---|
| [ ] | Langage | Spécification publiée | un document normatif, chaque règle avec son test | manuel complet, pas une norme |
| [ ] | Compatibilité | Projets 4.x préservés | la suite de référence 4.x passe entièrement avec la 5.0 | la suite existe ; la 4.0.2 y passe |
| [ ] | VM | Backend stable | même suite, produite depuis la MIR | VM stable, sans MIR |
| [ ] | Natif | Compilation AOT fonctionnelle | même suite, mêmes sorties et mêmes codes que la VM | rien |
| [ ] | Optimisations | Benchmarks documentés | mesures 4.x, VM 5 et natif 5 sur la même machine | 15 programmes, 4.x seulement |
| [ ] | Types | Vérification cohérente | aucun faux positif sur les programmes de référence ; mêmes types pour les deux sorties | tenu en 4.x, à garder |
| [ ] | Async | Concurrence structurée | annulation, délai, aucune tâche oubliée, testés | tâches sans annulation |
| [ ] | Packages | Registre sécurisé | registre ouvert, signatures vérifiées à l'installation | serveur prêt, pas ouvert, sans signature |
| [ ] | Sécurité | Audit et sandbox | rapport externe ; test du refus pour chaque fonction | audit fait, corrections dans la 4.1 |
| [ ] | WASM | Playground et runtime | suite de référence dans le navigateur et sous WASI | playground seulement |
| [ ] | Desktop | Linux, Windows, macOS | suite complète sur chaque cible publiée | 3 cibles testées sur 5 publiées |
| [ ] | Mobile | SDK iOS et Android | une application d'exemple sur un vrai appareil de chaque | rien |
| [ ] | IDE | Studio opérationnel | parcours complet : créer, lancer, déboguer, tester | les services, pas l'application |
| [ ] | IA | MCP et assistant facultatif | tout Rythme marche sans IA ; rien n'est publié sans confirmation | MCP existe |
| [ ] | Documentation | Référence complète | chaque fonction, commande et code, dans les huit langues prévues | manuel en 2 langues, aide et messages en 8 |
| [ ] | Tests | Matrice CI validée | toutes les cibles de la section 10.6 au vert | 3 lignes sur 9 |

## Les commandes

Des 21 commandes de la section 11, **9 existent** : `run`, `check`, `build`, `test`, `fmt`, `debug`,
`publish`, `doc`, `mcp`. Rythme en a 23 autres (`fix`, `steps`, `learn`, `exercise`, `lsp`...), à garder.

| Commande demandée | Recommandation |
|---|---|
| `targets`, `audit`, `migrate`, `profile`, `bench` | à ajouter, chacune quand elle fait vraiment quelque chose |
| `verify` | avec les signatures (phase 4) |
| `compile` | non : ce serait un deuxième nom pour `build` |
| `lint` | non : `check` donne déjà les avertissements ; plutôt une option de `check` |
| `package`, `registry` | non : `add`, `install`, `search`, `publish` et les autres font déjà ce travail, et la 4.x promet de les garder |
| `studio`, `playground` | avec la phase 6 |

## Les prochains pas

1. Corriger ce que l'audit de sécurité a trouvé (4.1).
2. Terminer la 4.1.
3. Terminer la phase 0 : relire les documents, décider ce qui revient au propriétaire, et lancer les tests
   de référence aussi sous Windows et macOS.
4. Corriger 328 en 319 dans le README et le manuel.
5. Tester Linux ARM64 et macOS Intel avant de les publier.
6. Dans une 4.x, permettre à `rythme.toml` de dire sa version de Rythme (par exemple `rythme = "5.0"`,
   une ligne, dans le format plat d'aujourd'hui). 4.0 refuse cette clé à la racine d'un projet (E025) :
   plus tôt elle existe, moins de versions installées s'arrêteront dessus.
7. Phase 1 : extraire les diagnostics et les sources, puis le lexer et le parser.

---

## Roadmap to Rythme 1.0

*En français : la feuille de route vers Rythme 1.0. Chaque point a été fait,
testé et fusionné l'un après l'autre ; toutes les cases sont cochées : c'est
Rythme 1.0 (voir [`CHANGELOG.md`](CHANGELOG.md)). Des idées pour la suite,
sans promesse, sont à la fin.*

**Every item is done: this is Rythme 1.0.** What it contains is in
[`CHANGELOG.md`](CHANGELOG.md), what 1.x guarantees in the
[stability promise](README.md#stability-promise), and ideas for what comes
next, without promises, under [After 1.0](#after-10).

Rythme 0.1 had the language, the checker, the formatter, the language server,
the playground and the manual. This list was what remained for a **complete**
language: one that universities everywhere and teams at work can adopt. Items
were worked on in order, one at a time, each one fully (code, checks, messages
in every supported language, `rythme help`, the reference manual in English
and French, tests, CI green) before it was checked.

The rules of the language stay the rules of every item: simpler than Python,
values that never change in place, safe like Rust (no `null`, no exceptions),
help everywhere.
No new keyword or syntax unless an item says so and nothing simpler works.

### Language

- [x] **Modules with names.** `use geometry` (or `use shapes/circle`,
  `use "geometry.ry" as geo`), then `geometry.area(2)`; names starting with
  `_` stay private to their file; the checker, the formatter, the language
  server (completion after `use ` and `geo.`, a quick fix adding a missing
  `use`) and the manual know it. Plain `use "x.ry"` keeps working.
- [x] **Ruby style.** Blocks given to calls (`xs.map do |x| x * 2 end`,
  `xs.select { |x| x > 2 }`), method chains without parentheses and over
  several lines (`xs.select(even?).sum`; a field wins over a function),
  names ending with `?` (`even?`, `fn adult?(p)`) with a precise rule
  against the `?` operator, `unless ... then ... else`, symbols (`:ok`),
  `"#{x}"` in texts, and the Ruby names of the library (`puts`, `upcase`,
  `select`, `reduce`, `size`...) as real built-in names; known by the
  checker, the formatter, the language server, the editors' grammars,
  `rythme help ruby` and the manual. Every existing program keeps working.
  - [x] **Calls without parentheses.** `puts "Hello"`, `print x, y`,
    `assert_eq total, 42`, `each xs do |x| ... end` at the start of a
    statement or of a result (a branch of `if`/`unless`, a case of `match`,
    the body after the `=` of a function, a lambda or a test:
    `if ok then puts "yes" else puts "no"`); `puts [1]` and `puts -1` call too, but `x [0]` and `x -1` stay
    an index and a subtraction when the code gives `x` a value (as in Ruby),
    and `rythme fmt` writes those `x[0]` and `x - 1`. Interpreter, checker,
    formatter, language server (signature help), Tree-sitter and VS Code
    grammars, `rythme steps`, `rythme help ruby` and the manual (3.15).
- [x] **Patterns on ranges and texts.** `1..9 -> ...` in `match` (Int and
  Float bounds, exhaustiveness knows nothing new), and a text prefix pattern
  only if it stays simple; the checker reports overlapping or empty ranges.
  Done as `1..9`, `-5..-1`, `0.0..0.5` (both ends included, Int or Float
  values) and `"Mr " + name`, in `match`, function definitions and
  definitions; W004 for empty ranges and ranges handled by the cases before,
  W010 for ranges that overlap.
- [x] **Whole numbers without limit.** Int grows beyond 64 bits instead of
  E012 (the way Python does), with the small-number fast path kept; `pow`,
  `gcd`, `text`, `parse_int`, JSON and comparisons with Float are exact.
- [x] **Types of parameters, inferred.** `rythme check` infers what a
  function's parameters must be from how it uses them, and reports a call
  that always fails (`area("big")` when `area` multiplies), with zero false
  positives; the language server shows the inferred signature on hover.

### Library

- [x] **Dates and times.** `now()`, `today()`, dates as records
  (`{year month day hour minute second}`), ISO 8601 parsing and
  printing, differences and additions in days/seconds, day of the week;
  UTC plus the local offset when the system gives it; no dependency if
  possible.
- [x] **Dictionaries and sets.** Keys of any comparable value (not only
  texts): `dict(...)`, `get`, `put`, `has`, `keys`... on them, and sets
  (`set(list)`, `union`, `intersection`, `difference`), printed and compared
  like the other values, persistent (no mutation), with the checker's types.
- [x] **Text tools.** Searching and splitting with simple patterns (wildcards
  or a small, well-explained regular expression subset), `format` of numbers
  (thousands separators, padding), `lines`/`words` helpers if missing,
  `trim_start`/`trim_end`, case-insensitive comparison.
- [x] **Files and the system.** Listing a folder (`list_folder`), creating
  folders (`create_folder`), file information (`file_info`), deleting one
  file and never a folder (`delete_file`), reading lines of stdin until the
  end (`input_lines`), `exit` codes documented (`rythme help system`),
  command-line options (`options()`: `args` parsed into a record), paths
  joined and split portably (`join_path`, `split_path`).

### Help everywhere, for everyone

- [x] **Messages in Spanish.** The translation system takes any number of
  languages (catalogs instead of two-argument `t!`), with tests that every
  message exists in every language; then every message, help topic and
  `rythme learn` in Spanish (`--lang es`). Done: `t!(en, fr)` stays, each
  other language is a catalog `src/i18n/<code>.rs` checked by
  `tests/i18n.rs` (see CONTRIBUTING); the 30 exercises too (statement,
  hints, test names, the file `rythme exercise start` writes, with a
  reference solution in each language checked by `tests/exercises.rs`).
- [x] **Messages in German, Portuguese and Chinese.** `src/i18n/de.rs`,
  `pt.rs` (Brazilian, "você") and `zh.rs` (simplified Chinese) translate all
  the texts, checked complete by `tests/i18n.rs`; `--lang de|pt|zh`,
  `LANG=de_*|pt_*|zh_*`, topic names in each language, the files of
  `rythme new`, the VS Code setting and its texts, README.de.md, README.pt.md
  and README.zh.md. The `^` under a mistake are placed by display width, so
  Chinese lines stay aligned.
- [x] **The website and the playground in every language.** The site has
  `/es/`, `/de/`, `/pt/` and `/zh/` beside `/fr/` and `/en/`: every text
  (`site/src/i18n/<code>.rs`, a missing one does not compile), the pieces of
  code of the home page, the tour and the playground written in each language
  and run by the tests through the interpreter in that language, a compact
  language menu, `Accept-Language`, manifests, screenshots, service worker,
  sitemap and `hreflang`, offline pages and the static export. The playground
  speaks the language of its page; the guide for teachers is shown in English,
  with a note, where it has no translation; Chinese falls back on the system's
  fonts.
- [x] **Step-by-step evaluation for teaching.** `rythme steps file.ry
  ["expression"]` (`rythme etapes`), `:steps` in the REPL and the Steps
  button of the playground show how an expression is reduced step by step
  (`fib(3)` → `fib(2) + fib(1)` → ...), bounded, in every language.
- [x] **Exercises.** `docs/exercises/` with graded exercises for a first
  course (each with tests that `rythme test` runs and hints), and
  `rythme exercise` (list, start, check) if it stays simple, in every
  language of the messages.

### Tools

- [x] **`rythme doc`.** Documentation of a file or a folder from its `##`
  comments, types and signatures, as Markdown and HTML, linked to the
  built-ins' docs.
- [x] **Better `rythme test`.** A folder of files, a filter by name,
  `--watch`, a summary with times, and property tests
  (`check_all(fn(x) = ..., generator)`) with shrinking of the failing case.
- [x] **Language server extras.** Inferred types as inlay hints, semantic
  highlighting, code lenses to run a test or a file, workspace symbols
  (and folding, selection ranges).
- [x] **A Tree-sitter grammar** for Neovim, Helix and Zed highlighting, with
  its tests, and the Zed extension completed.
- [x] **Projects and packages.** `rythme new name`, a `rythme.toml` manifest,
  dependencies from git or a path with a lock file, `use "package/file.ry"`,
  `rythme run`/`test` at the project root.

### Speed and release

- [x] **Faster where it still hurts.** Building texts with `+` and adding to
  lists in constant amortized time, cheaper calls between local functions;
  measured with `bench/`, no behavior change.
- [x] **Installers.** Rythme's own `curl | sh` and PowerShell installers,
  using the programs hosted on Cloudflare R2 (no Homebrew, winget or
  crates.io), and a workflow publishing the VS Code extension when
  a `VSCE_PAT` secret exists (skipped otherwise).
- [x] **Rythme 1.0.** Version 1.0.0 everywhere, a CHANGELOG, a stability
  promise in the README, the manual and the website up to date. Opened as a
  pull request; the `v1.0.0` tag is left to the owner. Done: every package
  (interpreter, macros, playground, site, VS Code, Tree-sitter, Zed) is at
  1.0.0, [`CHANGELOG.md`](CHANGELOG.md) lists what 1.0 contains, the READMEs
  give the stability promise of 1.x, and
  [CONTRIBUTING](CONTRIBUTING.md#releasing) explains how to tag `v1.0.0` and
  what the release workflows then do.

### After 1.0

Ideas, not promises: each one would be weighed against the rules above, and
none may break the [stability promise](README.md#stability-promise) of 1.x.

- [x] **Tasks: `async fn` and `await`**, functions that run at the same
  time on the other cores, without locks since values never change; no new
  reserved word (`async` only before `fn`, `await` a built-in function also
  written without parentheses), so every 1.x program keeps its meaning
  (manual 4.11).
- [x] **A bytecode virtual machine**, for programs several times faster that
  print exactly the same thing. Done: functions are compiled to register
  instructions (`src/vm/`), with instructions of their own for the common
  cases and a cache of the names of the program; the programs of `bench/`
  run up to about twice as fast as with 1.0 and print the same.
  - [x] Hardened: compared with the tree-walking interpreter of 1.0 on every
    program of the repository and on millions of generated ones (`run` and
    `rythme test`, the debugger, `rythme steps`, the REPL), every kind of
    instruction run under Miri, and deep programs measured in the
    playground's WebAssembly (it needs less stack than 1.0).
  - [x] Cheaper calls: built-in functions called directly, functions given
    to `map`, `fold`... called in place, the positions of fields kept by the
    instructions that read and update them (`bench/`: `count`, `fib`,
    `match`, `records` about twice as fast as 1.0).
  - [x] Faster still: values of 16 bytes instead of 24; values of types
    and records that keep their first fields in place (one block of memory
    instead of two); lists of Floats made by `matmul`, `vector_scale`...
    kept as numbers; a value stack that keeps its room, so that functions
    given to `map` or `fold` no longer write their registers again; values
    built by their constructors and functions of a group that call each
    other last without the path of calls (`bench/`: `local` 1.7 times as
    fast as 1.0, `bst` 1.6, the others 1.05 to 1.25; the playground needs
    no more stack than 1.0).
  - [ ] Calls that do not go through a Rust call each (tried as one loop
    for every frame: in safe Rust it was slower), and short texts kept in
    the value itself (most of the time left in `bench/text.ry` is one block
    of memory per text).
- [x] **Faster where the virtual machine cannot help**: regexes (an engine
  that tries one way after the other with a table of the places reached,
  same answers, `bench/regex.ry` about twice as fast), built-in functions
  that copied texts too much, the start of `rythme` (30 % fewer
  instructions for a small program), and the checker, the formatter and the
  language server on long programs (no longer quadratic: a program of
  25 000 lines is checked in less than half the time).
  - [ ] The start, further: the catalogs of messages are tables of
    pointers that the system fixes at every start (about a third of the
    page faults of `rythme hello.ry`); written as one text with positions,
    they would cost nothing until a language uses them.
- [x] **Types written by hand where they help**: optional, checked by
  `rythme check`, built on the inference that exists; code without them
  stays as it is. Done: `fn area(w: Int h: Int) -> Int`, `total: Float =
  0.0`, `Circle(radius: Float)`, `do |n: Int|`, with type variables (`a`);
  E027 for a value that surely does not fit or a type that does not exist;
  every 1.0 program keeps its syntax tree (manual 4.10, `rythme help types`).
  - [x] **Types with parameters**: `type Tree(a) = Leaf | Node(left:
    Tree(a), value: a, right: Tree(a))`, then `Tree(Int)` in written types,
    checked (E027) and used like `List(Int)`; type names completed and
    explained by the language server, `help(Node)` with the types of the
    fields, the debugger naming parameters written as patterns. Type
    variables stay one letter: a lowercase word written as a type is taken
    for a type named as in another language (manual 4.10).
- [x] **A package index**: finding and sharing packages by name, beside the
  dependencies from a repository or a folder of `rythme.toml`. Done, with no
  server: the index is a public git repository with one file per package
  (`packages/NAME.toml`, its versions with their tags, commits and
  checksums), copied into `RYTHME_HOME/index` and read without a network;
  `rythme search`, `info` (both with `--format json`), `add NAME[@RANGE]`
  (`{ version = "^1.2.0" }` in `rythme.toml`, the exact commit and checksum
  in `rythme.lock`), `update` within the ranges of semantic versioning, and
  `publish`, which checks a package and prints its entry and the steps of a
  pull request, never sending anything (`--verify` for the index's own
  checks). Names, addresses (https, ssh, file) and checksums are checked,
  git runs without hooks, and nothing of a package runs when it is
  installed (manual 7.11, `rythme help packages`). Left to the owner:
  creating `https://github.com/maxlestage/rythme-index` from
  its template.
- [x] **A debugger in the editors** (breakpoints, values of the names), building
  on `rythme steps` and the language server. Done: `rythme debug file.ry`
  in a terminal (breakpoints on lines and functions, `next`, `step`,
  `finish`, `where` with the arguments and the depth of recursion, `print`
  of any expression with values only, `locals`, a pause on errors, tail
  calls shown as such; `rythme help debug`), and `rythme dap`, the Debug
  Adapter Protocol, used by the VS Code extension for the debugger type
  `rythme`. Without the debugger, programs run at the same speed.
- **More languages of the messages**, and the guide for teachers translated
  where it is not yet.
  - [x] **The guide for teachers in Spanish, German, Portuguese and
    Chinese** (`docs/teaching.*.md`), up to date with grading, the
    playground, the debugger and AI assistants, each shown on its page of
    the website; a language added later shows the English guide with a note
    until it has its own.
- **More of the library**: CSV, HTTP requests, `random` with a seed that a
  program can repeat, with the same care for errors as values.
  - [x] **CSV**: `csv_parse`, `csv_records`, `csv_format` (RFC 4180, any
    one-character separator, errors as `Err` values with the line and the
    column; `rythme help csv`).
  - [x] **A seed for `random`**: `random_seed(n)` and `rythme run --seed N`
    (same seed, same version: same draws of `random` and `shuffle`;
    `rythme help random`), and the *Seed* option of the playground (every
    Run, Test and Steps with the same draws, kept with the draft, in sharing
    links as `&seed=N`; see [site/README.md](site/README.md#seed)).
  - [x] **HTTP requests**: `http_get` and `http_post`, `Ok(text)` or
    `Err(message)`, through the program curl (no dependency; keys never on a
    command line); an `Err` in the playground.
  - [x] **The library, completed**: an audit against Ruby's core, Python's
    builtins, `itertools`, `statistics` and `string`, and Elixir's `Enum`,
    `String` and `Map` ([`docs/stdlib-audit.md`](docs/stdlib-audit.md)),
    then 72 pure functions where Rythme had a gap (`format` with Python's
    specs, `tally`, `combinations`, `dig`, `update`, `all_ok`,
    `add_months`, date patterns, Base64...) and 26 Ruby names, each known to
    the checker, documented and translated; names the exercises define stay
    free.
- [x] **A command line that feels finished**: `--help` for every command in
  the eight languages, `rythme run -` (the standard input), `rythme check
  FOLDER`, `rythme completions bash|zsh|fish|powershell`, `rythme man`,
  `rythme version --verbose` and `rythme upgrade`.
- [x] **Rythme for AI assistants**: models learn the language fast, write
  it, and fix their own mistakes without a person. Done: `--format json`
  for `check`, `run`, `test`, `fix`, `explain` and `help` (versioned, with a
  JSON Schema), fixes as text edits and `rythme fix`, `rythme help llms`
  (`docs/llms.txt`, `docs/llms-full.txt`, generated and tested), the MCP
  server `rythme mcp` (sandboxed, time and memory limited), `AGENTS.md` in
  the repository and in new projects, and targeted messages for the habits
  of other languages (manual 7.10). The website shows it too: the AI page
  (`/{lang}/ai/`: what to give an assistant, the MCP configurations, the
  loop of `--format json` and `rythme fix`), `/llms.txt` and
  `/llms-full.txt`, every page as Markdown, and *Copy for AI* in the
  playground (see [site/README.md](site/README.md#for-ai-assistants)).
- [x] **Artificial intelligence in class**: what a course needs to write
  machine learning, neural networks, search, games and calls to language
  models, pure and readable. Done: vectors and matrices over lists (`dot`,
  `matmul`, `transpose`...), statistics (`stats`, `percentile`, `softmax`...),
  activations, chance that follows `random_seed` (`random_normal`,
  `train_test_split`...), numerical slopes (`derivative`, `gradient`), charts
  as text (`plot`, `histogram`), HTTP (see above); `rythme help ml`, the
  manual, ten examples, six exercises (31 to
  36) in every language.
  - [ ] Exact derivatives (automatic differentiation), if it can stay
    invisible: dual numbers would have to go through every operation and
    `print`.
  - [ ] Faster numbers for large data (a compact list of Floats inside the
    interpreter, invisible to programs), if courses need more than
    thousands of examples.
- [x] **Sharing in the playground**: a link to a program with its steps and its
  tests, for classrooms. Done: the Share button of the playground, a link that
  holds the program and its test mode (see [site/README.md](site/README.md#sharing-links)),
  and the steps of a calculation shown one at a time, with links that open on a
  step (`&mode=steps&step=3`, see [site/README.md](site/README.md#steps)).
