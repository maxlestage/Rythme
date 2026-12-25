# Cahier des charges technique définitif — RYTHME 5.0

**Ultimate Performance & Formal Reliability**

> **RYTHME — Write simply. Compile natively. Prove what matters.**

## Vision

Construire un langage de programmation moderne, natif et multiplateforme, extrêmement rapide, sûr par conception et doté d'un système de vérification formelle.

## Décisions verrouillées

| Domaine | Spécification |
| --- | --- |
| Performance | Ultimate |
| Fiabilité | Sécurité maximale + vérification formelle |
| Compilation | Interpréteur + VM + AOT natif + WASM |
| Implémentation | 100 % Rust |
| Compatibilité | Préserver les programmes RYTHME existants |
| Architectures | x86-64, ARM64 et cibles complémentaires |
| Plateformes | Linux, Windows, macOS, WASM, iOS, Android |

**Principe directeur :** la vitesse ne doit jamais être obtenue en supprimant une garantie de sécurité ou en modifiant la sémantique du langage.

Ce document distingue les fonctionnalités à conserver, les évolutions à construire et les objectifs à mesurer. Une performance supérieure à celle de Blood n'est pas considérée comme acquise avant les benchmarks.

## 1. Audit de l'architecture existante

État de référence du dépôt public `maxlestage/Rythme` (branche `master`) :

| Élément | État actuel |
| --- | --- |
| Version déclarée dans `Cargo.toml` | 4.0.2 |
| Implémentation | Rust 2021 |
| Architecture | Un crate principal |
| Backend actuel | Interpréteur + VM |
| Compilateur natif machine | À développer |
| Vérification formelle | À développer |
| Tests et fuzzing | Fondations existantes |

### Modules à conserver absolument

| Module existant | Rôle |
| --- | --- |
| `lexer.rs` | Analyse lexicale |
| `parser.rs` | Analyse syntaxique |
| `ast.rs` | Arbre syntaxique |
| `check.rs` | Vérification statique |
| `types.rs` | Système de types |
| `compile.rs` | Compilation actuelle vers la VM |
| `vm/` | Machine virtuelle |
| `value.rs` | Représentation des valeurs |
| `bigint.rs` | Arithmétique entière |
| `diagnostic.rs` | Diagnostics |
| `testing.rs` | Tests du langage |
| `standalone.rs` | Exécutables autonomes |

L'actuel `rythme build` ne doit pas être confondu avec un véritable compilateur AOT transformant directement le programme en instructions machine. Le nouveau pipeline doit être développé sans casser le système existant.

**Changement architectural principal :** transformer le dépôt en workspace Cargo. Chaque partie stratégique devient indépendante et testable, au lieu de conserver toute la logique dans un seul crate.

## 2. Architecture générale de RYTHME 5.0

```text
RYTHME LANGUAGE        Syntaxe · Modules · Types · Contrats
        ↓
FRONTEND               Lexer → Parser → AST → Résolution des symboles
                       Inférence des types → Contrôle des effets
                       → Analyse mémoire
        ↓
RYTHME IR              Typed IR → Control Flow Graph → SSA IR
                       Vérification des invariants et des contrats
        ↓
OPTIMIZATION ENGINE    Inlining · Constant folding
                       Dead-code elimination · Loop optimization
                       SIMD · Escape analysis · Devirtualization · LTO
        ↓
BACKENDS               Native AOT (x86-64, ARM64)
                       VM (bytecode portable, référence)
                       WebAssembly (WASM, WASI)
                       Interpreter (REPL, développement)
```

Un cinquième moteur, un **JIT optionnel**, pourra être ajouté ultérieurement pour les environnements compatibles.

**Règle absolue :** tous les backends partagent la même sémantique du langage. Le backend natif ne doit jamais produire un résultat différent de la VM.

## 3. Organisation des crates Rust

