# Rythme

**Plus simple que Python, avec une seule façon d'écrire chaque chose : un
petit langage de programmation, avec de l'aide partout.**
Les programmes sont des fichiers qui finissent par `.ry`. L'interpréteur est écrit en Rust.

Rythme sert pour les scripts, les fichiers, les données et les outils, pas
seulement pour le web. Il travaille avec vos programmes en Python, Go, Rust ou
Shell : il les lance, leur donne des valeurs et lit leurs réponses
(`rythme help other_languages`).

*[English version →](README.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## Commencer en 1 minute

**1. Installer** (Linux et macOS) :

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Sur Windows, dans PowerShell :

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Écrire** `bonjour.ry` :

```rythme
nom = input("Votre nom ? ")                      # demande, et attend la réponse
age = int(input("Votre âge ? "))                 # `int` lit un nombre dans la réponse
print("Bonjour {nom} ! Dans 10 ans : " + (age + 10))

if age >= 18 then print("majeur")                # majeur

total = 0
for x in [1 2 3] do total += x                   # sur une ligne, une boucle se passe de `end`
print(total)                                     # 6
```

**3. Lancer** : `rythme bonjour.ry`. Si quelque chose ne va pas, l'erreur dit où, pourquoi, et comment corriger.

**4. Apprendre** : `rythme learn` est un petit cours qui corrige ce que vous tapez, `rythme help` l'aide courte, `rythme help essentials` les fonctions dont la plupart des programmes ont besoin. Rien à installer : le [playground](https://maxlestage.github.io/Rythme/fr/) lance Rythme dans votre navigateur.

**Ensuite :** [le manuel](docs/reference.fr.md) · [les exemples](examples/) · [Facile, pour le web](https://github.com/maxlestage/Facile) (`rythme install facile`)

## Pourquoi Rythme ?

```rythme
# Les fonctions sont des valeurs : on les donne à d'autres, étape après étape.
fn carre(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # garder les nombres pairs
  |> map(carre)           # mettre chacun au carré
  |> sum                  # les additionner
  |> print                # 20
```

- **Plus simple que Python.** 18 mots-clés (Python en a 35). Pas de classes,
  pas de `null`, pas d'exceptions : moins de concepts à apprendre, moins de
  bugs à traquer. Et ce qu'attend un débutant fonctionne :
  `total = total + 1` ou `total += 1` change un nom, `xs[0] = 9` une partie
  de sa valeur, `for` et `while` répètent, `break` quitte une boucle,
  `return` une fonction.
- **Une seule façon d'écrire chaque chose.** Un appel a toujours des
  parenthèses (`print("salut")`), une fonction sans nom s'écrit toujours
  `fn(x) = x * 2`, une valeur passe d'étape en étape par un enchaînement
  (`xs.filter(is_even).sum`) ou avec `|>`, une étape par
  ligne, et une boucle s'écrit `for x in xs do ... end`. Ce que vous lisez
  dans le code des autres, c'est ce que vous avez appris.
- **Facile en venant de Ruby.** Des noms en `?` pour vos propres questions
  (`fn majeur?(p) = ...`), des symboles (`:ok`), `do ... end`.
  `rythme help ruby` donne la façon Rythme d'écrire ce que vous connaissez de
  Ruby, et une habitude de Ruby (`xs.each do |x|`, `unless`, `"#{nom}"`)
  reçoit une erreur qui montre quoi écrire ; `rythme fix` la réécrit pour
  vous.
- **Aussi peu de mots que REBOL.** Un mot lit un fichier ou une page web
  (`read("notes.txt")`, `read("https://example.com")`), `write_file`
  l'écrit, et `rythme help rebol` montre ce qui est pareil et ce qui change.
  Et plus besoin de virgules : `[1 2 3]`, `f(a b)`, `{nom: "Ada" age: 36}`.
- **Travaille avec vos autres programmes.** `run("git log -3")` lance un
  programme et donne ce qu'il a écrit ; `ask("moyenne.py" [1 2 3])` envoie une
  valeur à un programme en Python, Go, Rust, Shell ou JavaScript, et lit sa
  réponse. Fichiers, CSV, JSON, dates, expressions régulières et web : rien de
  plus à installer.
- **Des valeurs sûres.** `xs[0] = 9` donne une nouvelle valeur au nom `xs`,
  jamais à un autre nom, et une fonction ne peut pas changer les noms définis
  hors d'elle : ce que vous avez donné à une fonction est toujours ce que vous
  aviez. Les fonctions sont des valeurs, chaque `if` et chaque `match` est
  une expression, et la récursion en position terminale n'épuise jamais la
  pile.
- **Sûr comme Rust.** Pas de `null` : une valeur qui peut manquer est une
  `Option` (`Some(x)` ou `None`). Pas d'exceptions : une opération qui peut
  échouer renvoie un `Result` (`Ok(x)` ou `Err(e)`), et `?` transmet les
  erreurs. Types algébriques, filtrage par motifs, un vérificateur qui signale
  les cas oubliés, des nombres entiers qui ne
  débordent jamais.
- **De l'aide partout, tout le temps.**
  - Chaque erreur dit *où* elle est, *pourquoi*, et *comment la corriger*,
    comme Rust, et propose le bon nom en cas de faute de frappe.
  - Vous venez d'un autre langage ? `null`, `x++`, `&&`, `def`, `class`,
    `elif`... chacun reçoit une explication de la façon de
    faire en Rythme, et `rythme help python` (ou `ruby`, `javascript`) montre
    les deux côte à côte.
  - Le programme est vérifié **avant** d'être exécuté : tous les noms
    inconnus, les mauvais nombres d'arguments, les opérations sur de mauvaises
    sortes de valeurs (`"3" * 2`, `len(5)`, un champ mal écrit), les
    appels qui échouent à coup sûr (`aire("grand")` quand `aire` multiplie son
    paramètre) et les cas oubliés sont signalés d'un coup.
  - `rythme explain E003` explique n'importe quel code d'erreur en détail,
    avec des exemples.
  - `rythme help`, `rythme help map`, `help(x)` dans le code, `:doc` dans le
    mode interactif, `rythme learn` pour un cours, une petite étape à la fois.
  - Dans votre éditeur : les problèmes pendant la frappe, la documentation
    sous la souris, la complétion, aller à la définition, renommer
    (`rythme lsp`, le serveur de langage, pour VS Code, Neovim, Helix, Emacs...).
  - Chaque message, chaque documentation existe en **français, en anglais, en
    espagnol, en allemand, en portugais, en chinois, en italien et en japonais**
    (`--lang fr`, `--lang es`, `--lang de`, `--lang pt`, `--lang zh`,
    `--lang it`, `--lang ja`, ou automatiquement selon la langue du système).

Voici à quoi ressemble une erreur :

```
erreur[E003]: nom inconnu `agge`
 --> rapport.ry:3:20
  |
3 |   print("âge : " + agge)
  |                    ^^^^ non défini
  |
  = aide: vouliez-vous dire `age` ?
  = en savoir plus : `rythme explain E003`
```

```
erreur[E001]: `null` n'est pas utilisé en Rythme
 --> chercher.ry:3:3
  |
3 |   null
  |   ^^^^ vient d'un autre langage
  |
  = aide: Rythme n'a pas de null : utilisez `None` pour « pas de valeur » et `Some(x)` pour une valeur
  = en savoir plus : `rythme explain E001`
```

## Essayer dans le navigateur

Le site <https://maxlestage.github.io/Rythme/> a un playground qui fait
tourner le vrai interpréteur, compilé en WebAssembly ([`playground/`](playground)) :
modifier du code, le lancer, le vérifier, lancer des tests, le mettre en
forme, lire l'aide, en français, anglais, espagnol, allemand, portugais, chinois, italien ou japonais,
sans rien installer. Le site
s'installe aussi comme une application (une Progressive Web App) et fonctionne
hors ligne, playground compris. Son menu propose des thèmes de couleurs
(Auto, Clair, Sombre, Contraste élevé, Sépia, Tempo), et aucune page ne défile
de côté, d'un téléphone de 320 px à un grand écran.

Le dossier [`site/`](site) est le site web de Rythme (accueil, visite du
langage, exemples, playground, guide pour les enseignants, installation et
outils, référence, paquets, Rythme au travail et exercices, en huit
langues), écrit en Rust avec Paquets.

## Installer

Rythme a ses propres installeurs : rien d'autre à installer, ni Rust ni
cargo. Ils téléchargent le programme prêt à l'emploi, puis
vérifient sa somme SHA-256.

**Linux et macOS** (x86_64 et arm64) : le script télécharge le programme de
la dernière version, vérifie sa somme SHA-256 et le place dans
`~/.local/bin`.

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Options après `sh -s --` : `--dir /usr/local/bin` (un autre dossier),
`--version v1.1.0` (une autre version) ; `--help` les liste.

**Windows** (PowerShell) : le programme va dans
`%LOCALAPPDATA%\Programs\Rythme\bin`, ajouté à votre `PATH`.

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

Définissez `RYTHME_INSTALL_DIR` ou `RYTHME_VERSION` avant, ou lancez le
fichier téléchargé : `.\install.ps1 -Dir C:\Outils -Version v1.1.0 -NoModifyPath`.

**À la main :** les programmes de la dernière version, avec leurs sommes dans
[`SHA256SUMS`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/SHA256SUMS) :
[`rythme-linux-x86_64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-linux-x86_64.tar.gz),
[`rythme-linux-arm64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-linux-arm64.tar.gz),
[`rythme-macos-arm64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-macos-arm64.tar.gz),
[`rythme-macos-x86_64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-macos-x86_64.tar.gz),
[`rythme-windows-x86_64.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-windows-x86_64.zip),
[`rythme-windows-arm64.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-windows-arm64.zip).
Extrayez `rythme` (`rythme.exe` sous Windows) et placez-le dans un dossier de
votre `PATH`.

**En WebAssembly**, hors du navigateur : [`rythme-wasm.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-wasm.tar.gz) contient `rythme.wasm`, que
[wasmtime](https://wasmtime.dev) lance : `wasmtime --dir . rythme.wasm bonjour.ry`. Et `rythme build --for wasm bonjour.ry` fait un seul
fichier de votre programme, pour tous les systèmes.

**Dans une application** Android, iPhone ou Mac : [`rythme-android.aar`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-android.aar) et
[`rythme-swift.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-swift.zip) lancent des programmes Rythme depuis Kotlin, Java ou Swift. [Comment](docs/embed.fr.md).

**Facile**, le framework web de Rythme, s'installe avec Rythme lui-même, lui
aussi en programme prêt à l'emploi :

```sh
rythme install facile
```

**Depuis la source**, pour qui a [Rust](https://rustup.rs) (une version stable
récente) :

```sh
cargo install --git https://github.com/maxlestage/Rythme rythme   # le code le plus récent
```

Ou depuis une copie de ce dépôt :

```sh
cargo build --release        # le programme est target/release/rythme
cargo install --path .       # ou l'installer dans le PATH
```

## Utiliser

| Commande                    | Ce qu'elle fait                                     |
|-----------------------------|-----------------------------------------------------|
| `rythme`                    | mode interactif : tapez du code, voyez le résultat  |
| `rythme bonjour.ry`         | lancer un programme (`rythme run bonjour.ry` marche aussi ; `rythme run --seed 42 bonjour.ry` : les mêmes tirages de `random` à chaque fois) |
| `rythme run --watch bonjour.ry` | le relancer à chaque fois que vous enregistrez un de ses fichiers |
| `rythme check bonjour.ry`   | trouver les problèmes sans lancer le programme      |
| `rythme verify bonjour.ry`  | dire quelles promesses (`requires`, `ensures`...) sont prouvées, sans lancer le programme |
| `rythme profile bonjour.ry` | dire où un programme passe son temps : les fonctions et les lignes qui en prennent le plus |
| `rythme bench a.ry b.ry`    | dire combien de temps prennent des programmes, et lequel est le plus rapide |
| `rythme fix bonjour.ry`     | appliquer les corrections sûres de ces problèmes (`--dry-run` : montrer seulement le diff) |
| `rythme test bonjour.ry`    | lancer les tests écrits dans le fichier (aussi un dossier : `rythme test .`, avec `--filter NOM`, `--watch`) |
| `rythme fmt bonjour.ry`     | mettre le code en forme dans le style officiel (aussi un dossier : `rythme fmt .`) |
| `rythme fmt --check .`      | lister les fichiers à mettre en forme, sans les changer (pour l'intégration continue) |
| `rythme doc bonjour.ry`     | sa documentation tirée des commentaires `##`, en Markdown (`--html` : une page web) |
| `rythme help [sujet]`       | aide sur un sujet ou une fonction                   |
| `rythme help --all`         | toutes les commandes et tous les sujets (`rythme help` seul : l'aide courte) |
| `rythme explain E003`       | expliquer un code d'erreur                          |
| `rythme learn`              | un cours en 14 petites leçons, corrigées aussitôt   |
| `rythme new bonjour`        | un nouveau projet : `rythme.toml`, `src/`, `tests/` ; puis `rythme run`, `rythme test`... sans fichier |
| `rythme install`            | télécharger les dépendances de `rythme.toml` (git, dossiers ou un registre), et écrire `rythme.lock` |
| `rythme search vecteurs`    | trouver des paquets sur un [registre](docs/reference.fr.md#711-les-paquets-et-le-registre) que vous choisissez (il n'y en a pas de public pour l'instant) ; `rythme add mathlib` en ajoute un au projet, `rythme update` prend les versions les plus récentes, `rythme login` puis `rythme publish` partage les vôtres |
| `rythme build bonjour.ry`   | un exécutable qui lance le programme sur un ordinateur sans Rythme (`--for windows-x86_64` : pour un autre système ; `--native` : du code machine, plus rapide quand il calcule beaucoup ; [manuel](docs/reference.fr.md#712-un-programme-à-donner--rythme-build)) |
| `rythme exercise`           | [36 exercices gradués](docs/exercises/README.fr.md) : `list`, `start 1`, `check FICHIER` |
| `rythme etapes fib.ry "fib(4)"` | le calcul étape par étape : `fib(4)` → `fib(3) + fib(2)` → ... |
| `rythme debug fib.ry`       | le débogueur : `break 12`, `run`, `next`, `step`, `where`, `print n * 2` ([manuel](docs/reference.fr.md#79-le-débogueur--rythme-debug)) |
| `rythme -e 'print(1 + 2)'`  | exécuter un morceau de code                         |
| `rythme lsp`                | serveur de langage, lancé par votre éditeur ([éditeurs](editors/README.fr.md)) |
| `rythme mcp`                | serveur pour les assistants d'IA ([plus bas](#assistants-dia)) |
| `rythme test --help`        | l'utilisation et les options de n'importe quelle commande, dans votre langue |
| `rythme completions bash`   | complétion des commandes pour bash, zsh, fish ou PowerShell ; `rythme man` : la page de manuel |

Ajoutez `--lang` et une langue (`fr`, `en`, `es`, `de`, `pt`, `zh`, `it` ou `ja`) avant la
commande pour choisir la langue des messages, ou définissez `RYTHME_LANG`.

## Le langage en deux minutes

```rythme
# Noms et valeurs
nom = "Ada"
naissance = 1815
print("{nom} est née en {naissance}")    # {...} insère une valeur

# Un nom peut recevoir une nouvelle valeur ; `for` et `while` répètent
total = 0
for n in [1 2 3] do total += n            # sur une ligne : pas de `end`
while total < 100 do
  total *= 2
end
for n in [4 8 -1 5] do
  if n < 0 then break                     # quitte la boucle (`continue` : tour suivant)
  print(n)
end

# Fonctions
fn double(x) = x * 2
fn saluer(nom salut = "Bonjour")          # `salut` peut être omis
  message = "{salut}, {nom} !"
  print(message)                          # la dernière ligne est le résultat
end

# `return` quitte une fonction avant la fin
fn premier_grand(xs)
  for x in xs do
    if x > 100 then return Some(x)
  end
  None
end

# Une définition par cas, essayées dans l'ordre
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)

# Une condition donne une valeur, ou fait quelque chose (fermée par `end` sur plusieurs lignes)
fn signe(n) = if n < 0 then "négatif" else if n == 0 then "zéro" else "positif"
if signe(3) == "positif" then print("oui")

# Listes, intervalles, enregistrements, dictionnaires et ensembles
nombres = 1..10                           # [1 2 ... 10]
ada = {nom: "Ada" naissance: 1815}
autre = {..ada naissance: 1816}          # un nouvel enregistrement ; ada ne change pas
ages = dict([["Ada" 36] ["Alan" 41]])  # un dictionnaire : des clés de toute sorte
vus = set([1 2 2])                      # un ensemble : set(1 2)
ada.naissance = 1816                     # une partie d'une valeur : aussi xs[0] = 9

# Vos propres types, et match
type Forme = Cercle(rayon) | Rect(largeur hauteur)

fn aire(forme) = match forme
  Cercle(r) -> pi * r * r
  Rect(l h) -> l * h
end

# Les erreurs sont des valeurs
fn diviser(a b) = if b == 0 then Err("division par zéro") else Ok(a / b)

fn moyenne(a b)
  x = parse_float(a)?                     # s'arrête ici et renvoie le Err
  y = parse_float(b)?
  Ok((x + y) / 2)
end

# D'autres programmes, dans tout langage : un Result
match run("git --version")
  Ok(texte) -> print(texte)
  Err(message) -> print("pas de git ici : {message}")
end

# Les tests vivent à côté du code : rythme test fichier.ry
test "double marche" = assert_eq(double(21) 42)

# Autres fichiers, utilisés par leur nom
use geometrie                             # geometrie.ry, à côté de ce fichier
print(geometrie.aire(2))
```

Les mots-clés et les fonctions intégrées sont en anglais, comme dans tous les
langages répandus (c'est ce qui permet de partager du code dans le monde
entier), mais vos propres noms peuvent être en français, accents compris :
`prénom`, `âge`, `résultat`.

Pour aller plus loin : le [manuel de référence](docs/reference.fr.md),
[`examples/`](examples), `rythme help syntax`, `rythme learn`.

## Exemples

| Fichier | Montre |
|---------|--------|
| [`hello.ry`](examples/hello.ry) | le premier programme classique |
| [`fizzbuzz.ry`](examples/fizzbuzz.ry) | `match` sur une liste, intervalles, `each` |
| [`loops.ry`](examples/loops.ry) | les boucles `for` : décomposer chaque élément, un dictionnaire, des boucles imbriquées |
| [`fibonacci.ry`](examples/fibonacci.ry) | définitions par cas, appels terminaux, documentation `##` |
| [`shapes.ry`](examples/shapes.ry) | vos propres types, gardes, `sort_by` |
| [`quicksort.ry`](examples/quicksort.ry) | motifs de listes, `filter`, `+` sur les listes |
| [`words.ry`](examples/words.ry) | traitement de texte, `group_by`, enregistrements |
| [`cipher.ry`](examples/cipher.ry) | le chiffre de César : `char_code`, `char`, compter les lettres |
| [`results.ry`](examples/results.ry) | `Option`, `Result`, `?` |
| [`students.ry`](examples/students.ry) | enregistrements, mise à jour, regroupements, moyennes |
| [`library.ry`](examples/library.ry) | des listes d'enregistrements, `\|>` d'étape en étape, `for`, noms en `?`, symboles |
| [`bibliotheque.ry`](examples/bibliotheque.ry) | une bibliothèque en français : enchaînements avec `.` et avec `\|>`, `for`, un test |
| [`sales.ry`](examples/sales.ry) | un rapport : `scan`, colonnes alignées avec `pad_left`, `windows`, `chunks`, JSON |
| [`calendar.ry`](examples/calendar.ry) | des dates : la page d'un mois, des textes ISO 8601, `days_between`, `add_days` |
| [`logs.ry`](examples/logs.ry) | lire un journal avec des regex : `named_captures`, `matches`, `find_all`, `replace_all`, `format_number` |
| [`grades.ry`](examples/grades.ry) | les notes d'un tableur : `csv_records` avec `;`, `csv_format`, un tirage répétable avec `random_seed` |
| [`report.ry`](examples/report.ry) | un tableau écrit avec des spécifications de `format` et `center`, `tally`, `most_common`, `sort_by_desc`, un motif de date, `word_wrap` |
| [`tidy.ry`](examples/tidy.ry) | ranger les fichiers d'un dossier : `temp_folder`, `list_folder`, `move_file`, une valeur par défaut |
| [`python/`](examples/python) | travailler avec un programme en Python : `ask` lui envoie une valeur et lit sa réponse |
| [`fourmi.ry`](examples/fourmi.ry) | la fourmi de Langton : `break`, une partie d'une valeur qui change, des valeurs par défaut |
| [`tree.ry`](examples/tree.ry) | un type récursif : arbre binaire de recherche |
| [`primes.ry`](examples/primes.ry) | un crible récursif, `all`, `and` |
| [`testing.ry`](examples/testing.ry) | les blocs `test` |
| [`modules/`](examples/modules) | `use geometrie` puis `geometrie.aire(2)` : un programme en plusieurs fichiers, noms `_privés` |
| [`bonjour.ry`](examples/bonjour.ry) | des noms avec des accents |
| [`linear_regression.ry`](examples/linear_regression.ry) | régression linéaire par descente de gradient : gradient, scan, plot |
| [`perceptron.ry`](examples/perceptron.ry) | un perceptron, le premier neurone artificiel : dot, vector_add, fold |
| [`xor_network.ry`](examples/xor_network.ry) | un petit réseau de neurones apprend XOR : sigmoid, matmul, rétropropagation |
| [`kmeans.ry`](examples/kmeans.ry) | k-moyennes : des groupes dans des points sans étiquettes, random_normal, argmin |
| [`knn.ry`](examples/knn.ry) | k plus proches voisins : nommer un fruit, train_test_split, norm |
| [`naive_bayes.ry`](examples/naive_bayes.ry) | un classifieur bayésien naïf trie les spams : words, log, softmax |
| [`markov.ry`](examples/markov.ry) | une chaîne de Markov écrit des phrases : windows, group_by, random_choice_weighted |
| [`tictactoe.ry`](examples/tictactoe.ry) | le minimax joue parfaitement au morpion : récursion, set_at, max_by |
| [`pathfinding.ry`](examples/pathfinding.ry) | le plus court chemin dans un labyrinthe : parcours en largeur, dict, put |
| [`genetic.ry`](examples/genetic.ry) | un algorithme génétique fait évoluer une phrase : sélection, croisement, mutation |
| [`snake.ry`](examples/snake.ry) | un jeu dans le terminal : `read_key_timeout`, `draw_screen`, `style`, un nouvel état à chaque pas |
| [`server.ry`](examples/server.ry) | un tout petit serveur web : `serve`, une fonction testée sans aucun serveur, du JSON |
| [`window/pong.ry`](examples/window/pong.ry) | un jeu dans une fenêtre : `play`, un état, `step` pour chaque image et chaque touche, des formes à dessiner |
| [`window/todo.ry`](examples/window/todo.ry) | une application de bureau : `app`, un champ de texte, des cases à cocher et des boutons dont les messages vont à `step` |

## Éditeurs

- **VS Code** : l'extension dans [`editors/vscode`](editors/vscode) : couleurs,
  extraits de code, et le serveur de langage, pour les problèmes pendant la
  frappe, la documentation au survol, la complétion, les paramètres d'un
  appel, aller à la définition, les références, renommer, le plan du
  fichier, la mise en forme, les types des noms, *Lancer* et *Lancer le
  test* au-dessus du code, en français ou en anglais.
- **Neovim, Helix, Zed, Emacs, Sublime Text, Kate...** : tout éditeur qui
  parle le Language Server Protocol peut lancer `rythme lsp` ; quelques
  lignes de configuration pour chacun sont dans [`editors/README.fr.md`](editors/README.fr.md).

## Assistants d'IA

Rythme est nouveau, les assistants d'IA ne le connaissent donc pas encore ;
il est fait pour qu'ils l'apprennent vite et corrigent leurs propres erreurs :

- `rythme help llms` affiche [tout le langage en un texte](docs/llms-full.txt)
  (aussi [`docs/llms.txt`](docs/llms.txt)) : donnez-le d'abord à l'assistant.
- `rythme check --format json`, `verify`, `run`, `test`, `explain` et `help` affichent
  un [JSON versionné](docs/rythme-output.schema.json) : codes stables,
  endroits exacts, aide qui nomme la correction, et corrections sous forme
  de modifications du texte ; `rythme fix` applique les corrections sûres.
- `rythme mcp` est un serveur [Model Context Protocol](https://modelcontextprotocol.io)
  (lancer dans un bac à sable, vérifier, tester, corriger, mettre en forme,
  expliquer, aider) : comment l'ajouter à Cursor ou à VS Code dans le
  [manuel](docs/reference.fr.md#710-rythme-et-les-assistants-dia).
- `rythme new` écrit un `AGENTS.md` pour les agents qui travaillent dans le
  projet, et [`AGENTS.md`](AGENTS.md) guide ceux qui travaillent sur Rythme lui-même.

## Pour les enseignants

[`docs/enseigner.md`](docs/enseigner.md) propose un plan de cours construit
sur Rythme, et explique pourquoi il convient aussi bien à un premier cours de
programmation qu'à un cours de programmation fonctionnelle : des exercices
corrigés et notés automatiquement, le playground et le débogueur en cours,
et une politique pour les assistants d'IA. Il existe aussi en
[anglais](docs/teaching.md), en [espagnol](docs/teaching.es.md), en
[allemand](docs/teaching.de.md), en [portugais](docs/teaching.pt.md), en
[chinois](docs/teaching.zh.md), en [italien](docs/teaching.it.md) et en
[japonais](docs/teaching.ja.md).
[`docs/exercises/`](docs/exercises/README.fr.md) contient 36 exercices
gradués (dont six sur l'IA), avec énoncé, indices, tests et solutions, que `rythme exercise`
distribue et vérifie dans chaque langue des messages.

## Déployer le site

Le site est sur [GitHub Pages](https://maxlestage.github.io/Rythme/) : le
workflow [`Website`](.github/workflows/pages.yml) publie chaque push sur
`master`. Pour le lancer sur votre propre hôte, avec Docker
([`Dockerfile`](Dockerfile)) :

```sh
docker build -t rythme-site . && docker run --rm -p 8080:8080 rythme-site
```

Détails dans [`site/README.md`](site/README.md#deploy).

## État

Rythme 5.0 est un langage complet et testé : l'interpréteur, le vérificateur,
le formateur, le serveur de langage, les éditeurs, le bac à sable, le manuel
et des messages en huit langues. Son contenu est décrit dans
[`CHANGELOG.md`](CHANGELOG.md) ; des idées pour la suite sont à la fin de
[`ROADMAP.md`](ROADMAP.md#after-10). Les limites, honnêtement :

- **Vitesse.** Les programmes sont compilés en instructions d'une machine
  virtuelle à registres avant l'exécution : les noms locaux sont des cases
  numérotées, et la plupart des appels n'allouent rien. Les programmes de
  [`bench/`](bench) (`bench/run.sh`) tournent jusqu'à environ deux fois
  plus vite qu'avec Rythme 1.0, dont l'interpréteur parcourait l'arbre du
  programme (aussi vite quand ils passent leur temps dans des fonctions
  intégrées, comme `regex`), et affichent exactement la même chose ;
  c'est de l'ordre de Python, loin de Rust compilé. Construire un texte avec
  `+` ou `"{acc}..."` et ajouter à une liste (`push`, `xs + [x]`,
  `[..xs x]`) prennent un temps constant par ajout : 100 000 ajouts
  prennent 0,1 s, au lieu de 23 s (textes) et 150 s (listes) avant. Les
  fonctions locales qui s'appellent entre elles ne créent plus de fermeture
  à chaque appel (deux fois plus rapide).
- **Types.** Les valeurs sont vérifiées à l'exécution (strictement : seul `+`
  convertit, un nombre ajouté à un texte), et `rythme check` infère leurs types quand ils
  sont certains, pour signaler avant l'exécution les opérations qui
  échoueraient à coup sûr ; il déduit aussi ce que doivent être les
  paramètres de chaque fonction, pour signaler les appels qui échouent à
  coup sûr, et l'éditeur montre ces signatures au survol. Les types peuvent
  aussi être écrits là où ils aident à lire le code, et sont alors vérifiés
  (`fn aire(l: Int h: Int) -> Int`, `total: Float = 0.0`, `type Arbre(a) =
  Feuille | Noeud(gauche: Arbre(a), valeur: a, droite: Arbre(a))`) ; ils ne
  sont jamais obligatoires (voir `rythme help types`).
- **Outils.** `rythme fmt` met le code en forme dans le style officiel (voir
  `rythme help fmt`), `rythme doc` écrit la documentation de fichiers et de
  dossiers à partir de leurs commentaires `##` (voir `rythme help doc`),
  `rythme new` et `rythme install` créent des projets avec leurs dépendances
  (voir `rythme help projets`), `rythme search`, `add` et `publish` trouvent
  et partagent des paquets grâce à un registre que vous choisissez, car il n'y en a pas de
  public pour l'instant (voir `rythme help paquets`), et le serveur de langage (`rythme lsp`)
  apporte les erreurs et la documentation dans tous les éditeurs (voir
  `rythme help editors`). Le bac à sable en ligne fait tourner l'interpréteur
  compilé en WebAssembly.
- **Langues.** Les messages existent en anglais, en français, en espagnol, en
  allemand, en portugais, en chinois simplifié, en italien et en japonais ; ajouter une langue consiste
  à écrire un fichier de catalogue, `macros/i18n/<code>.rs`, qu'un test compare à
  tous les textes du programme (voir
  [CONTRIBUTING](CONTRIBUTING.md#messages-in-every-language)). Les
  contributions sont bienvenues.
- **Nombres.** Les nombres entiers n'ont pas de limite de taille et restent
  exacts (jusqu'à 100000 chiffres), les habituels sur 64 bits calculés le plus
  vite ; les nombres décimaux sont sur 64 bits.

## Promesse de stabilité

Rythme suit le [versionnage sémantique](https://semver.org/lang/fr/). Rythme
2.0 a retiré les seconds noms des fonctions et les fonctions qui faisaient ce
qu'une autre façon fait déjà : `rythme fix` réécrit un programme de la 1.x.
Rythme 2.1 et 2.2 ont terminé cette simplification : les valeurs s'affichent
comme elles s'écrivent (`[1 2]`, plus `[1, 2]`), `for` est devenu un
mot-clé, et entre crochets une espace sépare les valeurs (`[1 -2]` fait deux
nombres, `x - 1` soustrait). Rythme 3.0 a retiré les secondes façons
d'écrire venues de Ruby : les blocs (`do |x| ... end`, `{ |x| ... }`), les
appels sans parenthèses (`print "salut"`), `unless` et `#{x}` dans les
textes. Chacune est maintenant une erreur (E028) qui montre quoi écrire, et
`rythme fix` réécrit un programme de la 2.x (voir
[`CHANGELOG.md`](CHANGELOG.md)). Rythme 4.0 a rapproché le langage de ce
qu'attend un débutant : un nom peut recevoir une nouvelle valeur
(`total += 1`), les boucles changent les noms du code qui les entoure,
`while` et `return` existent, et une boucle sur une ligne se passe de `end`.
Quelques programmes de la 3.x changent de sens (un bloc qui reprenait un nom
du code autour de lui le change maintenant) : [`CHANGELOG.md`](CHANGELOG.md)
en donne la liste. Rythme 4.1 ne fait qu'ajouter : `break` et `continue`, des
valeurs par défaut pour les paramètres, `xs[0] = 9`, `run` et `ask` pour
travailler avec d'autres programmes, plus de fonctions pour les fichiers.
Rythme 5.0 ne fait qu'ajouter, elle aussi : les promesses (`requires`,
`ensures`, `invariant`, `where`) et `rythme verify`. Aucun programme de la 4.x
n'a besoin de changer. À partir de la 5.0, pour toutes les versions 5.x (5.0,
5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7,
5.9, 5.10...) :

- **Un programme qui fonctionne continue de fonctionner, avec la même
  sortie.** Le même programme, avec les mêmes entrées (arguments, fichiers,
  entrée standard, horloge), affiche la même chose sur la sortie standard (à
  part ce que tirent `random` et `shuffle`) et se termine avec le même code
  de sortie. La syntaxe, les mots-clés, les
  fonctions intégrées (leurs noms, leurs paramètres et leurs résultats), les
  formats de `rythme.toml` et de `rythme.lock`, et les commandes et options
  de `rythme` continuent de fonctionner. Aucun mot ne devient un mot-clé ;
  une nouvelle fonction intégrée ne remplace jamais une fonction à vous du
  même nom (votre définition l'emporte, et `rythme check` le signale avec
  W003).
- **Les codes d'erreur et d'avertissement sont stables.** `E003` ou `W004`
  gardent leur sens, et `rythme explain` continue de les expliquer ; de
  nouveaux codes peuvent s'ajouter, jamais être réutilisés.
- **Rien ne disparaît sans prévenir.** Ce qui doit être retiré est d'abord
  *déprécié* : cela continue de fonctionner et donne un avertissement, avec
  la façon de le remplacer, pendant au moins une version mineure entière
  (déprécié en 5.1, encore là et signalé pendant toute la 5.2). Les retraits
  n'arrivent que dans une 6.0.

Ce qui peut changer dans une version 5.x :

- la formulation des messages, des conseils et des pages d'aide, dans toutes
  les langues (comptez sur les codes, pas sur le texte) ;
- les performances, dans un sens ou dans l'autre pour certains programmes,
  même si le but est toujours d'aller plus vite ;
- de nouveaux avertissements de `rythme check`, de nouvelles fonctions
  intégrées, commandes, options et pages d'aide ;
- la mise en forme choisie par `rythme fmt` pour du code qu'il ne savait pas
  mettre en forme, ou mettait mal en forme ;
- la sortie d'un programme qui dépendait d'un bogue (un plantage, un résultat
  faux) : le corriger ne rompt pas la promesse.

## Licence

Rythme est propriétaire : © 2026 Maxime Nathan Lestage, tous droits réservés.
Utiliser les versions officielles est gratuit, et les programmes que vous
écrivez sont à vous. Copier, modifier ou redistribuer Rythme demande un accord
écrit : voir la [licence](LICENSE).

Conçu et développé par Maxime Nathan Lestage.
