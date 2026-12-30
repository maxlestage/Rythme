# Les plateformes : aujourd'hui, et vers Rythme 5

État de Rythme 5.10, lu dans `.github/workflows/`. La cible est la section 8 du
[cahier des charges](RYTHME_5_SPEC.md#8-plateformes-et-compilation-universelle).

L'**intégration continue** (CI) est ce qui construit et teste Rythme à chaque changement, sur des
machines distantes. Une **cible** est un système et un type de processeur.

Trois mots, à ne pas confondre :

- **construit** : le programme est fabriqué ;
- **testé** : la suite des tests tourne **sur** cette cible ;
- **publié** : les installeurs le proposent.

## Aujourd'hui

| Cible | Construit | Testé | Publié | Détail |
|---|---|---|---|---|
| Linux x86_64 | oui | **oui** | oui | `ci.yml` (tests, exemples) ; `release.yml` |
| Windows x86_64 | oui | **oui** | oui | `ci.yml` ; `release.yml` |
| macOS ARM64 (puces Apple) | oui | **oui** | oui | `macos-15` dans `ci.yml` ; `release.yml` |
| Linux ARM64 | oui | **oui** | oui | `ubuntu-24.04-arm` dans `ci.yml`, depuis la 5.1 ; `release.yml` le fabrique depuis x86_64 |
| macOS x86_64 (Intel) | oui | **oui** | oui | `macos-15-intel` dans `ci.yml`, depuis la 5.1 ; `release.yml` |
| Windows ARM64 | oui | **oui** | oui | `windows-11-arm` dans `ci.yml`, depuis la 5.10 ; `release.yml` le fabrique depuis x86_64 ; pas encore de `--native` |
| WebAssembly, navigateur | oui | **oui** | oui (le site) | construit par `ci.yml` ; il y compare chaque programme de référence avec Linux, dans le module du playground, et des programmes tournent dans un vrai Chromium (`site/tests/pwa/check.js`) |
| WebAssembly, WASI | oui | **oui** | oui | `rythme.wasm`, et `rythme build --for wasm`, depuis la 5.10 ; `ci.yml` y compare chaque programme de référence avec Linux |
| Android ARM64, x86_64 | oui | **oui**, x86_64 | oui | une bibliothèque pour une application, depuis la 5.8 ([embed.fr.md](embed.fr.md)) ; `ci.yml` l'essaie sur un Android émulé |
| iOS et macOS, en Swift | oui | **oui**, simulateur | oui | la même bibliothèque ; `ci.yml` l'essaie sur le Mac et sur un iPhone simulé |
| Android ARMv7 | non | non | non | un processeur 32 bits ancien |

Les sept programmes publiés sont donc testés à chaque changement. Les programmes exacts que `release.yml` fabrique
ne sont lancés avant la publication que pour Linux x86_64 : les autres viennent du même code, déjà testé.

**La réponse normale est la machine virtuelle.** `rythme build` fait un seul fichier à donner : une copie de `rythme` suivie du
code source (`src/standalone.rs`), pour les cinq cibles `linux-x86_64`, `linux-arm64`, `macos-arm64`, `macos-x86_64` et
`windows-x86_64`.

**Depuis la 5.6, `rythme build --native` fait du code machine**, sur Linux et macOS, x86_64 et ARM64, et depuis la 5.7 sur Windows
x86_64, pour tout le langage ; chaque système construit pour lui-même. Comment, et la vitesse :
[NATIVE.md](architecture/NATIVE.md).

## Un essai : le code accepte-t-il les cibles manquantes ?

`cargo check` vérifie tout le code Rust pour une cible, sans fabriquer ni lancer le programme. Lancé
depuis Linux avec Rust 1.97 :

| Cible | Sans les fenêtres (`--no-default-features`) | Avec les fenêtres |
|---|---|---|
| `aarch64-pc-windows-msvc` | accepté | accepté |
| `aarch64-unknown-linux-gnu` | accepté | demande un compilateur C pour cette cible |
| `aarch64-apple-darwin` | accepté | demande un compilateur C pour cette cible |
| `aarch64-linux-android`, `armv7-linux-androideabi` | accepté | demande un compilateur C pour cette cible |
| `aarch64-apple-ios` | accepté | refusé : la bibliothèque de fenêtres `minifb` prend iOS pour un Linux |
| `wasm32-wasip1` | accepté depuis la 5.10 (26 erreurs avant : la ligne de commande était retirée) | sans objet |

C'est une bonne nouvelle, et une seule : **le code Rust n'est pas l'obstacle.** « Accepté » ne veut dire
ni construit, ni testé.

## Ce qu'il manque, cible par cible

### Linux ARM64 et macOS Intel

Fait en 5.1 : la suite complète y passe à chaque envoi. Les machines Intel d'Apple sont les dernières que GitHub
propose ; quand elles disparaîtront, cette ligne redeviendra « publié, pas testé », et il faudra le dire.

### Windows ARM64

Fait en 5.10, avec la machine virtuelle. Il manque le code machine (`--native`) : le compilateur sait déjà écrire pour ARM64, mais
les règles d'appel de Windows et ses fichiers objets sur ce processeur sont à essayer.

### WebAssembly : navigateur

Fait en 5.10 : `tests/browser/compare.mjs` lance chaque programme de référence dans le module du playground, avec Node, comme le
fait la page, et le compare à la version Linux. 739 programmes sur 781 donnent la même chose. Les 42 autres demandent ce qu'une page
n'a pas (fichiers, réseau, fenêtre, clavier, plus de 600 appels) ; ils sont écrits un par un, avec la raison, dans
`tests/browser/different.txt`.

### WebAssembly : WASI

Fait en 5.10, pour `wasm32-wasip1`, la version la plus répandue. Dans le code, deux questions sont maintenant séparées :
`target_os = "unknown"` veut dire « dans un navigateur », `target_arch = "wasm32"` veut dire « ni fils, ni autres programmes ».

- `tests/wasi/compare.mjs` lance les 781 programmes de référence avec Linux et avec `rythme.wasm` : 774 donnent la même chose, et
  `tests/wasi/different.txt` dit pourquoi pour les 7 autres (le réseau, un autre programme, les fils).
- Un programme fait par `rythme build --for wasm` est une copie de `rythme.wasm` avec les fichiers Rythme dans sa mémoire
  (`src/standalone/wasm.rs`) : un module ne peut pas lire son propre fichier.
- La pile : wasmtime en donne 512 Ko. Les appels du programme n'en prennent pas ; ceux que fait le langage (`map`...) s'y emboîtent
  environ 200 fois, puis donnent l'erreur E014.
- Node 22 s'arrête parfois tout seul quand un module a beaucoup de mémoire : c'est un défaut de Node, que
  `--no-turbo-fast-api-calls` évite. wasmtime ne l'a pas.

Il manque les fils (une tâche va jusqu'au bout quand on l'appelle) et le réseau, que WASI 0.2 donne.

### Android et iOS

Fait en 5.8, avec la machine virtuelle : `embed/` est une bibliothèque à mettre dans une application, avec une interface C
(`embed/include/rythme.h`), un module pour Java et Kotlin (`embed/android/`) et un paquet Swift (`embed/swift/`). Comment s'en
servir : [embed.fr.md](embed.fr.md). `embed/build.sh android` marche depuis Linux ; `embed/build.sh ios` demande un Mac.

Il manque :

1. **Un vrai téléphone** de chaque sorte, pour la vitesse, la mémoire, la mise en veille : la CI n'a qu'un Android émulé et un
   iPhone simulé.
2. Le réseau : `http_get` passe par `curl`, qui n'existe pas sur téléphone. En attendant, l'application demande au réseau, et
   donne le texte à Rythme.
3. Les fenêtres : `play` et `app` ne dessinent pas encore dans une application.
4. Des applications toutes faites, publiées dans les magasins : cela demande les comptes et les clés du propriétaire.

La machine virtuelle convient à iOS : elle interprète, elle ne fabrique pas de code pendant l'exécution (pas de JIT).

## Ce qu'on ne peut pas faire sans Apple, ou sans appareil

| Action | Depuis Linux | Ce qu'il faut |
|---|---|---|
| Vérifier le code Rust pour macOS et iOS | oui (fait ci-dessus) | rien |
| Fabriquer un programme macOS | non, pas proprement : il faut le SDK d'Apple | un Mac et les outils Apple ; la CI l'a déjà |
| Signer et faire approuver un programme macOS (*notarisation*) | non | un compte développeur Apple payant, un certificat |
| Fabriquer une application iOS, la lancer dans le simulateur | non | un Mac avec Xcode ; une machine macOS de la CI suffit |
| Installer sur un iPhone, publier sur l'App Store | non | le compte payant, un certificat, un appareil |
| Mesurer la vitesse et la batterie sur téléphone | non | de vrais appareils |

Aujourd'hui, les programmes macOS et Windows publiés ne sont **pas signés** par un compte de
développeur : les workflows ne contiennent aucun certificat. Quand `rythme build` fait un programme
macOS depuis un autre système, il peut falloir une signature locale sur le Mac
(`codesign --force -s -`), comme le dit son aide.

## La commande

Le cahier des charges écrit `rythme build --target linux-x86_64`. **L'option existe déjà sous un autre
nom : `--for`.** Une seule façon d'écrire chaque chose : garder `--for` (la 4.x promet qu'elle marche),
et faire répondre à `--target` « écrivez `--for` ». `--backend native` s'écrit **`--native`**, depuis la 5.6 : un
seul mot, et rien à choisir d'autre.

`rythme targets` peut arriver dès la 4.x : une liste des cibles avec leur état réel (« prête »,
« demande un téléchargement », « pas encore »). Elle doit lire la même table que `rythme build`, pour ne
jamais annoncer une cible qui ne marche pas. `rythme targets list` n'apporte rien de plus que
`rythme targets`.

## Ordre de travail

1. ~~Tester Linux ARM64 et macOS Intel~~ : fait en 5.1.
2. ~~Android, puis iOS, avec la machine virtuelle~~ : fait en 5.8.
3. ~~WASI, puis Windows ARM64~~ : fait en 5.10.
4. ~~La suite de compatibilité dans WebAssembly pour le navigateur~~ : fait en 5.10.
5. Le code machine sous Windows ARM64.
6. HTTP sans `curl`, derrière une option de construction.
7. Le compilateur natif, cible par cible, chacune testée avant d'être annoncée.

## Ce qu'a apporté la 4.1

`run` et `ask` lancent d'autres programmes sous Linux, macOS et Windows ; dans le navigateur, ils
donnent un `Err` clair. Aucune cible nouvelle.