```text
Rythme/
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── rythme-core/            ├── rythme-ir/
│   ├── rythme-source/          ├── rythme-ir-verify/
│   ├── rythme-lexer/           ├── rythme-cfg/
│   ├── rythme-parser/          ├── rythme-ssa/
│   ├── rythme-ast/             ├── rythme-opt/
│   ├── rythme-hir/             ├── rythme-opt-inline/
│   ├── rythme-resolve/         ├── rythme-opt-loop/
│   ├── rythme-types/           ├── rythme-opt-simd/
│   ├── rythme-effects/         ├── rythme-opt-memory/
│   ├── rythme-ownership/       ├── rythme-codegen/
│   ├── rythme-contracts/       ├── rythme-codegen-cranelift/
│   ├── rythme-bytecode/        ├── rythme-codegen-llvm/
│   ├── rythme-vm/              ├── rythme-codegen-wasm/
│   ├── rythme-interpreter/     ├── rythme-linker/
│   ├── rythme-runtime/         ├── rythme-verify/
│   ├── rythme-memory/          ├── rythme-smt/
│   ├── rythme-diagnostics/     ├── rythme-model-check/
│   ├── rythme-debugger/        ├── rythme-proof/
│   ├── rythme-profiler/        ├── rythme-stdlib/
│   ├── rythme-bench/           ├── rythme-lsp/
│   ├── rythme-testing/         └── rythme-cli/
│   └── rythme-fuzz/
├── compiler/
├── std/
├── tests/
├── benchmarks/
├── proofs/
├── docs/
└── examples/
```

| Crate | Responsabilité |
| --- | --- |
| `rythme-core` | Types fondamentaux et invariants |
| `rythme-source` | Fichiers, positions et spans |
| `rythme-lexer` | Tokens |
| `rythme-parser` | AST et parsing |
| `rythme-hir` | Représentation après désucrage |
| `rythme-resolve` | Résolution des noms |
| `rythme-types` | Typage et inférence |
| `rythme-effects` | Effets et capacités |
| `rythme-ownership` | Propriété et emprunts |
| `rythme-contracts` | Préconditions et postconditions |
| `rythme-ir` | Représentation intermédiaire |
| `rythme-ssa` | Construction SSA |
| `rythme-opt` | Optimiseur principal |
| `rythme-codegen` | Génération de code |
| `rythme-vm` | Exécution bytecode |
| `rythme-verify` | Vérification des programmes |
| `rythme-model-check` | Exploration des états |
| `rythme-profiler` | Profilage des performances |

### Dépendances candidates

À intégrer progressivement, et seulement si elles sont justifiées par les mesures, la licence, la maintenance et la compatibilité des plateformes : `cranelift-codegen`, `cranelift-frontend`, `cranelift-module`, `cranelift-object`, `target-lexicon`, `object`, `wasm-encoder`, `wasmparser`, `proptest`, `cargo-fuzz`, `kani`, `mimalloc`, `criterion`, `rayon`.

## 4. Le nouveau compilateur natif

C'est le cœur de RYTHME 5.0.

### 4.1 Frontend

Pipeline : lecture du fichier source, tokenisation, parsing, construction de l'AST, résolution des symboles, inférence des types, vérification des contrats, analyse des effets, analyse de propriété mémoire, génération HIR.

Le frontend conserve les diagnostics actuels de RYTHME, avec les mêmes codes d'erreur et les corrections suggérées.

### 4.2 HIR — High-level Intermediate Representation

Représentation intermédiaire après analyse du langage. Elle contient les fonctions résolues, les types explicites, les variables et leurs portées, les appels de fonctions, les contrats, les effets, les informations de propriété et les emplacements sources. Elle sépare définitivement la syntaxe du langage de ses moteurs d'exécution.

### 4.3 RIR — Rythme Intermediate Representation

IR propriétaire, typée, déterministe, vérifiable, indépendante de l'architecture, facilement optimisable et sérialisable pour le cache de compilation, avec représentation SSA (*Static Single Assignment*).

```rythme
fn calculate(a: i64, b: i64) -> i64 {
    let c = a + b
    let d = c * 2
    return d
}
```

devient :

```text
function calculate:
    v0 = param i64
    v1 = param i64
    v2 = add.checked v0, v1
    v3 = mul.checked v2, 2
    return v3
```

Les opérations vérifiées restent explicites dans l'IR. L'optimiseur ne peut supprimer un contrôle que lorsqu'il a prouvé qu'il est inutile.

### 4.4 Backend natif

**Cranelift** est le premier backend : génération de code natif, support de plusieurs architectures, intégration Rust, construction progressive, contrôle des étapes de génération.

```text
RIR → Target Analysis → Instruction Selection → Register Allocation
    → Machine Code → Object File → Linker → Executable
```

