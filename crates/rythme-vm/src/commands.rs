//! What each command of `rythme` is: its usage, its options, its help. The
//! help pages, the completions and the manual page read it (`cli`).

use crate::lang;

/// A command of `rythme`, for its `--help`, the completions and the manual page.
pub struct Command {
    pub name: &'static str,
    /// The other names it answers to (`lancer` for `run`).
    pub aliases: &'static [&'static str],
    pub synopsis: &'static str,
    /// The options to complete, after the command.
    pub options: &'static [&'static str],
    /// Does `--help` after this command show its usage? (Some commands show
    /// their own help, and the words after the file of `run` belong to the program.)
    pub usage: Usage,
    /// The help topic that tells more.
    pub topic: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Usage {
    /// `--help` anywhere after the command.
    Anywhere,
    /// `--help` before the file only: what follows the file is the program's.
    BeforeFile,
    /// The command shows its own help.
    Own,
}

pub const COMMANDS: &[Command] = &[
    Command {
        name: "run",
        aliases: &["lancer"],
        synopsis: "rythme run [--seed N] [--watch] [--sandbox] [--format json] FILE.ry|- [ARGS...]",
        options: &["--seed", "--watch", "--sandbox", "--format"],
        usage: Usage::BeforeFile,
        topic: Some("system"),
    },
    Command {
        name: "check",
        aliases: &["verifier", "vérifier"],
        synopsis: "rythme check [--format json] [FILE.ry|FOLDER...]",
        options: &["--format"],
        usage: Usage::Anywhere,
        topic: Some("errors"),
    },
    Command {
        name: "verify",
        aliases: &["prouver"],
        synopsis: "rythme verify [--format json] [FILE.ry|FOLDER...]",
        options: &["--format"],
        usage: Usage::Anywhere,
        topic: Some("promises"),
    },
    Command {
        name: "profile",
        aliases: &["profiler"],
        synopsis: "rythme profile [--seed N] [--sandbox] [--format json] [FILE.ry [ARGS...]]",
        options: &["--seed", "--sandbox", "--format"],
        usage: Usage::BeforeFile,
        topic: Some("profile"),
    },
    Command {
        name: "bench",
        aliases: &["mesurer"],
        synopsis: "rythme bench [--runs N] [--native] [--against OLD.json] [--format json] [FILE.ry...] [-- ARGS...]",
        options: &["--runs", "--native", "--against", "--format"],
        usage: Usage::Anywhere,
        topic: Some("bench"),
    },
    Command {
        name: "test",
        aliases: &["tester"],
        synopsis: "rythme test [--filter NAME] [--seed N] [--watch] [--sandbox] [--format json] [FILE.ry|FOLDER...]",
        options: &["--filter", "--seed", "--watch", "--sandbox", "--format"],
        usage: Usage::Anywhere,
        topic: Some("tests"),
    },
    Command {
        name: "fmt",
        aliases: &["format", "formater"],
        synopsis: "rythme fmt [--check] FILE.ry|FOLDER|-...",
        options: &["--check"],
        usage: Usage::Anywhere,
        topic: Some("fmt"),
    },
    Command {
        name: "doc",
        aliases: &["documenter"],
        synopsis: "rythme doc [--html] [--out FILE] FILE.ry|FOLDER",
        options: &["--html", "--markdown", "--out"],
        usage: Usage::Own,
        topic: Some("doc"),
    },
    Command {
        name: "fix",
        aliases: &["corriger"],
        synopsis: "rythme fix [--dry-run] [--all] [--format json] FILE.ry...",
        options: &["--dry-run", "--all", "--format"],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command {
        name: "steps",
        aliases: &["etapes", "étapes"],
        synopsis: "rythme steps [--max N] [--width N] FILE.ry [\"EXPRESSION\"]",
        options: &["--max", "--width"],
        usage: Usage::BeforeFile,
        topic: Some("steps"),
    },
    Command {
        name: "debug",
        aliases: &["deboguer", "déboguer"],
        synopsis: "rythme debug FILE.ry [ARGS...]",
        options: &[],
        usage: Usage::BeforeFile,
        topic: Some("debug"),
    },
    Command { name: "dap", aliases: &[], synopsis: "rythme dap", options: &[], usage: Usage::Anywhere, topic: Some("debug") },
    Command {
        name: "exercise",
        aliases: &["exercises", "exercice", "exercices"],
        synopsis: "rythme exercise [list | start NAME | check FILE.ry]",
        options: &["list", "start", "check"],
        usage: Usage::Anywhere,
        topic: Some("exercises"),
    },
    Command {
        name: "new",
        aliases: &["nouveau"],
        synopsis: "rythme new NAME",
        options: &[],
        usage: Usage::Anywhere,
        topic: Some("projects"),
    },
    Command {
        name: "install",
        aliases: &["installer"],
        synopsis: "rythme install [facile [--version TAG] [--dir FOLDER]]",
        options: &["--version", "--dir"],
        usage: Usage::Anywhere,
        topic: Some("projects"),
    },
    Command {
        name: "build",
        aliases: &["construire"],
        synopsis: "rythme build [FILE.ry] [-o OUTPUT] [--native] [--for SYSTEM]",
        options: &["-o", "--native", "--for"],
        usage: Usage::Anywhere,
        topic: Some("projects"),
    },
    Command { name: "targets", aliases: &["cibles"], synopsis: "rythme targets", options: &[], usage: Usage::Anywhere, topic: None },
    Command {
        name: "search",
        aliases: &["chercher", "rechercher"],
        synopsis: "rythme search [--update] [--format json] [WORDS...]",
        options: &["--update", "--format"],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "info",
        aliases: &["infos"],
        synopsis: "rythme info [--update] [--format json] NAME",
        options: &["--update", "--format"],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "add",
        aliases: &["ajouter"],
        synopsis: "rythme add NAME[@RANGE]...",
        options: &[],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "update",
        aliases: &["mettre-a-jour", "mettre-à-jour"],
        synopsis: "rythme update [NAME...]",
        options: &[],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "publish",
        aliases: &["publier"],
        synopsis: "rythme publish [--dry-run] [--verify FILE...]",
        options: &["--dry-run", "--verify"],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "audit",
        aliases: &["controler", "contrôler"],
        synopsis: "rythme audit",
        options: &[],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command {
        name: "yank",
        aliases: &["retirer"],
        synopsis: "rythme yank NAME@VERSION [--undo]",
        options: &["--undo"],
        usage: Usage::Anywhere,
        topic: Some("packages"),
    },
    Command { name: "login", aliases: &[], synopsis: "rythme login", options: &[], usage: Usage::Anywhere, topic: Some("packages") },
    Command { name: "logout", aliases: &[], synopsis: "rythme logout", options: &[], usage: Usage::Anywhere, topic: Some("packages") },
    Command {
        name: "learn",
        aliases: &["apprendre", "tutorial", "tutoriel"],
        synopsis: "rythme learn [LESSON]",
        options: &[],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command {
        name: "help",
        aliases: &["aide"],
        synopsis: "rythme help [TOPIC|FUNCTION|CODE] [--all] [--format json]",
        options: &["--all", "--format"],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command {
        name: "explain",
        aliases: &["expliquer"],
        synopsis: "rythme explain [--format json] CODE",
        options: &["--format"],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command {
        name: "-e",
        aliases: &["eval"],
        synopsis: "rythme -e \"CODE\" [ARGS...]",
        options: &[],
        usage: Usage::BeforeFile,
        topic: None,
    },
    Command { name: "repl", aliases: &[], synopsis: "rythme repl", options: &[], usage: Usage::Anywhere, topic: Some("repl") },
    Command { name: "lsp", aliases: &[], synopsis: "rythme lsp", options: &[], usage: Usage::Own, topic: Some("editors") },
    Command { name: "mcp", aliases: &[], synopsis: "rythme mcp", options: &[], usage: Usage::Own, topic: None },
    Command {
        name: "version",
        aliases: &[],
        synopsis: "rythme version [--verbose]",
        options: &["--verbose"],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command {
        name: "completions",
        aliases: &[],
        synopsis: "rythme completions bash|zsh|fish|powershell",
        options: &["bash", "zsh", "fish", "powershell"],
        usage: Usage::Anywhere,
        topic: None,
    },
    Command { name: "man", aliases: &[], synopsis: "rythme man", options: &[], usage: Usage::Anywhere, topic: None },
    Command { name: "upgrade", aliases: &[], synopsis: "rythme upgrade", options: &[], usage: Usage::Anywhere, topic: None },
];

/// What a command does, in one line.
pub fn about(name: &str) -> String {
    match name {
        "run" => t!(
            "run a program; the words after the file are its arguments",
            "lancer un programme ; les mots après le fichier sont ses arguments"
        ),
        "verify" => t!(
            "say which promises of a program (requires, ensures...) are proved",
            "dire quelles promesses d'un programme (requires, ensures...) sont prouvées"
        ),
        "profile" => t!("run a program and show where it spends its time", "lancer un programme et montrer où il passe son temps"),
        "bench" => t!("measure how long programs take, and compare them", "mesurer le temps que prennent des programmes, et les comparer"),
        "check" => t!("find problems without running the program", "trouver les problèmes sans lancer le programme"),
        "test" => t!("run the tests of a file or of a folder", "lancer les tests d'un fichier ou d'un dossier"),
        "fmt" => t!("give the code its official layout", "donner au code sa mise en forme officielle"),
        "doc" => t!(
            "write the documentation of a file from its ## comments",
            "écrire la documentation d'un fichier à partir de ses commentaires ##"
        ),
        "fix" => t!(
            "apply the safe fixes of the problems that `rythme check` finds",
            "appliquer les corrections sûres des problèmes que trouve `rythme check`"
        ),
        "steps" => t!("show a calculation step by step", "montrer un calcul étape par étape"),
        "debug" => t!(
            "pause a program where you want and look at its values",
            "mettre un programme en pause où vous voulez et regarder ses valeurs"
        ),
        "dap" => t!("the debugger for editors (Debug Adapter Protocol)", "le débogueur pour les éditeurs (Debug Adapter Protocol)"),
        "exercise" => t!("exercises checked automatically", "des exercices vérifiés automatiquement"),
        "new" => t!("create a project (rythme.toml, src/, tests/)", "créer un projet (rythme.toml, src/, tests/)"),
        "install" => t!(
            "download the dependencies of the project; rythme install facile installs Facile, the web framework",
            "télécharger les dépendances du projet ; rythme install facile installe Facile, le framework web"
        ),
        "targets" => t!(
            "the systems for which rythme build makes programs, and what to write",
            "les systèmes pour lesquels rythme build fait des programmes, et quoi écrire"
        ),
        "build" => t!("make one program to give away, which runs without Rythme", "faire un programme à donner, qui se lance sans Rythme"),
        "search" => t!("search the registry of packages", "chercher dans le registre des paquets"),
        "info" => t!(
            "what the registry says of a package: its versions, license and owners",
            "ce que le registre dit d'un paquet : ses versions, sa licence et ses propriétaires"
        ),
        "add" => {
            t!("add a package of the registry to the project, then install it", "ajouter un paquet du registre au projet, puis l'installer")
        }
        "update" => t!(
            "take the newest versions that the ranges of rythme.toml allow",
            "prendre les versions les plus récentes que permettent les intervalles de rythme.toml"
        ),
        "publish" => t!(
            "check a package, then send it to the registry (--dry-run: only show what it sends)",
            "vérifier un paquet, puis l'envoyer au registre (--dry-run : montrer seulement ce qu'il envoie)"
        ),
        "audit" => t!(
            "check that the installed packages are those that their authors signed",
            "vérifier que les paquets installés sont ceux que leurs auteurs ont signés"
        ),
        "yank" => {
            t!("withdraw a version from the registry (--undo brings it back)", "retirer une version du registre (--undo la rétablit)")
        }
        "login" => t!(
            "keep an API token of the registry, read from the standard input",
            "garder un jeton d'API du registre, lu sur l'entrée standard"
        ),
        "logout" => t!("forget the API token of the registry", "oublier le jeton d'API du registre"),
        "learn" => t!("guided tour of the language, step by step", "visite guidée du langage, pas à pas"),
        "help" => t!("help on a topic, a function or an error code", "de l'aide sur un sujet, une fonction ou un code d'erreur"),
        "explain" => t!("explain an error or warning code, like E003", "expliquer un code d'erreur ou d'avertissement, comme E003"),
        "-e" => t!("run a piece of code given on the command line", "lancer un morceau de code donné sur la ligne de commande"),
        "repl" => t!(
            "interactive mode: try code line by line (also `rythme` alone)",
            "mode interactif : essayer du code ligne par ligne (aussi `rythme` seul)"
        ),
        "lsp" => t!("language server, for editors (VS Code, Neovim...)", "serveur de langage, pour les éditeurs (VS Code, Neovim...)"),
        "mcp" => t!("server for AI assistants (Model Context Protocol)", "serveur pour les assistants d'IA (Model Context Protocol)"),
        "version" => t!("the version of Rythme", "la version de Rythme"),
        "completions" => t!("completion of the commands in a shell", "complétion des commandes dans un shell"),
        "man" => t!("the manual page of the command, to install with `man`", "la page de manuel de la commande, à installer pour `man`"),
        "upgrade" => t!("how to install the latest version of Rythme", "comment installer la dernière version de Rythme"),
        _ => String::new(),
    }
}

/// The options of a command and what to know about it, a few lines.
pub fn details(name: &str) -> String {
    match name {
        "run" => format!("{}\n{}", t!(
            "  --seed N        the same draws of random and shuffle on every run\n  --watch         run the program again whenever one of its files changes\n  --sandbox       no files, folders, environment variables, network\n                  nor other programs\n  --format json   the output and the errors as JSON, for tools\n  FILE may be `-`: the program is read from the standard input.\n  At the root of a project, `rythme run` runs its program.",
            "  --seed N        les mêmes tirages de random et shuffle à chaque fois\n  --watch         relancer le programme dès qu'un de ses fichiers change\n  --sandbox       ni fichiers, ni dossiers, ni variables d'environnement,\n                  ni réseau, ni autres programmes\n  --format json   la sortie et les erreurs en JSON, pour les outils\n  FICHIER peut être `-` : le programme est lu sur l'entrée standard.\n  À la racine d'un projet, `rythme run` lance son programme."
        ), t!(
            "  `rythme run -- ARGS...` gives arguments to this program.",
            "  `rythme run -- ARGS...` donne des arguments à ce programme."
        )),
        "verify" => t!(
            "  --format json   the report as JSON, for tools and AI assistants\n  Nothing of the program is run, but its functions that only compute, on a few\n  values. PROVED: true each time. CHECKED: looked at while the program runs,\n  which stops when it is false. BROKEN: a case where it is false was found.\n  Exit code: 1 when a promise is BROKEN, or when the file has errors.",
            "  --format json   le rapport en JSON, pour les outils et les assistants d'IA\n  Rien du programme n'est lancé, sauf ses fonctions qui ne font que calculer,\n  sur quelques valeurs. PROVED : vraie à chaque fois. CHECKED : regardée pendant\n  l'exécution, qui s'arrête si elle est fausse. BROKEN : un cas faux est trouvé.\n  Code de sortie : 1 si une promesse est BROKEN, ou si le fichier a des erreurs."
        ),
        "profile" => t!(
            "  --seed N        the same draws of random on every run\n  --sandbox       no files, folders, environment variables, network\n                  nor other programs\n  --format json   the report as JSON, with every function and every line\n  The program runs as with `rythme run`, more slowly: each call is followed.\n  The report comes at the end, on the error output. Exit code: the program's.",
            "  --seed N        les mêmes tirages de random à chaque fois\n  --sandbox       ni fichiers, ni dossiers, ni variables d'environnement,\n                  ni réseau, ni autres programmes\n  --format json   le rapport en JSON, avec chaque fonction et chaque ligne\n  Le programme se lance comme avec `rythme run`, plus lentement : chaque appel\n  est suivi. Le rapport vient à la fin, sur la sortie d'erreur. Code de sortie :\n  celui du programme."
        ),
        "bench" => t!(
            "  --runs N            run each program N times (without it: 5 to 30 times,\n                      about 3 seconds for each program)\n  --native            measure its machine code too (rythme build --native)\n  --against OLD.json  compare with a report kept before\n  --format json       the report as JSON: `> old.json` keeps it\n  The words after `--` are the arguments of every program. What the programs\n  print is not shown. Exit code: 1 when a program stops with an error, or is\n  slower than in the report given to `--against`.",
            "  --runs N            lancer chaque programme N fois (sans elle : 5 à 30 fois,\n                      environ 3 secondes par programme)\n  --native            mesurer aussi son code machine (rythme build --native)\n  --against OLD.json  comparer avec un rapport gardé avant\n  --format json       le rapport en JSON : `> avant.json` le garde\n  Les mots après `--` sont les arguments de chaque programme. Ce que les\n  programmes affichent n'est pas montré. Code de sortie : 1 si un programme\n  s'arrête sur une erreur, ou est plus lent que dans le rapport de `--against`."
        ),
        "check" => t!(
            "  --format json   the problems as JSON, for tools and AI assistants\n  A folder checks every .ry file inside it; at the root of a project,\n  `rythme check` checks the files of the project.\n  Exit code: 0 without errors (warnings allowed), 1 with errors.",
            "  --format json   les problèmes en JSON, pour les outils et les assistants d'IA\n  Un dossier vérifie chaque fichier .ry qu'il contient ; à la racine d'un\n  projet, `rythme check` vérifie les fichiers du projet.\n  Code de sortie : 0 sans erreur (avertissements permis), 1 avec des erreurs."
        ),
        "test" => t!(
            "  --filter NAME   only the tests whose name contains NAME\n  --seed N        the same draws of random on every run\n  --watch         run the tests again whenever a file changes\n  --sandbox       no files, folders, environment variables, network\n                  nor other programs\n  --format json   the results as JSON\n  Exit code: 0 when every test passes, 1 otherwise.",
            "  --filter NOM    seulement les tests dont le nom contient NOM\n  --seed N        les mêmes tirages de random à chaque fois\n  --watch         relancer les tests dès qu'un fichier change\n  --sandbox       ni fichiers, ni dossiers, ni variables d'environnement,\n                  ni réseau, ni autres programmes\n  --format json   les résultats en JSON\n  Code de sortie : 0 quand tous les tests passent, 1 sinon."
        ),
        "fmt" => t!(
            "  --check         only check, for continuous integration: exit code 1 when a\n                  file must be formatted\n  A folder formats all its .ry files; `-` reads the code from the standard\n  input and writes it formatted.",
            "  --check         vérifier seulement, pour l'intégration continue : code de\n                  sortie 1 quand un fichier doit être mis en forme\n  Un dossier met en forme tous ses fichiers .ry ; `-` lit le code sur l'entrée\n  standard et l'écrit mis en forme."
        ),
        "fix" => t!(
            "  --dry-run       only show the changes, as a diff\n  --all           also apply the fixes that are only likely\n  --format json   the fixes as JSON\n  Exit code: 0 when no error is left, 1 otherwise (with --dry-run: 1 when\n  something would change).",
            "  --dry-run       montrer seulement les changements, comme un diff\n  --all           appliquer aussi les corrections seulement probables\n  --format json   les corrections en JSON\n  Code de sortie : 0 quand il ne reste aucune erreur, 1 sinon (avec --dry-run :\n  1 quand quelque chose changerait)."
        ),
        "steps" => t!(
            "  --max N         show at most N steps\n  --width N       cut the lines at N characters (20 at least)\n  Without an expression, the steps of the whole file, line after line.",
            "  --max N         montrer au plus N étapes\n  --width N       couper les lignes à N caractères (20 au moins)\n  Sans expression, les étapes de tout le fichier, ligne après ligne."
        ),
        "debug" => t!(
            "  In the debugger, `help` lists its commands: break, run, next, step,\n  finish, where, print, locals, quit.",
            "  Dans le débogueur, `help` liste ses commandes : break, run, next, step,\n  finish, where, print, locals, quit."
        ),
        "dap" => t!(
            "  Your editor starts it: the VS Code extension does, for the debugger type `rythme`.",
            "  Votre éditeur le lance : l'extension VS Code le fait, pour le type de débogueur `rythme`."
        ),
        "exercise" => t!(
            "  list            the exercises, from the easiest\n  start NAME      write the file of an exercise, to complete\n  check FILE.ry   run its tests and give hints",
            "  list            les exercices, du plus facile au plus difficile\n  start NOM       écrire le fichier d'un exercice, à compléter\n  check FICHIER   lancer ses tests et donner des indices"
        ),
        "install" => t!(
            "  facile          install Facile, the web framework, beside rythme\n  --version TAG   with facile: this version, like v0.2.0 (without it, the latest)\n  --dir FOLDER    with facile: in this folder\n  Alone, at the root of a project: what [dependencies] of rythme.toml asks for.",
            "  facile            installer Facile, le framework web, à côté de rythme\n  --version TAG     avec facile : cette version, comme v0.2.0 (sans elle, la dernière)\n  --dir DOSSIER     avec facile : dans ce dossier\n  Seule, à la racine d'un projet : ce que demande [dependencies] de rythme.toml."
        ),
        "build" => format!("{}\n{}", t!(
            "  -o OUTPUT       the program to write (by default the name of the file\n                  without .ry, with .exe for Windows)\n  --native        machine code: the same program, often several times faster\n                  (downloads its compiler the first time)\n  --for SYSTEM    for another system: linux-x86_64, linux-arm64, macos-arm64,\n                  macos-x86_64, windows-x86_64, windows-arm64, or wasm\n                  (WebAssembly: one file for all of them); downloads\n                  the rythme of that system\n  The program is checked first, and holds every file it uses. Its arguments\n  are all for args() and options(). At the root of a project, `rythme build`\n  makes its program. Built for macOS on another system, it may need\n  `codesign --force -s - PROGRAM` on the Mac.",
            "  -o SORTIE       le programme à écrire (par défaut le nom du fichier sans\n                  .ry, avec .exe pour Windows)\n  --native        du code machine : le même programme, souvent plusieurs fois\n                  plus rapide (télécharge son compilateur la première fois)\n  --for SYSTÈME   pour un autre système : linux-x86_64, linux-arm64, macos-arm64,\n                  macos-x86_64, windows-x86_64, windows-arm64, ou wasm\n                  (WebAssembly : un seul fichier pour tous) ;\n                  télécharge le rythme de ce système\n  Le programme est d'abord vérifié, et contient chaque fichier qu'il utilise.\n  Ses arguments sont tous pour args() et options(). À la racine d'un projet,\n  `rythme build` fait son programme. Construit pour macOS sur un autre\n  système, il peut demander `codesign --force -s - PROGRAMME` sur le Mac."
        ), t!(
            "  Only the Rythme files (`use`) are inside. The files that the program reads\n  (read_file...) are not: give them with it. They are looked for in the current\n  folder, the one where the program is started.",
            "  Seuls les fichiers Rythme (`use`) sont à l'intérieur. Les fichiers que le\n  programme lit (read_file...) n'y sont pas : donnez-les avec lui. Ils sont\n  cherchés dans le dossier actuel, celui où le programme est lancé."
        )),
        "search" => t!(
            "  --format json   the packages found as JSON\n  --update        with a package index: download its newest copy first\n  Without words, every package (on a registry, the 100 newest).",
            "  --format json   les paquets trouvés en JSON\n  --update        avec un index des paquets : télécharger d'abord sa copie la plus récente\n  Sans mots, tous les paquets (sur un registre, les 100 plus récents)."
        ),
        "info" => t!(
            "  --format json   the package and its versions as JSON\n  --update        with a package index: download its newest copy first",
            "  --format json   le paquet et ses versions en JSON\n  --update        avec un index des paquets : télécharger d'abord sa copie la plus récente"
        ),
        "add" => t!(
            "  NAME@RANGE      a range of versions, like mathlib@1.2; without a range,\n                  the newest version\n  rythme.toml gets the range, rythme.lock the exact version and its checksum.",
            "  NOM@INTERVALLE  un intervalle de versions, comme mathlib@1.2 ; sans\n                  intervalle, la version la plus récente\n  rythme.toml reçoit l'intervalle, rythme.lock la version exacte et sa somme de contrôle."
        ),
        "update" => t!(
            "  Without names, every dependency. rythme.toml does not change;\n  rythme.lock gets the new versions.",
            "  Sans noms, toutes les dépendances. rythme.toml ne change pas ;\n  rythme.lock reçoit les nouvelles versions."
        ),
        "publish" => t!(
            "  Checks rythme.toml, rythme check and rythme test, makes the archive\n  (rythme.toml, the .ry files, README, LICENSE, CHANGELOG), shows its files,\n  then sends it with the token of rythme login (or RYTHME_TOKEN).\n  --dry-run         check and show, send nothing\n  --verify FILE...  with a package index of git: its check of its entries",
            "  Vérifie rythme.toml, rythme check et rythme test, fait l'archive\n  (rythme.toml, les fichiers .ry, README, LICENSE, CHANGELOG), montre ses\n  fichiers, puis l'envoie avec le jeton de rythme login (ou RYTHME_TOKEN).\n  --dry-run         vérifier et montrer, ne rien envoyer\n  --verify FICHIER...  avec un index des paquets de git : la vérification de ses entrées"
        ),
        "audit" => t!(
            "  For each package of rythme.lock: is it signed with the key of its author,\n  and did a file change since? Nothing is downloaded, nothing runs. The code\n  of the command is 1 when a package is not what rythme.lock says.",
            "  Pour chaque paquet de rythme.lock : est-il signé avec la clé de son auteur,\n  et un fichier a-t-il changé depuis ? Rien n'est téléchargé, rien n'est lancé.\n  Le code de la commande est 1 quand un paquet n'est pas ce que dit rythme.lock."
        ),
        "yank" => t!(
            "  A withdrawn version is never chosen again, but the projects whose\n  rythme.lock has it still install it. --undo brings it back. Owners only.",
            "  Une version retirée n'est plus jamais choisie, mais les projets dont le\n  rythme.lock l'a l'installent encore. --undo la rétablit. Propriétaires seulement."
        ),
        "login" => t!(
            "  Paste a token made on the account page of the registry; it is kept in\n  RYTHME_HOME/credentials.toml, readable only by you. Also: rythme login < file.",
            "  Collez un jeton créé sur la page du compte du registre ; il est gardé dans\n  RYTHME_HOME/credentials.toml, lisible par vous seul. Aussi : rythme login < fichier."
        ),
        "help" => t!(
            "  `rythme help` shows what a newcomer needs, `rythme help --all` every command\n  and topic, `rythme help essentials` the functions most programs need,\n  `rythme help builtins` every function, `rythme help llms` the whole language\n  in one text (for AI assistants).",
            "  `rythme help` montre ce dont on a besoin pour commencer, `rythme help --all`\n  chaque commande et chaque sujet, `rythme help essentials` les fonctions dont la\n  plupart des programmes ont besoin, `rythme help builtins` chaque fonction,\n  `rythme help llms` tout le langage en un texte (pour les assistants d'IA)."
        ),
        "explain" => t!(
            "  Without a code, the list of the codes; --format json gives them all.",
            "  Sans code, la liste des codes ; --format json les donne tous."
        ),
        "-e" => t!(
            "  The value of the last expression is shown, unless it is ().",
            "  La valeur de la dernière expression est affichée, sauf si c'est ()."
        ),
        "repl" => t!("  `:help` lists the commands of the interactive mode.", "  `:help` liste les commandes du mode interactif."),
        "version" => t!(
            "  --verbose       also the system, the languages, the functions and the formats",
            "  --verbose       aussi le système, les langues, les fonctions et les formats"
        ),
        "completions" => format!(
            "  bash         rythme completions bash > ~/.local/share/bash-completion/completions/rythme\n  zsh          rythme completions zsh > \"${{fpath[1]}}/_rythme\"\n  fish         rythme completions fish > ~/.config/fish/completions/rythme.fish\n  powershell   rythme completions powershell >> $PROFILE\n  {}",
            t!("Then open a new shell.", "Ouvrez ensuite un nouveau shell.")
        ),
        "man" => t!(
            "  rythme man > rythme.1 && man ./rythme.1\n  To install it: put rythme.1 in a folder of the manual pages, like\n  ~/.local/share/man/man1.",
            "  rythme man > rythme.1 && man ./rythme.1\n  Pour l'installer : placez rythme.1 dans un dossier des pages de manuel,\n  comme ~/.local/share/man/man1."
        ),
        _ => String::new(),
    }
}

pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name || c.aliases.contains(&name))
}

/// Is this word a command (`run`, `lancer`, `--version`...)?
pub fn is_command(word: &str) -> bool {
    find(word).is_some() || matches!(word, "--help" | "-h" | "--version" | "-V")
}

/// The usage of a command, as `rythme CMD --help` shows it.
pub fn usage(name: &str) -> Option<String> {
    let c = find(name)?;
    let mut out = format!("{}\n  {}\n", c.synopsis, about(c.name));
    let more = details(c.name);
    if !more.is_empty() {
        out.push_str(&format!("\n{more}\n"));
    }
    let codes = lang::codes();
    out.push_str(&t!(
        "\nOptions of every command: --lang CODE ({codes}), --no-color\n",
        "\nOptions de toutes les commandes : --lang CODE ({codes}), --no-color\n"
    ));
    if let Some(topic) = c.topic {
        out.push_str(&t!("See also `rythme help {topic}`.\n", "Voir aussi `rythme help {topic}`.\n"));
    }
    Some(out)
}
