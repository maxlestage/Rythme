# La bibliothèque standard : aujourd'hui, et vers Rythme 5

État mesuré sur Rythme 4.0.2. La cible est la section 6 du
[cahier des charges](RYTHME_5_SPEC.md#6-bibliothèque-standard-ultimate). La liste complète, avec un
exemple par fonction : `rythme help builtins`. La comparaison avec Ruby, Python et Elixir :
[stdlib-audit.md](stdlib-audit.md).

## Les vrais nombres

| | Cahier des charges | Mesuré | Comment |
|---|---|---|---|
| Fonctions intégrées | 328 | **319** | `rythme version --verbose`, et la table `BUILTINS` de `crates/rythme-vm/src/builtins.rs` |
| Mots-clés | 18 | **18** | `KEYWORDS` de `crates/rythme-syntax/src/lexer.rs` |
| Mots réservés pour aider (`let`, `class`...) | — | 20 | `RESERVED` de `crates/rythme-syntax/src/lexer.rs` |
| Langues des messages | 8 | **8** (en, fr, es, de, pt, zh, it, ja) | `LANGUAGES` de `crates/rythme-base/src/lang.rs` |
| Commandes | — | 32 | `COMMANDS` de `src/cli.rs` |

**328 est l'ancien nombre**, juste avant Rythme 2.0. La 2.0 a retiré 9 fonctions qui faisaient double
emploi (`has`, `rest`, `is_zero`, `sort_desc`...) : 328 − 9 = 319. Le vieux nombre est resté écrit dans
`README.md`, `docs/reference.md`, `docs/reference.fr.md` et un commentaire de `crates/rythme-vm/src/builtins.rs`, et le
cahier des charges l'a repris. La promesse « aucune fonction ne disparaît » porte donc sur **319**
fonctions. À corriger dans ces quatre fichiers, avec un test qui compare le nombre écrit à la table.

`async`, `await`, `unless` et `in` ont une page d'aide, mais ne sont pas des mots-clés : un programme
peut encore s'en servir comme noms.

## Ce qui existe, par famille

Aujourd'hui, toutes les fonctions sont disponibles partout, sans `use`. Elles sont rangées en 14
catégories, qui servent à l'aide seulement (`rythme help --format json`) :

| Catégorie | Nombre | Catégorie | Nombre |
|---|---|---|---|
| Bases | 23 | Fichiers | 11 |
| Nombres | 37 | Dates | 14 |
| Texte | 59 | Tests de propriétés | 9 |
| Listes | 63 | Apprentissage automatique | 32 |
| Enregistrements | 14 | Web | 11 |
| Dictionnaires et ensembles | 8 | Terminal | 9 |
| Option et Result | 12 | Fenêtres | 17 |

Face aux modules demandés :

| Domaine demandé | État | Ce qui existe | Ce qui manque |
|---|---|---|---|
| Fondamentaux | existe | `type_of`, `inspect`, `unwrap_or`, `and_then`, `map_err`, `all_ok`... | |
| Collections | partiel | listes, dictionnaires, ensembles | file d'attente et tas (`queue`, `heap`) |
| Texte | existe | 59 fonctions, expressions régulières et Base64 comprises | normalisation Unicode, autres encodages que l'UTF-8 |
| Mathématiques | partiel | entiers sans limite, statistiques, algèbre simple | décimal exact (argent) |
| Système | partiel | fichiers, chemins, `env`, `options` | rien d'urgent : la 4.1 lance d'autres programmes (`run`, `ask`) |
| Réseau | partiel | `http_get`, `http_post`, `http_request` (4.1), `serve` (une requête à la fois) | WebSocket, DNS, connexions brutes |
| Données | partiel | JSON, CSV | XML, TOML, YAML |
| Cryptographie | partiel | `sha256` | signature, chiffrement, mots de passe |
| Dates | partiel | ISO 8601, décalage local | fuseaux nommés (`Europe/Paris`) |
| Concurrence | partiel | `async fn`, `await`, `await_all`, `await_for`, `await_first`, `cancel`, `channel`, `send`, `receive`, `close` | voir [ASYNC.md](runtime/ASYNC.md) |
| Base de données | à faire | rien dans Rythme ; un programme hôte écrit en Rust peut ajouter ses propres fonctions (`crates/rythme-vm/src/tasks.rs`, `on_worker_start`) | tout |
| Tests | existe | `test`, `assert_eq`, `check_all` et ses générateurs | |
| Applications | partiel | `play`, `app`, dessins et 5 éléments d'interface (texte, bouton, champ, case, liste) | vraies applications de bureau : menus, plusieurs fenêtres, accessibilité |
| IA | partiel | matrices en listes, statistiques, pentes numériques | tenseurs rapides, modèles existants |
| Compression | à faire | | tout |

## L'organisation proposée

**Un débutant doit continuer à écrire `len(xs)` sans rien importer.** Donc :

1. Les 319 noms restent disponibles sans `use`, pour toujours.
2. Une famille **nouvelle et lourde** (base de données, XML, compression, chiffrement) arrive comme un
   module : `use std/xml`, puis `xml.parse(texte)`. Cette forme existe déjà pour les fichiers et les
   paquets. Aujourd'hui `use std/xml` est une erreur (fichier introuvable, E017) : elle peut donc être
   donnée. Règle à garder : un dossier `std/` du programme passe en premier, car un programme 4.x peut
   en avoir un.
3. Une seule façon d'écrire : on n'ajoute pas `list.map(xs f)` à côté de `map(xs f)`. Les « modules »
   du cahier des charges sont, pour l'existant, un **rangement de l'aide**, pas des noms à taper.

Un module `std/` peut être écrit en Rythme quand c'est possible : il est alors vérifié, testé et lu
comme un programme ordinaire.

**Trois choix qui ont un coût :**

- *Zéro dépendance.* `AGENTS.md` interdit une nouvelle dépendance sans vraie raison. Aujourd'hui, HTTPS
  passe par le programme `curl`, et les archives par `tar`. Sur téléphone, ces programmes n'existent
  pas. Une bibliothèque TLS en Rust derrière une option de construction est à prévoir avant le mobile.
- *SQLite est écrit en C.* L'inclure contredit « 100 % Rust ». Recommandation : bases de données en
  paquets ou dans l'hôte, pas dans `rythme`.
- *Cryptographie.* Ne rien écrire soi-même au-delà des sommes de contrôle : prendre des bibliothèques
  relues, ou ne pas offrir la fonction.

## Règles de conception, et où elles en sont

| Règle (section 6) | État |
|---|---|
| APIs documentées | existe : chaque fonction a un texte en 8 langues et un exemple exécuté par les tests |
| Gestion d'erreurs uniforme | existe : `Option` si rien n'est trouvé, `Result` si le monde extérieur peut échouer, arrêt sinon |
| Types de retour cohérents | existe, connus du vérificateur (`crates/rythme-vm/src/types.rs`, `crates/rythme-vm/src/types/stdlib.rs`) |
| Multiplateforme | partiel : testé sur Linux, macOS et Windows ; un `Err` clair dans le navigateur |
| Hors ligne | existe, sauf ce qui demande le réseau |
| Dépendances optionnelles pour le lourd | partiel : seules les fenêtres (`window`) sont une option de construction |
| Conformité sur toutes les cibles | à faire : ARM64 et WebAssembly ne lancent pas la suite des tests ([PLATFORMS.md](PLATFORMS.md)) |

## Le plus petit pas

1. **Fait en 4.1** : corriger 328, et ajouter le test du nombre.
2. Dans l'aide, dire pour chaque fonction ce qu'elle touche : rien, fichiers, réseau, clavier, fenêtre.
   Le code le sait déjà presque (`Outside` dans `crates/rythme-vm/src/builtins.rs`) ; [SECURITY.md](SECURITY.md) en a
   besoin pour les permissions.
3. Un premier module `std/`, petit et écrit en Rythme (une file d'attente, par exemple), pour éprouver
   le chemin `use std/...`, l'éditeur, `rythme build` et le navigateur avant les gros modules.

## Ce qu'a apporté la 4.1

Dix fonctions : `run`, `ask`, `copy_file`, `move_file`, `find_files`, `read_bytes`, `write_bytes`,
`current_folder`, `temp_folder`, `http_request`. Il y en avait donc 329.
`ask` était l'ancien nom de `input`, retiré en 2.0 : il a maintenant son nouveau sens.

## Ce qu'apporte la 5.1

Trois fonctions pour les tâches : `await_for`, `await_first`, `cancel`. Il y en avait donc 332.

## Ce qu'apporte la 5.2

Quatre fonctions pour les canaux entre les tâches : `channel`, `send`, `receive`, `close`. Il y en a donc **336** ; un test
compare ce nombre avec les textes.

## Ce qu'apporte la 5.3

Aucune fonction de plus : la 5.3 rend la VM plus rapide, et ajoute la commande `rythme profile`.

## Ce qu'apporte la 5.4

Aucune fonction de plus : la 5.4 rend les appels de fonctions plus rapides, et `rythme verify` prouve plus de choses.

## Ce qu'apporte la 5.5

Aucune fonction de plus : `rythme verify` prouve plus de choses, dans les boucles et sur les nombres à virgule.

## Ce qu'apporte la 5.6

Aucune fonction de plus : `rythme build --native` fait du code machine.

## Ce qu'apporte la 5.7

Aucune fonction de plus : `rythme build --native` marche sous Windows, et avec toutes les fonctions du langage.