| Architecture | Priorité |
| --- | --- |
| x86-64 | P0 |
| ARM64 / AArch64 | P0 |
| WebAssembly | P0 |
| Windows ARM64 | P1 |
| RISC-V 64 | P2 |

**Cranelift et LLVM :** ne pas développer simultanément deux backends complets. Cranelift est le premier backend natif opérationnel ; LLVM sera le backend complémentaire pour les optimisations avancées, la vectorisation et les architectures nécessitant une meilleure couverture. RYTHME conserve la propriété de sa sémantique, de son IR, de ses passes d'optimisation et de ses vérifications.

### 4.5 Compilation AOT et JIT

```bash
rythme run program.ry
rythme check program.ry
rythme build program.ry
rythme build --release program.ry
rythme build --target x86_64-linux program.ry
rythme build --target aarch64-macos program.ry
rythme build --target wasm32 program.ry
rythme build --verify program.ry
rythme profile program.ry
rythme bench program.ry
```

| Mode | Utilisation |
| --- | --- |
| Debug | Compilation rapide et diagnostics |
| Dev | VM et compilation incrémentale |
| Release | Optimisations natives |
| Release LTO | Optimisation intermodulaire |
| Verified | Vérification renforcée |
| WASM | Applications Web |
| JIT | Exécution dynamique optionnelle |

Sur iOS, le mode AOT est privilégié : le JIT n'est pas disponible sur toutes les plateformes, notamment en raison des restrictions d'exécution du code dynamique.

## 5. Ultimate Performance Engine

L'objectif est de supprimer les coûts inutiles à chaque niveau.

### 5.1 Optimiseur

| Optimisation | Fonction |
| --- | --- |
| Constant folding | Calculer les constantes à la compilation |
| Constant propagation | Propager les valeurs connues |
| Dead-code elimination | Supprimer le code inutile |
| Function inlining | Éviter les appels coûteux |
| Loop unrolling | Dérouler certaines boucles |
| Loop invariant motion | Déplacer les calculs invariants |
| Escape analysis | Détecter les allocations évitables |
| Devirtualization | Éliminer les appels dynamiques inutiles |
| Tail call optimization | Optimiser les appels terminaux |
| LTO | Optimiser plusieurs modules ensemble |
| PGO | Utiliser les profils d'exécution |
| SIMD | Traiter plusieurs données simultanément |

Toutes les passes sont activables individuellement pour les tests.

### 5.2 SIMD et calcul parallèle

RYTHME doit exploiter SSE2 et AVX2, AVX-512 lorsque disponible, NEON sur ARM64 et les extensions SIMD WebAssembly, avec une sélection selon la cible et les capacités réelles du processeur.

```rythme
fn add_vectors(a: Vector<f32>, b: Vector<f32>) =
    a + b
```

Le compilateur génère des instructions vectorielles lorsque c'est possible. Le développeur ne doit pas écrire de code dangereux pour obtenir une optimisation SIMD.

### 5.3 Gestion mémoire avancée

Modèle hybride : règles simples par défaut, possibilités avancées pour les applications exigeantes.

| Composant | Objectif |
| --- | --- |
| Stack allocation | Valeurs locales simples |
| Heap allocation | Données dynamiques |
| Arena allocation | Groupes de données à durée de vie commune |
| Ownership | Propriété unique |
| Borrowing | Emprunts contrôlés |
| Copy-on-write | Éviter les copies inutiles |
| Escape analysis | Déplacer certaines allocations vers la pile |
| Compact layouts | Réduire les coûts mémoire |

**Décision fondamentale :** RYTHME conserve son expérience actuelle, fondée sur des valeurs simples et immuables. Un modèle de propriété explicite s'ajoute progressivement pour les applications systèmes, sans obliger les utilisateurs existants à réécrire leurs programmes. Il faut éviter de transformer RYTHME en Rust avec une autre syntaxe : la simplicité reste une caractéristique centrale.

### 5.4 Collections

Collections spécialisées : tableaux contigus, vecteurs dynamiques, hash maps optimisées, sets spécialisés, chaînes UTF-8 efficaces, structures compactes, itérateurs sans allocations inutiles. Le compilateur élimine les abstractions coûteuses lorsque leur comportement est connu à la compilation.

