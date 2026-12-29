# La compatibilité : `rythme-compat`

Un programme qui marche avec Rythme 4.0 marche de la même façon avec toutes les versions 4.x, et avec la
5.0. Ce document dit ce qui est comparé, ce qui a le droit de changer, et quoi
faire quand quelque chose change.

État : **existe**. La suite est dans `tests/compat.rs` et `tests/compat/`. Elle répond aux points 10.2 et
10.3 du [cahier des charges](RYTHME_5_SPEC.md) ; ce qui manque encore est dit [à la fin](#ce-que-la-suite-ne-regarde-pas).

Deux mots reviennent partout :

- la **référence** : ce que donne le programme publié 4.0.2, enregistré une fois dans des fichiers ;
- une **régression** : quelque chose qui marchait et qui ne marche plus.

## En bref

```sh
cargo test --release --test compat                                   # comparer ce code à la référence
RYTHME_COMPAT_ONLY=language/ cargo test --release --test compat       # seulement une partie
RYTHME_COMPAT_PROGRAM=chemin/rythme cargo test --release --test compat   # comparer un autre programme
RYTHME_COMPAT_ACCEPT="4.1: pourquoi" cargo test --release --test compat  # accepter un changement voulu
tests/compat/record.sh chemin/du/rythme/de/reference                  # enregistrer la référence
```

La comparaison prend de 5 à 10 secondes avec le programme optimisé, et 10 secondes avec le programme de
développement (`cargo test`, sans `--release`), une fois Rythme compilé. Mesuré sous Linux, sur
[cette machine](../bench/reference-4.0.2.md#la-machine). Sous Windows et macOS, la durée n'est pas
mesurée : l'intégration continue la donnera au premier envoi.

## Ce que promet Rythme 4.x

La promesse est écrite dans le [README](../README.fr.md#promesse-de-stabilité). La suite la transforme en
comparaisons :

| Ce qui est promis | Ce que la suite compare |
|---|---|
| la même sortie | la sortie standard, au caractère près |
| le même code de sortie | le nombre que `rythme` rend au système |
| les codes `E003`, `W004`... gardent leur sens | chaque code encore donné par la 4.0.2 (tous sauf E012), et la **place** (fichier, ligne, colonne) de chaque message |
| les fonctions intégrées restent | le nom de chacune des 319, et le nombre de valeurs qu'elle accepte |
| les mots-clés, commandes et options restent | leur liste, avec les noms français des commandes |
| `rythme.toml` et `rythme.lock` restent lisibles | des projets entiers, installés, lancés et construits |
| aucun mot ne devient un mot-clé | 54 mots que d'autres langages réservent, employés ici comme noms |

## Ce qui n'est pas comparé, ou peut différer

| Quoi | Pourquoi | Ce que fait la suite |
|---|---|---|
| les mots des messages, des conseils et de l'aide | la 4.x peut les améliorer | elle ne garde que le code et la place |
| la vitesse et la mémoire | elles peuvent changer | elles ont [leur document](../bench/reference-4.0.2.md) |
| l'horloge, `uuid`, le hasard sans graine | différents à chaque fois | les programmes montrent ce qui reste vrai (`d.year >= 2024`), jamais la valeur |
| le hasard **avec** une graine | la promesse ne vaut que pour une version | comparé quand même : on veut le savoir. Un changement voulu s'accepte |
| l'ordre des tâches qui tournent en même temps | il dépend de la machine | les programmes affichent les résultats, dans l'ordre où ils les attendent |
| les derniers chiffres des nombres à virgule | `sin` ou `exp` viennent du système | exact sur le système de la référence (Linux x86_64) ; ailleurs, un écart d'un pour mille milliards (1e-12) est accepté, dans les nombres d'au moins 14 caractères |
| les chemins de fichiers | `/` ou `\` | ramenés à `/` ; le dossier temporaire devient `<DIR>` |
| les fins de ligne | Windows en écrit d'autres | ramenées à une seule forme |
| les messages du système (« fichier absent ») | chaque système a les siens | les programmes disent `is_err(...)`, pas le texte |

Deux endroits sont volontairement **plus stricts** que la promesse, pour ne rien laisser passer sans qu'on
le voie : un avertissement nouveau, et une autre mise en forme par `rythme fmt`, sont signalés comme des
différences. Tous deux sont permis : il suffit de les accepter en disant pourquoi.

## Ce que contient la suite

740 programmes, 7 projets et le web, soit 2 654 résultats enregistrés.

| Dossier de `tests/compat/programs/` | Programmes | Ce qu'ils couvrent |
|---|---|---|
| `builtins/` | 319 | un par fonction intégrée : l'exemple de sa documentation |
| `manual/` | 111 | les exemples du manuel, erreurs comprises |
| `errors/` | 108 | chaque code d'erreur et d'avertissement, souvent sous plusieurs formes |
| `exercises/`, `exercices/` | 72 | les solutions des 36 exercices, avec leurs tests, en anglais et en français |
| `language/` | 41 | chaque construction du manuel : nombres, textes, motifs, boucles, types, tâches... |
| `since-4.1/` | 10 | ce qu'a apporté la 4.1, comparé à la 4.1.0, et les mots des promesses employés comme noms |
| `since-5.0/` à `since-5.4/` | 22 | ce qu'a apporté chaque version 5.x ou ce que la suivante a rendu plus rapide, comparé à la version publiée du même numéro |
| `examples/` | 38 | tous les exemples de Rythme 4.0.2 |
| `library/` | 14 | les cas limites des fonctions : listes vides, accents, mauvais nombre ou mauvaise sorte de valeurs |
| `real/` | 5 | des programmes complets : calculatrice, comptes bancaires, jeu de la vie, ventes, outils de texte |

Chaque programme est lancé, puis passe par `check`, `fmt` (deux fois : la seconde ne doit rien changer),
et, quand il y a de quoi, par `test`, `doc` et `fix`.

Les **projets** (`tests/compat/scenarios/`) sont des dossiers avec une liste de commandes, `steps.txt` :

- `modules` : les fichiers entre eux (`use`), et leurs erreurs ;
- `project`, `manifests` : `rythme new`, `rythme.toml`, `rythme.lock`, et leurs erreurs ;
- `packages-folder`, `packages-git`, `package-index` : les paquets d'un dossier, d'un dépôt git et d'un
  index, tous sur la machine : rien n'est pris sur le réseau ;
- `commands` : les façons de lancer un programme, `fmt`, `fix`, `test`, `doc`, et les codes de sortie.

Le **web** (`tests/compat/web/`) : `serve` reçoit de vraies demandes, et `http_get`, `http_post` et `read`
parlent à un petit serveur du test, toujours sur `127.0.0.1`. Cette seconde partie demande `curl`, comme
Rythme lui-même ; sans lui, elle est sautée et le test le dit.

Ces fichiers sont **figés** : ce sont des copies. Changer un exemple du manuel ne change pas la suite.

## Quand une différence apparaît

Le test montre la référence et le résultat d'aujourd'hui :

```
manual/04-02-4.ry (run):
    reference exit 1
    reference error E001 04-02-4.ry:2:1
    now       exit 0
```

Une seule question : la promesse permet-elle ce changement ?

- **Non** : c'est une régression. On corrige Rythme, jamais la référence.
- **Oui** : on l'écrit dans `tests/compat/accepted.txt`, avec la version et la raison.

La commande avec `RYTHME_COMPAT_ACCEPT` écrit les différences à la fin de ce fichier. **Relisez-les une par
une** : elle prend tout ce qui diffère, y compris une vraie régression. Une ligne acceptée est exacte : si le
résultat change encore, le test le dit. Si le résultat redevient celui de la référence, il demande de
retirer la ligne.

La référence, elle, reste celle de la 4.0.2 pendant toute la 4.x. La refaire à chaque version effacerait
la mémoire des changements.

## La 4.1

La 4.1 publiée a été comparée à la 4.0.2 : **11 résultats** diffèrent, tous voulus, avec leur raison dans
`tests/compat/accepted.txt` :

- `xs[0] = 9` était une erreur, c'est maintenant permis. Un programme refusé ne marchait pas ;
- un programme qui a déjà une fonction `run`, `ask` ou `copy_file` reçoit l'avertissement W003. Il **donne le
  même résultat** : son nom passe avant celui du langage ;
- un message et un test, comptés deux fois quand un fichier était utilisé deux fois, le sont une fois.

## Plusieurs façons d'exécuter un programme

Le cahier des charges (10.3) demande de lancer un même programme par trois chemins : interpréteur, machine
virtuelle et code natif. Il y en a **deux** : la machine virtuelle (`crates/rythme-vm/src/vm/`), la référence, et le code machine
de `rythme build --native`.
L'ancien interpréteur, qui suivait l'arbre du programme, n'existe plus.

La suite est prête pour la suite. La table `ENGINES` de `tests/compat.rs` donne les façons de lancer un
programme :

| Nom | Comment | État |
|---|---|---|
| `vm` | `rythme run programme.ry` | existe, c'est la référence |
| `built` | le programme fait par `rythme build` | existe ; c'est la même machine virtuelle dans un autre fichier |
| code natif | les mêmes programmes, comparés à `vm` par `crates/rythme-native/tests/compare.rs` | existe : 652 pareils, 23 refusés ([NATIVE.md](architecture/NATIVE.md#ce-qui-est-refusé)) |
| nouvelle machine virtuelle | une ligne de plus dans la table | à faire, avec elle |

Chaque façon doit donner la même sortie, le même code et les mêmes erreurs que la première. Une ligne dit
aussi quels dossiers elle sait déjà lancer.

`built` n'affiche pas les avertissements, que son auteur a déjà vus : c'est la seule différence admise.

## Ajouter un programme

1. Écrire `tests/compat/programs/<dossier>/<nom>.ry`. Le dossier est déjà connu, ou il est nouveau.
2. S'il lui faut des arguments ou une entrée, une ligne dans `tests/compat/cases.txt`.
3. Enregistrer avec le programme de **référence**, pas avec celui qu'on vient de compiler :
   `tests/compat/record.sh chemin/rythme-4.0.2`.
4. Relire ce qui a été ajouté dans `tests/compat/recorded/` : c'est ce qu'on promet.

L'enregistrement lance tout deux fois, et refuse un résultat qui change d'une fois à l'autre.

Une fonction nouvelle de la 4.1 ne peut pas s'enregistrer avec la 4.0.2 : ses tests vont avec les autres
tests de Rythme. Il reste à [choisir](#ce-quil-reste-à-décider) où mettre les siens.

`tests/compat/extract.py` a fait les premiers fichiers, à partir des exemples, des exercices, du manuel et
de l'aide. Il n'écrase jamais un fichier : il ne sert plus qu'à voir d'où ils viennent.

## La suite voit-elle vraiment les différences ?

Elle a été essayée avec des programmes déjà publiés :

| Programme | Différences avec la 4.0.2 |
|---|---|
| 4.0.1 | aucune |
| 4.0.0 | une : `rythme publish --dry-run` sans registre réussissait |
| 2.2.0 | plus de 200, et des mots-clés, codes et commandes absents |

## Ce que l'enregistrement a montré

Des défauts de la 4.0.2, enregistrés tels quels. Les corriger ne rompt pas la promesse : c'est « la sortie
d'un programme qui dépendait d'un bogue », ou un message en trop.

- Le cahier des charges, le README et le manuel parlent de **328 fonctions** : il y en a **319**
  ([détail](STDLIB.md#les-vrais-nombres)).
- `rythme install --help` est une erreur (code de sortie 2) : toutes les autres commandes ont leur aide.
- `rythme check DOSSIER` répète le message d'un fichier autant de fois que d'autres fichiers l'utilisent
  (`scenarios/modules`, étape 7).
- `rythme test` compte deux fois le test d'un fichier utilisé sous deux noms
  (`scenarios/project`, étape 21).

Et un piège pour la 5. Le cahier des charges montre des mots nouveaux comme `trait`. En 4.0, `trait`,
`package`, `module`, `native` ou `task` sont des **noms permis** : en faire des mots-clés casserait les
programmes qui les emploient. La suite le garde (`language/06-free-words.ry`).

## Ce que la suite ne regarde pas

- Ce qui dialogue : `repl`, `learn`, `debug`, et les serveurs pour éditeurs et assistants (`lsp`, `dap`,
  `mcp`). D'autres tests s'en chargent ([TESTING.md](TESTING.md)).
- Le contenu des pages HTML de `rythme doc`, les fenêtres et les images : leurs tests sont à part.
- Un vrai registre de paquets (`publish`, `yank`) : seules les erreurs sans registre sont comparées ;
  `tests/registry.rs` teste le reste.
- `rythme upgrade` et les installeurs : ils touchent à la machine.
- La vitesse.
- Les textes affichés dans les autres langues : tout est lancé en anglais ; `tests/i18n.rs` vérifie les
  traductions.
- Windows et macOS : la CI y lance la suite à chaque envoi, et elle passe. La durée n'y a pas été mesurée.
- Linux ARM64, macOS Intel, WebAssembly, iOS, Android : [PLATFORMS.md](PLATFORMS.md).

## Ce qui a été décidé

- **Les mots nouveaux de la 5** (`requires`, `ensures`, `invariant`, `where`) n'ont un sens spécial qu'à leur place ; partout
  ailleurs, ce sont des noms.
- **La référence de la 4.1** est un second enregistrement, avec ses propres programmes : `programs/since-4.1/` et
  `recorded/since-4.1.txt`, écrits par le programme 4.1.0 publié. La 4.0.2 reste la mémoire de la promesse.
