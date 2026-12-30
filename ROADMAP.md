# Feuille de route

*In English: Rythme 5.0 and what comes after it, phase by phase, with what really exists today. The roadmap to 1.0,
finished, is [below](#roadmap-to-rythme-10), in English, with the [ideas after 1.0](#after-10).*

Rythme 5.0 est une **évolution** de Rythme 4.x, jamais une réécriture. La cible est écrite dans deux cahiers des
charges du propriétaire : le [premier](docs/RYTHME_5_SPEC.md) (tout l'écosystème) et le
[second](docs/RYTHME_5_SPEC_2.md) (vitesse et preuves), aussi [remis au propre](rythme-5-0-cahier-des-charges.md)
par lui. **Il n'y a qu'un plan, celui-ci** : les 12 phases du second,
où les 8 du premier ont trouvé leur place. Cette page dit où l'on en est **vraiment**.

**La 5.0 n'est pas la fin de ce plan : elle en est la première partie.** Elle apporte les promesses vérifiées, `rythme verify`
et un code découpé en crates. Le code machine est arrivé en 5.6 ; le mobile est arrivé en 5.8 (Rythme dans une application), le Studio et le reste viendront dans des versions
5.x, quand ils marcheront vraiment. [Ce que tient la 5.0](#ce-que-tient-la-50), point par point.

- **existe** : dans le programme publié, avec des tests ;
- **partiel** : une partie est là, ou un autre moyen rend le service ;
- **en cours** : écrit, en partie ou en entier, mais pas dans le programme publié ;
- **à faire** : rien, ou seulement une idée ;
- **écarté** : on a décidé de ne pas le faire, et [pourquoi](#quand-les-textes-et-le-code-ne-sont-pas-daccord).

La 4.1 est **publiée** depuis le 27 décembre 2026.

Les mots courts qui reviennent :

| Mot | Sens |
|---|---|
| crate, workspace | une bibliothèque Rust ; un groupe de crates construites ensemble |
| VM | la machine virtuelle : elle lit des instructions simples et les exécute. C'est Rythme aujourd'hui |
| natif, AOT | du code machine, fabriqué avant de lancer le programme |
| HIR, MIR | les deux formes du programme entre le texte et les instructions : un arbre, puis des blocs simples ([exemple](docs/architecture/COMPILER.md#un-exemple-du-texte-à-la-vm)) |
| SSA | la règle de la MIR : chaque valeur est calculée à un seul endroit |
| passe | une étape qui simplifie la MIR sans changer ce que fait le programme |
| SIMD | une instruction du processeur qui calcule sur plusieurs nombres à la fois |
| LTO, PGO | optimiser tout le programme d'un bloc ; optimiser d'après des lancements mesurés |
| FFI | appeler du code écrit en C |
| WASM, WASI | WebAssembly, le code machine des navigateurs ; le même, hors du navigateur |
| CI | les tests lancés tout seuls à chaque changement |
| SBOM | la liste de tout ce que contient un programme publié |

## En bref

| Phase | Du premier texte | État |
|---|---|---|
| [0. Audit et gel](#phase-0--audit-et-gel-des-fondations) | 0 | finie, sauf une description du langage écrite comme une norme |
| [1. Workspace](#phase-1--workspace-rust) | 1 | **fait** : `rythme-base`, `rythme-syntax` et `rythme-vm` sont sorties de `rythme` ; deux crates neuves, à côté |
| [2. Types](#phase-2--types-effets-et-hir) | 1, 3 | partiel ; types avec condition en 5.0 ; la HIR est en cours |
| [3. Forme intermédiaire](#phase-3--la-forme-intermédiaire-mir) | 1 | en cours |
| [4. Premier natif](#phase-4--premier-natif) | 2 | **fait** : `rythme build --native`, en 5.6 pour Linux et macOS, en 5.7 pour Windows et avec les tâches |
| [5. Optimisations](#phase-5--optimisations) | 2 | à faire, sauf quatre passes simples, en cours |
| [6. Mémoire](#phase-6--mémoire) | 3 | l'essentiel existe déjà par construction |
| [7. Vérification](#phase-7--vérification) | — | **l'essentiel existe en 5.0** : promesses, `rythme verify` ; ni solveur, ni Lean |
| [8. Bibliothèque, tâches, paquets](#phase-8--bibliothèque-tâches-et-paquets) | 3, 4 | partiel |
| [9. Plateformes](#phase-9--plateformes) | 5 | partiel : bureau, navigateur, et depuis la 5.8 dans une application Android ou iPhone |
| [10. Qualité et vitesse](#phase-10--qualité-et-vitesse) | 7 | partiel |
| [11. Stabilisation](#phase-11--stabilisation) | 7 | partiel : [ce que tient la 5.0](#ce-que-tient-la-50) |
| [À part : Studio et IA](#à-part--studio-et-ia) | 6 | partiel : les services existent, pas l'application |

**Durée.** Le premier texte dit 54 à 87 semaines, le second 12 à 18 mois pour une personne : à peu près la même
chose. Ce sont **leurs** estimations ; aucune n'a été vérifiée ici.

**L'ordre réel** n'est pas celui des numéros : la 3 avant la fin de la 1, parce que c'est du code neuf qui ne
déplace rien, et la 6 presque sans travail. Le détail des étapes est dans
[MIGRATION.md](docs/architecture/MIGRATION.md). Le principe des deux textes est le même : **un natif juste, puis rapide,
puis des preuves**.

**La sécurité passe avant la suite.** L'audit de `--sandbox` est fait, et ses corrections sont dans la 4.1 :
[SECURITY.md](docs/SECURITY.md).

## Quand les textes et le code ne sont pas d'accord

Chaque ligne donne la réponse choisie. Celles marquées **à confirmer** reviennent au propriétaire ; les autres
suivent une règle qu'il a déjà posée.

### L'architecture

| Le second texte dit | La réponse | Pourquoi |
|---|---|---|
| 43 crates | **7 pour commencer**, une autre quand elle a un vrai contenu | décidé. Deux modules qui s'appellent dans les deux sens ne peuvent pas vivre dans deux crates, et 38 modules sur 52 étaient dans ce cas au départ. [Où va chacune](docs/architecture/MIGRATION.md#les-crates) |
| « RIR », une forme à inventer | c'est la **MIR** du premier texte et du code | une seule chose, un seul nom |
| un interpréteur et une VM | **un seul** chemin : la VM. `rythme steps` a son évaluateur, pour montrer les étapes | l'ancien interpréteur n'existe plus ; le refaire n'apporterait rien |
| LLVM en complément | **pas dans Rythme** | c'est du C++. Cranelift, en Rust, seul et isolé dans sa crate. Si un jour il ne suffit pas : un programme à part, en option |
| Z3 | un **programme à part**, s'il est installé | du C++ aussi. [Comment](docs/VERIFICATION.md#le-solveur) |
| mimalloc | **non** | du C. À mesurer seulement si une mesure montre que l'allocation est le problème |
| proptest, criterion, rayon, wasm-encoder... | non, sauf besoin montré | le dépôt a déjà ses tests au hasard et ses mesures ; toute dépendance doit se justifier |
| JIT optionnel (code machine fabriqué pendant l'exécution) | **pas en 5.0** | interdit aux applications d'iOS, et un moteur de plus à garder identique aux autres |
| compiler les programmes en WebAssembly | **la VM en WebAssembly d'abord** | elle marche déjà dans le navigateur ; Cranelift n'en produit pas, il faudrait un second générateur |
| Rythme écrit en Rythme (*self-hosting*) | **après la 5.0**, et jamais à la place de Rust | décidé : Rust seulement pour l'implémentation. Un bon premier essai serait un lecteur de Rythme écrit en Rythme, comme programme d'exemple |

### Le langage

| Le second texte dit | La réponse | Pourquoi |
|---|---|---|
| accolades, `->` sans `end`, `Result<T, E>`, virgules | la syntaxe de Rythme : `end`, `Result(T E)`, des espaces | décidé. Une accolade écrit un enregistrement ; celle d'un bloc est une erreur (E001, E028) |
| « pas de débordement entier silencieux », `add.checked`, `i64` | **sans objet** : `Int` ne déborde pas | les entiers de 64 bits sont une optimisation que personne ne voit : au-delà, le calcul continue en grand entier. Seul arrêt : 100 000 chiffres (E023) |
| mots `requires`, `ensures`, `invariant`, `where`, `needs` | des mots **contextuels** | un programme 4.x peut avoir ces noms ; la promesse de stabilité interdit un nouveau mot-clé. [Essayé](docs/language/CONTRACTS.md#ces-formes-sont-elles-libres-) |
| `type UserId = Int where value > 0` | `type Age = Age(value: Int) where value >= 0`, en 5.0 | `type X = Int` marche déjà et veut dire autre chose |
| `Vector<f32>`, `std.simd` | pas de type nouveau ; `dot`, `matmul` et `sum` d'abord | le programmeur ne change rien, et y gagne partout où ils servent |
| typage statique strict | un type est **certain ou inconnu** | un débutant n'écrit jamais un type s'il n'en a pas envie |
| refuser de construire si une propriété n'est pas satisfaite | seulement si elle est **sûrement fausse** ; sinon, vérifier à l'exécution et le dire dans le rapport | le vérificateur ne refuse jamais un programme correct |
| `needs Filesystem` | plus tard, avec les permissions du premier texte : une seule liste | deux façons de dire la même chose, sinon. Le code sait déjà ce que touche chaque fonction du langage (`Outside`) |
| `std.collections`, `std.io`... | les 319 noms restent sans `use` ; `std/` pour ce qui est nouveau et lourd | [STDLIB.md](docs/STDLIB.md#lorganisation-proposée) |

### Les commandes

| Le second texte dit | La réponse | Pourquoi |
|---|---|---|
| `build --target aarch64-macos` | `build --for macos-arm64`, et `--target` répond « écrivez `--for` » | `--for` existe, la 4.x promet de la garder |
| `build --release`, Debug, Dev, LTO, Verified | un seul réglage visible : `--native`, depuis la 5.6 | la VM reste la réponse normale. Une construction est toujours optimisée |
| `verify --formal`, `--report json` | `rythme verify`, et `--format json`, en 5.0 | cette option existait déjà pour `check`, `run` et `test` |
| `profile`, `bench` | à ajouter, chacune quand elle fait vraiment quelque chose | |
| `PASSED` dans le rapport | non : `PROVED`, `CHECKED` ou `BROKEN` | `PASSED` ne dit pas si c'est une preuve ou un test. [Les mots exacts](docs/VERIFICATION.md#les-mots-du-rapport) |

### La mémoire

Le second texte veut une « propriété » et des « emprunts » (*ownership*, *borrowing*), et demande en même temps
de ne pas faire « Rust avec une autre syntaxe ». Ces règles servent à empêcher des fautes. **Presque toutes sont déjà
impossibles à écrire en Rythme**, parce qu'une valeur ne change jamais, et qu'on ne la libère jamais soi-même :

| Danger (6.2) | Dans un programme Rythme, aujourd'hui |
|---|---|
| lire une valeur libérée, la libérer deux fois, adresse perdue | **ne peut pas s'écrire** : ni adresse, ni libération ; chaque valeur compte ceux qui la tiennent |
| deux noms sur une valeur que l'un change | **ne peut pas exister** : on donne une nouvelle valeur à un **nom**, jamais à une valeur |
| deux tâches qui écrivent au même endroit de la mémoire | **ne peut pas exister** : chaque `async fn` reçoit des copies. Le même fichier, si : c'est au programme d'y penser |
| nom sans valeur | E003, presque toujours avant l'exécution |
| indice hors de la liste | arrêt propre, E007 ; jamais une lecture ailleurs |
| valeurs qui se tiennent en rond et restent pour toujours | **ne peut pas exister** : une valeur ne contient que des valeurs plus anciennes |
| mémoire abîmée | jamais par la faute du programme ; seulement par un défaut des blocs `unsafe` de la VM, du futur natif, ou d'une extension en C (il n'y en a pas) |

Ce qui reste utile est un **travail du compilateur**, sans aucun mot nouveau : savoir où une valeur est lue pour la
dernière fois, pour la changer sur place ou la rendre plus tôt. La VM le fait déjà en partie (`Take`, `Replace`).
**Réponse choisie : pas de mot `own`, pas de `&`, pas de durées de vie dans le langage.** La question se rouvrira si un vrai
programme en montre le besoin.

### Blood et Rattle

**Décidé par le propriétaire le 26 décembre 2026 : Rust seul construit Rythme.** La dernière partie du second texte
proposait d'y ajouter ces deux langages. Ils servent seulement de comparaison : Blood pour la vitesse, Rattle pour les
idées de preuve. Jamais une dépendance, jamais une partie du produit.
[Leur état, avec les sources](docs/BENCHMARKS.md#blood-et-rattle).

### Ce que le premier texte ne savait pas

| Il dit | En réalité (4.0.2) |
|---|---|
| 328 fonctions natives | **319**. 328 est le nombre d'avant la 2.0, resté dans le README et le manuel ([détail](docs/STDLIB.md#les-vrais-nombres)) |
| Async/Await est une nouvelle capacité | existe depuis la 1.1 ([détail](docs/runtime/ASYNC.md)) |
| Les génériques sont à ajouter | types à paramètres et variables de type existent ([détail](docs/language/TYPES.md)) |
| `rythme.toml` avec `[project]`, `[language]`, `[build]` | le format est plat (`name = "..."` en haut) ; 4.0 **refuse** toute clé ou section inconnue (E025) dès qu'elle lit ce fichier, ce que `rythme run fichier.ry` ne fait pas toujours |
| Les exemples de `trait`, `where`, `async fn`, `permissions` | refusés par la syntaxe de la 4.0 ; une forme à la façon de Rythme est proposée dans chaque document |

## Ce qu'a apporté la 4.1

Elle prépare la 5.0 sans rien casser :

- **langage** : `break` et `continue`, valeurs par défaut des paramètres, `p.x = 3` et `xs[0] = 9` ;
- **bibliothèque** : lancer d'autres programmes (`run`, `ask`), copier, déplacer et chercher des
  fichiers, octets, `http_request` ;
- **outils** : `rythme run --watch` (`rythme test --watch` existe déjà).

Elle ne contient ni types nouveaux, ni permissions, ni architecture. Chaque construction qu'elle ajoute
passe aussi par la nouvelle représentation du programme.

## Ce qu'apporte la 5.0

Elle ajoute, et n'enlève rien :

- **langage** : `requires`, `ensures`, `invariant` et `where`, vérifiés pendant que le programme tourne, avec l'erreur E029.
  Aucun mot n'est réservé ;
- **outil** : `rythme verify`, qui dit ce qui est **prouvé** et ce qui est seulement vérifié ;
- **architecture** : trois crates sorties de `rythme`, sans changer un seul chemin public.

## Ce qu'apporte la 5.1

Elle ajoute, et n'enlève rien :

- **tâches** : `await_for` (un délai), `await_first` (la première réponse) et `cancel`. Une tâche qui attend laisse son
  cœur aux autres ;
- **`rythme verify`** suit le contenu des listes, et peut prouver qu'un programme finit ;
- **atelier** : Linux ARM64, macOS Intel et Miri dans la CI.

## Ce qu'apporte la 5.2

Elle ajoute, et n'enlève rien :

- **canaux** entre les tâches : `channel`, `send`, `receive`, `close` et `for x in canal`. Une attente que rien ne peut
  finir est une erreur, pas un programme muet ;
- **promesses** des fonctions `async` ;
- **`rythme verify`** suit les enregistrements et les dictionnaires, et prouve que des fonctions qui s'appellent l'une
  l'autre finissent.

## Ce qu'apporte la 5.3

Elle ajoute, et n'enlève rien :

- **vitesse** : la VM lance deux à quatre fois plus vite les boucles sur des entiers, sur des nombres à virgule et sur une
  liste ou un dictionnaire changé sur place ; aucun programme de `bench/` n'est plus lent ;
- **`rythme profile`** : où un programme passe son temps, par fonction et par ligne ;
- **`rythme verify`** suit les textes, par leur longueur, les `Option` et les `Result`, et regarde chaque `unwrap`.

## Ce qu'apporte la 5.4

Elle ajoute, et n'enlève rien :

- **vitesse** : les appels de fonctions restent dans la même boucle de la VM ; un programme fait de petits appels prend environ
  40 % de temps en moins ;
- **`rythme verify`** suit les types à plusieurs cas, les fonctions données à d'autres et ce que garde un `fold`, et prouve
  qu'une fonction qui parcourt un arbre finit.

## Ce qu'apporte la 5.5

Elle ajoute, et n'enlève rien : **`rythme verify`** trouve ce que garde une boucle sans qu'on écrive son `invariant`, et suit
les nombres à virgule, avec l'arrondi, l'infini et le `nan` de la machine.

## Ce qu'apporte la 5.6

Elle ajoute, et n'enlève rien : **`rythme build --native`** fait du code machine de presque tout programme, sous Linux et macOS,
sans aucun autre outil. Un calcul y est 3 à 9 fois plus rapide ([NATIVE.md](docs/architecture/NATIVE.md)).

## Ce qu'apporte la 5.7

Elle ajoute, et n'enlève rien : `rythme build --native` marche **sous Windows**, et fait du code machine de **tout programme** : les
tâches, les canaux, les serveurs, les jeux et les applications.

## Ce qu'apporte la 5.8

Publiée avec la 5.9. Elle ajoute, et n'enlève rien : Rythme **dans une application**, Android, iPhone, Mac, ou en C. L'application ouvre un programme,
appelle ses fonctions, et reçoit leurs réponses en JSON. Un programme ne peut ni la bloquer, ni l'arrêter, ni lire ses fichiers si
elle ne le veut pas.

## Ce qu'apporte la 5.9

Elle ajoute, et n'enlève rien : le code machine de **`rythme build --native`** sait entre quelles bornes restent les nombres, et
range les listes de nombres deux fois plus serré. Un calcul d'entiers va 9 fois plus vite que dans la VM, au lieu de 3 ; un crible 16
fois, au lieu de 3 ; face à Rust, c'est 1,5 à 1,7 fois son temps sur les calculs. **`rythme bench`** dit combien de temps prennent des programmes, et lequel est le plus rapide. Autour du langage :
chaque semaine, 280 000 programmes au hasard, les failles connues des dépendances, et une construction refaite à l'identique.

## Ce qu'apporte la 5.10

Elle ajoute, et n'enlève rien : Rythme **en WebAssembly hors du navigateur** et **sous Windows ARM64**.
`rythme build --for wasm programme.ry` fait un seul fichier, que tous les systèmes lancent ([PLATFORMS.md](docs/PLATFORMS.md#webassembly--wasi)).
Le code machine garde un entier dans un registre tant qu'il y tient, et lit deux à quatre fois plus vite une liste de nombres dans une
boucle.

## Ce qu'apporte la 5.11

Elle ajoute, et n'enlève rien : les paquets sont **signés par leur auteur**, et `rythme audit` vérifie ceux qui sont installés ; le
langage a sa **[spécification](docs/language/SPECIFICATION.md)**, dont chaque règle est un programme lancé par les tests ; les
**dictionnaires** vont deux fois plus vite ; le code machine existe **sous Windows ARM64**. `rythme targets` dit pour quels systèmes
un programme peut être construit.

## Phase 0 — Audit et gel des fondations

Livrable : Rythme 4.x figé comme référence de compatibilité.

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Carte de tous les modules | existe | [OVERVIEW.md](docs/architecture/OVERVIEW.md) : 54 modules et leurs liens | `tools/carte.py --verifier` |
| Inventaire des fonctions | existe | 319 en 4.0.2, 329 en 4.1, 332 en 5.1, 336 en 5.2, rangées dans [STDLIB.md](docs/STDLIB.md) | `rythme help --format json` |
| Suite de conformité `.ry` | existe | 708 programmes et 7 projets comparés à la 4.0.2 : [COMPATIBILITY.md](docs/COMPATIBILITY.md) | `cargo test --release --test compat` ; lancé aussi sous Windows et macOS par la CI |
| Mesures de départ | existe | [15 programmes](bench/reference-4.0.2.md), et [face à Rust, C et Go](docs/BENCHMARKS.md) | `bench/run.sh`, `bench/lab/lab.py` |
| Spécification du langage | existe | [SPECIFICATION.md](docs/language/SPECIFICATION.md), depuis la 5.11 : des règles numérotées, chacune avec ses programmes ; le [manuel](docs/reference.fr.md) et sa grammaire (annexe A) | `tests/spec.rs`, et les mêmes programmes en code machine, WASI et dans le navigateur |
| Plan du workspace | existe | [MIGRATION.md](docs/architecture/MIGRATION.md) | la première étape a été essayée sur une copie |

## Phase 1 — Workspace Rust

Livrable : Rythme construit avec la nouvelle architecture, sans rien changer pour l'utilisateur.

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Création des crates | existe | `rythme-base` (langues, noms, sources, messages, sortie), `rythme-syntax` et `rythme-vm` sont sorties de `rythme`, qui les utilise ; `rythme-ir` et `rythme-native` servent à `rythme build --native` | `cargo test` dans la crate |
| Séparation du frontend | existe | mots, phrases, AST, mise en forme et corrections : `crates/rythme-syntax`, qui n'utilise que `rythme-base`. Le vérificateur reste avec la VM ([pourquoi](docs/architecture/MIGRATION.md#les-crates)) | la carte : aucun lien de cette crate vers le haut |
| Extraction de la VM | existe | `crates/rythme-vm`, qui ne connaît ni les commandes ni le débogueur | toute la suite, avant et après ; les instructions comptées |
| Interfaces internes stables | partiel | les chemins à garder sont écrits | Facile, le site et le playground se construisent sans changer |
| Erreurs communes | existe | `crates/rythme-base/src/diagnostic.rs`, 29 erreurs et 14 avertissements | `tests/i18n.rs`, `rythme explain` |
| CI complète | partiel | mise en forme, clippy, tests sur 3 systèmes | voir la [phase 10](#phase-10--qualité-et-vitesse) |

## Phase 2 — Types, effets et HIR

Livrable : un programme dont chaque nom est résolu une seule fois, et chaque type certain connu de la suite.
Détails : [TYPES.md](docs/language/TYPES.md).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| HIR (forme haute : un arbre, noms numérotés, types) | en cours | dans `crates/rythme-ir` ; le programme publié n'a qu'une forme partielle, `compile::Node` | tous les programmes du dépôt deviennent une HIR que la relecture accepte |
| Génériques | partiel | variables de type, types à paramètres ; ni traits, ni contraintes écrites | `tests/written_types.rs`, `tests/type_parameters.rs` |
| Inférence | partiel | ce qui est certain, et ce qu'une fonction demande à ses paramètres | `tests/types.rs` : les types trouvés sont ceux des valeurs |
| Types avec condition | existe | `type Age = Age(value: Int) where value >= 0` : [CONTRACTS.md](docs/language/CONTRACTS.md#un-type-avec-une-condition) ; un type à un seul constructeur | `tests/promises.rs` |
| Exhaustivité | partiel | un cas oublié est l'avertissement W002, pas une erreur : la 4.x a promis de lancer ces programmes | `tests/warnings.rs` |
| Traits, types associés | à faire | forme proposée | |
| Effets typés | partiel | connus pour les fonctions du langage (`Outside`), pas pour celles du programme | |
| Macros déclaratives (premier texte) | à faire | recommandation : seulement si un vrai besoin résiste aux fonctions | |

## Phase 3 — La forme intermédiaire, MIR

Livrable : une forme indépendante de ce qui exécute le programme, et qu'on peut vérifier. Détails et état exact :
[COMPILER.md](docs/architecture/COMPILER.md).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Définition de la MIR : blocs, sauts, SSA, types | en cours | `crates/rythme-ir` | elle sait dire toute la 4.0.2 et ce qu'ajoute la 4.1 |
| Relecture (*IR verifier*) | en cours | après chaque passe, dans les tests et les constructions de développement | elle refuse des formes abîmées exprès |
| Tests différentiels | en cours | la MIR, lue par un petit évaluateur de test, comparée à la VM | mêmes sorties, mêmes erreurs aux mêmes places |
| Instructions de la VM faites depuis la MIR | à faire | elles viennent de l'arbre (`crates/rythme-vm/src/vm/gen.rs`) | `tests/compat.rs`, et aucun programme de `bench/` plus lent |
| Garder la MIR dans un fichier (cache) | à faire | **après** : un format publié est une promesse. Vérifier 14 000 lignes prend 0,1 s aujourd'hui | une mesure qui montre le besoin |

## Phase 4 — Premier natif

Livrable : le premier vrai compilateur AOT. Détails : [NATIVE.md](docs/architecture/NATIVE.md). `rythme build` seul
donne un fichier qui est la VM suivie du code source ; avec `--native`, c'est du code machine.

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Cranelift dans une crate à part, en option | existe | `crates/rythme-native`, dans son propre workspace ; `rythme build --native` télécharge ce programme la première fois | `rythme` se construit sans elle, avec les mêmes dépendances |
| Linux x86-64 | existe | tout le langage : les 675 programmes comparés | `cargo test --release` dans `crates/rythme-native` |
| Listes, textes, erreurs avec leur place | existe | listes, fiches, dictionnaires, types, promesses, fonctions en valeur | mêmes messages que la VM |
| ARM64, macOS | existe | Linux ARM64, macOS ARM64 et x86-64 | la même suite, **sur** chaque machine, dans la CI |
| Windows | existe | x86-64, depuis la 5.7 | la même suite, sur Windows, dans la CI |
| Tâches, `serve`, `app`, `play`, `check_all`, `help` | existe | depuis la 5.7 | la même suite, et des programmes au hasard avec des tâches |
| Liaison, exécutables | existe | sans éditeur de liens : le programme est une copie du runtime, suivie du code machine | un programme lancé sur chaque système annoncé |
| Débogage natif | à faire | | |

## Phase 5 — Optimisations

Livrable : un natif rapide, mesuré. Chaque passe se lance seule dans les tests, et ne change ni un résultat, ni une
erreur, ni sa place.

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Constantes, code inutile, copies, sauts | en cours | quatre passes dans `crates/rythme-ir` | chacune seule, comparée à la VM |
| Bornes des entiers, listes compactes, fonctions en deux versions, boucles en deux copies | existe | depuis la 5.9 et la 5.10, dans `crates/rythme-native` ([NATIVE.md](docs/architecture/NATIVE.md#les-valeurs)) | `tests/random_bounds.rs`, `random_growth.rs` |
| Fonctions mises en place (*inlining*), boucles | partiel | depuis la 5.10, celles qui ne font que calculer ; les listes d'une boucle y sont cherchées une seule fois | même comparaison, et le [laboratoire](docs/BENCHMARKS.md) |
| Moins d'allocations (*escape analysis*) | partiel | la VM change sur place ce que personne d'autre ne tient | la mémoire tenue, mesurée |
| Appels terminaux | existe | garantis par la VM et par le code machine, sans limite | `bench/count.ry` |
| SIMD | à faire | en dernier, comme le demande le texte ; dans `dot`, `matmul` et `sum` d'abord | mêmes bits en sortie : une addition de `Float` dans un autre ordre change le résultat |
| LTO, PGO, déroulage de boucles | à faire | seulement si une mesure le demande | |

## Phase 6 — Mémoire

Livrable : un modèle mémoire sûr et documenté. [Pourquoi l'essentiel existe déjà](#la-mémoire).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Ownership, borrow checker, lifetimes, régions | écarté | sans objet dans le langage | |
| Nom toujours initialisé | existe | E003 avant la première ligne, sauf pour les noms du programme lus trop tôt | la relecture de la MIR le refait pour les valeurs |
| Dernière lecture d'une valeur | partiel | `Take` dans la VM, incomplet dans les boucles | la MIR le saura partout |
| Compteurs de références du natif | existe | un plan relu à chaque construction (`counts.rs`) | chaque programme comparé finit avec 0 valeur en mémoire ; Miri pour la VM |
| Extensions en C (FFI) | à faire | il n'y en a pas : rien à contrôler aujourd'hui | |

## Phase 7 — Vérification

Livrable : des promesses écrites, et un rapport qui ne ment pas. Détails :
[CONTRACTS.md](docs/language/CONTRACTS.md), [VERIFICATION.md](docs/VERIFICATION.md).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Préconditions (`requires`), à l'exécution | existe | toujours vérifiées, sans option pour les couper | `tests/promises.rs` ; `tests/compat.rs` : aucun programme de 4.x ne change |
| Types avec condition, invariants, postconditions | existe | `where`, `invariant`, `ensures` | les mêmes |
| `rythme verify` et son rapport | existe | `PROVED`, `CHECKED`, `BROKEN`, et ce sur quoi chaque preuve s'appuie ; JSON | `tests/verify.rs` : des programmes au hasard, lancés pour chercher une preuve fausse |
| Petit calcul en Rust, puis solveur en option | partiel | le calcul existe, pour les entiers, le contenu des listes, les fiches, les dictionnaires, les textes, les `Option`, les types à plusieurs cas, les fonctions données en valeur et la fin des boucles et des fonctions ; pas de solveur | 68 fausses règles glissées exprès, une par une : les tests les voient toutes |
| Exploration d'un modèle | à faire | après l'annulation des tâches | |
| Preuves ciblées en Lean | à faire | un petit cœur de la MIR ; outil d'atelier | la preuve est relue par Lean ; le lien avec le code Rust n'est que testé |

## Phase 8 — Bibliothèque, tâches et paquets

Livrable : des paquets utilisables par des développeurs extérieurs, et des tâches qu'on peut arrêter. Les paquets
viennent du premier texte.

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Bibliothèque standard | partiel | 336 fonctions ; [STDLIB.md](docs/STDLIB.md) | chaque exemple de l'aide est lancé |
| Collections | existe | listes, fiches, dictionnaires, ensembles ; pas de version compacte pour les nombres, sauf dans quelques fonctions | `bench/` |
| Async/Await | existe | [ASYNC.md](docs/runtime/ASYNC.md) ; 2 à 8 fils qui calculent, 64 en tout | `tests/tasks.rs` |
| Annulation, délai, première réponse | existe | `cancel`, `await_for`, `await_first` ; une tâche qui attend laisse son cœur aux autres | `tests/tasks.rs` : une tâche arrêtée arrête celles qu'elle a lancées, et le programme qu'elle attend |
| Canaux | existe | `channel`, `send`, `receive`, `close` ; une attente que rien ne peut finir est une erreur | `tests/tasks.rs` |
| Erreurs | partiel | typées (`Result(Text Erreur)`, `map_err`) ; pas de chaîne de causes toute faite | |
| Cryptographie | écarté dans le langage | rien au-delà des sommes de contrôle : des bibliothèques auditées, ou pas de fonction. La signature des paquets prend la bibliothèque `ed25519-compact` | |
| Gestionnaire de paquets | existe | `new`, `add`, `install`, `update`, `search`, `info`, `publish`, `yank`, `login` ; `rythme.lock` ; registres privés | `tests/projects.rs`, `tests/registry.rs` |
| Registre public | à faire | le serveur existe (`registry/`), avec ses tests ; **aucun n'est ouvert** | |
| Publication sûre | existe | jeton, HTTPS, empreintes, et depuis la 5.11 la signature de l'auteur | `tests/registry.rs` |
| Audit, SBOM | existe | depuis la 5.9 : [SECURITY.md](docs/SECURITY.md) | `weekly.yml`, `packaging/sbom.py` |
| Signatures | partiel | les paquets, depuis la 5.11 : la clé reste chez l'auteur ; pas encore les programmes `rythme` publiés | `tests/registry.rs`, `src/signing.rs` |
| Intégration PAQUETS facultative | à faire | à garder facultative : Rythme n'en dépend pas | |

## Phase 9 — Plateformes

Livrable : Rythme sur six plateformes. Détails : [PLATFORMS.md](docs/PLATFORMS.md).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Linux et macOS (x86-64 et ARM64), Windows x86-64 | existe | la VM ; Linux ARM64 et macOS Intel testés depuis la 5.1 | la CI, à chaque changement |
| Navigateur | existe | la VM en WebAssembly, pour le playground ; depuis la 5.10, la suite de référence y est lancée | `tests/browser/compare.mjs`, dans la CI : 739 programmes sur 781 donnent la même chose, les autres demandent ce qu'une page n'a pas |
| WASI | existe | depuis la 5.10 : `rythme.wasm`, et `rythme build --for wasm` ; ni réseau, ni fils | `tests/wasi/compare.mjs`, dans la CI |
| Windows ARM64 | existe | depuis la 5.10, avec la VM ; en code machine depuis la 5.11 | la CI, à chaque changement |
| iOS, Android, Swift, Kotlin | existe | depuis la 5.8 : une bibliothèque à mettre dans une application ([embed.fr.md](docs/embed.fr.md)) ; la VM, sans JIT | la CI, sur un Android émulé et un iPhone simulé ; reste un vrai appareil de chaque, pour la vitesse et la mise en veille |
| RISC-V | à faire | expérimental dans le texte ; après tout le reste | |

## Phase 10 — Qualité et vitesse

Livrable : un rapport public. Détails : [TESTING.md](docs/TESTING.md), [BENCHMARKS.md](docs/BENCHMARKS.md).

| Livrable | État | Aujourd'hui | Comment le vérifier |
|---|---|---|---|
| Programmes au hasard | existe | à chaque test, avec une graine fixe ; et 320 000 programmes chaque semaine, avec une graine nouvelle, depuis la 5.9 | `.github/workflows/weekly.yml` |
| Conformité | existe | la suite de la phase 0 ; une ligne de plus par façon d'exécuter | |
| Mesures face à d'autres langages | partiel | Rust, C et Go, 5 programmes : la VM est 4 à 20 fois plus lente que Rust, le code machine a le même temps ou jusqu'à 1,7 fois | `bench/lab/lab.py` |
| Mesures face à Blood | à faire | possible depuis la 5.6 : le code machine sait lancer le laboratoire | la même ligne du même tableau |
| Rien ne ralentit sans qu'on le sache | existe | la CI échoue si un programme de `bench/` demande 5 % d'instructions de plus que la version publiée | `bench/instructions.sh` |
| Profileur | existe | `rythme profile` : appels comptés, temps par fonction et par ligne ; ne suit pas les tâches | `tests/machine.rs` : même affichage qu'avec `run`, sur des exemples |
| Mesurer un programme | existe | `rythme bench`, depuis la 5.9 : la médiane, l'intervalle, et une différence seulement quand elle est nette | `tests/machine.rs` |
| Audit des dépendances | existe | chaque semaine et à chaque changement, depuis la 5.9 | `.github/workflows/weekly.yml` |
| Audit de sécurité externe | à faire | l'audit interne de `--sandbox` est fait | un rapport écrit par d'autres |

## Phase 11 — Stabilisation

La 5.0 fige ce qu'elle apporte : la [promesse de stabilité](README.fr.md#promesse-de-stabilité) vaut maintenant pour toutes
les versions 5.x. Reste à faire : la description du langage écrite comme une norme. Depuis la 5.9, la construction de `rythme`
lui-même peut être refaite à l'identique sous Linux ([comment](packaging/README.md#refaire-les-mêmes-fichiers)).

## À part — Studio et IA

Du premier texte ; le second n'en parle pas. **Après le compilateur et la compatibilité**, sans bloquer la suite.

| Livrable | État | Aujourd'hui |
|---|---|---|
| IDE officiel | à faire | extensions VS Code et Zed, réglages pour Neovim, Helix, Emacs ; `rythme lsp` et `rythme dap` font le travail qu'un Studio réutilisera |
| Débogueur graphique | partiel | dans VS Code, par `rythme dap` |
| Voir la HIR et la MIR, effets et contrats dans l'éditeur | à faire | |
| Rythme Flow | partiel | `rythme steps` montre le calcul pas à pas, en texte |
| Assistant IA | partiel | `rythme mcp` donne les outils à un assistant ; aucun n'est intégré |
| Génération des tests | à faire | `check_all` produit des valeurs, pas des tests |
| Playground, documentation interactive | partiel | étapes, tests, partage, hors ligne, téléphone ; `rythme learn`, 36 exercices |

## Ce que tient la 5.0

La section 16 du premier texte et la 14 du second, réunies. **Tenu** : la vérification est automatique, et refaite sur la
version publiée. Tout le reste passe dans des versions 5.x, avec ce qui manque.

| Domaine | Critère | En 5.0 | Il manque |
|---|---|---|---|
| Compatibilité | Projets 4.x préservés | **tenu** : 736 programmes, 7 projets et le web, face à la 4.0.2 et à chaque version publiée depuis | |
| VM | Sémantique de référence | **tenu** : une seule façon d'exécuter, et `rythme build` donne les mêmes résultats | les instructions tirées de la MIR |
| Types | Vérification cohérente | **tenu** : aucun faux positif sur les programmes de référence | traits |
| Preuves | Statuts bien distingués | **tenu** : un test par mot, et des programmes au hasard contre les fausses preuves | solveur, textes (listes : fait en 5.1) |
| Bureau | Linux, Windows, macOS | partiel : 3 cibles testées sur 5 publiées | rien : les 5 sont testées depuis la 5.1 |
| Mémoire | Propriétés de sécurité établies | partiel : Miri passe sur la VM, lancé à la main | dans la CI depuis la 5.1 ; Miri sur le reste |
| Documentation | Référence complète | partiel : manuel en 2 langues, aide et messages en 8 | le manuel en 8 langues |
| Langage | Spécification publiée | existe : [SPECIFICATION.md](docs/language/SPECIFICATION.md), chaque règle lancée par les tests | rien |
| Sécurité | Audit et sandbox | partiel : audit interne, un test par fonction refusée | un audit externe |
| Hasard | Aucun plantage inexpliqué | partiel : à chaque passage des tests, avec des graines fixes | de longues recherches régulières : faites en 5.9 |
| WASM | Playground et runtime | existe : playground et site, WASI depuis la 5.10 ; la suite de référence passe dans les deux | rien |
| Tests | Matrice CI validée | partiel : 3 lignes sur 9 | les autres systèmes |
| IA | MCP et assistant facultatif | partiel : `rythme mcp` ; tout marche sans IA | l'assistant |
| Natif | Compilation AOT sur toutes les cibles annoncées | **pas en 5.0** ; fait en 5.6 pour Linux et macOS | [ce qu'il refuse](docs/architecture/NATIVE.md#ce-qui-est-refusé) |
| Optimisations | Gains mesurés | **pas en 5.0** : la même vitesse que la 4.1 | la MIR branchée |
| Async | Concurrence structurée | **pas en 5.0** | annulation et délai : faits en 5.1 ; canaux : faits en 5.2 ; lier une tâche à sa fonction |
| Paquets | Registre sûr | **pas en 5.0** : le serveur est prêt, pas ouvert | registre ouvert, signatures |
| Mobile | SDK iOS et Android | **pas en 5.0** | tout |
| IDE | Studio opérationnel | **pas en 5.0** : les services existent | l'application |

## Les commandes

Des 21 commandes de la section 11 du premier texte, **9 existent** : `run`, `check`, `build`, `test`, `fmt`, `debug`,
`publish`, `doc`, `mcp`. Rythme en a 23 autres (`fix`, `steps`, `learn`, `exercise`, `lsp`...), à garder.

| Commande demandée | Recommandation |
|---|---|
| `migrate` | à ajouter quand elle fait vraiment quelque chose : la 5.x n'enlève rien, il n'y a donc rien à migrer (`profile` : fait en 5.3 ; `bench` : en 5.9 ; `audit` et `targets` : en 5.11) |
| `verify` | les contrats d'un programme, comme dans le second texte (phase 7). La vérification des signatures des paquets, que le premier texte mettait là, est dans `install` et `audit` |
| `compile` | non : ce serait un deuxième nom pour `build` |
| `lint` | non : `check` donne déjà les avertissements ; plutôt une option de `check` |
| `package`, `registry` | non : `add`, `install`, `search`, `publish` et les autres font déjà ce travail, et la 4.x promet de les garder |
| `studio`, `playground` | avec le Studio |

## Les prochains pas

1. Tirer de `crates/rythme-ir` les instructions de la VM (phase 3).
2. Une boucle dont rien ne borne les nombres, sans quitter les registres ; les textes et les dictionnaires plus rapides : fait en 5.11, avec le code
   machine sous Windows ARM64.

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
- [x] **Messages in German, Portuguese and Chinese.** `macros/i18n/de.rs`,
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
  instructions (`crates/rythme-vm/src/vm/`), with instructions of their own for the common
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