## 6. RYTHME Guarantee Engine — sécurité maximale

La fiabilité est un composant central du compilateur, pas une option facultative.

> **RYTHME GUARANTEE ENGINE** — Core compiler subsystem
> Compile-time safety · Memory safety · Contract verification · Runtime integrity

Son objectif : refuser de produire un exécutable lorsqu'une propriété de sécurité obligatoire n'est pas satisfaite.

### 6.1 Système de types renforcé

Typage statique strict, inférence de types, types génériques, types algébriques, types optionnels, types de résultats, types affinés (*refinement types*), types numériques spécialisés, vérification de compatibilité des fonctions, exhaustivité des correspondances `match`.

```rythme
type UserId = Int where value > 0

fn create_user(id: UserId) -> Result<User, UserError> {
    ...
}
```

Le compilateur vérifie que la condition `value > 0` est satisfaite ou garantie par le contexte.

### 6.2 Système de propriété mémoire

Éliminer, dans le code RYTHME sûr : use-after-free, double free, références pendantes, data races, accès hors limites, variables non initialisées, aliasing mutable dangereux, corruption mémoire.

Moyens : ownership checker, borrow checker, analyse des lifetimes et des régions, definite initialization, alias analysis, escape analysis, vérification des accès aux tableaux, contrôle des frontières FFI. La mémoire est libérée de façon déterministe lorsque les règles de propriété le permettent ; les allocations dynamiques qui ne peuvent pas être éliminées sont également contrôlées.

### 6.3 Système d'effets typés

```rythme
fn save_file(path: String, data: Bytes)
    -> Result<Unit, IoError>
    needs Filesystem
{
    ...
}
```

| Effet | Fonction |
| --- | --- |
| `Filesystem` | Accès aux fichiers |
| `Network` | Accès réseau |
| `Clock` | Horloge |
| `Random` | Génération aléatoire |
| `Process` | Processus externes |
| `Threads` | Concurrence |
| `Unsafe` | Opérations explicitement dangereuses |

Le compilateur connaît les capacités requises par chaque fonction, ce qui permet aussi de tester sans dépendre directement du système réel.

### 6.4 Gestion des erreurs

RYTHME ne transforme jamais une erreur en résultat silencieusement incorrect :

- aucun panic provoqué par une erreur normale du programme ;
- pas de débordement entier silencieux ;
- divisions vérifiées et conversions explicites ;
- erreurs propagées avec `Result`, valeurs optionnelles avec `Option` ;
- erreurs système correctement représentées ;
- diagnostics cohérents entre tous les backends.

Une erreur interne du compilateur est distinguée d'une erreur du programme utilisateur.

## 7. Vérification formelle — RYTHME Formal Proof System

C'est la partie qui doit réellement différencier RYTHME. Blood propose déjà des fonctions de vérification intégrées, des tests par propriétés, des contrats et du model checking : RYTHME doit aller au-delà d'une simple analyse statique. Trois niveaux de vérification :

### 7.1 Niveau 1 — Static Verification (obligatoire)

Effectué à chaque compilation : vérification des types, de la mémoire, des propriétés de contrôle, des contrats simples, des retours, des accès, des effets et de l'IR. Ce niveau ne doit pas ralentir inutilement le développement.

### 7.2 Niveau 2 — Formal Contracts

Trois éléments : `requires` (préconditions), `ensures` (postconditions) et `invariant` (invariants).

```rythme
fn divide(a: Int, b: Int) -> Result<Int, MathError>
    requires true
    ensures result is Ok(value) implies value * b == a
{
    if b == 0 then
        Err(MathError.DivisionByZero)
    else
        Ok(a / b)
}
```

Pour les entiers, les contrats respectent la sémantique exacte de l'arithmétique et des arrondis. L'exemple ci-dessus illustre le langage de contrats ; ce n'est pas, à lui seul, une preuve mathématique suffisante de la division entière.

Le compilateur doit pouvoir vérifier certaines propriétés statiquement, générer des obligations de preuve, appeler un solveur SMT, expliquer les propriétés non démontrées et produire un rapport vérifiable.

### 7.3 Niveau 3 — Formal Proof (ambition maximale)

