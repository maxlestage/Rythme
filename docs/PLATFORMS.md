# Les plateformes : aujourd'hui, et vers Rythme 5

État de Rythme 4.0.2, lu dans `.github/workflows/`. La cible est la section 8 du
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
| Windows ARM64 | non | non | non | l'installeur donne le programme x86_64, que Windows émule (`install.ps1`) |
| WebAssembly, navigateur | oui | partiel | oui (le site) | construit par `ci.yml` ; des programmes tournent dans un vrai Chromium (`site/tests/pwa/check.js`), mais pas la suite des tests |
| WebAssembly, WASI | non | non | non | voir plus bas |
| iOS ARM64 | non | non | non | |
| Android ARM64, ARMv7 | non | non | non | |

Les cinq programmes publiés sont donc testés à chaque changement. Les programmes exacts que `release.yml` fabrique
ne sont lancés avant la publication que pour Linux x86_64 : les autres viennent du même code, déjà testé.

**La réponse normale est la machine virtuelle.** `rythme build` fait un seul fichier à donner : une copie de `rythme` suivie du
code source (`src/standalone.rs`), pour les cinq cibles `linux-x86_64`, `linux-arm64`, `macos-arm64`, `macos-x86_64` et
`windows-x86_64`.

**Depuis la 5.6, `rythme build --native` fait du code machine** pour presque tout le langage, sur Linux et macOS, x86_64 et
ARM64 ; chaque système construit pour lui-même. Windows ne l'a pas encore. Ce qui est refusé, et la vitesse :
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
| `wasm32-wasip1` | la bibliothèque : accepté ; la commande `rythme` : 26 erreurs, car la ligne de commande est retirée | sans objet |

C'est une bonne nouvelle, et une seule : **le code Rust n'est pas l'obstacle.** « Accepté » ne veut dire
ni construit, ni testé.

## Ce qu'il manque, cible par cible

### Linux ARM64 et macOS Intel

Fait en 5.1 : la suite complète y passe à chaque envoi. Les machines Intel d'Apple sont les dernières que GitHub
propose ; quand elles disparaîtront, cette ligne redeviendra « publié, pas testé », et il faudra le dire.

### Windows ARM64

Le code est accepté. Il faut une ligne dans `release.yml`, un nom d'archive, `SYSTEMS` dans
`src/standalone.rs`, `install.ps1`, et une machine ARM64 pour les tests.

### WebAssembly : navigateur

Existe et sert au playground. Manque : lancer la suite de compatibilité avec le module lui-même, sans
navigateur (Node suffit), pour comparer chaque programme à la version Linux. Différences voulues : ni
fichiers, ni réseau, ni fils ; 600 appels imbriqués au lieu de plus de 600 000.

### WebAssembly : WASI

WASI donne à un module WebAssembly des fichiers et une horloge, hors du navigateur. Le code confond
aujourd'hui « WebAssembly » et « navigateur » : 53 endroits, dans 17 fichiers de `src/`, se décident
sur `target_arch = "wasm32"`. La ligne de commande y est retirée, et l'heure est demandée à la page (`crates/rythme-base/src/io.rs`,
`rythme_now`). **Le premier pas est de séparer les deux questions** (« suis-je dans un navigateur ? »,
« ai-je des fichiers ? »), au même endroit que les permissions de [SECURITY.md](SECURITY.md).

Version à viser : `wasm32-wasip1` d'abord, la plus répandue. Sans processus, donc sans `curl` ni `git` :
ni HTTP, ni `rythme install`. À décider par le propriétaire : passer plus tard à WASI 0.2, qui a le
réseau.

### Android

1. Fabriquer une bibliothèque (`.so`) avec le NDK, les outils C d'Android. **Possible depuis Linux.**
2. Une petite interface C, sur le modèle de celle du playground (`rythme_run`, `rythme_alloc` dans
   `playground/src/lib.rs`), puis un module Kotlin qui l'appelle (JNI).
3. Remplacer `curl` pour HTTP : ce programme n'existe pas sur téléphone.
4. Un émulateur dans la CI. **Un vrai téléphone reste nécessaire** pour la vitesse, la mémoire, la mise
   en veille.
5. Publier un APK ou un AAB demande une clé de signature, à garder par le propriétaire.

ARMv7 : recommandation de ne pas le retenir en 5.0. C'est un processeur 32 bits ancien, et une cible de
plus à tester.

### iOS

1. Une bibliothèque statique et la même interface C, puis un module Swift.
2. Le même remplacement de `curl`, et une réponse claire pour `run` : iOS interdit de lancer un autre
   programme.
3. Le cycle de vie : le système met en pause ou arrête l'application.

La machine virtuelle convient à iOS : elle interprète, elle ne fabrique pas de code pendant l'exécution
(pas de JIT). Une première version mobile est donc possible **sans** le compilateur natif. C'est plus
simple que ce que suppose le cahier des charges, qui demande l'AOT dès le départ ; recommandation :
machine virtuelle d'abord, AOT ensuite.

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

1. Tester Linux ARM64 et macOS Intel avant de les publier.
2. `cargo check` pour Android, iOS, Windows ARM64 et la bibliothèque WASI dans la CI : quelques minutes,
   et plus aucun recul silencieux.
3. `rythme targets`.
4. La suite de compatibilité dans WebAssembly, puis WASI.
5. Windows ARM64.
6. HTTP sans `curl`, derrière une option de construction.
7. Android, puis iOS, avec la machine virtuelle.
8. Le compilateur natif, cible par cible, chacune testée avant d'être annoncée.

## Ce qu'a apporté la 4.1

`run` et `ask` lancent d'autres programmes sous Linux, macOS et Windows ; dans le navigateur, ils
donnent un `Err` clair. Aucune cible nouvelle.