Prouver mathématiquement certaines propriétés des programmes, par exemple : absence de division par zéro dans une fonction, absence de dépassement numérique, respect des limites d'un tableau, conservation d'un invariant, préservation d'une propriété métier, terminaison d'une fonction lorsque démontrable, équivalence des transformations de l'optimiseur.

| Outil | Utilisation |
| --- | --- |
| Kani | Vérification de propriétés du code Rust |
| Creusot | Preuves de programmes Rust |
| SMT / Z3 | Résolution des contraintes |
| Lean 4 | Formalisation mathématique de la sémantique |
| Proptest | Vérification par propriétés |
| Miri | Détection de problèmes dans le code Rust compatible |
| Model checking | Exploration exhaustive de modèles finis |

Lean 4 est recommandé pour le noyau mathématique de la spécification et la preuve de certaines propriétés de l'IR. Il n'est pas nécessaire à l'exécution de RYTHME.

| Élément | Garantie visée |
| --- | --- |
| Type checker | Correction démontrée |
| Ownership checker | Soundness démontrée |
| IR verifier | Invariants prouvés |
| Optimizer | Passes préservant la sémantique |
| VM | Conformité à la sémantique |
| Codegen | Conformité aux obligations établies |
| Runtime | Contrôles de sécurité |
| Bibliothèque standard | Tests, audits et preuves ciblées |

**Distinction fondamentale :** un test montre qu'un programme fonctionne sur un ensemble d'entrées ; une preuve établit une propriété pour toutes les entrées couvertes par ses hypothèses. Et une preuve du vérificateur ne suffit pas : il faut également démontrer que le vérificateur lui-même applique correctement les règles.

### 7.4 Compiler Trust Chain

```text
Source RYTHME → Type Checking → Ownership Verification
→ Contract Verification → Verified RIR → Optimization
→ Optimized RIR Verification → Backend → Executable
→ Verification Report
```

Chaque étape conserve une trace des propriétés vérifiées. Le rapport est exportable en JSON :

```bash
rythme verify program.ry
rythme verify program.ry --formal
rythme verify program.ry --report json
```

```text
RYTHME FORMAL VERIFICATION

Type safety             PASSED
Memory safety           PROVED
Bounds safety           PROVED
Integer safety          PROVED
Ownership               PROVED
Contract verification   PARTIAL
Termination             NOT PROVED

Overall status: NOT FULLY VERIFIED
```

On n'affiche **jamais** `PROVED` lorsqu'une propriété est seulement testée ou supposée.

## 8. Sécurité du compilateur et de son écosystème

### 8.1 Sécurité du compilateur

Parsing résistant aux entrées malformées, limitation des ressources de compilation, protection contre les débordements de capacité, gestion des erreurs sans panic inattendu, validation de toutes les IR, isolation des processus de compilation si nécessaire, contrôle des fichiers générés, gestion sécurisée des caches.

### 8.2 Sécurité des exécutables

Protection des frontières mémoire, vérification des imports natifs, politique stricte pour les extensions FFI, permissions explicites, protection contre les dépassements de ressources, options de durcissement selon le système, aucune exécution implicite de code téléchargé.

### 8.3 Sécurité des packages

Registre signé, fichiers de verrouillage, vérification des empreintes, provenance des builds, analyse des dépendances, détection des vulnérabilités, reproductibilité des builds, isolation des scripts de construction. Le système reste utilisable sans dépendre obligatoirement d'un service cloud.

### 8.4 CI obligatoire

```text
FORMAT → CLIPPY → UNIT TESTS → INTEGRATION TESTS → FUZZ TESTS
→ PROPERTY TESTS → IR VERIFICATION → CROSS-BACKEND TESTS
→ BENCHMARK REGRESSION → SECURITY AUDIT
```

Une régression de sécurité bloquante empêche la publication.

## 9. Benchmark Lab — RYTHME contre Blood

### 9.1 État de Blood à prendre comme référence

Blood est un concurrent technique sérieux. Sa documentation publique présente notamment la compilation native et WebAssembly, la vérification de propriété mémoire, les effets typés, la vérification de modèles, les tests par propriétés, la compilation incrémentale et les optimisations natives.

Cependant, Blood est encore annoncé en pré-alpha et son dépôt signale des lacunes connues dans son vérificateur de propriété. Ses composants cryptographiques et TLS ne sont pas audités. Il ne faut donc pas confondre ambition technique et maturité de production. Ses performances publiées doivent être analysées par tâche, version, configuration et environnement.

### 9.2 Langages de référence

Blood, Rust, C, C++, Go et Swift — sur les versions réellement installées et archivées.

### 9.3 Suite de benchmarks

| Catégorie | Contenu |
| --- | --- |
| CPU intensive | Calculs numériques, Fibonacci, matrices, FFT |
| Memory | Allocations, collections, chaînes, parcours |
| Algorithms | Tri, graphes, arbres, recherche |
| SIMD | Traitement de blocs, parsing, comparaison |
| Concurrency | Threads, tâches, synchronisation |
| I/O | Fichiers, sockets, flux |
| JSON | Parsing, sérialisation, filtrage |
| Compiler | Temps de compilation, incrémentalité, cache |
| WebAssembly | Taille du module, vitesse, démarrage |

### 9.4 Règles de comparaison

Même machine physique, même système d'exploitation, même nombre de threads, mêmes données d'entrée, même algorithme, même niveau de vérification du résultat, versions exactes des compilateurs enregistrées, warm-up identique, au moins 20 mesures pour les benchmarks importants, médiane, dispersion et percentiles publiés. Méthodologie ABBA ou ordre aléatoire contrôlé, pour limiter les biais liés à la chauffe du processeur et à la charge de la machine.

### 9.5 Objectifs de performance

Seuils de pilotage internes, pas des performances déjà obtenues :

| Indicateur | Objectif RYTHME 5.0 |
| --- | --- |
| Calcul CPU | Égaler ou dépasser Rust sur certains workloads |
| Calcul SIMD | Exploiter les capacités du processeur |
| Collections | Éviter les abstractions coûteuses |
| Mémoire | Réduire les allocations inutiles |
| Compilation à froid | Rester compétitif |
| Compilation incrémentale | Réutiliser efficacement les résultats |
| Exécution VM | Dépasser nettement l'interpréteur actuel |
| WASM | Taille et vitesse compétitives |
| Démarrage natif | Coût minimal |

Étape 1 : parité avec Blood. Ensuite, progression mesurée vers une avance sur certaines catégories. Ne pas chercher à gagner tous les benchmarks : un langage performant est celui qui reste performant sur des programmes réels.

### 9.6 Comparaison des modes RYTHME

RYTHME est aussi mesuré contre lui-même : interpréteur (simplicité et démarrage), VM (portabilité), natif debug (débogage), natif release (performance), natif LTO + PGO (performance maximale), WASM (portabilité Web). Le compilateur doit démontrer que les optimisations apportent un bénéfice réel.

## 10. Bibliothèque standard — RYTHME STD 5.0

| Module | Fonctionnalités |
| --- | --- |
| `std.core` | Types fondamentaux |
| `std.collections` | Collections |
| `std.memory` | Mémoire et allocations |
| `std.math` | Mathématiques |
| `std.simd` | Calcul vectoriel |
| `std.string` | Chaînes UTF-8 |
| `std.io` | Entrées et sorties |
| `std.fs` | Système de fichiers |
| `std.net` | Réseau |
| `std.async` | Programmation asynchrone |
| `std.concurrent` | Concurrence |
| `std.crypto` | Cryptographie |
| `std.json` | JSON |
| `std.time` | Temps |
| `std.process` | Processus |
| `std.testing` | Tests |
| `std.verify` | Contrats et vérification |
| `std.platform` | Fonctions spécifiques aux plateformes |

Exigences : API cohérentes, types stricts, erreurs explicites, documentation complète, tests systématiques, implémentations optimisées, compatibilité multiplateforme, aucune dépendance réseau obligatoire. Les composants cryptographiques s'appuient sur des implémentations reconnues et auditées plutôt que développés entièrement de zéro.

## 11. Débogueur, profiler et outils développeur

**Débogueur :** breakpoints, step into, step over, step out, inspection des variables et de la mémoire, pile d'appels, débogage VM, natif et WASM.

**Profiler :** fonctions les plus lentes, allocations mémoire, temps CPU, temps d'attente, appels coûteux, cache misses lorsque mesurables, utilisation SIMD, concurrence, consommation mémoire.

```bash
rythme profile app.ry
rythme profile app.ry --memory
rythme profile app.ry --cpu
rythme profile app.ry --flamegraph
```

**Language Server (LSP) :** conserver et améliorer l'existant — diagnostics instantanés, complétion, refactoring, navigation, inférence des types, documentation, inspection des contrats, affichage des effets, explication des optimisations, affichage du code machine généré.

## 12. Compatibilité et migration depuis RYTHME actuel

Cette partie est obligatoire : le langage, sa documentation, ses exemples, son playground, son LSP et son écosystème existent déjà.

| Élément | Décision |
| --- | --- |
| Fichiers `.ry` | Préservés |
| Syntaxe existante | Préservée |
| Fonctions existantes | Préservées |
| Types existants | Préservés |
| Diagnostics | Codes conservés |
| VM | Conservée |
| REPL | Conservé |
| LSP | Conservé |
| Playground | Conservé |
| Packages | Compatibilité maintenue |
| Nouveaux contrats | Ajout progressif |
| Ownership avancé | Extension additive |

Règles de migration :

- aucun remplacement brutal de l'interpréteur ;
- les nouveaux modules sont développés indépendamment ;
- les programmes existants fonctionnent sans modification ;
- le nouveau backend natif passe la suite de tests commune avant de devenir le mode Release par défaut ;
- une suite de conformité du langage, indépendante de la VM et du backend natif, est créée.

## 13. Roadmap détaillée RYTHME 5.0

Douze grandes phases. Pour un développeur principalement seul, prévoir un projet de longue durée : **12 à 18 mois** constituent une première enveloppe de planification, pas une date garantie de livraison.

### Phase 0 — Audit et gel des fondations (P0)

Cartographie de tous les modules existants, inventaire des fonctionnalités, suite de conformité `.ry`, baseline de performance, spécification du langage, architecture du workspace.

**Livrable :** RYTHME 4.x figé comme référence de compatibilité.

### Phase 1 — Workspace Rust

Création des crates, séparation du frontend, extraction du moteur VM, API internes stables, gestion des erreurs commune, CI complète.

**Livrable :** RYTHME compilable avec la nouvelle architecture.

### Phase 2 — Nouveau système de types

HIR, types génériques renforcés, inférence bidirectionnelle, refinement types, analyse de contrôle, exhaustivité, effets typés.

**Livrable :** frontend 5.0.

### Phase 3 — RYTHME IR

Définition du format RIR, SSA, Control Flow Graph, typage IR, vérificateur IR, sérialisation, tests différentiels.

**Livrable :** IR indépendante et vérifiable.

### Phase 4 — Premier backend natif

Intégration Cranelift, x86-64, ARM64, génération objet, linking, exécutables natifs, débogage natif initial.

**Livrable :** premier véritable compilateur AOT.

### Phase 5 — Optimisation avancée

Inlining, constant propagation, dead-code elimination, loop optimization, escape analysis, allocation optimisée, SIMD, LTO et PGO.

**Livrable :** RYTHME Native Release.

### Phase 6 — Memory Safety

Ownership checker, borrow checker, lifetimes, region analysis, definite initialization, alias analysis, contrôle FFI.

**Livrable :** modèle mémoire sûr et documenté.

### Phase 7 — Formal Verification

Contrats, préconditions, postconditions, invariants, solveur SMT, model checking, preuves ciblées, vérification de l'optimiseur.

**Livrable :** RYTHME Formal Proof System.

### Phase 8 — Runtime et bibliothèque standard

Runtime natif, mémoire, collections, SIMD, concurrence, async, I/O, Standard Library 5.0.

**Livrable :** écosystème runtime complet.

### Phase 9 — WebAssembly et multiplateforme

WASM, WASI, Windows, macOS, Linux, iOS, Android, RISC-V expérimental.

**Livrable :** compilation multiplateforme.

### Phase 10 — Qualité et performances

Fuzzing massif, stress tests, tests de sécurité, benchmarks Blood et Rust, tests de conformité, profilage, audit des dépendances.

**Livrable :** rapport public de performance et de fiabilité.

### Phase 11 — Stabilisation 5.0

Gel de la syntaxe et de la sémantique, compatibilité, documentation, migration, builds reproductibles, publication stable.

**Livrable :** RYTHME 5.0 STABLE.

## 14. Critères d'acceptation définitifs

On ne publie pas RYTHME 5.0 simplement parce que le compilateur natif fonctionne.

| Domaine | Condition de publication |
| --- | --- |
| Syntaxe | Compatibilité validée |
| Frontend | Suite de conformité complète |
| Typage | Vérificateur testé et audité |
| VM | Sémantique de référence |
| AOT | Fonctionne sur toutes les cibles annoncées |
| Optimisations | Aucun changement de sémantique |
| Mémoire | Propriétés de sécurité établies |
| Formal | Statuts de preuve correctement distingués |
| Fuzzing | Aucun crash inexpliqué sur les campagnes de validation |
| Cross-platform | CI verte sur chaque cible |
| Performance | Pas de régression non justifiée |
| Packages | Builds reproductibles |
| Documentation | Complète et à jour |

### Self-hosting — le compilateur de confiance

Objectif à terme : RYTHME vérifie son propre compilateur.

- Le compilateur initial est développé en Rust.
- RYTHME développe progressivement son propre compilateur.
- Le compilateur RYTHME compile son propre code source.
- Les deux compilateurs produisent des résultats comparables.
- Des tests de bootstrap vérifient la reproductibilité.
- Le compilateur auto-hébergé est validé indépendamment.

La migration vers un compilateur écrit en RYTHME est progressive et ne supprime jamais la possibilité de reconstruire le langage depuis une base de confiance.

## 15. Décisions techniques finales

**RYTHME 5.0 — Ultimate Edition**

| Élément | Choix |
| --- | --- |
| Langage interne | Rust |
| Architecture | Workspace modulaire |
| Frontend | RYTHME natif |
| IR | RIR propriétaire |
| Optimiseur | RYTHME Optimizer |
| Backend principal | Cranelift |
| Backend complémentaire | LLVM |
| Interpréteur | Conservé |
| VM | Conservée |
| AOT | Obligatoire |
| JIT | Optionnel |
| WASM | Obligatoire |
| Mémoire | Ownership + borrowing |
| Typage | Statique strict |
| Effets | Typés |
| Contrats | Intégrés |
| Vérification | SMT + model checking |
| Preuves | Lean 4 + preuves ciblées |
| Tests | Fuzzing + property testing |
| Sécurité | Défense en profondeur |
| Compatibilité | RYTHME 4.x |
| Self-hosting | Objectif à terme |

## 16. Trois recommandations stratégiques

1. **Ne pas commencer par le SIMD.** Commencer par le système de types, la représentation intermédiaire et la sémantique. Sans ces fondations, les optimisations deviennent difficiles à vérifier.
2. **Ne pas développer toutes les preuves formelles immédiatement.** Prouver d'abord la correction de quelques composants critiques : vérificateur IR, transformations SSA et règles de propriété mémoire. Étendre ensuite progressivement le périmètre.
3. **Ne jamais sacrifier la simplicité de RYTHME.** Un langage peut avoir un compilateur extrêmement complexe tout en restant simple à utiliser.

## 17. Premier sprint RYTHME 5.0

- [ ] Créer une branche dédiée `rythme-5.0`
- [ ] Cartographier et figer la sémantique actuelle
- [ ] Créer le workspace Cargo
- [ ] Extraire `rythme-core`
- [ ] Extraire le lexer et le parser
- [ ] Extraire le système de types
- [ ] Créer `rythme-hir`
- [ ] Définir la première spécification RIR
- [ ] Créer le vérificateur IR
- [ ] Mettre en place les tests de conformité multi-backends

## Conclusion

RYTHME 5.0 est bien plus qu'une simple amélioration de performances. Le langage dispose déjà d'une syntaxe, d'un interpréteur, d'une VM, d'un vérificateur statique, d'outils développeur et d'une bibliothèque. Le vrai saut consiste à construire une plateforme de compilation native et de vérification formelle autour de ces fondations.

| Pilier | Engagement |
| --- | --- |
| **Ultimate Speed** | Performance native et optimisations avancées |
| **Memory Safety** | Propriété et sécurité par conception |
| **Formal Proof** | Propriétés mathématiquement vérifiables |
| **Universal Runtime** | VM, natif, JIT et WebAssembly |

Construire d'abord un compilateur natif correct, puis un optimiseur performant, puis une chaîne de preuves fiable. La combinaison des trois vaudra bien plus qu'un langage qui gagne quelques benchmarks contre Blood.
