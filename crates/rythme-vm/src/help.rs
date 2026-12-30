//! Help everywhere: topics, function documentation, error explanations and
//! a guided tour, in English and in French (and in the languages of
//! `macros/i18n/`, see [`crate::lang`]).

use std::cell::RefCell;
use std::collections::HashMap;

use crate::ast::Item;
use crate::builtins::{self, Builtin, Category, BUILTINS};
use crate::interp::{Interp, Wrap};
use crate::lang::pick;
use crate::source;
use crate::suggest;
use crate::symbol::Sym;
use crate::value::Value;

thread_local! {
    /// The constructors of the program that is running whose code writes
    /// types (`Circle(radius: Float)`) or whose type has parameters
    /// (`type Tree(a)`), by the name the interpreter stores each one under:
    /// their signature and their type, for `help(Circle)`.
    static WRITTEN: RefCell<HashMap<Sym, (String, String)>> = RefCell::new(HashMap::new());
}

/// Notes the types written for the constructors of a module about to run
/// (`stored`: the name the interpreter stores a name of the module under),
/// so that `help(Circle)` shows them. Running never looks at them.
pub fn note_types(items: &[Item], stored: impl Fn(Sym) -> Sym) {
    WRITTEN.with(|w| {
        let mut w = w.borrow_mut();
        for item in items {
            let Item::Type(t) = item else { continue };
            for v in &t.variants {
                if t.params.is_empty() && v.types.iter().all(Option::is_none) {
                    w.remove(&stored(v.name));
                } else {
                    w.insert(stored(v.name), (v.signature(), t.header()));
                }
            }
        }
    });
}

mod more;
mod notes;
mod programs;
mod window;

/// Topic names, in the order of the guided tour, with their aliases in the other languages.
pub const TOPICS: &[(&str, &[&str])] = &[
    (
        "start",
        &[
            "intro",
            "debut",
            "début",
            "commencer",
            "inicio",
            "empezar",
            "einstieg",
            "anfang",
            "comecar",
            "começar",
            "开始",
            "入门",
            "inizio",
            "iniziare",
            "はじめに",
            "入門",
        ],
    ),
    (
        "essentials",
        &[
            "essential",
            "basics",
            "essentiel",
            "essentiels",
            "esencial",
            "esenciales",
            "grundlagen",
            "wesentliches",
            "essencial",
            "essenciais",
            "要点",
            "基础",
            "essenziale",
            "essenziali",
            "基本",
            "variable",
            "variables",
            "name",
            "names",
            "nom",
            "noms",
            "number",
            "numbers",
            "nombre",
            "nombres",
            "calcul",
            "calculs",
            "argent",
            "money",
        ],
    ),
    (
        "syntax",
        &[
            "//",
            "division",
            "syntaxe",
            "sintaxis",
            "sintaxe",
            "语法",
            "sintassi",
            "構文",
            "operator",
            "operators",
            "operateurs",
            "opérateurs",
            "comment",
            "comments",
            "commentaire",
            "commentaires",
        ],
    ),
    (
        "functions",
        &[
            "fonctions",
            "fn",
            "funciones",
            "funktionen",
            "funcoes",
            "funções",
            "函数",
            "funzioni",
            "関数",
            "function",
            "fonction",
            "funcion",
            "función",
            "funktion",
            "funcao",
            "função",
            "funzione",
            "scope",
            "portee",
            "portée",
            "closure",
            "closures",
            "fermeture",
        ],
    ),
    ("lists", &["listes", "list", "liste", "listas", "listen", "列表", "lista", "リスト", "comprehension", "compréhension"]),
    (
        "text",
        &[
            "texte",
            "texts",
            "textes",
            "string",
            "texto",
            "textos",
            "文本",
            "testo",
            "testi",
            "テキスト",
            "文字列",
            "strings",
            "chaine",
            "chaîne",
            "chaines",
            "chaînes",
        ],
    ),
    (
        "records",
        &[
            "enregistrements",
            "record",
            "enregistrement",
            "registros",
            "registro",
            "datensatz",
            "datensaetze",
            "datensätze",
            "记录",
            "レコード",
            "json",
        ],
    ),
    (
        "dicts",
        &[
            "dict",
            "dictionaries",
            "dictionary",
            "set",
            "sets",
            "dictionnaires",
            "dictionnaire",
            "ensembles",
            "ensemble",
            "hash",
            "hashmap",
            "diccionarios",
            "diccionario",
            "conjuntos",
            "conjunto",
            "woerterbuch",
            "wörterbuch",
            "mengen",
            "menge",
            "dicionarios",
            "dicionários",
            "dicionario",
            "dicionário",
            "字典",
            "集合",
            "dizionari",
            "dizionario",
            "insiemi",
            "insieme",
            "辞書",
        ],
    ),
    (
        "types",
        &[
            "type",
            "tipos",
            "typen",
            "typ",
            "类型",
            "annotations",
            "annotation",
            "written-types",
            "types-ecrits",
            "types-écrits",
            "anotaciones",
            "annotationen",
            "anotacoes",
            "anotações",
            "类型注解",
            "tipi",
            "tipo",
            "型",
        ],
    ),
    (
        "promises",
        &[
            "promesses",
            "promesse",
            "contracts",
            "contract",
            "contrats",
            "contrat",
            "promesas",
            "contratos",
            "versprechen",
            "verträge",
            "vertrag",
            "promessas",
            "承诺",
            "契约",
            "promessa",
            "contratti",
            "約束",
            "契約",
        ],
    ),
    ("match", &["patterns", "motifs", "patrones", "muster", "padroes", "padrões", "模式", "匹配", "パターン"]),
    ("errors", &["erreurs", "option", "result", "?", "errores", "fehler", "erros", "错误", "errori", "エラー", "exception", "exceptions"]),
    (
        "functional",
        &[
            "fonctionnel",
            "loops",
            "boucles",
            "funcional",
            "bucles",
            "funktional",
            "schleifen",
            "lacos",
            "laços",
            "函数式",
            "循环",
            "funzionale",
            "cicli",
            "関数型",
            "ループ",
            "loop",
            "boucle",
            "bucle",
            "schleife",
            "laco",
            "laço",
            "ciclo",
        ],
    ),
    ("tests", &["test", "pruebas", "prueba", "testes", "teste", "测试", "テスト"]),
    (
        "exercises",
        &[
            "exercices",
            "exercise",
            "exercice",
            "ejercicios",
            "ejercicio",
            "uebungen",
            "übungen",
            "exercicios",
            "exercícios",
            "练习",
            "esercizi",
            "esercizio",
            "練習問題",
            "練習",
        ],
    ),
    (
        "modules",
        &[
            "use",
            "files",
            "fichiers",
            "modulos",
            "módulos",
            "archivos",
            "module",
            "dateien",
            "arquivos",
            "模块",
            "文件",
            "moduli",
            "モジュール",
            "ファイル",
        ],
    ),
    (
        "system",
        &[
            "systeme",
            "système",
            "folders",
            "folder",
            "dossiers",
            "dossier",
            "paths",
            "path",
            "chemins",
            "chemin",
            "stdin",
            "exit-codes",
            "sistema",
            "carpetas",
            "rutas",
            "ordner",
            "pfade",
            "pastas",
            "caminhos",
            "系统",
            "cartelle",
            "percorsi",
            "システム",
            "file",
            "fichier",
            "io",
            "archivo",
            "datei",
            "arquivo",
        ],
    ),
    (
        "other_languages",
        &[
            "other-languages",
            "languages",
            "langages",
            "autres_langages",
            "programs",
            "program",
            "programmes",
            "programme",
            "programas",
            "programa",
            "programme starten",
            "programmi",
            "programma",
            "程序",
            "プログラム",
            "command",
            "commands",
            "commande",
            "commandes",
            "subprocess",
            "shell",
            "bash",
            "rust",
            "go",
            "golang",
        ],
    ),
    (
        "projects",
        &[
            "project",
            "projet",
            "projets",
            "new",
            "install",
            "dependencies",
            "dépendances",
            "dependances",
            "rythme.toml",
            "proyectos",
            "proyecto",
            "projekte",
            "projekt",
            "projetos",
            "projeto",
            "项目",
            "progetti",
            "progetto",
            "プロジェクト",
        ],
    ),
    (
        "packages",
        &[
            "package",
            "paquets",
            "paquet",
            "index",
            "registry",
            "publish",
            "publier",
            "semver",
            "paquetes",
            "paquete",
            "pakete",
            "paket",
            "pacotes",
            "pacote",
            "包",
            "软件包",
            "pacchetti",
            "pacchetto",
            "パッケージ",
            "registre",
            "login",
            "audit",
            "yank",
        ],
    ),
    (
        "dates",
        &[
            "date",
            "heure",
            "heures",
            "temps",
            "calendar",
            "calendrier",
            "datetime",
            "fechas",
            "fecha",
            "hora",
            "datum",
            "zeit",
            "kalender",
            "datas",
            "data",
            "horas",
            "日期",
            "时间",
            "日付",
            "日時",
        ],
    ),
    (
        "regex",
        &[
            "regexp",
            "regexes",
            "regular-expressions",
            "expressions-regulieres",
            "expressions-régulières",
            "re",
            "expresiones-regulares",
            "regulaere-ausdruecke",
            "reguläre-ausdrücke",
            "expressoes-regulares",
            "expressões-regulares",
            "正则表达式",
            "正则",
            "正規表現",
        ],
    ),
    (
        "csv",
        &[
            "tableur",
            "tableurs",
            "spreadsheet",
            "spreadsheets",
            "hoja-de-calculo",
            "hojas-de-calculo",
            "tabellenkalkulation",
            "planilha",
            "planilhas",
            "表格",
            "excel",
        ],
    ),
    (
        "random",
        &[
            "seed",
            "graine",
            "hasard",
            "aleatoire",
            "aléatoire",
            "azar",
            "semilla",
            "aleatorio",
            "zufall",
            "acaso",
            "semente",
            "随机",
            "种子",
            "caso",
            "乱数",
        ],
    ),
    (
        "ml",
        &[
            "ai",
            "ia",
            "ki",
            "machine-learning",
            "apprentissage",
            "apprentissage-automatique",
            "aprendizaje",
            "aprendizaje-automatico",
            "maschinelles-lernen",
            "aprendizado",
            "aprendizado-de-maquina",
            "neural",
            "neurones",
            "人工智能",
            "机器学习",
            "機械学習",
        ],
    ),
    ("server", &["serveur", "servidor", "http", "web", "webserver", "服务器", "サーバー"]),
    (
        "terminal",
        &[
            "term",
            "console",
            "tui",
            "keyboard",
            "keys",
            "colors",
            "clavier",
            "touches",
            "couleurs",
            "teclado",
            "tastatur",
            "terminale",
            "终端",
            "ターミナル",
        ],
    ),
    ("repl", &["interactive", "interactif", "interactivo", "interaktiv", "interativo", "交互", "対話モード"]),
    (
        "fmt",
        &[
            "formater",
            "formatage",
            "formatting",
            "style",
            "mise-en-forme",
            "formatear",
            "formatieren",
            "formatar",
            "formatacao",
            "formatação",
            "格式化",
            "整形",
        ],
    ),
    (
        "doc",
        &[
            "documentation",
            "documenter",
            "docs",
            "documentacion",
            "documentación",
            "dokumentation",
            "documentacao",
            "documentação",
            "文档",
            "documentazione",
            "ドキュメント",
        ],
    ),
    (
        "steps",
        &[
            "etapes",
            "étapes",
            "step",
            "etape",
            "étape",
            "stepper",
            "pas-a-pas",
            "pas-à-pas",
            "pasos",
            "paso",
            "paso-a-paso",
            "schritte",
            "schritt-fuer-schritt",
            "schritt-für-schritt",
            "passos",
            "passo-a-passo",
            "步骤",
            "passi",
            "ステップ",
        ],
    ),
    (
        "debug",
        &[
            "debugger",
            "debogueur",
            "débogueur",
            "deboguer",
            "déboguer",
            "breakpoint",
            "breakpoints",
            "dap",
            "depurador",
            "depurar",
            "debuggen",
            "调试",
            "调试器",
            "デバッガー",
            "デバッグ",
        ],
    ),
    ("bench", &["mesurer", "benchmark", "benchmarks", "measure", "faster", "medir", "misurare", "messen", "基准测试", "ベンチマーク"]),
    (
        "profile",
        &[
            "profiler",
            "profiling",
            "profil",
            "speed",
            "vitesse",
            "slow",
            "lent",
            "performance",
            "perfil",
            "profilo",
            "rendimiento",
            "velocidad",
            "leistung",
            "geschwindigkeit",
            "desempenho",
            "velocidade",
            "prestazioni",
            "velocità",
            "性能",
            "速度",
            "プロファイル",
        ],
    ),
    (
        "editors",
        &["editor", "lsp", "editeurs", "éditeurs", "editeur", "éditeur", "vscode", "ide", "editores", "editoren", "编辑器", "エディター"],
    ),
    ("python", &["py", "python3"]),
    ("ruby", &["rb", "rubyist", "blocks", "blocs", "symbols", "symboles"]),
    ("javascript", &["js", "node", "nodejs", "deno", "typescript", "ts", "ecmascript", "mdn"]),
    ("rebol", &["rebol2", "rebol3", "r3"]),
    (
        "builtins",
        &[
            "functions-list",
            "fonctions-integrees",
            "library",
            "bibliotheque",
            "bibliothèque",
            "stdlib",
            "biblioteca",
            "funciones-integradas",
            "eingebaute-funktionen",
            "bibliothek",
            "funcoes-embutidas",
            "funções-embutidas",
            "内置函数",
            "predefinite",
            "組み込み関数",
        ],
    ),
    (
        "window",
        &[
            "windows",
            "games",
            "game",
            "gui",
            "fenetre",
            "fenêtre",
            "fenetres",
            "fenêtres",
            "jeux",
            "jeu",
            "ventana",
            "ventanas",
            "juegos",
            "fenster",
            "spiele",
            "janela",
            "janelas",
            "jogos",
            "窗口",
            "游戏",
            "finestra",
            "finestre",
            "giochi",
            "ウィンドウ",
            "ゲーム",
        ],
    ),
];

/// Everyday words, and those of other languages, that a keyword or a
/// function answers: `rythme help si` shows the page of `if`.
const WORDS: &[(&str, &[&str])] = &[
    ("if", &["si", "condition", "conditions", "wenn", "se"]),
    ("then", &["alors", "entonces", "dann", "entao", "então", "allora"]),
    ("else", &["sinon", "sino", "sonst", "senao", "senão", "altrimenti"]),
    ("for", &["pour", "para", "fuer", "für", "per"]),
    ("while", &["tant", "tant que", "tantque", "tant_que", "mientras", "solange", "enquanto", "mentre"]),
    ("end", &["fin", "fim", "ende", "fine"]),
    ("async", &["task", "tasks", "tache", "tâche", "taches", "tâches", "parallel", "parallele", "parallèle", "concurrency"]),
    ("async", &["promise", "promises", "thread", "threads"]),
    ("input", &["question", "questions", "demander", "prompt", "saisie", "saisir"]),
    ("round", &["arrondir", "arrondi", "rounding", "decimals", "decimales", "décimales"]),
    ("sort", &["sorting", "tri", "trier"]),
    ("format", &["align", "alignment", "aligner", "alignement"]),
];

fn canonical_topic(name: &str) -> Option<&'static str> {
    let name = name.trim().to_lowercase();
    TOPICS.iter().find(|(t, aliases)| *t == name || aliases.contains(&name.as_str())).map(|(t, _)| *t)
}

pub fn overview() -> String {
    let v = crate::VERSION;
    t!(
        r#"Rythme {v} — help

Commands
  rythme                    interactive mode (try code line by line)
  rythme file.ry            run a program
  rythme run --seed 42 f.ry run it with the same draws of random every time
  rythme check file.ry      find problems without running the program
  rythme verify file.ry     say which promises are proved (rythme help promises)
  rythme fix file.ry        apply the safe fixes of those problems (--dry-run: only show them)
  rythme test file.ry       run the tests of a file (or of a folder)
  rythme fmt file.ry        give the code its official layout (--check: only check)
  rythme doc file.ry        write its documentation, in Markdown (--html: a web page)
  rythme steps file.ry      show the calculation step by step (fib(3) → fib(2) + fib(1) → ...)
  rythme debug file.ry      pause the program where you want and look at its values
  rythme profile file.ry    show where the program spends its time
  rythme bench a.ry b.ry    say how long programs take, and which one is faster
  rythme exercise           exercises checked automatically (list, start, check)
  rythme new NAME           create a project (rythme.toml, src/, tests/)
  rythme install            download the dependencies of the project
  rythme add NAME           add a package of the registry to the project (rythme search WORDS finds them)
  rythme learn              guided tour of the language, step by step
  rythme help TOPIC         help on a topic or a function
  rythme explain E003       explain an error code
  rythme help llms          the whole language in one text, for AI assistants
  rythme -e "code"          run a piece of code
  rythme lsp                language server, for editors (VS Code, Neovim...)
  rythme mcp                server for AI assistants (Model Context Protocol)
  option --lang CODE        language of the messages: en, fr, es, de, pt, zh, it, ja (or RYTHME_LANG)

Topics (rythme help TOPIC)
  start       the language in one minute
  essentials  the notions and the functions most programs need
  syntax      the whole syntax on one page
  functions   functions, |>, recursion
  lists       lists and their functions
  text        texts
  records     records {{name: value}}
  dicts       dictionaries and sets: dict(...), set(...)
  types       your own types, and types written in the code
  promises    what a function needs and gives, checked: requires, ensures
  match       choosing according to the shape of a value
  errors      Option, Result and ?
  functional  loops (for, while), and the functions that replace them
  tests       writing and running tests
  exercises   exercises to learn, with their tests
  modules     using several files
  system      files, folders, paths, options, input, exit codes
  projects    projects and packages: rythme new, rythme.toml, rythme install
  packages    the registry of packages: rythme search, add, publish, login
  dates       dates and times: now(), today(), calendar, ISO 8601
  regex       searching, cutting and replacing with regular expressions
  csv         the tables of spreadsheets: csv_parse, csv_records, csv_format
  random      chance, and the same draws again with a seed
  ml          machine learning and AI: vectors, statistics, slopes, charts, HTTP
  server      a small web server: serve(port handler)
  terminal    colors, the cursor, keys one at a time: menus and games
  repl        the interactive mode
  fmt         the official layout of the code (rythme fmt)
  doc         documentation from the ## comments (rythme doc)
  steps       the calculation shown step by step (rythme steps)
  debug       the debugger: breakpoints, line by line, values (rythme debug)
  profile     where a program spends its time (rythme profile)
  bench       how long programs take, compared (rythme bench)
  editors     Rythme in your editor (VS Code, Neovim, Helix...)
  python      coming from Python: what changes, side by side
  ruby        coming from Ruby: blocks, symbols, method chains
  javascript  coming from JavaScript: its standard library in Rythme
  rebol       coming from REBOL: a few words, read and write, probe
  builtins    every built-in function

A specific function: rythme help map
"#,
        r#"Rythme {v} — aide

Commandes
  rythme                    mode interactif (essayer du code ligne par ligne)
  rythme fichier.ry         lancer un programme
  rythme run --seed 42 f.ry le lancer avec les mêmes tirages de random à chaque fois
  rythme check fichier.ry   trouver les problèmes sans lancer le programme
  rythme prouver fichier.ry dire quelles promesses sont prouvées (rythme help promises)
  rythme fix fichier.ry     appliquer les corrections sûres de ces problèmes (--dry-run : les montrer seulement)
  rythme test fichier.ry    lancer les tests d'un fichier (ou d'un dossier)
  rythme fmt fichier.ry     mettre le code en forme (--check : vérifier seulement)
  rythme doc fichier.ry     écrire sa documentation, en Markdown (--html : une page web)
  rythme etapes fichier.ry  montrer le calcul étape par étape (fib(3) → fib(2) + fib(1) → ...)
  rythme debug fichier.ry   mettre le programme en pause où vous voulez et regarder ses valeurs
  rythme profile fichier.ry montrer où le programme passe son temps
  rythme bench a.ry b.ry    dire combien de temps prennent des programmes, et lequel est le plus rapide
  rythme exercise           exercices corrigés automatiquement (list, start, check)
  rythme new NOM            créer un projet (rythme.toml, src/, tests/)
  rythme install            télécharger les dépendances du projet
  rythme add NOM            ajouter un paquet du registre au projet (rythme search MOTS les trouve)
  rythme learn              visite guidée du langage, pas à pas
  rythme help SUJET         aide sur un sujet ou une fonction
  rythme explain E003       expliquer un code d'erreur
  rythme help llms          tout le langage en un texte, pour les assistants d'IA
  rythme -e "code"          exécuter un morceau de code
  rythme lsp                serveur de langage, pour les éditeurs (VS Code, Neovim...)
  rythme mcp                serveur pour les assistants d'IA (Model Context Protocol)
  option --lang CODE        langue des messages : en, fr, es, de, pt, zh, it, ja (ou variable RYTHME_LANG)

Sujets (rythme help SUJET)
  start       le langage en une minute
  essentials  les notions et les fonctions dont la plupart des programmes ont besoin
  syntax      toute la syntaxe sur une page
  functions   fonctions, |>, récursion
  lists       listes et leurs fonctions
  text        textes
  records     enregistrements {{nom: valeur}}
  dicts       dictionnaires et ensembles : dict(...), set(...)
  types       vos propres types, et les types écrits dans le code
  promises    ce qu'il faut à une fonction et ce qu'elle donne, vérifié : requires, ensures
  match       choisir selon la forme d'une valeur
  errors      Option, Result et ?
  functional  les boucles (for, while), et les fonctions qui les remplacent
  tests       écrire et lancer des tests
  exercises   des exercices pour apprendre, avec leurs tests
  modules     utiliser plusieurs fichiers
  system      fichiers, dossiers, chemins, options, entrée, codes de sortie
  projects    projets et paquets : rythme new, rythme.toml, rythme install
  packages    le registre des paquets : rythme search, add, publish, login
  dates       dates et heures : now(), today(), calendrier, ISO 8601
  regex       chercher, découper et remplacer avec des expressions régulières
  csv         les tableaux des tableurs : csv_parse, csv_records, csv_format
  random      le hasard, et les mêmes tirages à nouveau avec une graine
  ml          apprentissage automatique et IA : vecteurs, statistiques, pentes, graphiques, HTTP
  server      un petit serveur web : serve(port handler)
  terminal    les couleurs, le curseur, les touches une à une : menus et jeux
  repl        le mode interactif
  fmt         la mise en forme officielle du code (rythme fmt)
  doc         la documentation tirée des commentaires ## (rythme doc)
  steps       le calcul montré étape par étape (rythme etapes)
  debug       le débogueur : points d'arrêt, ligne par ligne, valeurs (rythme debug)
  profile     où un programme passe son temps (rythme profile)
  bench       combien de temps prennent des programmes, comparés (rythme bench)
  editors     Rythme dans votre éditeur (VS Code, Neovim, Helix...)
  python      venir de Python : ce qui change, côte à côte
  ruby        venir de Ruby : blocs, symboles, enchaînements de méthodes
  javascript  venir de JavaScript : sa bibliothèque standard en Rythme
  rebol       venir de REBOL : quelques mots, read et write, probe
  builtins    toutes les fonctions intégrées

Une fonction précise : rythme help map
"#
    ) + &window::overview()
}

/// `rythme help`: what a newcomer needs, in one screen. Everything else is
/// in [`overview`] (`rythme help --all`).
pub fn short_overview() -> String {
    let v = crate::VERSION;
    t!(
        r#"Rythme {v} — help
A simple programming language, where every error explains itself.

Start
  rythme file.ry            run a program
  rythme                    interactive mode (try code line by line)
  rythme learn              guided tour of the language, step by step
  rythme new NAME           create a project (rythme.toml, src/, tests/)
  rythme test file.ry       run the tests of a file (or of a folder)
  rythme help TOPIC         help on a topic or a function, like rythme help map

Topics to begin with
  start       the language in one minute
  essentials  the notions and the functions most programs need
  lists       lists and their functions
  text        texts
  errors      Option, Result and ?

Every command, topic and tool: rythme help --all
"#,
        r#"Rythme {v} — aide
Un langage de programmation simple, où chaque erreur s'explique.

Commencer
  rythme fichier.ry         lancer un programme
  rythme                    mode interactif (essayer du code ligne par ligne)
  rythme learn              visite guidée du langage, pas à pas
  rythme new NOM            créer un projet (rythme.toml, src/, tests/)
  rythme test fichier.ry    lancer les tests d'un fichier (ou d'un dossier)
  rythme help SUJET         aide sur un sujet ou une fonction, comme rythme help map

Sujets pour commencer
  start       le langage en une minute
  essentials  les notions et les fonctions dont la plupart des programmes ont besoin
  lists       listes et leurs fonctions
  text        textes
  errors      Option, Result et ?

Toutes les commandes, tous les sujets et les outils : rythme help --all
"#
    )
}

/// The text of a topic, or the documentation of a built-in function.
pub fn topic(name: &str) -> Option<String> {
    let builtin = builtins::lookup(name.trim());
    if let (Some(b), None) = (builtin, canonical_topic(name)) {
        let text = builtin_doc(b);
        // `run` is both a function and a command.
        #[cfg(not(target_os = "unknown"))]
        if let Some(usage) = crate::commands::usage(b.name) {
            return Some(format!("{text}\n\n{}\n{usage}", t!("The command:", "La commande :")));
        }
        return Some(text);
    }
    if let Some(text) = explain(name) {
        return Some(text);
    }
    if name.trim() == "pi" {
        return Some(t!("pi\n  The number π = 3.141592653589793.", "pi\n  Le nombre π = 3.141592653589793."));
    }
    if canonical_topic(name).is_none() {
        if let Some(text) = keyword_help(name.trim()) {
            return Some(text);
        }
        // `rythme help run`: the usage of the command.
        #[cfg(not(target_os = "unknown"))]
        if let Some(text) = crate::commands::usage(name.trim()) {
            return Some(text);
        }
        let word = name.trim().to_lowercase();
        if let Some((own, _)) = WORDS.iter().find(|(_, words)| words.contains(&word.as_str())) {
            return topic(own);
        }
    }
    let t = canonical_topic(name)?;
    if t == "builtins" {
        return Some(builtins_list());
    }
    let mut text = topic_text(t).to_string();
    if t == "types" {
        text.push_str(&format!("\n\n{}", pick(WRITTEN_EN, WRITTEN_FR)));
    }
    if let Some(extra) = more::extra(t) {
        text.push_str(&format!("\n\n{extra}"));
    }
    if let Some(note) = notes::note(t) {
        text.push_str(&format!("\n\n{note}"));
    }
    if name.trim().eq_ignore_ascii_case("json") {
        // The end of the page of records, which is about JSON only.
        if let Some(at) = text.find("\n\nJSON") {
            text = text[at..].trim_start().to_string();
        }
    }
    if let Some(b) = builtin {
        // `text` is both a topic and a function: show both.
        text.push_str(&format!("\n\n{}\n{}", t!("The function:", "La fonction :"), builtin_doc(b)));
    }
    Some(text)
}

/// Help when the topic is unknown: suggestions.
pub fn unknown_topic(name: &str) -> String {
    let mut names: Vec<&str> = TOPICS.iter().map(|(t, _)| *t).collect();
    names.extend(BUILTINS.iter().map(|b| b.name));
    let mut out = t!("No help found for `{name}`.", "Aucune aide trouvée pour `{name}`.");
    // The functions with this word in their name: `case` for `snake_case`.
    let word = name.trim().to_lowercase();
    let related: Vec<String> = BUILTINS
        .iter()
        .filter(|b| word.len() > 2 && b.name.split('_').any(|part| part == word))
        .take(8)
        .map(|b| format!("`{}`", b.name))
        .collect();
    // A typo rarely changes the first letter: `lenth` is `len`, `json` is not `asin`.
    let first = |s: &str| s.chars().next().map(|c| c.to_ascii_lowercase());
    let typo = |best: &str| first(best) == first(name) || suggest::distance(name, best) < 2;
    if name == "main" {
        out.push_str(&t!(
            "\n`main` is a name like any other: a program runs its lines from top to bottom.\nIf you write a function `main`, call it on the last line: `main()`",
            "\n`main` est un nom comme un autre : un programme exécute ses lignes de haut en bas.\nSi vous écrivez une fonction `main`, appelez-la à la dernière ligne : `main()`"
        ));
    } else if let Some(h) = suggest::alias_hint(name).or_else(|| suggest::foreign_keyword_hint(name)) {
        out.push_str(&format!("\n{h}"));
    } else if !related.is_empty() {
        out.push_str(&t!("\nFunctions with this word: {}", "\nFonctions avec ce mot : {}", related.join(", ")));
    } else if let Some(best) = suggest::closest(name, names.iter().copied().filter(|n| typo(n))) {
        out.push_str(&t!("\nDid you mean `{best}`?", "\nVouliez-vous dire `{best}` ?"));
    }
    out.push_str(&t!("\nSee the list of topics with `rythme help`.", "\nVoyez la liste des sujets avec `rythme help`."));
    out
}

/// Every keyword, explained: (keyword, English, French, example, topic).
const KEYWORD_DOCS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "fn",
        "Defines a function: `fn name(x) = expression`, or with its body on the following lines, finished by `end`. Without a name, `fn(x) = x * 2` is an anonymous function.",
        "Définit une fonction : `fn nom(x) = expression`, ou avec son corps sur les lignes suivantes, terminé par `end`. Sans nom, `fn(x) = x * 2` est une fonction anonyme.",
        "fn double(x) = x * 2",
        "functions",
    ),
    (
        "async",
        "Before `fn`, at the top level of a file: `async fn name(x) = ...` defines a function whose call starts it at once and gives a Task; `await task` gives its result. Tasks run at the same time, on other cores: start several, then await them. `async` is a keyword only before `fn`; elsewhere it is a name like any other.",
        "Devant `fn`, au premier niveau d'un fichier : `async fn nom(x) = ...` définit une fonction dont l'appel la lance aussitôt et donne une Task ; `await tâche` donne son résultat. Les tâches tournent en même temps, sur d'autres cœurs : lancez-en plusieurs, puis attendez-les. `async` n'est un mot-clé que devant `fn` ; ailleurs, c'est un nom comme un autre.",
        "async fn square(x) = x * x\ntasks = [1 2 3] |> map(square)\nprint(await_all(tasks))    # [1 4 9]",
        "functions",
    ),
    (
        "await",
        "Before a value: `await task` waits for a task (the call of an `async fn`) and gives its result, like `await(task)`. An error in the task stops the program at the `await`. `await_all(tasks)` waits for a list of tasks. `await_for(task seconds)` waits no longer than that time. A channel (`channel()`, `send`, `close`) gives values while the task runs.",
        "Devant une valeur : `await tâche` attend une tâche (l'appel d'une `async fn`) et donne son résultat, comme `await(tâche)`. Une erreur dans la tâche arrête le programme au `await`. `await_all(tâches)` attend une liste de tâches. `await_for(tâche secondes)` n'attend que ce temps. Un canal (`channel()`, `send`, `close`) donne des valeurs pendant que la tâche tourne.",
        "async fn square(x) = x * x\nprint(await square(7) + 1)    # 50",
        "functions",
    ),
    (
        "if",
        "Chooses between two values, `if condition then value else other`, or does something only when a condition is true, without `else`. On several lines, it is closed by `end`.",
        "Choisit entre deux valeurs, `if condition then valeur else autre`, ou ne fait quelque chose que si une condition est vraie, sans `else`. Sur plusieurs lignes, il est fermé par `end`.",
        "sign = if n < 0 then \"negative\" else \"positive\"\nif n > 9 then print(\"big\")\nif n > 9 then\n  print(\"big\")\n  print(n)\nend",
        "syntax",
    ),
    (
        "then",
        "Separates the condition of an `if` from the value it gives when the condition is true.",
        "Sépare la condition d'un `if` de la valeur donnée quand la condition est vraie.",
        "if n < 0 then \"negative\" else \"positive\"",
        "syntax",
    ),
    (
        "else",
        "Gives the value of an `if` when the condition is false; `else if` chains several conditions. An `if` that only does something (`if ready then print(x)`) needs no `else`.",
        "Donne la valeur d'un `if` quand la condition est fausse ; `else if` enchaîne plusieurs conditions. Un `if` qui ne fait qu'agir (`if pret then print(x)`) n'a pas besoin de `else`.",
        "if n < 0 then \"negative\" else if n == 0 then \"zero\" else \"positive\"",
        "syntax",
    ),
    (
        "unless",
        "Removed in Rythme 3.0: write the opposite with `not`, `if not condition then a else b`. `rythme fix` rewrites it.",
        "Retiré dans Rythme 3.0 : écrivez le contraire avec `not`, `if not condition then a else b`. `rythme fix` le réécrit.",
        "if not (n < 0) then \"positive\" else \"negative\"",
        "syntax",
    ),
    (
        "match",
        "Chooses according to the shape of a value: one case per line, `pattern -> result`, finished by `end`. Cases are tried in order, and `rythme check` warns about forgotten cases.",
        "Choisit selon la forme d'une valeur : un cas par ligne, `motif -> résultat`, terminé par `end`. Les cas sont essayés dans l'ordre, et `rythme check` signale les cas oubliés.",
        "match list\n  [] -> \"empty\"\n  [x ..rest] -> \"starts with {x}\"\nend",
        "match",
    ),
    (
        "for",
        "Goes through a list, one element at a time: `for x in list do ... end` runs the body for each element, and gives `()`. The body may give new values to the names of the code around the loop (`total += x`). When the body follows `do` on the same line, the loop is complete without `end`: `for x in list do print(x)`. The name may be a pattern (`for [i x] in enumerate(xs)`); a dict gives two names, its key and its value; a set works too. The next turn always gives the name its next element, even if the body changed it: to skip some, use a `while`. A change of this name does not change the list: for that, write `for [i x] in enumerate(xs) do xs[i].hp -= 1`.",
        "Parcourt une liste, un élément à la fois : `for x in liste do ... end` exécute le corps pour chaque élément, et donne `()`. Le corps peut donner de nouvelles valeurs aux noms du code autour de la boucle (`total += x`). Quand le corps suit `do` sur la même ligne, la boucle est complète sans `end` : `for x in liste do print(x)`. Le nom peut être un motif (`for [i x] in enumerate(xs)`) ; un dictionnaire donne deux noms, sa clé et sa valeur ; un ensemble marche aussi. Le tour suivant donne toujours au nom l'élément suivant, même si le corps l'a changé : pour en sauter, utilisez un `while`. Changer ce nom ne change pas la liste : pour cela, écrivez `for [i x] in enumerate(xs) do xs[i].hp -= 1`.",
        "for name in [\"Ada\" \"Alan\"] do\n  print(\"Hello, {name}!\")\nend\ntotal = 0\nfor i in 1..3 do total += i * i\nprint(total)",
        "lists",
    ),
    (
        "while",
        "Repeats its body while a condition is true: `while condition do ... end`. The body gives a new value to a name the condition reads, or the loop never ends. When the body follows `do` on the same line, the loop is complete without `end`. It gives `()`.",
        "Répète son corps tant qu'une condition est vraie : `while condition do ... end`. Le corps donne une nouvelle valeur à un nom que la condition lit, sinon la boucle ne finit jamais. Quand le corps suit `do` sur la même ligne, la boucle est complète sans `end`. Elle donne `()`.",
        "n = 27\nsteps = 0\nwhile n != 1 do\n  n = if n % 2 == 0 then n // 2 else 3 * n + 1\n  steps += 1\nend\nprint(steps)",
        "functional",
    ),
    (
        "break",
        "Leaves the nearest loop at once: the program goes on after its `end`. Written alone, on its line or after `then`: `if x > 3 then break`. It gives no value. Outside of a loop, `break` is a name like any other.",
        "Quitte tout de suite la boucle la plus proche : le programme continue après son `end`. S'écrit seul, sur sa ligne ou après `then` : `if x > 3 then break`. Il ne donne aucune valeur. En dehors d'une boucle, `break` est un nom comme un autre.",
        "for x in [3 8 -1 5] do\n  if x < 0 then break\n  print(x)\nend\nprint(\"done\")",
        "functional",
    ),
    (
        "continue",
        "Goes on at once with the next turn of the nearest loop: the rest of the body does not run this time. Written alone, on its line or after `then`: `if x < 0 then continue`. It gives no value. Outside of a loop, `continue` is a name like any other.",
        "Passe tout de suite au tour suivant de la boucle la plus proche : la suite du corps ne s'exécute pas cette fois. S'écrit seul, sur sa ligne ou après `then` : `if x < 0 then continue`. Il ne donne aucune valeur. En dehors d'une boucle, `continue` est un nom comme un autre.",
        "for x in [3 8 -1 5] do\n  if x < 0 then continue\n  print(x)\nend",
        "functional",
    ),
    (
        "return",
        "Leaves the function at once, with a value: `return value` (`return` alone gives `()`). The last line of a function already gives its value: `return` is for leaving earlier, from an `if` or a loop. In a `fn(x) ... end` given to `each`, it leaves only that `fn`: to leave the whole function, use a `for` loop.",
        "Quitte la fonction tout de suite, avec une valeur : `return valeur` (`return` seul donne `()`). La dernière ligne d'une fonction donne déjà sa valeur : `return` sert à partir plus tôt, depuis un `if` ou une boucle. Dans une `fn(x) ... end` donnée à `each`, il ne quitte que cette `fn` : pour quitter toute la fonction, utilisez une boucle `for`.",
        "fn first_negative(xs)\n  for x in xs do\n    if x < 0 then return Some(x)\n  end\n  None\nend\nprint(first_negative([3 -1 -2]))",
        "functions",
    ),
    (
        "in",
        "In a `for` loop, separates the names from what the loop goes through: `for x in list do ... end`. Elsewhere, `in` is a name like any other: to know if a list, a text or a dict contains a value, write `contains(xs x)`.",
        "Dans une boucle `for`, sépare les noms de ce que la boucle parcourt : `for x in liste do ... end`. Ailleurs, `in` est un nom comme un autre : pour savoir si une liste, un texte ou un dictionnaire contient une valeur, écrivez `contains(xs x)`.",
        "for [i x] in enumerate([\"a\" \"b\"]) do\n  print(\"{i}: {x}\")\nend",
        "lists",
    ),
    (
        "requires",
        "At the top of a function, what it needs: `requires n > 0`. It is checked at each call; when it is false, the program stops (E029) and shows the call. Elsewhere, `requires` is a name like any other.",
        "En haut d'une fonction, ce qu'il lui faut : `requires n > 0`. C'est vérifié à chaque appel ; si c'est faux, le programme s'arrête (E029) et montre l'appel. Ailleurs, `requires` est un nom comme un autre.",
        "fn half(n)\n  requires n % 2 == 0\n  n // 2\nend\nprint(half(4))",
        "promises",
    ),
    (
        "ensures",
        "At the top of a function, what its result is: `ensures result >= 0`. `result` is what the function gives, and the parameters are as the call gave them. It is checked each time the function gives a result. Elsewhere, `ensures` is a name like any other.",
        "En haut d'une fonction, ce que vaut son résultat : `ensures result >= 0`. `result` est ce que donne la fonction, et les paramètres sont tels que l'appel les a donnés. C'est vérifié chaque fois que la fonction donne un résultat. Ailleurs, `ensures` est un nom comme un autre.",
        "fn gap(a b)\n  ensures result >= 0\n  if a > b then a - b else b - a\nend\nprint(gap(3 8))",
        "promises",
    ),
    (
        "invariant",
        "At the top of a loop on several lines, what stays true: `invariant total >= 0`. It is checked at the start of each turn, and when the loop ends by itself. Elsewhere, `invariant` is a name like any other.",
        "En haut d'une boucle sur plusieurs lignes, ce qui reste vrai : `invariant total >= 0`. C'est vérifié au début de chaque tour, et quand la boucle finit d'elle-même. Ailleurs, `invariant` est un nom comme un autre.",
        "total = 0\nfor x in [1 -2 3] do\n  invariant total >= 0\n  total += x * x\nend\nprint(total)",
        "promises",
    ),
    (
        "where",
        "After the only constructor of a type, what is true of all its values: `type Age = Age(value: Int) where value >= 0`. It is checked each time a value is made. Elsewhere, `where` is a name like any other.",
        "Après le seul constructeur d'un type, ce qui est vrai de toutes ses valeurs : `type Age = Age(valeur: Int) where valeur >= 0`. C'est vérifié chaque fois qu'une valeur est faite. Ailleurs, `where` est un nom comme un autre.",
        "type Age = Age(value: Int) where value >= 0\nprint(Age(36))",
        "promises",
    ),
    (
        "end",
        "Closes a block: a function written on several lines, a `match`, a `for` or a `while`, an `if` on several lines, a `do` or a `test`.",
        "Ferme un bloc : une fonction écrite sur plusieurs lignes, un `match`, un `for` ou un `while`, un `if` sur plusieurs lignes, un `do` ou un `test`.",
        "fn greet(name)\n  print(\"Hello, {name}!\")\nend",
        "syntax",
    ),
    (
        "do",
        "Groups several steps inside an expression, up to `end`. The last line gives the value. It also opens the body of a `for` loop.",
        "Regroupe plusieurs étapes dans une expression, jusqu'à `end`. La dernière ligne donne la valeur. Il ouvre aussi le corps d'une boucle `for`.",
        "total = do\n  a = 1\n  a + 1\nend\nfor name in [\"Ada\" \"Alan\"] do\n  print(\"Hello, {name}!\")\nend",
        "syntax",
    ),
    (
        "type",
        "Defines your own type and its variants. Each variant is a constructor, with or without fields.",
        "Définit votre propre type et ses variantes. Chaque variante est un constructeur, avec ou sans champs.",
        "type Shape = Circle(radius) | Rect(width height)",
        "types",
    ),
    (
        "test",
        "Defines a test, next to the code. `rythme test file.ry` runs the tests of the file.",
        "Définit un test, à côté du code. `rythme test fichier.ry` lance les tests du fichier.",
        "test \"double works\" = assert_eq(double(21) 42)",
        "tests",
    ),
    (
        "use",
        "Uses another file through its name: `use geometry`, then `geometry.area(2)`. The path is relative to the folder of the file that contains `use`.",
        "Utilise un autre fichier par son nom : `use geometrie`, puis `geometrie.aire(2)`. Le chemin est relatif au dossier du fichier qui contient `use`.",
        "use geometry",
        "modules",
    ),
    (
        "and",
        "True when both conditions are true. The second one is computed only if the first one is true.",
        "Vrai quand les deux conditions sont vraies. La seconde n'est calculée que si la première est vraie.",
        "if age >= 18 and has_ticket then \"enter\" else \"wait\"",
        "syntax",
    ),
    (
        "or",
        "True when at least one of the conditions is true. The second one is computed only if the first one is false.",
        "Vrai quand au moins une des conditions est vraie. La seconde n'est calculée que si la première est fausse.",
        "is_weekend = day == \"saturday\" or day == \"sunday\"",
        "syntax",
    ),
    ("not", "Inverts a condition: `not true` is `false`.", "Inverse une condition : `not true` vaut `false`.", "if not done then \"wait\" else \"go\"", "syntax"),
    ("true", "One of the two values of the type Bool.", "L'une des deux valeurs du type Bool.", "is_ready = true", "syntax"),
    ("false", "One of the two values of the type Bool.", "L'une des deux valeurs du type Bool.", "is_ready = false", "syntax"),
];

/// The documentation of a keyword in the current language, with an example
/// and the help topic that tells more.
/// The keywords that have a documentation (`rythme help fn`), in order.
pub fn keywords() -> impl Iterator<Item = &'static str> {
    KEYWORD_DOCS.iter().map(|k| k.0)
}

pub fn keyword_doc(word: &str) -> Option<(&'static str, &'static str, &'static str)> {
    KEYWORD_DOCS.iter().find(|k| k.0 == word).map(|&(_, en, fr, example, topic)| (pick(en, fr), example, topic))
}

/// What `rythme help then` shows.
pub fn keyword_help(word: &str) -> Option<String> {
    let (doc, example, topic) = keyword_doc(word)?;
    let mut out = format!("{word}  ({})\n  {doc}\n  {}\n", t!("keyword", "mot-clé"), t!("Example:", "Exemple :"));
    for line in example.lines() {
        out.push_str(&format!("    {line}\n"));
    }
    out.push_str(&t!("  More: rythme help {topic}\n", "  Plus : rythme help {topic}\n"));
    Some(out)
}

pub fn builtin_doc(b: &Builtin) -> String {
    let mut out = format!("{}\n  {}\n", b.sig, b.doc());
    out.push_str(&format!("  {}\n", t!("Example:", "Exemple :")));
    for line in b.example.lines() {
        out.push_str(&format!("    {line}\n"));
    }
    out
}

pub fn builtins_list() -> String {
    // The first sentence of a documentation, ended by ". " (or "。" in Chinese).
    let short = |b: &Builtin| {
        let doc = b.doc();
        doc.split(". ").next().unwrap_or(doc).split('。').next().unwrap_or(doc).trim_end_matches('.').to_string()
    };
    let line = |b: &Builtin| format!("  {:<28} {}\n", b.sig, short(b));
    let mut out = t!("BUILT-IN FUNCTIONS\n", "FONCTIONS INTÉGRÉES\n");
    // The essentials first: what most programs need (rythme help essentials).
    out.push_str(&format!(
        "\n{}\n",
        t!(
            "Essentials (with an example each: rythme help essentials)",
            "L'essentiel (avec un exemple pour chacune : rythme help essentials)"
        )
    ));
    for name in builtins::ESSENTIALS {
        if let Some(b) = BUILTINS.iter().find(|b| b.name == *name) {
            out.push_str(&line(b));
        }
    }
    // Then the others, by category. The names that Ruby, REBOL and JavaScript give
    // them are in their own topics, not here.
    for cat in Category::ALL {
        out.push_str(&format!("\n{}\n", cat.title()));
        for b in BUILTINS.iter().filter(|b| b.cat == cat && !builtins::is_essential(b.name)) {
            out.push_str(&line(b));
        }
        if cat == Category::Numbers {
            out.push_str(&format!("  {:<28} {}\n", "pi", t!("the number π", "le nombre π")));
        }
        if cat == Category::Options {
            out.push_str(&format!(
                "  {:<28} {}\n",
                "Some(x)  None  Ok(x)  Err(e)",
                t!("build an Option or a Result", "construire une Option ou un Result")
            ));
        }
    }
    out.push_str(&t!(
        "\nDetails and example for one function: rythme help NAME (or help(NAME) in code)\nTheir names in Ruby, REBOL and JavaScript: rythme help ruby, rythme help rebol, rythme help javascript\n",
        "\nDétails et exemple pour une fonction : rythme help NOM (ou help(NOM) dans le code)\nLeurs noms en Ruby, REBOL et JavaScript : rythme help ruby, rythme help rebol, rythme help javascript\n"
    ));
    out
}

/// The `##` documentation of the type of a constructor, if it has one.
fn push_type_doc(out: &mut String, c: &crate::value::CtorInfo) {
    if let Some(doc) = &c.doc {
        for line in doc.lines() {
            out.push_str(&format!("  {line}\n"));
        }
    }
}

/// What `help(x)` shows inside a program or in the REPL.
pub fn help_for_value(it: &Interp, v: Option<&Value>) -> String {
    let Some(v) = v else {
        return t!(
            "help(x) explains x: a function (help(map)), a topic (help(\"lists\")), or a value (help([1 2])).\nTopics: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins.",
            "help(x) explique x : une fonction (help(map)), un sujet (help(\"lists\")), ou une valeur (help([1 2])).\nSujets : start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."
        );
    };
    match v {
        Value::Builtin(b) => builtin_doc(b),
        Value::Func(c) => {
            // (A call of an `async fn` starts its body: the function as it is written.)
            let body = it.globals.values().find_map(|v| match v {
                Value::Func(f) if f.def.is_async && f.def.span == c.def.span => Some(&f.def),
                _ => None,
            });
            let def = body.unwrap_or(&c.def);
            let mut out = format!("{}\n", def.signature());
            for promise in def.promised() {
                out.push_str(&format!("  {promise}\n"));
            }
            match &def.doc {
                Some(doc) => {
                    for line in doc.lines() {
                        out.push_str(&format!("  {line}\n"));
                    }
                }
                None => out.push_str(&t!(
                    "  (no documentation: write `## description` on the line above `fn`)\n",
                    "  (pas de documentation : écrivez `## description` sur la ligne au-dessus de `fn`)\n"
                )),
            }
            if def.name.is_some() {
                out.push_str(&format!("  {} {}\n", t!("defined at", "définie en"), source::location(def.span)));
            }
            out
        }
        Value::Ctor(c) => {
            let fields: Vec<String> = c.fields.iter().map(|f| f.to_string()).collect();
            // With the types written for its fields (`Circle(radius: Float)`),
            // and the parameters of its type (`Tree(a)`).
            let written = WRITTEN.with(|w| w.borrow().get(&c.id).cloned()).and_then(|(sig, ty)| {
                let inside = sig.strip_prefix(&format!("{}(", c.name))?.strip_suffix(')')?.to_string();
                Some((inside, ty))
            });
            let (fields, ty) = written.unwrap_or_else(|| (fields.join(" "), c.type_name.to_string()));
            let rule = c.rule.as_ref().map(|r| format!(" {}", crate::ast::rule_text(&r.def))).unwrap_or_default();
            let fields = format!("({fields}){rule}");
            let mut out = t!("{}{}\n  A constructor of the type `{}`.\n", "{}{}\n  Un constructeur du type `{}`.\n", c.name, fields, ty);
            push_type_doc(&mut out, c);
            out
        }
        Value::Text(s) => topic(s).unwrap_or_else(|| unknown_topic(s)),
        other => {
            let ty = other.type_name();
            let cat = match other {
                Value::List(_) => Some(Category::Lists),
                Value::Text(_) => Some(Category::Text),
                Value::Int(_) | Value::Big(_) | Value::Float(_) => Some(Category::Numbers),
                Value::Record(_) => Some(Category::Records),
                Value::Dict(_) | Value::Set(_) => Some(Category::Dicts),
                Value::Variant(_) if it.wrap(other) != Wrap::Other => Some(Category::Options),
                _ => None,
            };
            let mut out = t!("This is a value of type {ty}: {}\n", "Ceci est une valeur de type {ty} : {}\n", other.repr());
            if let Value::Variant(var) = other {
                push_type_doc(&mut out, &var.ctor);
            }
            if let Some(cat) = cat {
                let names: Vec<&str> = BUILTINS.iter().filter(|b| b.cat == cat).map(|b| b.name).collect();
                out.push_str(&t!("Useful functions: {}\n", "Fonctions utiles : {}\n", names.join(", ")));
                // Functions of other categories that work on this kind of value too.
                let also = match cat {
                    Category::Lists => "len, contains, join, repeat, min, max, to_json",
                    Category::Records if matches!(other, Value::Record(r) if builtins::date::is_date_record(r)) => {
                        "len, get, contains, is_empty, to_json, format_date, add_days, add_seconds, days_between, seconds_between, day_of_week"
                    }
                    Category::Records => "len, get, contains, is_empty, to_json",
                    Category::Dicts if matches!(other, Value::Set(_)) => {
                        "contains, push, remove, len, is_empty, values, filter, map, to_json"
                    }
                    Category::Dicts => "get, put, contains, remove, keys, values, entries, len, is_empty, map_values, filter, to_json",
                    Category::Options => "map",
                    _ => "",
                };
                if !also.is_empty() {
                    out.push_str(&t!("Also: {also}\n", "Aussi : {also}\n"));
                }
            }
            if let Value::Variant(var) = other {
                if it.wrap(other) == Wrap::Other {
                    out.push_str(&t!(
                        "Use `match` to handle each variant of `{}`.\n",
                        "Utilisez `match` pour traiter chaque variante de `{}`.\n",
                        var.ctor.type_name
                    ));
                }
            }
            out
        }
    }
}

const PYTHON_EN: &str = r#"COMING FROM PYTHON

Much stays the same: for, while, lists, input, len, sum. Four differences:

  - a block ends with `end`, not with its indentation;
  - no function changes a value: xs = push(xs 4), not xs.append(4);
  - 1..5 includes 5, unlike range(1, 5);
  - no exceptions: what may fail gives Ok(value) or Err(message).

  fn greet(name)                 # def greet(name):
    if name == "" then
      print("Who are you?")
    else
      print("Hello {name}!")     # print(f"Hello {name}!")
    end
  end
  for name in ["Ada" ""] do greet(name)

The language
  def f(x): return x * 2         fn f(x) = x * 2
  def f(x, n=2): return x * n    fn f(x n = 2) = x * n
  lambda x: x * 2                fn(x) = x * 2
  a if c else b                  if c then a else b
  elif                           else if
  [x * 2 for x in xs]            map(xs fn(x) = x * 2)
  [x for x in xs if x > 1]       filter(xs fn(x) = x > 1)
  for i in range(n):             for i in 0..n - 1 do ... end
  for i, x in enumerate(xs):     for [i x] in enumerate(xs) do ... end
  a, b = b, a                    [a b] = [b a]
  x in xs, x not in xs           contains(xs x), not contains(xs x)
  x is None                      x == None (a value that is there is Some(x))
  True, False                    true, false
  try/except, raise              match on Ok(x) and Err(e), and ? to pass it on
  break, continue                the same, in a for or a while
  class                          records {name: "Ada"} and types
  import math, csv, json         nothing: their functions are built in
  import shop                    use shop, then shop.f(x)
  if __name__ == "__main__":     nothing: a program runs from its first line
  """docstring"""                ## comment, above the function

Values and functions
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s); parse_int(s)
                                 gives Ok(42) or Err(message)
  print(x, end="")               print writes a line: build the text first
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            the same (p.x = 3 and += too), and one difference:
  ys = xs, then xs[0] = 9        ys keeps its value: only the name xs changes
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json (a Result), to_json
  open(p).read()                 read_file(p) (a Result)
  subprocess.run(["ls"])         run(["ls"]) (a Result)
  datetime.now(), sys.argv       now(), args()"#;

const PYTHON_FR: &str = r#"VENIR DE PYTHON

Beaucoup de choses restent pareilles : for, while, les listes, input, len,
sum. Quatre différences :

  - un bloc finit par `end`, et non par son indentation ;
  - aucune fonction ne change une valeur : xs = push(xs 4), et non xs.append(4) ;
  - 1..5 contient 5, contrairement à range(1, 5) ;
  - pas d'exceptions : ce qui peut échouer donne Ok(valeur) ou Err(message).

  fn saluer(nom)                 # def saluer(nom):
    if nom == "" then
      print("Qui êtes-vous ?")
    else
      print("Bonjour {nom} !")   # print(f"Bonjour {nom} !")
    end
  end
  for nom in ["Ada" ""] do saluer(nom)

Le langage
  def f(x): return x * 2         fn f(x) = x * 2
  def f(x, n=2): return x * n    fn f(x n = 2) = x * n
  lambda x: x * 2                fn(x) = x * 2
  a if c else b                  if c then a else b
  elif                           else if
  [x * 2 for x in xs]            map(xs fn(x) = x * 2)
  [x for x in xs if x > 1]       filter(xs fn(x) = x > 1)
  for i in range(n):             for i in 0..n - 1 do ... end
  for i, x in enumerate(xs):     for [i x] in enumerate(xs) do ... end
  a, b = b, a                    [a b] = [b a]
  x in xs, x not in xs           contains(xs x), not contains(xs x)
  x is None                      x == None (une valeur présente est Some(x))
  True, False                    true, false
  try/except, raise              match sur Ok(x) et Err(e), et ? pour transmettre
  break, continue                pareil, dans un for ou un while
  class                          des enregistrements {nom: "Ada"} et des types
  import math, csv, json         rien : leurs fonctions sont intégrées
  import magasin                 use magasin, puis magasin.f(x)
  if __name__ == "__main__":     rien : un programme part de sa première ligne
  """docstring"""                ## commentaire, au-dessus de la fonction

Valeurs et fonctions
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s) ; parse_int(s)
                                 donne Ok(42) ou Err(message)
  print(x, end="")               print écrit une ligne : faites d'abord le texte
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            pareil (p.x = 3 et += aussi), à une différence près :
  ys = xs, puis xs[0] = 9        ys garde sa valeur : seul le nom xs change
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json (un Result), to_json
  open(p).read()                 read_file(p) (un Result)
  subprocess.run(["ls"])         run(["ls"]) (un Result)
  datetime.now(), sys.argv       now(), args()"#;

const JAVASCRIPT_EN: &str = r#"COMING FROM JAVASCRIPT

Rythme looks like modern JavaScript without its traps: no function
changes a value (`push` gives a new array), there is no null, no undefined
and no exceptions, and == never converts. What you write every
day has a short equivalent:

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

The language
  let x = 1, const x = 1         x = 1 (no keyword; x = 2 changes it later)
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!" (without `$`)
  a === b                        a == b (never converts: 1 == "1" is false)
  c ? a : b, if/else             if c then a else b (else is optional)
  switch                         match value ... end, one case per line
  null, undefined                None, or Some(x)
  try/catch, throw               Ok(x) or Err(message), and ? to pass it on
  async function, await          async fn, await (tasks run on other cores)
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tasks)
  a timeout, AbortController     await_for(task seconds), cancel(task)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           the same; b, from b = a before, keeps its value
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (see rythme help regex)
  import { f } from "./geo.js"   use geo, then geo.f(x)
  class, new, this               records {name: "Ada"} and types:
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs): new values
  return x                       return x, or just x on the last line
  break, continue                the same, in a for or a while

Methods are functions
  xs.map(f) is map(xs f), and both are written in Rythme: x.name(...)
  calls the function `name` with x first. Its names are in snake_case, and a
  JavaScript name gives the Rythme one: findLast says "did you mean
  `find_last`?". The most used:

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (a Result, never NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (an Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (an Option), last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json (a Result), to_json
  new URL(s)                     parse_url(s) (a Result)
  new URLSearchParams(s)         parse_query(s), format_query(record)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(seconds)
  fetch(url)                     http_get(url), http_post(url body)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

The whole standard library of JavaScript, with what is absent on purpose
and why: docs/javascript.md in the sources of Rythme; on its site, the page
of each function says what JavaScript writes for it."#;

const JAVASCRIPT_FR: &str = r#"VENIR DE JAVASCRIPT

Rythme ressemble au JavaScript moderne sans ses pièges : aucune
fonction ne change une valeur (`push` donne un nouveau tableau), il n'y a
ni null, ni undefined, ni exceptions, et == ne convertit jamais. Ce
que vous écrivez tous les jours a un équivalent court :

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Salut {n} !"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  personne = {name: "Ada" langs: ["fr"]}
  plus_age = {..personne age: 36}   # {...personne, age: 36}

Le langage
  let x = 1, const x = 1         x = 1 (sans mot-clé ; x = 2 le change ensuite)
  x => x * 2                     fn(x) = x * 2
  `Salut ${nom} !`               "Salut {nom} !" (sans `$`)
  a === b                        a == b (ne convertit jamais : 1 == "1" est false)
  c ? a : b, if/else             if c then a else b (else est facultatif)
  switch                         match valeur ... end, un cas par ligne
  null, undefined                None, ou Some(x)
  try/catch, throw               Ok(x) ou Err(message), et ? pour le transmettre
  async function, await          async fn, await (des tâches sur d'autres cœurs)
  Promise.all(ps)                await_all(taches)
  Promise.race(ps)               await_first(taches)
  un délai, AbortController      await_for(tache secondes), cancel(tache)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           pareil ; b, donné avant par b = a, garde sa valeur
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (voir rythme help regex)
  import { f } from "./geo.js"   use geo, puis geo.f(x)
  class, new, this               des enregistrements {name: "Ada"} et des types :
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs) : des valeurs neuves
  return x                       return x, ou simplement x sur la dernière ligne
  break, continue                pareil, dans un for ou un while

Les méthodes sont des fonctions
  xs.map(f) est map(xs f), et les deux s'écrivent en Rythme : x.nom(...)
  appelle la fonction `nom` avec x en premier. Ses noms sont en snake_case, et
  un nom JavaScript donne celui de Rythme : findLast répond « vouliez-vous
  dire `find_last` ? ». Les plus utilisés :

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (un Result, jamais NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (une Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (une Option), last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json (un Result), to_json
  new URL(s)                     parse_url(s) (un Result)
  new URLSearchParams(s)         parse_query(s), format_query(enregistrement)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(secondes)
  fetch(url)                     http_get(url), http_post(url corps)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

Toute la bibliothèque standard de JavaScript, avec ce qui manque exprès et
pourquoi : docs/javascript.md dans les sources de Rythme ; sur son site, la
page de chaque fonction dit ce que JavaScript écrit pour elle."#;

const RUBY_EN: &str = r#"COMING FROM RUBY

Rythme keeps Ruby's ease, with one way to write each thing, and values that
never change (`xs << 4` is `xs = push(xs 4)`): no nil, no exceptions.

  names = ["Ada" "Grace" "Alan"]
  for name in names do
    print("Hello, {name}!")
  end

  [1 2 3 4 5 6]
    .filter(is_even)
    .map(fn(x) = x * x)
    .sum                         # 56

  fn adult?(person) = person.age >= 18
  kind = if adult?(ada) then :adult else :minor

The same as in Ruby
  method calls    xs.sum   name.upper   xs.first(2)   xs.filter(is_even).len
  names with ?    fn adult?(p) = ...   adult?(ada)
  symbols         :ok   :error (compared with ==, used in match)
  for             for x in xs do ... end
  texts           "Hello {name}"

Ruby                                Rythme
  puts "hi"                           print("hi")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Hello #{name}"                     "Hello {name}"
  unless done then a else b           if not done then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 the same; b, from b = a before, keeps its value
  xs << 4                             xs = push(xs 4)
  return x                            return x, or just x on the last line
  nil                                 None, and Some(x) for a value
  raise / rescue                      Err(message) and Ok(x), passed on with ?
  case x when ... end                 match x ... end, one case per line
  class                               records {name: "Ada"} and types
  { ada: 36 }                         dict([[:ada 36]]) or {ada: 36}

Rythme 3.0 removed the Ruby ways it accepted until then that did what
another way already does (blocks, calls without parentheses, unless, #{}):
each one is an error (E028) that shows what to write, and `rythme fix`
rewrites them.

How x.name works
  x.name reads the field `name` of a record; when x has no such field, it
  calls the function `name` with x: xs.sum is sum(xs), xs.first(2) is
  first(xs 2), the same as xs |> first(2). A chain may go on over several
  lines, each starting with `.`.

The Ruby names removed in Rythme 2.0 (rythme fix writes the new ones)
  puts → print, to_s → text, to_i → int, to_f → float, even? → is_even,
  odd? → is_odd, length → len, size → len, upcase → upper, downcase → lower,
  strip → trim, include? → contains, start_with? → starts_with,
  end_with? → ends_with, select → filter, reduce → fold, inject → fold,
  uniq → unique, each_slice → chunks, each_cons → windows, any? → any,
  all? → all, empty? → is_empty, key? → contains, lstrip → trim_start,
  rstrip → trim_end, casecmp? → equals_ignore_case, clamp → constrain,
  swapcase → swap_case, ljust → pad_right, rjust → pad_left, ord → char_code,
  chr → char, delete_prefix → remove_prefix, delete_suffix → remove_suffix,
  rindex → last_index_of, positive? → x > 0, negative? → x < 0,
  zero? → x == 0, nan? → is_nan, finite? → is_finite, detect → find,
  collect → map, rotate → rotate_by, combination → combinations,
  permutation → permutations, transform_values → map_values,
  transform_keys → map_keys, each_pair → each, to_h → dict,
  subset? → is_subset, disjoint? → is_disjoint, warn → print_error.

When ? is part of a name
  adult?(ada), fn adult?(p): right after a name, before `(`. adult? without
  `(`: when such a function is defined with fn in the file. Otherwise value?
  is the ? that stops on None or Err, and (value)? always is."#;

const RUBY_FR: &str = r#"VENIR DE RUBY

Rythme garde la simplicité de Ruby, avec une seule façon d'écrire chaque
chose, et des valeurs qui ne changent jamais (`xs << 4` s'écrit
`xs = push(xs 4)`) : pas de nil, pas d'exceptions.

  noms = ["Ada" "Grace" "Alan"]
  for nom in noms do
    print("Bonjour, {nom} !")
  end

  [1 2 3 4 5 6]
    .filter(is_even)
    .map(fn(x) = x * x)
    .sum                         # 56

  fn majeur?(personne) = personne.age >= 18
  genre = if majeur?(ada) then :majeur else :mineur

Comme en Ruby
  méthodes        xs.sum   nom.upper   xs.first(2)   xs.filter(is_even).len
  noms avec ?     fn majeur?(p) = ...   majeur?(ada)
  symboles        :ok   :error (comparés avec ==, utilisés dans match)
  for             for x in xs do ... end
  textes          "Bonjour {nom}"

Ruby                                Rythme
  puts "salut"                        print("salut")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Bonjour #{nom}"                    "Bonjour {nom}"
  unless fini then a else b           if not fini then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 pareil ; b, donné avant par b = a, garde sa valeur
  xs << 4                             xs = push(xs 4)
  return x                            return x, ou simplement x sur la dernière ligne
  nil                                 None, et Some(x) pour une valeur
  raise / rescue                      Err(message) et Ok(x), transmis avec ?
  case x when ... end                 match x ... end, un cas par ligne
  class                               enregistrements {nom: "Ada"} et types
  { ada: 36 }                         dict([[:ada 36]]) ou {ada: 36}

Rythme 3.0 a retiré les façons de Ruby qu'il acceptait jusque-là et qui
faisaient ce qu'une autre façon fait déjà (blocs, appels sans parenthèses,
unless, #{}) : chacune est une erreur (E028) qui montre quoi écrire, et
`rythme fix` les réécrit.

Comment marche x.nom
  x.nom lit le champ `nom` d'un enregistrement ; quand x n'a pas ce champ,
  il appelle la fonction `nom` avec x : xs.sum est sum(xs), xs.first(2) est
  first(xs 2), comme xs |> first(2). Un enchaînement peut continuer sur
  plusieurs lignes, chacune commençant par `.`.

Les noms Ruby retirés dans Rythme 2.0 (rythme fix écrit les nouveaux)
  puts → print, to_s → text, to_i → int, to_f → float, even? → is_even,
  odd? → is_odd, length → len, size → len, upcase → upper, downcase → lower,
  strip → trim, include? → contains, start_with? → starts_with,
  end_with? → ends_with, select → filter, reduce → fold, inject → fold,
  uniq → unique, each_slice → chunks, each_cons → windows, any? → any,
  all? → all, empty? → is_empty, key? → contains, lstrip → trim_start,
  rstrip → trim_end, casecmp? → equals_ignore_case, clamp → constrain,
  swapcase → swap_case, ljust → pad_right, rjust → pad_left, ord → char_code,
  chr → char, delete_prefix → remove_prefix, delete_suffix → remove_suffix,
  rindex → last_index_of, positive? → x > 0, negative? → x < 0,
  zero? → x == 0, nan? → is_nan, finite? → is_finite, detect → find,
  collect → map, rotate → rotate_by, combination → combinations,
  permutation → permutations, transform_values → map_values,
  transform_keys → map_keys, each_pair → each, to_h → dict,
  subset? → is_subset, disjoint? → is_disjoint, warn → print_error.

Quand ? fait partie d'un nom
  majeur?(ada), fn majeur?(p) : juste après un nom, avant `(`. majeur? sans
  `(` : quand une telle fonction est définie avec fn dans le fichier. Sinon
  valeur? est le ? qui s'arrête sur None ou Err, et (valeur)? l'est toujours."#;

const REBOL_EN: &str = r#"COMING FROM REBOL

REBOL showed that a language can be small and still do a lot: a few words
that say what they do, one word to read a file or a web page, values that
can be printed and read again. Rythme keeps that spirit, with values that
never change and errors that are values:

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("Your name? ")                         # name: ask "Your name? "
  print(join(["Hello, " name "!"]))                   # print rejoin ["Hello, " name "!"]
  [1 2 3] |> debug |> sum |> print                    # probe shows [1 2 3], then 6

The same as in REBOL
  words that say what they do   print debug input read write_file now random
  questions                     is_empty file_exists is_some is_none
                                is_even is_odd (a question gives true or false)
  symbols                       :ok, like 'ok in REBOL (a word as a value)
  blocks without commas         [1 2 3], f(a b), print(a b), {name: "Ada" age: 36};
                                first, last, reverse, sort, unique (first and
                                last give an Option)
  help                          help(map), rythme help map; rythme help
                                builtins lists every function, as what does

The REBOL names of Rythme 1, removed in Rythme 2.0 (rythme fix writes the new ones)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read gives the text of a file, or of a web address.

What is written differently
  x: 10                         x = 10 (x: Int = 10 gives its type too)
  %notes.txt                    "notes.txt": a file is named by a text
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, or fn double(x) = x * 2
  does [print "hi"]             fn hello() = print("hi")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, or each(xs f)
  f a b                         f(a b)
  ; a comment                   # a comment
  obj/field, make object! [...] obj.field, and records {name: "Ada" age: 36}
  append xs 4                   push(xs 4): a new list, xs stays as it was
  pick xs 2                     get(xs 1): an Option, positions from 0
  attempt [...], try            Ok(x) or Err(message), and ? to pass it on
  switch, case                  match value ... end, one case per line
  parse                         split, find_all, captures: regular
                                expressions (rythme help regex)

Operators follow the rules of mathematics, not the order of the line:
1 + 2 * 3 is 7 (REBOL gives 9). Write (1 + 2) * 3 for 9."#;

const REBOL_FR: &str = r#"VENIR DE REBOL

REBOL a montré qu'un langage peut être petit et faire beaucoup : quelques
mots qui disent ce qu'ils font, un seul mot pour lire un fichier ou une page
web, des valeurs qu'on peut afficher puis relire. Rythme garde cet esprit,
avec des valeurs qui ne changent jamais et des erreurs qui sont des valeurs :

  page = read("https://example.com")                   # read http://example.com
  unwrap(write_file("copie.html" unwrap_or(page "")))  # write %copie.html page
  nom = input("Votre nom ? ")                          # nom: ask "Votre nom ? "
  print(join(["Bonjour, " nom " !"]))                  # print rejoin ["Bonjour, " nom " !"]
  [1 2 3] |> debug |> sum |> print                     # probe montre [1 2 3], puis 6

Comme en REBOL
  des mots clairs               print debug input read write_file now random
  des questions                 is_empty file_exists is_some is_none
                                is_even is_odd (une question donne true ou false)
  les symboles                  :ok, comme 'ok en REBOL (un mot comme valeur)
  des blocs sans virgules       [1 2 3], f(a b), print(a b), {nom: "Ada" age: 36} ;
                                first, last, reverse, sort, unique (first et
                                last donnent une Option)
  l'aide                        help(map), rythme help map ; rythme help
                                builtins liste toutes les fonctions, comme what

Les noms REBOL de Rythme 1, retirés dans Rythme 2.0 (rythme fix écrit les nouveaux)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read donne le texte d'un fichier, ou d'une adresse web.

Ce qui s'écrit autrement
  x: 10                         x = 10 (x: Int = 10 donne aussi son type)
  %notes.txt                    "notes.txt" : un fichier se nomme par un texte
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, ou fn double(x) = x * 2
  does [print "salut"]          fn salut() = print("salut")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, ou each(xs f)
  f a b                         f(a b)
  ; un commentaire              # un commentaire
  obj/champ, make object! [...] obj.champ, et les enregistrements
                                {nom: "Ada" age: 36}
  append xs 4                   push(xs 4) : une nouvelle liste, xs reste tel
                                quel
  pick xs 2                     get(xs 1) : une Option, positions depuis 0
  attempt [...], try            Ok(x) ou Err(message), et ? pour transmettre
  switch, case                  match valeur ... end, un cas par ligne
  parse                         split, find_all, captures : les expressions
                                régulières (rythme help regex)

Les opérateurs suivent les règles des mathématiques, pas l'ordre de la ligne :
1 + 2 * 3 vaut 7 (REBOL donne 9). Écrivez (1 + 2) * 3 pour 9."#;

const PROMISES_EN: &str = r#"PROMISES

What a function needs and what it gives can be written in the code, and
checked. Nothing here is required: a program without promises works the same.

What the function needs, and what its result is: at the top of its body.
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) stops with E029, and shows the call that gave 3

`requires` speaks of the parameters. `ensures` speaks of the parameters, as
the call gave them, and of `result`, what the function gives.

What stays true in a loop: at the top of a loop on several lines.
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
It is checked at the start of each turn, and when the loop ends by itself.

What is true of every value of a type: after its only constructor.
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) stops with E029

The condition
  It is `true` or `false`, and only computes: it cannot print, read a file or
  change a name. It calls functions of the language (len, all, contains...),
  not those of the program. Write one promise per line, as many as needed.

What it costs
  Promises are checked each time, and never switched off. A function with
  `ensures` still has work to do after its last call: a very deep recursion
  (more than about 600,000 calls) then needs a loop.

What can be known without running
  rythme verify file.ry  says, for each promise, whether it is PROVED (true
  every time), CHECKED (looked at while the program runs) or BROKEN.

requires, ensures, invariant, where and result stay names like any other
elsewhere: `result = 3` is fine. Error: rythme explain E029."#;

const PROMISES_FR: &str = r#"LES PROMESSES

Ce qu'il faut à une fonction et ce qu'elle donne peuvent s'écrire dans le code,
et se vérifier. Rien n'est obligatoire : un programme sans promesse marche pareil.

Ce qu'il faut à la fonction, et ce que vaut son résultat : en haut de son corps.
  fn moitie(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(moitie(4))       # 2
  # moitie(3) s'arrête sur E029, et montre l'appel qui a donné 3

`requires` parle des paramètres. `ensures` parle des paramètres, tels que
l'appel les a donnés, et de `result`, ce que donne la fonction.

Ce qui reste vrai dans une boucle : en haut d'une boucle sur plusieurs lignes.
  fn somme_des_carres(xs)
    somme = 0
    for x in xs do
      invariant somme >= 0
      somme += x * x
    end
    somme
  end
C'est vérifié au début de chaque tour, et quand la boucle finit d'elle-même.

Ce qui est vrai de chaque valeur d'un type : après son seul constructeur.
  type Age = Age(valeur: Int) where valeur >= 0
  ada = Age(36)          # Age(-1) s'arrête sur E029

La condition
  Elle vaut `true` ou `false`, et ne fait que calculer : elle ne peut ni
  afficher, ni lire un fichier, ni changer un nom. Elle appelle des fonctions du
  langage (len, all, contains...), pas celles du programme. Une promesse par
  ligne, autant qu'il en faut.

Ce que cela coûte
  Les promesses sont vérifiées à chaque fois, et ne se coupent jamais. Une
  fonction avec `ensures` a encore du travail après son dernier appel : une
  récursion très profonde (plus de 600 000 appels environ) demande alors une
  boucle.

Ce qu'on peut savoir sans lancer
  rythme verify fichier.ry  dit, pour chaque promesse, si elle est PROVED
  (vraie à chaque fois), CHECKED (regardée pendant l'exécution) ou BROKEN
  (rompue).

requires, ensures, invariant, where et result restent des noms comme les
autres partout ailleurs : `result = 3` est permis. Erreur : rythme explain E029."#;

fn topic_text(name: &str) -> &'static str {
    let (en, fr) = topic_texts(name);
    pick(en, fr)
}

/// The text of a topic, in English and French.
fn topic_texts(name: &str) -> (&'static str, &'static str) {
    match name {
        "start" => (START_EN, START_FR),
        "essentials" => (ESSENTIALS_EN, ESSENTIALS_FR),
        "syntax" => (SYNTAX_EN, SYNTAX_FR),
        "functions" => (FUNCTIONS_EN, FUNCTIONS_FR),
        "lists" => (LISTS_EN, LISTS_FR),
        "text" => (TEXT_EN, TEXT_FR),
        "records" => (RECORDS_EN, RECORDS_FR),
        "dicts" => (DICTS_EN, DICTS_FR),
        "types" => (TYPES_EN, TYPES_FR),
        "promises" => (PROMISES_EN, PROMISES_FR),
        "match" => (MATCH_EN, MATCH_FR),
        "errors" => (ERRORS_EN, ERRORS_FR),
        "functional" => (FUNCTIONAL_EN, FUNCTIONAL_FR),
        "tests" => (TESTS_EN, TESTS_FR),
        "exercises" => (EXERCISES_EN, EXERCISES_FR),
        "modules" => (MODULES_EN, MODULES_FR),
        "system" => (SYSTEM_EN, SYSTEM_FR),
        "projects" => (PROJECTS_EN, PROJECTS_FR),
        "packages" => (PACKAGES_EN, PACKAGES_FR),
        "dates" => (DATES_EN, DATES_FR),
        "regex" => (REGEX_EN, REGEX_FR),
        "csv" => (CSV_EN, CSV_FR),
        "random" => (RANDOM_EN, RANDOM_FR),
        "ml" => (ML_EN, ML_FR),
        "server" => (SERVER_EN, SERVER_FR),
        "terminal" => (TERMINAL_EN, TERMINAL_FR),
        "repl" => (REPL_EN, REPL_FR),
        "fmt" => (FMT_EN, FMT_FR),
        "doc" => (DOC_EN, DOC_FR),
        "steps" => (STEPS_EN, STEPS_FR),
        "debug" => (DEBUG_EN, DEBUG_FR),
        "profile" => (PROFILE_EN, PROFILE_FR),
        "bench" => (BENCH_EN, BENCH_FR),
        "editors" => (EDITORS_EN, EDITORS_FR),
        "python" => (PYTHON_EN, PYTHON_FR),
        "ruby" => (RUBY_EN, RUBY_FR),
        "javascript" => (JAVASCRIPT_EN, JAVASCRIPT_FR),
        "rebol" => (REBOL_EN, REBOL_FR),
        "window" => (window::EN, window::FR),
        "other_languages" => (programs::EN, programs::FR),
        _ => ("", ""),
    }
}

const START_EN: &str = r#"RYTHME IN ONE MINUTE

Rythme is a simple language, made to be read: names for values, functions,
and messages that say how to fix a mistake. Programs are files ending with
.ry.

  # A comment
  name = "World"                 # a name for a value
  print("Hello, {name}!")        # {...} inserts a value in a text
  name = input("Your name? ")    # asks, and waits for the answer: a text
  age = int(input("Your age? ")) # a number: int reads it

  fn square(x) = x * x           # a function
  print(square(4))               # 16

  total = 0
  for x in [1 2 3] do total += x # a loop; `total` gets a new value each time
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # keep the even numbers
    |> map(square)               # square each one
    |> sum                       # add them up
    |> print                     # 20

Run it:     rythme hello.ry
Check it:   rythme check hello.ry
Try code:   rythme          (interactive mode)

Rythme helps you all the time: every error says where it is, why, and how
to fix it. `rythme explain E003` explains an error code in detail."#;

const START_FR: &str = r#"RYTHME EN UNE MINUTE

Rythme est un langage simple, fait pour être lu : des noms pour les valeurs,
des fonctions, et des messages qui disent comment corriger une erreur. Les
programmes sont des fichiers qui finissent par .ry.

  # Un commentaire
  nom = "Monde"                  # un nom pour une valeur
  print("Bonjour, {nom} !")      # {...} insère une valeur dans un texte
  nom = input("Votre nom ? ")    # demande, et attend la réponse : un texte
  age = int(input("Votre âge ? "))   # un nombre : int le lit dans le texte

  fn carre(x) = x * x            # une fonction
  print(carre(4))                # 16

  total = 0
  for x in [1 2 3] do total += x # une boucle ; `total` reçoit une nouvelle valeur à chaque tour
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # garder les nombres pairs
    |> map(carre)                # mettre chacun au carré
    |> sum                       # les additionner
    |> print                     # 20

Lancer :        rythme bonjour.ry
Vérifier :      rythme check bonjour.ry
Essayer :       rythme          (mode interactif)

Rythme vous aide tout le temps : chaque erreur dit où elle est, pourquoi,
et comment la corriger. `rythme explain E003` explique un code d'erreur."#;

/// The essential notions and functions: [`builtins::ESSENTIALS`], each with
/// a one-line example (a test checks that both name the same functions).
const ESSENTIALS_EN: &str = r#"ESSENTIALS: WHAT MOST PROGRAMS NEED

A few notions and about thirty functions are enough for most programs.
Every other function: rythme help builtins. One in detail: rythme help map.

Notions
  name = "Ada"                   # a name for a value
  score = score + 1   score += 1 # the name gets a new value
  "Hello {name}!"                # a text; {...} inserts a value
  [1 2 3]   1..5                 # lists; 1..5 is [1 2 3 4 5]
  [1 -2]   [x - 1]               # a space separates values: two numbers, one subtraction
  {name: "Ada" age: 36}          # a record; person.age reads a field
  fn double(x) = x * 2           # a function; its last value is its result
  [1 2 3] |> map(double)         # |> passes a value on: map([1 2 3] double)
  if n > 0 then print("+")       # else is optional; on several lines, end closes it
  while n > 0 do n -= 1          # repeats while the condition is true
  Some(1) None   Ok(1) Err("?")  # no null, no exceptions (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # a test, run by rythme test

Show and read
  print("Total:" 42)             # shows Total: 42
  input("Name? ")                # the line the user types: always a text
  age = int(input("Age? "))      # a number: `int` reads it in the text
  read_file("notes.txt")         # Ok(its text), or Err(why)

Numbers
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45: a whole number, the decimals are lost
  float("45.50")                 # 45.5: a decimal number (a point, never a comma)
  parse_int("42")                # Ok(42), or Err(why) if it is not a number
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50": a text with 2 decimals, for a price

Texts
  len("hello")                   # 5
  upper("hi")   lower("HI")      # "HI"   "hi"
  trim("  hi  ")                 # "hi"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("hello" "ell")        # true
  replace("a-b" "-" "+")         # "a+b"

Lists
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # shows 1, then 2
  for x in [1 2] do print(x)     # the same, as a loop (on one line: no end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), or None if missing
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0: the value inside, or this one
  assert_eq(double(2) 4)         # in a test: fails if they differ"#;

const ESSENTIALS_FR: &str = r#"L'ESSENTIEL : CE DONT LA PLUPART DES PROGRAMMES ONT BESOIN

Quelques notions et une trentaine de fonctions suffisent à la plupart des
programmes. Toutes les autres fonctions : rythme help builtins. Une seule
en détail : rythme help map.

Notions
  nom = "Ada"                    # un nom pour une valeur
  compte = compte + 1   compte += 1   # le nom reçoit une nouvelle valeur
  "Bonjour {nom} !"              # un texte ; {...} y insère une valeur
  [1 2 3]   1..5                 # des listes ; 1..5 est [1 2 3 4 5]
  {nom: "Ada" age: 36}           # un enregistrement ; personne.age lit un champ
  fn double(x) = x * 2           # une fonction ; sa dernière valeur est son résultat
  [1 2 3] |> map(double)         # |> passe une valeur : map([1 2 3] double)
  if n > 0 then print("+")       # else est facultatif ; sur plusieurs lignes, end le ferme
  while n > 0 do n -= 1          # répète tant que la condition est vraie
  Some(1) None   Ok(1) Err("?")  # ni null ni exceptions (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # un test, lancé par rythme test

Afficher et lire
  print("Total :" 42)            # affiche Total : 42
  input("Nom ? ")                # la ligne que tape l'utilisateur : toujours un texte
  age = int(input("Âge ? "))     # un nombre : `int` le lit dans le texte
  read_file("notes.txt")         # Ok(son texte), ou Err(pourquoi)

Nombres
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45 : un nombre entier, les décimales sont perdues
  float("45.50")                 # 45.5 : un nombre décimal (un point, jamais une virgule)
  parse_int("42")                # Ok(42), ou Err(pourquoi) si ce n'est pas un nombre
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50" : un texte avec 2 décimales, pour un prix

Textes
  len("bonjour")                 # 7
  upper("oui")   lower("OUI")    # "OUI"   "oui"
  trim("  oui  ")                # "oui"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("bonjour" "jour")     # true
  replace("a-b" "-" "+")         # "a+b"

Listes
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # affiche 1, puis 2
  for x in [1 2] do print(x)     # pareil, avec une boucle (sur une ligne : pas de end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), ou None s'il manque
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0 : la valeur dedans, ou celle-ci
  assert_eq(double(2) 4)         # dans un test : échoue si elles diffèrent"#;

const SYNTAX_EN: &str = r#"SYNTAX

Values
  42   -7   1_000_000            whole numbers (Int), of any size
  3.14   2.0                     decimal numbers (Float)
  "hello"   "total: {x}"         texts (Text); {...} inserts a value
  true   false                   booleans (Bool)
  :ok   :error                   symbols (Symbol): a name used as a value
  [1 2 3]                        lists; commas are optional, as in REBOL
  [1 -2]   [x - 1]               a space separates values: two numbers, one subtraction
  {name: "Ada" age: 36}          records
  Some(3)   None                 a value that may be missing (Option)
  Ok(3)   Err("oops")            a result that may fail (Result)
  1..5                           the list [1 2 3 4 5]

Names
  x = 5                          a name for a value
  x = x + 1   x += 1             the name gets a new value (also -= *= /=)
  xs[0] = 9   p.age += 1         the same for a part: another name keeps its value
  [a b] = [1 2]                  take a value apart
  {name age} = person

Operators
  + - * /   // (whole division)   % (remainder)   ** (power)
  == != < <= > >=   and   or   not
  x |> f(y)                      same as f(x y): steps from left to right
  xs                             the steps may go on, each line starting with |>
    |> filter(is_even)
    |> sum
  person.name                    the field name of a record
  x.f(y)                         also the same as f(x y), when x has no field f:
  xs.filter(is_even).len         a chain of calls, from left to right

Functions
  fn double(x) = x * 2           on one line, with =
  fn greet(name)                 on several lines, finished by `end`
    message = "Hello {name}"
    print(message)               the last line gives the result
  end
  fn price(p rate = 0.2) = ...   the last parameters may have a default value
  fn(x) = x + 1                  a function without a name
  xs |> map(fn(x) = x * 2)       given to another function
  fn(x)                          on several lines, finished by `end`
    print(x)
  end
  fn adult?(p) = p.age >= 18     a name may end with ?

Conditions
  if x > 0 then print("positive")          to do something, or nothing
  if x > best then best = x                or to give a name a new value
  if x > 0 then "positive" else if x == 0 then "zero" else "negative"
  if x > 0 then                            on several lines, closed by `end`
    print("positive")
  else
    print("not positive")
  end
  if not ready then "wait" else "go"

Choosing by shape
  match list
    [] -> "empty"
    [x] -> "one element: {x}"
    [x ..rest] -> "{x}, then {len(rest)} more"
  end

Going through a list
  for x in [1 2 3] do            for each element
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # on one line: no `end`

Repeating while a condition is true
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           leaves the loop (a for too)
  if n == 5 then continue        goes on with its next turn

Leaving a function early
  return value                   the last line gives the result anyway

Several steps inside an expression
  do
    a = 1
    a + 1
  end

Your own types
  type Shape = Circle(radius) | Rect(width height)

Types written in the code (optional, checked by rythme check)
  fn area(w: Int h: Int) -> Int = w * h
  total: Float = 0.0
  type Box(a) = Box(value: a)    a type that takes a type: Box(Int), Box(Text)

Tests and other files
  test "double works" = assert_eq(double(2) 4)
  use geometry                   then geometry.area(2)

Comments
  # an ordinary comment
  ## a documentation comment, above a function or a type, shown by help(...)"#;

const SYNTAX_FR: &str = r#"SYNTAXE

Valeurs
  42   -7   1_000_000            nombres entiers (Int), de toute taille
  3.14   2.0                     nombres décimaux (Float)
  "bonjour"   "total : {x}"      textes (Text) ; {...} insère une valeur
  true   false                   booléens (Bool)
  :ok   :erreur                  symboles (Symbol) : un nom utilisé comme valeur
  [1 2 3]                        listes ; les virgules sont facultatives, comme en REBOL
  [1 -2]   [x - 1]               une espace sépare les valeurs : deux nombres, une soustraction
  {nom: "Ada" age: 36}           enregistrements
  Some(3)   None                 une valeur qui peut manquer (Option)
  Ok(3)   Err("oups")            un résultat qui peut échouer (Result)
  1..5                           la liste [1 2 3 4 5]

Noms
  x = 5                          un nom pour une valeur
  x = x + 1   x += 1             le nom reçoit une nouvelle valeur (aussi -= *= /=)
  xs[0] = 9   p.age += 1         pareil pour une partie : un autre nom garde sa valeur
  [a b] = [1 2]                  décomposer une valeur
  {nom age} = personne

Opérateurs
  + - * /   // (division entière)   % (reste)   ** (puissance)
  == != < <= > >=   and (et)   or (ou)   not (non)
  x |> f(y)                      comme f(x y) : des étapes de gauche à droite
  xs                             les étapes peuvent continuer, chaque ligne
    |> filter(is_even)           commençant par |>
    |> sum
  personne.nom                   le champ nom d'un enregistrement
  x.f(y)                         aussi comme f(x y), quand x n'a pas de champ f :
  xs.filter(is_even).len         des appels enchaînés, de gauche à droite

Fonctions
  fn double(x) = x * 2           sur une ligne, avec =
  fn saluer(nom)                 sur plusieurs lignes, terminée par `end`
    message = "Bonjour {nom}"
    print(message)               la dernière ligne donne le résultat
  end
  fn price(p rate = 0.2) = ...   les derniers paramètres peuvent avoir une valeur par défaut
  fn(x) = x + 1                  une fonction sans nom
  xs |> map(fn(x) = x * 2)       donnée à une autre fonction
  fn(x)                          sur plusieurs lignes, terminée par `end`
    print(x)
  end
  fn majeur?(p) = p.age >= 18    un nom peut finir par ?

Conditions
  if x > 0 then print("positif")           pour faire quelque chose, ou rien
  if x > record then record = x            ou pour donner une nouvelle valeur à un nom
  if x > 0 then "positif" else if x == 0 then "zéro" else "négatif"
  if x > 0 then                            sur plusieurs lignes, fermé par `end`
    print("positif")
  else
    print("pas positif")
  end
  if not pret then "attendre" else "partir"

Choisir selon la forme
  match liste
    [] -> "vide"
    [x] -> "un élément : {x}"
    [x ..reste] -> "{x}, puis {len(reste)} autres"
  end

Parcourir une liste
  for x in [1 2 3] do            pour chaque élément
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # sur une ligne : pas de `end`

Répéter tant qu'une condition est vraie
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           quitte la boucle (un for aussi)
  if n == 5 then continue        passe au tour suivant

Quitter une fonction plus tôt
  return valeur                  la dernière ligne donne déjà le résultat

Plusieurs étapes dans une expression
  do
    a = 1
    a + 1
  end

Vos propres types
  type Forme = Cercle(rayon) | Rect(largeur hauteur)

Types écrits dans le code (facultatifs, vérifiés par rythme check)
  fn aire(l: Int h: Int) -> Int = l * h
  total: Float = 0.0
  type Boite(a) = Boite(valeur: a)   un type qui prend un type : Boite(Int), Boite(Text)

Tests et autres fichiers
  test "double marche" = assert_eq(double(2) 4)
  use geometrie                  puis geometrie.aire(2)

Commentaires
  # un commentaire ordinaire
  ## un commentaire de documentation, au-dessus d'une fonction ou d'un type, affiché par help(...)"#;

const FUNCTIONS_EN: &str = r#"FUNCTIONS

Define and call
  fn add(a b) = a + b
  add(2 3)                      # 5

On several lines: the last expression is the result
  fn describe(n)
    kind = if n % 2 == 0 then "even" else "odd"
    "{n} is {kind}"
  end

One definition per case (tried in order)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

A default value for the last parameters
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # computed at each call that needs it

With a condition (a guard)
  fn sign(n) if n < 0 = "negative"
  fn sign(0) = "zero"
  fn sign(_) = "positive"

Functions are values
  double = fn(x) = x * 2
  [1 2 3] |> map(double)       # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Pipes read from left to right
  "  Hello  " |> trim |> upper   # "HELLO"
  x |> f(a b)    means    f(x a b)

Method style
  "hello".upper()                # same as upper("hello")

Documentation
  ## Adds two numbers.
  fn add(a b) = a + b
  help(add)                      # shows "Adds two numbers."

Recursion without limit
  When the recursive call is the very last thing a function does, it can
  repeat millions of times:
  fn count_down(0) = print("Liftoff!")
  fn count_down(n)
    print(n)
    count_down(n - 1)
  end"#;

const FUNCTIONS_FR: &str = r#"FONCTIONS

Définir et appeler
  fn ajouter(a b) = a + b
  ajouter(2 3)                  # 5

Sur plusieurs lignes : la dernière expression est le résultat
  fn decrire(n)
    sorte = if n % 2 == 0 then "pair" else "impair"
    "{n} est {sorte}"
  end

Une définition par cas (essayées dans l'ordre)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Une valeur par défaut pour les derniers paramètres
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # calculée à chaque appel qui en a besoin

Avec une condition (une garde)
  fn signe(n) if n < 0 = "négatif"
  fn signe(0) = "zéro"
  fn signe(_) = "positif"

Les fonctions sont des valeurs
  double = fn(x) = x * 2
  [1 2 3] |> map(double)       # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Les enchaînements se lisent de gauche à droite
  "  Salut  " |> trim |> upper   # "SALUT"
  x |> f(a b)    signifie    f(x a b)

Style méthode
  "salut".upper()                # comme upper("salut")

Documentation
  ## Additionne deux nombres.
  fn ajouter(a b) = a + b
  help(ajouter)                  # affiche "Additionne deux nombres."

Récursion sans limite
  Quand l'appel récursif est la toute dernière chose que fait une fonction,
  elle peut se répéter des millions de fois :
  fn compte_a_rebours(0) = print("Décollage !")
  fn compte_a_rebours(n)
    print(n)
    compte_a_rebours(n - 1)
  end"#;

const LISTS_EN: &str = r#"LISTS

  numbers = [3 1 2]
  numbers[0]                     # 3 (the first; -1 is the last)
  len(numbers)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numbers]                 # [0 3 1 2]   (.. inserts a whole list)
  numbers + [9]                  # [3 1 2 9]
  [1 -2 numbers[0]]              # [1 -2 3]: a space separates values; x - 1 subtracts

Work on the whole list (no loops needed)
  map(numbers fn(x) = x * 10)            # [30 10 20]
  filter(numbers fn(x) = x > 1)          # [3 2]
  fold(numbers 0 fn(acc x) = acc + x)  # 6
  sort(numbers)                           # [1 2 3]
  numbers |> each(fn(x) = print(x))       # prints each element

Go through a list, one element at a time
  for x in numbers do                     # the body runs for each element
    print(x)
  end
  for [i x] in enumerate(numbers) do print("{i}: {x}")

Safe access (never an error)
  first([])                      # None
  get(numbers 10)               # None

"Change" a list: you get a new list, the old one stays the same
  set_at(numbers 0 9)          # [9 1 2]
  insert_at(numbers 1 7)       # [3 7 1 2]
  remove_at(numbers -1)          # [3 1]
  copy = numbers
  copy[0] = 9                    # copy = set_at(copy 0 9)
  numbers                        # [3 1 2]

Pieces of a list
  take_while(numbers fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Take a list apart with patterns
  match numbers
    [] -> "empty"
    [first ..rest] -> "{first}, then {len(rest)} more"
  end

All the functions: rythme help builtins"#;

const LISTS_FR: &str = r#"LISTES

  nombres = [3 1 2]
  nombres[0]                     # 3 (le premier ; -1 est le dernier)
  len(nombres)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..nombres]                 # [0 3 1 2]   (.. insère toute une liste)
  nombres + [9]                  # [3 1 2 9]
  [1 -2 nombres[0]]              # [1 -2 3] : une espace sépare les valeurs ; x - 1 soustrait

Travailler sur toute la liste (pas besoin de boucles)
  map(nombres fn(x) = x * 10)            # [30 10 20]
  filter(nombres fn(x) = x > 1)          # [3 2]
  fold(nombres 0 fn(acc x) = acc + x)  # 6
  sort(nombres)                           # [1 2 3]
  nombres |> each(fn(x) = print(x))       # affiche chaque élément

Parcourir une liste, un élément à la fois
  for x in nombres do                     # le corps s'exécute pour chaque élément
    print(x)
  end
  for [i x] in enumerate(nombres) do print("{i}: {x}")

Accès sûr (jamais d'erreur)
  first([])                      # None
  get(nombres 10)               # None

« Modifier » une liste : on obtient une nouvelle liste, l'ancienne ne change pas
  set_at(nombres 0 9)          # [9 1 2]
  insert_at(nombres 1 7)       # [3 7 1 2]
  remove_at(nombres -1)          # [3 1]
  copie = nombres
  copie[0] = 9                   # copie = set_at(copie 0 9)
  nombres                        # [3 1 2]

Des morceaux d'une liste
  take_while(nombres fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Décomposer une liste avec des motifs
  match nombres
    [] -> "vide"
    [premier ..reste] -> "{premier}, puis {len(reste)} autres"
  end

Toutes les fonctions : rythme help builtins"#;

const TEXT_EN: &str = r#"TEXT

  name = "Ada"
  "Hello, {name}!"               # "Hello, Ada!"  ({...} inserts any expression)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "age: " + 36       # "ab"   "age: 36"  (a text and a number make a text)
  len("été")                     # 3 (characters, accents included)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hello" "ell")       # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (a number with 2 decimals)
  pad_left("7" 3 "0")          # "007"  (and pad_right: to line up columns)
  char_code("A")   char(66)      # 65 and "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...): a conversion that cannot crash
  trim_start("  x")   trim_end("x  ")
  words("Hi, you!")              # ["Hi" "you"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   (with "fr": "1 234,50")
  find_all("3 cats, 12 dogs" "[0-9]+")     # ["3" "12"]  (regexes: rythme help regex)

Special characters: \n (new line), \t (tab), \r (carriage return),
\0 (null character), \" (quote), \\ (backslash), \{ and \} (braces, because
{ starts an insertion), \u{e9} (any character by its Unicode number: é)."#;

const TEXT_FR: &str = r#"TEXTE

  nom = "Ada"
  "Bonjour, {nom} !"             # "Bonjour, Ada !"  ({...} insère n'importe quelle expression)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "âge : " + 36      # "ab"   "âge : 36"  (un texte et un nombre font un texte)
  len("été")                     # 3 (caractères, accents compris)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("bonjour" "jour")    # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (un nombre avec 2 décimales)
  pad_left("7" 3 "0")          # "007"  (et pad_right : pour aligner des colonnes)
  char_code("A")   char(66)      # 65 et "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...) : une conversion qui ne plante jamais
  trim_start("  x")   trim_end("x  ")
  words("Salut, toi !")          # ["Salut" "toi"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2 "fr")            # "1 234,50"
  find_all("3 chats, 12 chiens" "[0-9]+")  # ["3" "12"]  (les regex : rythme help regex)

Caractères spéciaux : \n (nouvelle ligne), \t (tabulation), \r (retour
chariot), \0 (caractère nul), \" (guillemet), \\ (barre oblique inverse),
\{ et \} (accolades, car { commence une insertion), \u{e9} (tout caractère
par son numéro Unicode : é)."#;

const RECORDS_EN: &str = r#"RECORDS

A record groups named values:
  ada = {name: "Ada" born: 1815}
  ada.name                       # "Ada"
  ada["name"]                    # "Ada"

Records never change: build a new one from an old one
  older = {..ada born: 1816}    # same fields, `born` replaced
  older.born = 1817              # older = {..older born: 1817}

Take apart
  {name born} = ada
  fn greet({name}) = "Hello {name}"

Useful functions
  keys(ada)   values(ada)   contains(ada "name")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["name" "Ada"] ["born" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Records as dictionaries
  counts = {apple: 2}
  put(counts "pear" 5)         # {apple: 2 pear: 5}
  map_values(counts fn(n) = n * 10)      # {apple: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  For keys that are not names (numbers, lists...), use a dict: rythme help dicts

JSON, the format of data on the web
  parse_json(text)               # Ok(...): objects become records, arrays lists
  to_json(value)                 # the text, ready to save with write_file"#;

const RECORDS_FR: &str = r#"ENREGISTREMENTS

Un enregistrement regroupe des valeurs nommées :
  ada = {nom: "Ada" naissance: 1815}
  ada.nom                        # "Ada"
  ada["nom"]                     # "Ada"

Les enregistrements ne changent jamais : on en construit un nouveau
  autre = {..ada naissance: 1816}   # mêmes champs, `naissance` remplacé
  autre.naissance = 1817         # autre = {..autre naissance: 1817}

Décomposer
  {nom naissance} = ada
  fn saluer({nom}) = "Bonjour {nom}"

Fonctions utiles
  keys(ada)   values(ada)   contains(ada "nom")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["nom" "Ada"] ["naissance" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Les enregistrements comme dictionnaires
  compte = {pomme: 2}
  put(compte "poire" 5)        # {pomme: 2 poire: 5}
  map_values(compte fn(n) = n * 10)      # {pomme: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  Pour des clés qui ne sont pas des noms (nombres, listes...), utilisez un
  dictionnaire : rythme help dicts

JSON, le format des données du web
  parse_json(texte)              # Ok(...) : les objets deviennent des enregistrements, les tableaux des listes
  to_json(valeur)                # le texte, prêt à enregistrer avec write_file"#;

const SYSTEM_EN: &str = r#"FILES AND THE SYSTEM

Every function that touches the system returns a Result: Ok(...), or
Err(message) with a message that says what went wrong.

Files and folders (relative paths start in the current folder)
  read_file("notes.txt")         # Ok("...") or Err("file not found: notes.txt")
  unwrap(write_file("out.txt" "hi"))       # replaces the content
  unwrap(append_file("log.txt" "done\n"))  # adds at the end
  file_exists("notes.txt")       # true or false
  file_info("notes.txt")         # Ok({is_folder: false size: 11}), in bytes
  list_folder(".")               # Ok(["notes.txt" "photos"]), in order
  unwrap(create_folder("backup/2024"))     # with the missing folders around it
  delete_file("old.txt")         # Ok(()); never a folder
  copy_file("a.txt" "b.txt")     # or a folder; move_file moves or renames it
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), at every level
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes writes them
  current_folder()               # Ok("/home/ada"); temp_folder() makes a new one

Other programs (rythme help other_languages)
  run("git log -3")              # Ok(what it wrote) or Err(message)
  ask("mean.py" [1 2 3])         # sends and receives values in JSON

Paths that work on Linux, macOS and Windows
  join_path(["data" "notes.txt"])       # "data/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

The command line: rythme tool.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  name = unwrap_or(get(opts "name") "World")   # an option that may be missing
  env("HOME")                    # Some("/home/ada") or None

The standard input: rythme count.ry < names.txt
  input("Name? ")                # one line
  input_lines()                  # Ok(["Ada" "Alan"]): every line until the end

Exit codes, for the scripts that run your program
  0    everything went well (also at the end of the program)
  1    an error in the program: syntax, check, while running, failed test
  2    a wrong use of the command (unknown command or option)
  101  an internal error of Rythme (a bug, to report)
  exit(code)                     # stops now with this code, from 0 to 255

In the playground, in the browser, there are no files and no input: these
functions give Err("... is not available in the browser ...")."#;

const SYSTEM_FR: &str = r#"FICHIERS ET SYSTÈME

Chaque fonction qui touche au système renvoie un Result : Ok(...), ou
Err(message) avec un message qui dit ce qui ne va pas.

Fichiers et dossiers (les chemins relatifs partent du dossier courant)
  read_file("notes.txt")         # Ok("...") ou Err("fichier introuvable : notes.txt")
  unwrap(write_file("out.txt" "salut"))        # remplace le contenu
  unwrap(append_file("journal.txt" "fini\n"))  # ajoute à la fin
  file_exists("notes.txt")       # true ou false
  file_info("notes.txt")         # Ok({is_folder: false size: 11}), en octets
  list_folder(".")               # Ok(["notes.txt" "photos"]), dans l'ordre
  unwrap(create_folder("sauvegarde/2024"))     # avec les dossiers manquants autour
  delete_file("ancien.txt")      # Ok(()) ; jamais un dossier
  copy_file("a.txt" "b.txt")     # ou un dossier ; move_file le déplace ou le renomme
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), à tous les niveaux
  read_bytes("chat.png")         # Ok([137 80 ...]) ; write_bytes les écrit
  current_folder()               # Ok("/home/ada") ; temp_folder() en crée un nouveau

Les autres programmes (rythme help other_languages)
  run("git log -3")              # Ok(ce qu'il a écrit) ou Err(message)
  ask("mean.py" [1 2 3])         # envoie et reçoit des valeurs en JSON

Des chemins qui marchent sous Linux, macOS et Windows
  join_path(["données" "notes.txt"])    # "données/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

La ligne de commande : rythme outil.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  nom = unwrap_or(get(opts "name") "le monde")   # une option qui peut manquer
  env("HOME")                    # Some("/home/ada") ou None

L'entrée standard : rythme compter.ry < noms.txt
  input("Nom ? ")                # une ligne
  input_lines()                  # Ok(["Ada" "Alan"]) : toutes les lignes jusqu'à la fin

Codes de sortie, pour les scripts qui lancent votre programme
  0    tout s'est bien passé (aussi à la fin du programme)
  1    une erreur dans le programme : syntaxe, vérification, exécution, test échoué
  2    une mauvaise utilisation de la commande (commande ou option inconnue)
  101  une erreur interne de Rythme (un bug, à signaler)
  exit(code)                     # s'arrête tout de suite avec ce code, de 0 à 255

Dans le playground, dans le navigateur, il n'y a ni fichiers ni entrée : ces
fonctions donnent Err("... n'est pas disponible dans le navigateur ...")."#;
const DICTS_EN: &str = r#"DICTIONARIES AND SETS

A dict (dictionary) gives a value for each key. Keys can be any value but
functions: numbers, texts, lists, records... They are always sorted,
whatever the order they were added in (a record keeps the order it is
written in).
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36 (an error if the key is missing)
  get(ages "Bob")               # None: an Option, never an error
  grid = dict([[[0 0] "start"]])   # a list as a key
  dict({x: 1})                   # from a record: dict("x" => 1)

Dicts never change: functions give a new one, quickly (in O(log n))
  put(ages "Bob" 20)           # added (or replaced)
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # without this key
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(name age) = age > 40)   # f receives the key and the value
  for name age in ages do print(name age) end   # filter and reject too
  union(a b)                    # both; for a key in both, b's value wins

A set holds values without repetition, in order.
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values: a list
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

Dicts and sets compare with == and <, and print as dict(k => v ...) and
set(a b ...). `to_json` writes a dict whose keys are all texts (or all symbols) as an
object, a set as an array; `dict(parse_json(text)?)` reads an object back."#;

const DICTS_FR: &str = r#"DICTIONNAIRES ET ENSEMBLES

Un dict (dictionnaire) donne une valeur pour chaque clé. Les clés peuvent
être n'importe quelle valeur sauf les fonctions : nombres, textes, listes,
enregistrements... Elles sont toujours triées, quel que soit l'ordre dans
lequel on les ajoute (un enregistrement garde l'ordre où il est écrit).
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36 (une erreur si la clé manque)
  get(ages "Bob")               # None : une Option, jamais d'erreur
  grille = dict([[[0 0] "départ"]])   # une liste comme clé
  dict({x: 1})                   # depuis un enregistrement : dict("x" => 1)

Les dictionnaires ne changent jamais : les fonctions en donnent un nouveau,
rapidement (en O(log n))
  put(ages "Bob" 20)           # ajoutée (ou remplacée)
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # sans cette clé
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(nom age) = age > 40)   # f reçoit la clé et la valeur
  for nom age in ages do print(nom age) end   # filter et reject aussi
  union(a b)                    # les deux ; pour une clé des deux, la valeur de b l'emporte

Un ensemble (set) contient des valeurs sans répétition, dans l'ordre.
  e = set([3 1 3])             # set(1 3)
  contains(e 3)   push(e 5)   remove(e 1)   len(e)   values(e)   # values : une liste
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(e is_odd)   map(e fn(x) = x * 10)

Dictionnaires et ensembles se comparent avec == et <, et s'affichent comme
dict(k => v ...) et set(a b ...). `to_json` écrit un dictionnaire dont
toutes les clés sont des textes (ou toutes des symboles) comme un objet, un ensemble comme un
tableau ; `dict(parse_json(texte)?)` relit un objet."#;

const DATES_EN: &str = r#"DATES AND TIMES

A date is a record: {year month day}, with hour, minute and second for a
moment of the day, and offset (minutes ahead of UTC) when it is known.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  birthday = {year: 1815 month: 12 day: 10}
  birthday.year                  # 1815

Text and back, in the ISO 8601 form
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... February 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # with a time and an offset
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Calendar arithmetic (leap years and month lengths included)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # in one hour
  days_between(today() {year: 2027 month: 1 day: 1})   # days left
  seconds_between(a b)          # negative when b is before a
  day_of_week(today())           # 1 = Monday ... 7 = Sunday
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

A date that does not exist stops the functions with E023, which says why.
The local offset comes from the system (UTC when it does not tell); time()
gives seconds since 1970 as a Float, to measure durations."#;

const DATES_FR: &str = r#"DATES ET HEURES

Une date est un enregistrement : {year month day}, avec hour, minute et
second pour un moment de la journée, et offset (minutes d'avance sur UTC)
quand il est connu.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  anniversaire = {year: 1815 month: 12 day: 10}
  anniversaire.year              # 1815

Du texte et retour, sous la forme ISO 8601
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... février 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # avec une heure et un décalage
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Calculs de calendrier (années bissextiles et longueurs des mois comprises)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # dans une heure
  days_between(today() {year: 2027 month: 1 day: 1})   # jours restants
  seconds_between(a b)          # négatif quand b est avant a
  day_of_week(today())           # 1 = lundi ... 7 = dimanche
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

Une date qui n'existe pas arrête les fonctions avec E023, qui dit pourquoi.
Le décalage local vient du système (UTC quand il ne le dit pas) ; time()
donne les secondes depuis 1970 en Float, pour mesurer des durées."#;

const REGEX_EN: &str = r#"REGEX: SEARCHING WITH A PATTERN

A regex (regular expression) describes pieces of text: "[0-9]+" means "one
digit or more". Rythme reads the usual regexes, and a search never takes
more than (length of the text) × (size of the regex).

  matches("2024" "[0-9]+")                  # true: the WHOLE text matches
  find_first("tel: 06 12" "[0-9]+")         # Some("06"): the first piece
  find_all("3 cats, 12 dogs" "[0-9]+")      # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("a cat" "\\b\\w" upper)      # "A Cat" (a function for each piece)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<year>[0-9]+)-(?<month>[0-9]+)")
                                             # Some({year: "2024" month: "02"})

What a regex can say
  abc          these characters, in this order
  .            any character but a line break
  [abc]        one of these characters; [a-z] one from a to z; [^0-9] any other
  \d \w \s     a digit (0-9); a letter (accents included), a digit or _; a space
  \D \W \S     anything else
  \b           the edge of a word
  ^  $         the start and the end of the text
  x|y          x or y
  (...)        a group: to repeat it, or to capture its text ($1, `captures`)
  (?:...)      a group that captures nothing; (?<name>...) a group with a name
  x*  x+  x?   x zero times or more, once or more, zero or one time (the longest)
  x{3}  x{2,5}  x{2,}    3 times, 2 to 5 times, 2 times or more
  x*?  x+?     the shortest instead of the longest
  (?i)         at the start: uppercase and lowercase letters count as equal

Writing a regex in a Rythme text
  A backslash is written twice: "\\d+" is the regex \d+. Braces are written
  \{ and \}: "[0-9]\{4\}" is the regex [0-9]{4}. For a sign itself, put it in
  brackets: "[.]" is a dot, "[(]" a parenthesis, "[$]" a dollar.

A mistake in a regex stops the program with E026, which shows where it is;
when the regex is written in the code, `rythme check` finds it before."#;

const REGEX_FR: &str = r#"REGEX : CHERCHER AVEC UN MOTIF

Une regex (expression régulière) décrit des morceaux de texte : "[0-9]+" veut
dire « un chiffre ou plus ». Rythme lit les regex habituelles, et une
recherche ne prend jamais plus que (longueur du texte) × (taille de la regex).

  matches("2024" "[0-9]+")                  # true : le texte ENTIER correspond
  find_first("tél : 06 12" "[0-9]+")        # Some("06") : le premier morceau
  find_all("3 chats, 12 chiens" "[0-9]+")   # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("un chat" "\\b\\w" upper)    # "Un Chat" (une fonction pour chaque morceau)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<annee>[0-9]+)-(?<mois>[0-9]+)")
                                             # Some({annee: "2024" mois: "02"})

Ce qu'une regex peut dire
  abc          ces caractères, dans cet ordre
  .            n'importe quel caractère sauf un retour à la ligne
  [abc]        un de ces caractères ; [a-z] un de a à z ; [^0-9] n'importe quel autre
  \d \w \s     un chiffre (0-9) ; une lettre (accents compris), un chiffre ou _ ; un espace
  \D \W \S     tout le reste
  \b           le bord d'un mot
  ^  $         le début et la fin du texte
  x|y          x ou y
  (...)        un groupe : pour le répéter, ou pour capturer son texte ($1, `captures`)
  (?:...)      un groupe qui ne capture rien ; (?<nom>...) un groupe avec un nom
  x*  x+  x?   x zéro fois ou plus, une fois ou plus, zéro ou une fois (le plus long)
  x{3}  x{2,5}  x{2,}    3 fois, de 2 à 5 fois, 2 fois ou plus
  x*?  x+?     le plus court au lieu du plus long
  (?i)         au début : majuscules et minuscules comptent comme égales

Écrire une regex dans un texte Rythme
  La barre oblique inverse s'écrit deux fois : "\\d+" est la regex \d+. Les
  accolades s'écrivent \{ et \} : "[0-9]\{4\}" est la regex [0-9]{4}. Pour un
  signe lui-même, mettez-le entre crochets : "[.]" est un point, "[(]" une
  parenthèse, "[$]" un dollar.

Une erreur dans une regex arrête le programme avec E026, qui montre où elle
est ; quand la regex est écrite dans le code, `rythme check` la trouve avant."#;

const CSV_EN: &str = r#"CSV: THE TABLES OF SPREADSHEETS

A CSV text is a table: one row per line, its fields separated by commas.
Every spreadsheet (LibreOffice, Excel, Google Sheets...) opens and saves it.

  csv_parse("name,age\nAda,36")              # Ok([["name" "age"] ["Ada" "36"]])
  csv_records("name,age\nAda,36")            # Ok([{name: "Ada" age: "36"}])
  csv_format([["name" "age"] ["Ada" 36]]) # "name,age\nAda,36\n"
  csv_format([{name: "Ada" age: 36}])       # the same text: records give a header

With files
  match read_file("grades.csv").and_then(csv_records)
    Ok(rows) -> print(len(rows) "students")
    Err(e) -> print("Error: {e}")
  end
  unwrap(write_file("copy.csv" csv_format(rows)))

The rules (RFC 4180)
  A field between quotes may hold commas, line breaks and quotes, written
  twice: "say ""hi""" is the field  say "hi"  ; csv_format adds the quotes
  only where they are needed.
  Lines end with \n or \r\n (Windows); the last one may have no line break.
  Empty lines are skipped; spaces are kept as they are in the file.
  Every field is a text: parse_int(r.age) or parse_float(r.price) give numbers.
  csv_records: the first line names the columns, which become the fields of
  the records (r.name; get(r "first name") for a name with spaces); every
  line must have as many fields as the header.

Another separator: the last argument
  ";" (spreadsheets in French, where the comma is the decimal point), "\t"
  (tabs), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(rows ";")

A text that is not valid CSV gives Err, which says where (line and column):
  csv_parse("a,b\"c")   # Err("line 1, column 4: a quote in the middle of a field: ...")"#;

const CSV_FR: &str = r#"CSV : LES TABLEAUX DES TABLEURS

Un texte CSV est un tableau : une ligne du tableau par ligne de texte, ses
champs séparés par des virgules. Tous les tableurs (LibreOffice, Excel,
Google Sheets...) l'ouvrent et l'enregistrent.

  csv_parse("nom,age\nAda,36")               # Ok([["nom" "age"] ["Ada" "36"]])
  csv_records("nom,age\nAda,36")             # Ok([{nom: "Ada" age: "36"}])
  csv_format([["nom" "age"] ["Ada" 36]])  # "nom,age\nAda,36\n"
  csv_format([{nom: "Ada" age: 36}])        # le même texte : les enregistrements donnent un en-tête

Avec des fichiers
  match read_file("notes.csv").and_then(csv_records)
    Ok(lignes) -> print(len(lignes) "élèves")
    Err(e) -> print("Erreur : {e}")
  end
  unwrap(write_file("copie.csv" csv_format(lignes)))

Les règles (RFC 4180)
  Un champ entre guillemets peut contenir des virgules, des retours à la
  ligne et des guillemets, écrits deux fois : "dit ""bonjour""" est le champ
  dit "bonjour"  ; csv_format ajoute les guillemets là seulement où il en faut.
  Les lignes finissent par \n ou \r\n (Windows) ; la dernière peut ne pas
  avoir de retour à la ligne.
  Les lignes vides sont sautées ; les espaces restent tels qu'ils sont dans le fichier.
  Chaque champ est un texte : parse_int(r.age) ou parse_float(r.prix) donnent
  des nombres.
  csv_records : la première ligne nomme les colonnes, qui deviennent les
  champs des enregistrements (r.nom ; get(r "prénom usuel") pour un nom avec
  des espaces) ; chaque ligne doit avoir autant de champs que l'en-tête.

Un autre séparateur : le dernier argument
  ";" (les tableurs en français, où la virgule est celle des décimales),
  "\t" (les tabulations), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(lignes ";")

Un texte qui n'est pas du CSV valide donne Err, qui dit où (ligne et colonne) :
  csv_parse("a,b\"c")   # Err("ligne 1, colonne 4 : un guillemet au milieu d'un champ : ...")"#;

const ML_EN: &str = r#"MACHINE LEARNING AND AI

A vector is a list of numbers, a matrix a list of rows of the same length.
These functions never change them: they give new lists, always of Floats.

Vectors and matrices
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, the length
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # number by number
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # product of matrices, or matrix by vector
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f on the pairs, for anything else

Neurons
  sigmoid(x)  tanh(x)  relu(x)   softmax(scores)   # scores into probabilities

Statistics
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # from 0.0 (smallest) to 1.0 (largest)

Chance, the same on every run after random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs weights)
  train_test_split(examples 0.8)    # {train test}

Slopes, for gradient descent (central differences, about 9 digits)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Charts as text
  print(plot(losses))  print(plot(xs ys))  print(histogram(heights))

The web and language models
  http_get(url)  http_post(url body headers)   # Ok(text) or Err(message)
  http_request("PUT" url {body: "..."})        # any method
  Keep API keys out of the code: env("API_KEY").

A mistake of shape names both shapes ("cannot multiply a 2×3 matrix by a
2×2 matrix"). Programs to read: the examples linear_regression, perceptron,
xor_network, kmeans, knn, naive_bayes, markov, tictactoe, pathfinding and
genetic; exercises 31 to 36 (rythme exercise list)."#;

const ML_FR: &str = r#"APPRENTISSAGE AUTOMATIQUE ET IA

Un vecteur est une liste de nombres, une matrice une liste de lignes de même
longueur. Ces fonctions ne les changent jamais : elles donnent de nouvelles
listes, toujours de Floats.

Vecteurs et matrices
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, la longueur
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # nombre par nombre
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # produit de matrices, ou matrice par vecteur
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f sur les paires, pour tout le reste

Neurones
  sigmoid(x)  tanh(x)  relu(x)   softmax(scores)   # des scores aux probabilités

Statistiques
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # de 0.0 (le plus petit) à 1.0 (le plus grand)

Le hasard, le même à chaque lancement après random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs poids)
  train_test_split(exemples 0.8)    # {train test}

Des pentes, pour la descente de gradient (différences centrées, environ 9 chiffres)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Des graphiques en texte
  print(plot(pertes))  print(plot(xs ys))  print(histogram(tailles))

Le web et les modèles de langage
  http_get(url)  http_post(url corps en_tetes)   # Ok(texte) ou Err(message)
  http_request("PUT" url {body: "..."})        # n'importe quelle méthode
  Gardez les clés d'API hors du code : env("API_KEY").

Une erreur de forme nomme les deux formes (« impossible de multiplier une
matrice 2×3 par une matrice 2×2 »). Des programmes à lire : les exemples
linear_regression, perceptron, xor_network, kmeans, knn, naive_bayes, markov,
tictactoe, pathfinding et genetic ; les exercices 31 à 36 (rythme exercise
list)."#;

const SERVER_EN: &str = r#"A SMALL WEB SERVER

serve(port handler) answers each request made to http://localhost:port with
what the function handler gives for it. It runs until Ctrl-C.

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # then open http://localhost:8080/hello?name=Ada

The request: a record
  method    "GET", "POST"...
  path      "/hello" (decoded: %20 is a space)
  query     dict("name" => "Ada"), from ?name=Ada
  headers   dict("user-agent" => "..."), the names in lower case
  body      the text sent (POST, PUT), "" otherwise

The answer: a text (status 200), or a record whose fields may be left out
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Without content-type: HTML if the body starts with <, JSON with { or [,
  plain text otherwise. to_json(value) writes JSON; parse_json reads a body.

serve gives Err(message) when it cannot listen (the port is already used).
serve(8080 answer) answers this computer only; serve("0.0.0.0:8080" answer)
answers the others too. Each request is written on the error output.

One request at a time. A request that is not valid HTTP gets an answer 400
(or 408, 411, 413, 431, 505) and the server goes on; a mistake in the
handler answers 500 and stops the program with its message. The handler is
an ordinary function: test it without any server.
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
Not available in the playground. A whole one: the example server."#;

const SERVER_FR: &str = r#"UN PETIT SERVEUR WEB

serve(port handler) répond à chaque requête faite à http://localhost:port
par ce que la fonction handler donne pour elle. Il tourne jusqu'à Ctrl-C.

  fn reponse(requete) =
    match requete.path
      "/" -> "Bonjour !"
      "/salut" -> "Salut, {unwrap_or(get(requete.query "nom") "toi")} !"
      _ -> {status: 404 body: "Introuvable"}
    end
  serve(8080 reponse)     # puis ouvrez http://localhost:8080/salut?nom=Ada

La requête : un enregistrement
  method    "GET", "POST"...
  path      "/salut" (décodé : %20 est une espace)
  query     dict("nom" => "Ada"), de ?nom=Ada
  headers   dict("user-agent" => "..."), les noms en minuscules
  body      le texte envoyé (POST, PUT), "" sinon

La réponse : un texte (statut 200), ou un enregistrement dont les champs
peuvent manquer
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Sans content-type : du HTML si le corps commence par <, du JSON par { ou [,
  du texte sinon. to_json(valeur) écrit du JSON ; parse_json lit un corps.

serve donne Err(message) quand il ne peut pas écouter (le port est déjà pris).
serve(8080 reponse) ne répond qu'à cet ordinateur ; serve("0.0.0.0:8080"
reponse) répond aussi aux autres. Chaque requête est écrite sur la sortie
d'erreur.

Une requête à la fois. Une requête qui n'est pas du HTTP valide reçoit une
réponse 400 (ou 408, 411, 413, 431, 505) et le serveur continue ; une erreur
dans handler répond 500 et arrête le programme avec son message. handler est
une fonction ordinaire : testez-la sans aucun serveur.
  requete = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(reponse(requete) "Bonjour !")
Pas disponible dans le playground. Un serveur entier : l'exemple server."#;

const TERMINAL_EN: &str = r#"THE TERMINAL: COLORS, CURSOR, KEYS

For menus, games and tools that use the whole terminal.

Colors and styles
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  colors       :black :red :green :yellow :blue :magenta :cyan :white :gray
  backgrounds  :on_red, :on_blue... (the same colors)
  styles       :bold :dim :italic :underline :reverse

The screen
  clear_screen()               # an empty screen, the cursor in the top left corner
  move_cursor(row column)      # counted from 0: move_cursor(0 0) is the top left
  hide_cursor()  show_cursor() # the end of the program shows it again
  terminal_size()              # Ok({columns: 80 rows: 24}), or Err(message)
  draw_screen(lines)           # a whole frame at once, without flicker

Keys, one at a time, without Enter
  read_key()                   # Ok("a"), Ok(:up)...: waits for a key
  read_key_timeout(100)        # Ok(Some(key)), or Ok(None) after 100 ms
  A character is a text: "a", "A", " ", "é". The other keys are symbols:
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  The keys typed are not shown. Ctrl-C still stops the program, and the
  terminal comes back as it was, as at the end of the program; `input`
  reads whole lines again.

A game: a function that calls itself with the next state
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key: Some(k), or None in time
      Err(e) -> game.score
    end
  where step moves everything one step and draws the frame with draw_screen.

Outside a terminal (a file, another program, the tests, the playground):
style gives the text unchanged, clear_screen and move_cursor write nothing,
draw_screen prints the lines, terminal_size and read_key give Err. NO_COLOR turns
the colors off; CLICOLOR_FORCE=1 keeps them in a file.

A whole game to read: the example snake."#;

const TERMINAL_FR: &str = r#"LE TERMINAL : COULEURS, CURSEUR, TOUCHES

Pour des menus, des jeux et des outils qui utilisent tout le terminal.

Couleurs et styles
  print(style("Perdu" [:bold :red]))
  print(style("ok" :green) "tout va bien")
  couleurs     :black :red :green :yellow :blue :magenta :cyan :white :gray
  fonds        :on_red, :on_blue... (les mêmes couleurs)
  styles       :bold :dim :italic :underline :reverse

L'écran
  clear_screen()               # un écran vide, le curseur en haut à gauche
  move_cursor(ligne colonne)   # comptées à partir de 0 : move_cursor(0 0) est en haut à gauche
  hide_cursor()  show_cursor() # la fin du programme le montre à nouveau
  terminal_size()              # Ok({columns: 80 rows: 24}), ou Err(message)
  draw_screen(lignes)          # une image entière d'un coup, sans clignotement

Les touches, une à la fois, sans Entrée
  read_key()                   # Ok("a"), Ok(:up)... : attend une touche
  read_key_timeout(100)        # Ok(Some(touche)), ou Ok(None) après 100 ms
  Un caractère est un texte : "a", "A", " ", "é". Les autres touches sont
  des symboles : :up :down :left :right :enter :escape :backspace :tab
  :delete :insert :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  Les touches tapées ne s'affichent pas. Ctrl-C arrête toujours le programme,
  et le terminal redevient comme avant, comme à la fin du programme ; `input`
  lit à nouveau des lignes entières.

Un jeu : une fonction qui s'appelle avec l'état suivant
  fn jouer(partie) =
    match read_key_timeout(150)
      Ok(Some("q")) -> partie.score
      Ok(touche) -> jouer(avancer(partie touche))   # touche : Some(t), ou None à temps
      Err(e) -> partie.score
    end
  où avancer fait tout bouger d'un pas et dessine l'image avec draw_screen.

Hors d'un terminal (un fichier, un autre programme, les tests, le playground) :
style donne le texte tel quel, clear_screen et move_cursor n'écrivent rien,
draw_screen affiche les lignes, terminal_size et read_key donnent Err. NO_COLOR
enlève les couleurs ; CLICOLOR_FORCE=1 les garde dans un fichier.

Un jeu entier à lire : l'exemple snake."#;

const RANDOM_EN: &str = r#"RANDOM: CHANCE, AND THE SAME CHANCE AGAIN

  random()                   # a decimal number from 0 (included) to 1 (excluded)
  random(1 6)               # a whole number from 1 to 6, both included
  random(["a" "b" "c"])    # one element of the list
  shuffle([1 2 3])         # the list in a random order

Every run draws other values. To get the same draws again (a test, a class
where everyone sees the same game, a mistake to find again), give a seed:

  random_seed(42)                  # in the program: the draws that follow
  rythme run --seed 42 game.ry     # from the command line: the whole run

The same seed gives the same draws, in the same order, with the same version
of Rythme (another version may draw other values). Without a seed, nothing
changes: every run is different.

In a test, call random_seed at its start: its draws then do not depend on
the tests before it.
  test "a dice roll stays between 1 and 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

The property tests (check_all, sample) have their own seed:
rythme test --seed N (see rythme help tests)."#;

const RANDOM_FR: &str = r#"RANDOM : LE HASARD, ET LE MÊME HASARD À NOUVEAU

  random()                   # un nombre décimal de 0 (compris) à 1 (non compris)
  random(1 6)               # un nombre entier de 1 à 6, tous deux compris
  random(["a" "b" "c"])    # un élément de la liste
  shuffle([1 2 3])         # la liste dans un ordre au hasard

Chaque lancement tire d'autres valeurs. Pour retrouver les mêmes tirages (un
test, un cours où tout le monde voit la même partie, une erreur à retrouver),
donnez une graine :

  random_seed(42)                  # dans le programme : les tirages qui suivent
  rythme run --seed 42 jeu.ry      # depuis la ligne de commande : tout le lancement

La même graine donne les mêmes tirages, dans le même ordre, avec la même
version de Rythme (une autre version peut tirer d'autres valeurs). Sans
graine, rien ne change : chaque lancement est différent.

Dans un test, appelez random_seed au début : ses tirages ne dépendent alors
pas des tests d'avant.
  test "un lancer de dé reste entre 1 et 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

Les tests de propriétés (check_all, sample) ont leur propre graine :
rythme test --seed N (voir rythme help tests)."#;

const TYPES_EN: &str = r#"YOUR OWN TYPES

A type lists the possible shapes of a value:
  type Shape = Circle(radius) | Rect(width height) | Empty

  c = Circle(2.0)
  c.radius                       # 2.0

Handle each shape with match
  fn area(shape) = match shape
    Circle(r) -> pi * r * r
    Rect(w h) -> w * h
    Empty -> 0
  end

Or with one definition per shape
  fn perimeter(Circle(r)) = 2 * pi * r
  fn perimeter(Rect(w h)) = 2 * (w + h)
  fn perimeter(Empty) = 0

If you forget a shape, `rythme check` tells you which one.

A type can contain itself (trees...):
  type Tree = Leaf | Node(left value right)"#;

/// After the topic `types`: the types written in the code.
const WRITTEN_EN: &str = r#"TYPES WRITTEN IN THE CODE (optional)

Rythme finds the types by itself. You may also write them where they help
to read the code; `rythme check` then verifies them (E027):
  fn area(width: Int height: Int) -> Int = width * height
  total: Float = 0.0
  type Shape = Circle(radius: Float) | Rect(width: Float height: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

The types
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) or [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {name: Text age: Int}        a record with at least these fields
  fn(Int Int) -> Int           a function
  Shape                        a type defined with `type` (geometry.Shape
                               for a type of `use geometry`)
  Tree(Int)                    a type defined with parameters, with its types
  a                            any type: one lowercase letter, the same type
                               everywhere in a definition
  List, Dict, Set, Option, Result, Record, Function alone: any content
  (Tree alone too)

  fn first_of(xs: List(a)) -> a = xs[0]
  first_of([1 2]) + 1         # the checker knows it is an Int

Types with parameters: a type can take types, like List(Int)
  type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))
  type Pair(a b) = Pair(first: a second: b)

  fn depth(t: Tree(a)) -> Int = ...      a Tree of anything
  fn total(t: Tree(Int)) -> Int = ...    a Tree of whole numbers
  total(Node(Leaf "two" Leaf))         E027: this is a Tree(Text)

A type variable is one letter: a lowercase word, like `int` or `string`, is
taken for a type named as in another language, and `rythme check` gives its
Rythme name.

Written types are never needed and change nothing when the program runs;
the editors and `rythme doc` show them."#;

const WRITTEN_FR: &str = r#"TYPES ÉCRITS DANS LE CODE (facultatifs)

Rythme trouve les types tout seul. Vous pouvez aussi les écrire là où ils
aident à lire le code ; `rythme check` les vérifie alors (E027) :
  fn aire(largeur: Int hauteur: Int) -> Int = largeur * hauteur
  total: Float = 0.0
  type Forme = Cercle(rayon: Float) | Rect(largeur: Float hauteur: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

Les types
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) ou [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {nom: Text age: Int}         un enregistrement avec au moins ces champs
  fn(Int Int) -> Int           une fonction
  Forme                        un type défini avec `type` (geometrie.Forme
                               pour un type de `use geometrie`)
  Arbre(Int)                   un type défini avec des paramètres, et ses types
  a                            n'importe quel type : une lettre minuscule, le
                               même type partout dans une définition
  List, Dict, Set, Option, Result, Record, Function seuls : contenu quelconque
  (Arbre seul aussi)

  fn premier(xs: List(a)) -> a = xs[0]
  premier([1 2]) + 1          # le vérificateur sait que c'est un Int

Types avec paramètres : un type peut prendre des types, comme List(Int)
  type Arbre(a) = Feuille | Noeud(gauche: Arbre(a) valeur: a droite: Arbre(a))
  type Paire(a b) = Paire(premier: a second: b)

  fn profondeur(t: Arbre(a)) -> Int = ...   un Arbre de n'importe quoi
  fn total(t: Arbre(Int)) -> Int = ...      un Arbre de nombres entiers
  total(Noeud(Feuille "deux" Feuille))    E027 : c'est un Arbre(Text)

Une variable de type est une lettre : un mot en minuscules, comme `int` ou
`string`, est pris pour un type nommé comme dans un autre langage, et
`rythme check` donne son nom en Rythme.

Les types écrits ne sont jamais obligatoires et ne changent rien quand le
programme tourne ; les éditeurs et `rythme doc` les montrent."#;

const TYPES_FR: &str = r#"VOS PROPRES TYPES

Un type liste les formes possibles d'une valeur :
  type Forme = Cercle(rayon) | Rect(largeur hauteur) | Vide

  c = Cercle(2.0)
  c.rayon                        # 2.0

Traiter chaque forme avec match
  fn aire(forme) = match forme
    Cercle(r) -> pi * r * r
    Rect(l h) -> l * h
    Vide -> 0
  end

Ou avec une définition par forme
  fn perimetre(Cercle(r)) = 2 * pi * r
  fn perimetre(Rect(l h)) = 2 * (l + h)
  fn perimetre(Vide) = 0

Si vous oubliez une forme, `rythme check` vous dit laquelle.

Un type peut se contenir lui-même (arbres...) :
  type Arbre = Feuille | Noeud(gauche valeur droite)"#;

const MATCH_EN: &str = r#"MATCH AND PATTERNS

`match` compares a value with patterns, in order, and gives the result of the
first one that fits:

  fn describe(x) = match x
    0 -> "zero"
    1 | 2 | 3 -> "small"
    n if n < 0 -> "negative"
    _ -> "big"
  end

Patterns
  42   "text"   true             exactly this value
  1..9   -5..-1   0.0..0.5       a number from the first to the second, both included
  "Mr " + name                   a text that starts with "Mr "; name is the rest
  x                              anything, named x
  _                              anything, ignored
  Some(x)   Circle(r)            a constructor and what it contains
  []   [a b]    [first ..rest]  lists, by shape
  {name age}                     a record with these fields
  p if condition                 a pattern and a condition (guard)
  a | b                          one pattern or the other

Patterns work everywhere a name is given:
  [x y] = [1 2]
  fn head_or_zero([]) = 0
  fn head_or_zero([x ..]) = x"#;

const MATCH_FR: &str = r#"MATCH ET MOTIFS

`match` compare une valeur à des motifs, dans l'ordre, et donne le résultat
du premier qui correspond :

  fn decrire(x) = match x
    0 -> "zéro"
    1 | 2 | 3 -> "petit"
    n if n < 0 -> "négatif"
    _ -> "grand"
  end

Motifs
  42   "texte"   true            exactement cette valeur
  1..9   -5..-1   0.0..0.5       un nombre du premier au second, inclus
  "M. " + nom                    un texte qui commence par "M. " ; nom est la suite
  x                              n'importe quoi, nommé x
  _                              n'importe quoi, ignoré
  Some(x)   Cercle(r)            un constructeur et ce qu'il contient
  []   [a b]    [premier ..reste]   des listes, selon leur forme
  {nom age}                      un enregistrement avec ces champs
  m if condition                 un motif et une condition (garde)
  a | b                          un motif ou l'autre

Les motifs marchent partout où l'on donne un nom :
  [x y] = [1 2]
  fn tete_ou_zero([]) = 0
  fn tete_ou_zero([x ..]) = x"#;

const ERRORS_EN: &str = r#"ERRORS ARE VALUES (Option, Result, ?)

Rythme has no null and no exceptions. A value that may be missing is an
Option: Some(value) or None. An operation that may fail gives a Result:
Ok(value) or Err(message). `rythme check` warns when an error is lost.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

  match divide(10 2)
    Ok(x) -> print("result: {x}")
    Err(e) -> print("error: {e}")
  end

The ? operator: take the value, or stop and pass the error on
  fn average(a b)
    x = parse_float(a)?          # if this is Err(...), average returns it
    y = parse_float(b)?
    Ok((x + y) / 2)            # its own value goes in Ok(...)
  end
  print(unwrap(average("4" "8")))   # 6.0, or stops with the reason

Quick tools
  unwrap_or(get(list 5) 0)     # the value, or a default
  unwrap(Some(3))                # 3 (stops the program on None or Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(person "age") "no age")   # Err("no age") if missing: ready for ?
  and_then(x f)                 # one more step that may fail
  map_err(r fn(e) = "config: {e}")     # explain an error better

To stop the whole program: fail("message")."#;

const ERRORS_FR: &str = r#"LES ERREURS SONT DES VALEURS (Option, Result, ?)

Rythme n'a ni null ni exceptions. Une valeur qui peut manquer est une
Option : Some(valeur) ou None. Une opération qui peut échouer donne un
Result : Ok(valeur) ou Err(message). `rythme check` prévient quand une
erreur est perdue.

  fn diviser(a b) = if b == 0 then Err("division par zéro") else Ok(a / b)

  match diviser(10 2)
    Ok(x) -> print("résultat : {x}")
    Err(e) -> print("erreur : {e}")
  end

L'opérateur ? : prendre la valeur, ou s'arrêter et transmettre l'erreur
  fn moyenne(a b)
    x = parse_float(a)?          # si c'est Err(...), moyenne le renvoie
    y = parse_float(b)?
    Ok((x + y) / 2)            # sa propre valeur va dans Ok(...)
  end
  print(unwrap(moyenne("4" "8")))   # 6.0, ou s'arrête en disant pourquoi

Outils rapides
  unwrap_or(get(liste 5) 0)    # la valeur, ou une valeur par défaut
  unwrap(Some(3))                # 3 (arrête le programme sur None ou Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(personne "age") "pas d'âge")   # Err("pas d'âge") s'il manque : prêt pour ?
  and_then(x f)                 # une étape de plus qui peut échouer
  map_err(r fn(e) = "config : {e}")    # mieux expliquer une erreur

Pour arrêter tout le programme : fail("message")."#;

const FUNCTIONAL_EN: &str = r#"LOOPS, AND THE FUNCTIONS THAT REPLACE THEM

A value never changes in Rythme: `push(list 4)` gives a new list, and the
old one stays as it is. A name, however, can be given a new value, and a
loop does it again and again:

  total = 0
  for x in numbers do total += x * x    # total = total + x * x

  n = 27
  steps = 0
  while n != 1 do                       # while the condition is true
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    steps += 1
  end

  fn first_negative(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # leaves the function at once
    end
    -1
  end

A loop whose body follows `do` on the same line is complete without `end`.
On one line, a branch of an `if` may give a value to a name too:

  best = 0
  for x in numbers do
    if x > best then best = x
  end

`break` leaves the nearest loop, and `continue` goes on with its next turn:

  for x in numbers do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

A part of a value is changed through a name, and only this name changes:

  scores[0] = 9                         # scores = set_at(scores 0 9)
  game.player.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

Many loops are one function of the library, which says what is done rather
than how:

A loop that transforms:   map(list f)
A loop that selects:      filter(list f)
A loop that accumulates:  fold(list start f)   or sum, product
Running totals:           scan(list start f)
A loop that searches:     find, any, all, index_of, min_by, max_by
A loop that stops early:  take_while(list f)

  total = numbers |> map(fn(x) = x * x) |> sum

What stays true everywhere: a function cannot change the names of the code
that calls it. It gives a value back, and the caller keeps it. A function
that only uses its arguments always gives the same result for the same ones,
which makes programs easy to read, test and trust:

  fn older(person) = {..person age: person.age + 1}
  ada = older(ada)
  list = push(list 4)"#;

const FUNCTIONAL_FR: &str = r#"LES BOUCLES, ET LES FONCTIONS QUI LES REMPLACENT

Une valeur ne change jamais en Rythme : `push(liste 4)` donne une nouvelle
liste, et l'ancienne reste comme elle est. Un nom, lui, peut recevoir une
nouvelle valeur, et une boucle le fait encore et encore :

  total = 0
  for x in nombres do total += x * x    # total = total + x * x

  n = 27
  etapes = 0
  while n != 1 do                       # tant que la condition est vraie
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    etapes += 1
  end

  fn premier_negatif(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # quitte la fonction tout de suite
    end
    -1
  end

Une boucle dont le corps suit `do` sur la même ligne est complète sans
`end`. Sur une ligne, une branche d'un `if` peut aussi donner une valeur
à un nom :

  record = 0
  for x in nombres do
    if x > record then record = x
  end

`break` quitte la boucle la plus proche, et `continue` passe au tour suivant :

  for x in nombres do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

Une partie d'une valeur se change par un nom, et seul ce nom change :

  notes[0] = 9                          # notes = set_at(notes 0 9)
  jeu.joueur.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

Beaucoup de boucles sont une fonction de la bibliothèque, qui dit ce qui est
fait plutôt que comment :

Une boucle qui transforme :    map(liste f)
Une boucle qui sélectionne :   filter(liste f)
Une boucle qui accumule :      fold(liste depart f)   ou sum, product
Des totaux cumulés :           scan(liste depart f)
Une boucle qui cherche :       find, any, all, index_of, min_by, max_by
Une boucle qui s'arrête tôt :  take_while(liste f)

  total = nombres |> map(fn(x) = x * x) |> sum

Ce qui reste vrai partout : une fonction ne peut pas changer les noms du
code qui l'appelle. Elle renvoie une valeur, et celui qui l'appelle la
garde. Une fonction qui n'utilise que ses arguments donne toujours le même
résultat pour les mêmes, ce qui rend les programmes faciles à lire, à tester
et à croire :

  fn vieillir(personne) = {..personne age: personne.age + 1}
  ada = vieillir(ada)
  liste = push(liste 4)"#;

const TESTS_EN: &str = r#"TESTS

Write tests next to your code:
  fn double(x) = x * 2

  test "double of 2 is 4" = assert_eq(double(2) 4)

  test "several checks"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "should stay negative")
  end

Run them:
  rythme test my_file.ry            the tests of one file
  rythme test .                     of every .ry file of a folder (and below)
  rythme test . --filter double     only the tests whose name contains "double"
  rythme test . --watch             again each time a file changes (Ctrl+C stops)
  rythme test my_file.ry -- a b     with `args()` giving ["a" "b"]
  rythme test                       in a project: its files with tests

While testing, top-level expressions such as print(...) are not run: the
definitions are loaded, then each test runs. (A loop or an `if` that changes a
name does run, without showing anything, unless it uses `input`, `sleep`,
`exit`, files or the web.) A test passes if it ends without error, and its
value is not false, Err(...) or None. The summary gives the counts and the
time; the exit code is 0 when every test passes.

Property tests: check that something holds for many values
  test "reversing twice gives the list back" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Generators: ints(min max), floats(min max), texts(max_length), bools(),
lists_of(generator max_length), one_of(list), records_of({x: ints() y: texts()}).
`sample(generator)` shows what one gives. When a value makes the property
false, it is simplified (shrinking) and shown with the seed that made it: the
same values come back on every run, and `--seed N` tries others
(`--seed random` picks one)."#;

const TESTS_FR: &str = r#"TESTS

Écrivez les tests à côté de votre code :
  fn double(x) = x * 2

  test "le double de 2 est 4" = assert_eq(double(2) 4)

  test "plusieurs vérifications"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "doit rester négatif")
  end

Lancez-les :
  rythme test mon_fichier.ry        les tests d'un fichier
  rythme test .                     de chaque fichier .ry d'un dossier (et en dessous)
  rythme test . --filter double     seulement les tests dont le nom contient « double »
  rythme test . --watch             à nouveau à chaque changement d'un fichier (Ctrl+C arrête)
  rythme test mon_fichier.ry -- a b avec `args()` qui donne ["a" "b"]
  rythme test                       dans un projet : ses fichiers avec des tests

Pendant les tests, les expressions du premier niveau comme print(...) ne sont
pas exécutées : les définitions sont chargées, puis chaque test est lancé. (Une
boucle ou un `if` qui change un nom s'exécute, sans rien afficher, sauf s'il
utilise `input`, `sleep`, `exit`, des fichiers ou le web.) Un test réussit s'il
se termine sans erreur, et que sa valeur n'est ni false, ni Err(...), ni None. Le résumé donne les nombres et le temps ; le code de sortie
est 0 quand tous les tests réussissent.

Tests de propriétés : vérifier qu'une chose est vraie pour beaucoup de valeurs
  test "inverser deux fois redonne la liste" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Générateurs : ints(min max), floats(min max), texts(max_length), bools(),
lists_of(générateur max_length), one_of(liste), records_of({x: ints() y: texts()}).
`sample(générateur)` montre ce qu'il donne. Quand une valeur rend la propriété
fausse, elle est simplifiée et montrée avec la graine qui l'a donnée : les
mêmes valeurs reviennent à chaque lancement, et `--seed N` en essaie d'autres
(`--seed random` en choisit une)."#;

const EXERCISES_EN: &str = r#"EXERCISES

Rythme comes with 36 graded exercises for a first course, from the first
values to recursion, lists, records, types, Option, Result and tests, then six
about artificial intelligence (31 to 36: vectors, statistics, a neuron,
gradient descent, nearest neighbours, minimax). Each one is a file with a
statement, hints, the functions to write and their tests.

  rythme exercise list              the exercises, from ★☆☆ (easy) to ★★★
  rythme exercise start 7           copies exercise 7 into the current folder
  rythme exercise check 07-recursion.ry
                                    runs its tests, and says what to do next

In the file, replace each fail("to do") with your code; do not change the
tests. `rythme test file.ry` runs the tests too. The exercises follow the
language of the messages (`rythme --lang es exercise start 7`); the folder
docs/exercises of the repository of Rythme has them in English and French."#;

const EXERCISES_FR: &str = r#"EXERCICES

Rythme est livré avec 36 exercices gradués pour un premier cours, des
premières valeurs à la récursivité, aux listes, aux enregistrements, aux types,
à Option, à Result et aux tests, puis six sur l'intelligence artificielle (31
à 36 : vecteurs, statistiques, un neurone, descente de gradient, plus proches
voisins, minimax). Chacun est un fichier avec un énoncé, des indices, les
fonctions à écrire et leurs tests.

  rythme exercise list              les exercices, de ★☆☆ (facile) à ★★★
  rythme exercise start 7           copie l'exercice 7 dans le dossier actuel
  rythme exercise check 07-recursivite.ry
                                    lance ses tests, et dit quoi faire ensuite

Dans le fichier, remplacez chaque fail("à faire") par votre code ; ne modifiez
pas les tests. `rythme test fichier.ry` lance aussi les tests. Les exercices
suivent la langue des messages (`rythme --lang es exercise start 7`) ; le
dossier docs/exercises du dépôt de Rythme les contient en anglais et en
français."#;

const MODULES_EN: &str = r#"SEVERAL FILES

To read and write files from a program: rythme help system.

  # geometry.ry
  ## Area of a rectangle.
  fn area(w h) = w * h
  fn _check(x) = x >= 0          # private: starts with `_`

  # main.ry
  use geometry                    # the file geometry.ry, next to main.ry
  print(geometry.area(2 3))      # 6

`use geometry` gives the definitions of geometry.ry through its name:
`geometry.area`, `geometry.Circle(1)`, and in a `match`, `geometry.Circle(r)`.
So you always see where a name comes from. A file in a folder:
`use shapes/circle`, then `circle.perimeter(1)`. Another name:
`use geometry as geo`, then `geo.area(2 3)`. Names starting with `_` stay
private to their file.

The path is relative to the folder of the file that contains `use`. Each file
runs only once. Rythme says which file defines a name you forgot to use.

Older form: `use "geometry.ry"` (with quotes) gives its definitions directly,
as `area(2 3)`; prefer `use geometry`."#;

const MODULES_FR: &str = r#"PLUSIEURS FICHIERS

Pour lire et écrire des fichiers depuis un programme : rythme help system.

  # geometrie.ry
  ## Aire d'un rectangle.
  fn aire(l h) = l * h
  fn _verifier(x) = x >= 0       # privée : commence par `_`

  # principal.ry
  use geometrie                   # le fichier geometrie.ry, à côté de principal.ry
  print(geometrie.aire(2 3))     # 6

`use geometrie` donne les définitions de geometrie.ry par son nom :
`geometrie.aire`, `geometrie.Cercle(1)`, et dans un `match`,
`geometrie.Cercle(r)`. On voit ainsi toujours d'où vient un nom. Un fichier
dans un dossier : `use formes/cercle`, puis `cercle.perimetre(1)`. Un autre
nom : `use geometrie as geo`, puis `geo.aire(2 3)`. Les noms qui commencent
par `_` restent privés à leur fichier.

Le chemin est relatif au dossier du fichier qui contient `use`. Chaque
fichier n'est exécuté qu'une fois. Rythme dit quel fichier définit un nom que
vous avez oublié d'utiliser.

Ancienne forme : `use "geometrie.ry"` (avec des guillemets) donne ses
définitions directement, comme `aire(2 3)` ; préférez `use geometrie`."#;

const PROJECTS_EN: &str = r#"PROJECTS AND PACKAGES

  rythme new hello        # a folder hello/ with a new project:
                          #   rythme.toml, src/main.ry, src/greeting.ry,
                          #   tests/greeting_test.ry, README.md, .gitignore,
                          #   AGENTS.md (for AI assistants)
  cd hello
  rythme run              # runs the program: `entry` of rythme.toml
  rythme run -- a b       # the same, with the arguments a and b
  rythme test             # runs the files with tests of src/ and tests/
  rythme check            # checks every file; also `rythme fmt`, `rythme doc`
  rythme build            # makes one program to give away

rythme.toml describes the project:

  name = "hello"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # the oldest Rythme that can run it (optional)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  plot = { version = "^1.2.0" }

A dependency comes from git, at a `tag` or a `commit`, from a folder, or
from a registry (a range of versions: `rythme help packages`).
`rythme install` downloads them and writes rythme.lock, the exact commit
or version of each one: keep it with the project, so that everyone gets the
same code. Then:

  use mathlib/vectors       # the file src/vectors.ry of mathlib
  use mathlib               # its program, the `entry` of its rythme.toml
  use hello/greeting        # a file of the project itself, from tests/

A file next to the one that contains `use` comes first. Downloaded packages
are kept in ~/.rythme/packages (or RYTHME_HOME/packages). Finding packages
by name and sharing yours: `rythme help packages`."#;

const PACKAGES_EN: &str = r#"PACKAGES AND THE REGISTRY

There is no public registry for now: a package comes from git or from a
folder (`rythme help projects`), or from a registry that you choose, with
`registry = "https://packages.example.org"` in rythme.toml or the variable
RYTHME_REGISTRY. Accounts and their API tokens are made on its pages. A
package index of git or a folder, as before: `index = "..."` in rythme.toml,
or RYTHME_INDEX.

With a registry chosen:

  rythme search vectors      # the packages whose name, description or keywords say it
  rythme info mathlib        # its description, license, owners, versions
  rythme add mathlib         # adds `mathlib = { version = "^1.2.0" }` to rythme.toml,
                             #   then installs it (rythme.lock keeps the version and its checksum)
  rythme add mathlib@1.1     # a range of versions of your choice
  rythme update              # the newest version in the range of each dependency
  rythme login               # keeps an API token, pasted on the standard input
  rythme publish             # checks your package, then sends it (--dry-run: only shows it)
  rythme audit               # are the installed packages those that their authors signed?
  rythme yank mathlib@1.2.0  # withdraws a version (--undo brings it back)

A dependency from the registry gives a range of versions:

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 or newer, below 2.0.0 (the default)
  geometry = { version = "~0.3.1" }   # 0.3.x, from 0.3.1
  tools = { version = "=1.0.0" }      # exactly this one

`rythme install` takes the version of rythme.lock while it is in the range,
and `rythme update` the newest one; a withdrawn version is never chosen,
but a project whose rythme.lock has it still installs it.

Safety: names are Rythme names (no `/`, no `..`), the registry is reached
with https, each archive must have the checksum of the registry (and of
rythme.lock), its files must stay in their folder, and nothing of a package
runs when it is installed.

Publishing: make an API token on the account page of the registry, give it
to `rythme login` (kept in RYTHME_HOME/credentials.toml, readable only by
you; or the variable RYTHME_TOKEN), then `rythme publish` checks rythme.toml
(description, license), `rythme check` and `rythme test`, and sends
rythme.toml, the .ry files, README, LICENSE and CHANGELOG. A published
version never changes.

`rythme publish` signs the package with your key (RYTHME_HOME/signing.key,
made the first time, or the variable RYTHME_SIGNING_KEY). rythme.lock keeps
this key, and refuses a next version signed with another one: keep a copy
of the file, and show it to nobody."#;

const PACKAGES_FR: &str = r#"LES PAQUETS ET LE REGISTRE

Il n'y a pas de registre public pour l'instant : un paquet vient de git ou
d'un dossier (`rythme help projects`), ou d'un registre que vous choisissez,
avec `registry = "https://packages.example.org"` dans rythme.toml ou la
variable RYTHME_REGISTRY. Les comptes et leurs jetons d'API se créent sur ses
pages. Un index des paquets de git ou un dossier, comme avant :
`index = "..."` dans rythme.toml, ou RYTHME_INDEX.

Avec un registre choisi :

  rythme search vecteurs     # les paquets dont le nom, la description ou les mots-clés le disent
  rythme info mathlib        # sa description, sa licence, ses propriétaires, ses versions
  rythme add mathlib         # ajoute `mathlib = { version = "^1.2.0" }` à rythme.toml,
                             #   puis l'installe (rythme.lock garde la version et sa somme de contrôle)
  rythme add mathlib@1.1     # un intervalle de versions de votre choix
  rythme update              # la version la plus récente de l'intervalle de chaque dépendance
  rythme login               # garde un jeton d'API, collé sur l'entrée standard
  rythme publish             # vérifie votre paquet, puis l'envoie (--dry-run : le montre seulement)
  rythme audit               # les paquets installés sont-ils ceux que leurs auteurs ont signés ?
  rythme yank mathlib@1.2.0  # retire une version (--undo la rétablit)

Une dépendance venant du registre donne un intervalle de versions :

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 ou plus récente, sous 2.0.0 (par défaut)
  geometrie = { version = "~0.3.1" }  # 0.3.x, à partir de 0.3.1
  outils = { version = "=1.0.0" }     # exactement celle-ci

`rythme install` prend la version de rythme.lock tant qu'elle est dans
l'intervalle, et `rythme update` la plus récente ; une version retirée n'est
jamais choisie, mais un projet dont le rythme.lock l'a l'installe encore.

Sécurité : les noms sont des noms Rythme (pas de `/`, pas de `..`), le
registre est joint en https, chaque archive doit avoir la somme de contrôle
du registre (et de rythme.lock), ses fichiers doivent rester dans leur
dossier, et rien d'un paquet ne tourne quand il est installé.

Publier : créez un jeton d'API sur la page du compte du registre, donnez-le
à `rythme login` (gardé dans RYTHME_HOME/credentials.toml, lisible par vous
seul ; ou la variable RYTHME_TOKEN), puis `rythme publish` vérifie
rythme.toml (description, licence), `rythme check` et `rythme test`, et
envoie rythme.toml, les fichiers .ry, README, LICENSE et CHANGELOG. Une
version publiée ne change jamais.

`rythme publish` signe le paquet avec votre clé (RYTHME_HOME/signing.key,
faite la première fois, ou la variable RYTHME_SIGNING_KEY). rythme.lock garde
cette clé, et refuse une version suivante signée avec une autre : gardez une
copie du fichier, et ne le montrez à personne."#;

const PROJECTS_FR: &str = r#"PROJETS ET PAQUETS

  rythme new bonjour      # un dossier bonjour/ avec un nouveau projet :
                          #   rythme.toml, src/main.ry, src/salutation.ry,
                          #   tests/salutation_test.ry, README.md, .gitignore,
                          #   AGENTS.md (pour les assistants IA)
  cd bonjour
  rythme run              # lance le programme : `entry` de rythme.toml
  rythme run -- a b       # pareil, avec les arguments a et b
  rythme test             # lance les fichiers avec des tests de src/ et tests/
  rythme check            # vérifie chaque fichier ; aussi `rythme fmt`, `rythme doc`
  rythme build            # fait un programme à donner

rythme.toml décrit le projet :

  name = "bonjour"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # le plus ancien Rythme qui peut le lancer (facultatif)

  [dependencies]
  mathlib = { git = "https://github.com/quelqu-un/mathlib", tag = "v1.0.0" }
  outils = { path = "../outils" }
  graphes = { version = "^1.2.0" }

Une dépendance vient de git, à un `tag` ou à un `commit`, d'un dossier, ou
d'un registre (un intervalle de versions : `rythme help packages`).
`rythme install` les télécharge et écrit rythme.lock, le commit ou la
version exacte de chacune : gardez-le avec le projet, pour que tout le monde
ait le même code. Ensuite :

  use mathlib/vecteurs      # le fichier src/vecteurs.ry de mathlib
  use mathlib               # son programme, l'`entry` de son rythme.toml
  use bonjour/salutation    # un fichier du projet lui-même, depuis tests/

Un fichier à côté de celui qui contient `use` passe en premier. Les paquets
téléchargés sont gardés dans ~/.rythme/packages (ou RYTHME_HOME/packages).
Trouver des paquets par leur nom et partager les vôtres : `rythme help packages`."#;

const EDITORS_EN: &str = r#"RYTHME IN YOUR EDITOR

Rythme helps inside the editor too: problems as you type, the documentation
of a function under the mouse (with the signature inferred from its code,
like `fn area(side: Int|Float) -> Int|Float`), completion, the parameters of
a call, go to definition, references, rename, quick fixes for typos,
formatting like `rythme fmt`, the types of the names when they are certain
(and the signatures of the functions), colors that follow what each name is,
"Run" and "Run test" above the code, the names of the whole workspace,
folding. This is the language server, that the editor
starts by itself:
  rythme lsp

VS Code
  the extension in editors/vscode: colors, snippets and the language server.
  Settings: rythme.path (the program), rythme.language (en, fr, es, de, pt, zh, it, ja or auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  every editor that speaks the Language Server Protocol: tell it to start
  `rythme lsp` for .ry files. Ready-made configurations: editors/README.md
  ("Run" and "Run test" name the commands rythme.runFile, rythme.testFile and
  rythme.runTest, that the editor carries out: see editors/README.md)

Zed
  the extension in editors/zed: colors and the language server.

Colors in Neovim, Helix and Zed
  the Tree-sitter grammar in editors/tree-sitter-rythme (see editors/README.md).

The language of the messages follows the editor, unless `--lang` (en, fr, es, de, pt, zh, it, ja) or
RYTHME_LANG chooses it: rythme --lang fr lsp"#;

const EDITORS_FR: &str = r#"RYTHME DANS VOTRE ÉDITEUR

Rythme aide aussi dans l'éditeur : les problèmes pendant la frappe, la
documentation d'une fonction sous la souris (avec la signature déduite de son
code, comme `fn aire(cote: Int|Float) -> Int|Float`), la complétion, les
paramètres d'un appel, aller à la définition, les références, renommer, les
corrections rapides des fautes de frappe, la mise en forme comme `rythme fmt`,
les types des noms quand ils sont certains (et les signatures des fonctions),
des couleurs qui suivent ce qu'est chaque nom, « Lancer » et « Lancer le test »
au-dessus du code, les noms de tout l'espace de travail, le pliage. C'est le
serveur de langage, que l'éditeur lance tout seul :
  rythme lsp

VS Code
  l'extension dans editors/vscode : couleurs, extraits de code et serveur de
  langage. Réglages : rythme.path (le programme), rythme.language (en, fr, es, de, pt, zh, it, ja ou auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  tout éditeur qui parle le Language Server Protocol : demandez-lui de lancer
  `rythme lsp` pour les fichiers .ry. Configurations prêtes : editors/README.fr.md
  (« Lancer » et « Lancer le test » nomment les commandes rythme.runFile,
  rythme.testFile et rythme.runTest, que l'éditeur exécute : voir
  editors/README.fr.md)

Zed
  l'extension dans editors/zed : couleurs et serveur de langage.

Couleurs dans Neovim, Helix et Zed
  la grammaire Tree-sitter dans editors/tree-sitter-rythme (voir editors/README.fr.md).

La langue des messages suit celle de l'éditeur, sauf si `--lang` (en, fr, es, de, pt, zh, it, ja) ou
RYTHME_LANG la choisit : rythme --lang fr lsp"#;

const REPL_EN: &str = r#"THE INTERACTIVE MODE

Run `rythme` without a file. Type an expression and see its value:
  ry> 1 + 2
  3
Definitions are kept from one line to the next. If a line is not finished
(open bracket, block without `end`...), it continues on the next line.

Commands
  :help           this help              :quit          leave (or Ctrl-D)
  :doc map        help on a name         :load f.ry     load a file
  :reset          forget everything      :lang fr       change the language (en, fr, es, de, pt, zh, it, ja)
  :learn          guided tour            :explain E003  explain an error
  :steps fib(4)   show the calculation step by step
  :names          the names defined so far
After a change in geometry.ry, type `use geometry` again: it is read again.
The Tab key completes names."#;

const REPL_FR: &str = r#"LE MODE INTERACTIF

Lancez `rythme` sans fichier. Tapez une expression et voyez sa valeur :
  ry> 1 + 2
  3
Les définitions sont gardées d'une ligne à l'autre. Si une ligne n'est pas
finie (parenthèse ouverte, bloc sans `end`...), elle continue à la ligne
suivante.

Commandes
  :help           cette aide             :quit          quitter (ou Ctrl-D)
  :doc map        aide sur un nom        :load f.ry     charger un fichier
  :reset          tout oublier           :lang en       changer de langue (en, fr, es, de, pt, zh, it, ja)
  :learn          visite guidée          :explain E003  expliquer une erreur
  :etapes fib(4)  montrer le calcul étape par étape
  :noms           les noms déjà définis
Après un changement dans geometrie.ry, retapez `use geometrie` : il est relu.
La touche Tab complète les noms."#;

const STEPS_EN: &str = r#"STEP BY STEP: rythme steps

`rythme steps` shows how a program computes its values, one step at a time:
each call is replaced by the body of its function, with the values of the
arguments in place, until only the result remains.

  rythme steps fib.ry              each definition and expression of the file
  rythme steps fib.ry "fib(4)"     an expression, after the definitions of the file
  rythme steps fib.ry --max 50     show at most 50 steps of each expression
  rythme steps fib.ry --width 80   cut the lines longer than 80 characters

With  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

A step is one call or one operation. The body of a called function is shown
already simplified as far as it can be without calling another function.
Built-in functions (and the functions of other files) give their result in
one step. What the program prints appears between the steps. After the
steps shown (200 by default), the rest is computed without being shown.

Code that loops, changes names or uses `return` is followed line by line:
after `•`, each turn of a loop (or a call); below, what its lines do, with
the values of the moment. For a `while`, `•` shows its condition.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

In the interactive mode: :steps fib(4). In the playground: the Steps button.
In French: rythme etapes."#;

const STEPS_FR: &str = r#"ÉTAPE PAR ÉTAPE : rythme etapes

`rythme etapes` montre comment un programme calcule ses valeurs, une étape à
la fois : chaque appel est remplacé par le corps de sa fonction, avec les
valeurs des arguments à leur place, jusqu'à ce qu'il ne reste que le résultat.

  rythme etapes fib.ry              chaque définition et expression du fichier
  rythme etapes fib.ry "fib(4)"     une expression, après les définitions du fichier
  rythme etapes fib.ry --max 50     montrer au plus 50 étapes de chaque expression
  rythme etapes fib.ry --width 80   couper les lignes de plus de 80 caractères

Avec  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

Une étape est un appel ou une opération. Le corps d'une fonction appelée est
montré déjà simplifié autant que possible sans appeler une autre fonction.
Les fonctions intégrées (et les fonctions d'autres fichiers) donnent leur
résultat en une étape. Ce que le programme affiche apparaît entre les étapes.
Après les étapes montrées (200 par défaut), le reste est calculé sans être
montré.

Le code qui fait des boucles, change des noms ou utilise `return` est suivi
ligne par ligne : après `•`, chaque tour d'une boucle (ou un appel) ; dessous,
ce que font ses lignes, avec les valeurs du moment. Pour un `while`, `•`
montre sa condition.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

En mode interactif : :etapes fib(4). Dans le playground : le bouton Étapes.
En anglais : rythme steps."#;

const PROFILE_EN: &str = r#"WHERE A PROGRAM SPENDS ITS TIME: rythme profile

`rythme profile` runs a program, then says where its time went:

  rythme profile scores.ry

  function   calls  its own time         with its calls
  sort          10      61.20 ms  58 %        61.20 ms  58 %  of Rythme
  best          10      40.02 ms  38 %       101.22 ms  96 %  scores.ry:3

  line         calls       time
  scores.ry:5     10   61.20 ms  58 %  sorted = sort(scores)

  calls            how many times it was called: counted, not estimated
  its own time     the time spent in the function itself
  with its calls   the same, with everything it calls

The functions come in the order of their own time: the first one is the one
to improve. A line shows the time of everything that runs from it: the calls
written there, or the turns of its loop. What takes less than a half percent
of the time is left out.

The words after the file are the arguments of the program, as with
`rythme run`. The program runs more slowly, since each call is followed: the
time of this work is not counted. What `async` functions do in their tasks is
not followed: the time to wait for them is the one of `await`.

What often makes a program faster:
  - a call moved out of a loop, when its result is the same at each turn;
  - `xs[i] = v` and `d = put(d key v)`, which change a value where it is;
  - a set or a dict to look for a value, instead of `contains` on a list.

`rythme profile --format json scores.ry` gives every function and every line
to programs. The place where a program is slow is seldom the one you think:
measure first, change after."#;

const PROFILE_FR: &str = r#"OÙ UN PROGRAMME PASSE SON TEMPS : rythme profile

`rythme profile` lance un programme, puis dit où est passé son temps :

  rythme profile scores.ry

  fonction   appels  temps propre        avec ses appels
  sort           10      61.20 ms  58 %         61.20 ms  58 %  de Rythme
  meilleurs      10      40.02 ms  38 %        101.22 ms  96 %  scores.ry:3

  ligne        appels      temps
  scores.ry:5      10   61.20 ms  58 %  tries = sort(scores)

  appels            combien de fois elle est appelée : compté, pas estimé
  temps propre      le temps passé dans la fonction elle-même
  avec ses appels   le même, avec tout ce qu'elle appelle

Les fonctions viennent dans l'ordre de leur temps propre : la première est
celle à améliorer. Une ligne montre le temps de tout ce qui part d'elle : les
appels écrits là, ou les tours de sa boucle. Ce qui prend moins d'un demi pour
cent du temps n'est pas montré.

Les mots après le fichier sont les arguments du programme, comme avec
`rythme run`. Le programme tourne plus lentement, car chaque appel est suivi :
le temps de ce travail n'est pas compté. Ce que les fonctions `async` font dans
leurs tâches n'est pas suivi : le temps de les attendre est celui de `await`.

Ce qui rend souvent un programme plus rapide :
  - un appel sorti d'une boucle, quand son résultat est le même à chaque tour ;
  - `xs[i] = v` et `d = put(d cle v)`, qui changent une valeur là où elle est ;
  - un ensemble ou un dictionnaire pour chercher une valeur, au lieu de
    `contains` sur une liste.

`rythme profile --format json scores.ry` donne chaque fonction et chaque ligne
aux programmes. L'endroit où un programme est lent est rarement celui qu'on
croit : mesurez d'abord, changez ensuite.
En français : rythme profiler."#;

const BENCH_EN: &str = r#"HOW LONG PROGRAMS TAKE: rythme bench

`rythme bench` runs a program several times and gives its time. With two files,
it says which one is faster:

  rythme bench loop.ry fold.ry

  program       time              between
  loop.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry   19.87 ms  19.50 ms – 20.66 ms  2.1 times as fast

  time      the median: half of the runs are faster, half are slower
  between   where 8 runs in 10 are

When these times meet, it says `no clear difference`: a computer never takes
twice the same time, and a smaller difference would mean nothing.

The words after `--` are the arguments of every program:

  rythme bench sort.ry -- 1000

`--native` measures the machine code of each program too, next to it.

To know whether a change makes a program faster, keep the report before it,
then compare:

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

The exit code is then 1 when a program is slower than before.
To know why a program is slow: rythme help profile."#;

const BENCH_FR: &str = r#"COMBIEN DE TEMPS PRENNENT DES PROGRAMMES : rythme bench

`rythme bench` lance un programme plusieurs fois et donne son temps. Avec deux
fichiers, il dit lequel est le plus rapide :

  rythme bench boucle.ry fold.ry

  programme      temps                entre
  boucle.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry     19.87 ms  19.50 ms – 20.66 ms  2.1 fois plus rapide

  temps   la médiane : la moitié des lancements est plus rapide, l'autre moitié
          plus lente
  entre   où tombent 8 lancements sur 10

Quand ces temps se rejoignent, il dit `pas de différence nette` : un ordinateur
ne prend jamais deux fois le même temps, et une différence plus petite ne
voudrait rien dire.

Les mots après `--` sont les arguments de chaque programme :

  rythme bench tri.ry -- 1000

`--native` mesure aussi le code machine de chaque programme, à côté.

Pour savoir si un changement rend un programme plus rapide, gardez le rapport
d'avant, puis comparez :

  rythme bench --format json tri.ry > avant.json
  rythme bench --against avant.json tri.ry

Le code de sortie est alors 1 quand un programme est plus lent qu'avant.
Pour savoir pourquoi un programme est lent : rythme help profile.
En français : rythme mesurer."#;

const DEBUG_EN: &str = r#"THE DEBUGGER: rythme debug

`rythme debug` runs a program and pauses it where you ask, to look at the
values of its names while it runs:

  rythme debug factorial.ry          then type commands at the prompt (debug)

  break 12         pause at line 12 (or at the next line with code)
  break geo.ry:3   pause at line 3 of a file the program uses
  break fact       pause each time the function fact starts
  run              start the program (step: pause at its first line)
  next             go to the next line, without entering the functions called
  step             go to the next line, entering the functions called
  finish           go on until this function gives its result, and show it
  continue         go on until the next breakpoint
  where            the calls in progress, with their arguments
  frame 1          look at another call of where (print and locals use it)
  print n * 2      the value of an expression, computed where the program is
  locals           the names visible here and their values
  list             the lines around the current one
  delete 1         remove a breakpoint (breakpoints lists them)
  quit             stop

An empty line repeats next, step, finish or continue.

Each pause shows the line, the call (fact(n = 2)) and the depth: how many
calls are in progress, and how many of the same function when it calls
itself. A call in tail position (the last thing a function does) takes the
place of the frame of its caller: the debugger says so, and where shows it.

print computes only values: the functions that print, read, write files or
draw random numbers are refused there, so that looking never changes the
program. When an error stops the program, the debugger pauses where it
happened, so that you can look at the values before the message.

In VS Code: the Rythme extension adds the debugger (Run > Start Debugging,
or F5 on a .ry file): breakpoints in the margin, the values of the names,
step over, step into, step out. Other editors can start `rythme dap`, which
speaks the Debug Adapter Protocol.
The function `debug(value)` is something else: it prints a value and gives it back."#;

const DEBUG_FR: &str = r#"LE DÉBOGUEUR : rythme debug

`rythme debug` lance un programme et le met en pause où vous le demandez,
pour regarder les valeurs de ses noms pendant qu'il tourne :

  rythme debug factorielle.ry        puis tapez des commandes à l'invite (debug)

  break 12         faire une pause à la ligne 12 (ou à la suivante qui a du code)
  break geo.ry:3   faire une pause à la ligne 3 d'un fichier que le programme utilise
  break fact       faire une pause à chaque début de la fonction fact
  run              lancer le programme (step : pause à sa première ligne)
  next             aller à la ligne suivante, sans entrer dans les fonctions appelées
  step             aller à la ligne suivante, en entrant dans les fonctions appelées
  finish           continuer jusqu'à ce que cette fonction donne son résultat, et le montrer
  continue         continuer jusqu'au prochain point d'arrêt
  where            les appels en cours, avec leurs arguments
  frame 1          regarder un autre appel de where (print et locals l'utilisent)
  print n * 2      la valeur d'une expression, calculée là où est le programme
  locals           les noms visibles ici et leurs valeurs
  list             les lignes autour de la ligne courante
  delete 1         enlever un point d'arrêt (breakpoints les liste)
  quit             arrêter

Une ligne vide répète next, step, finish ou continue.

Chaque pause montre la ligne, l'appel (fact(n = 2)) et la profondeur :
combien d'appels sont en cours, et combien de la même fonction quand elle
s'appelle elle-même. Un appel terminal (la dernière chose que fait une
fonction) prend la place du cadre de la fonction qui l'appelle : le
débogueur le dit, et where le montre.

print ne calcule que des valeurs : les fonctions qui affichent, lisent,
écrivent des fichiers ou tirent au hasard y sont refusées, pour que regarder
ne change jamais le programme. Quand une erreur arrête le programme, le
débogueur fait une pause là où elle s'est produite, pour regarder les valeurs
avant le message.

Dans VS Code : l'extension Rythme ajoute le débogueur (Exécuter > Démarrer le
débogage, ou F5 sur un fichier .ry) : points d'arrêt dans la marge, valeurs
des noms, pas à pas principal, détaillé et sortant. Les autres éditeurs
peuvent lancer `rythme dap`, qui parle le Debug Adapter Protocol.
La fonction `debug(valeur)` est autre chose : elle affiche une valeur et la rend."#;

const FMT_EN: &str = r#"FORMATTING: rythme fmt

`rythme fmt` gives code the official layout of Rythme: every program looks
the same, and nobody has to argue about spaces.

  rythme fmt hello.ry            format a file (it is rewritten)
  rythme fmt .                   every .ry file of a folder and its subfolders
  rythme fmt --check .           only check: lists the files to format and
                                 fails (exit code 1) if there are any, for CI
  rythme fmt - < hello.ry        reads the code, writes the result

The style
  - 2 spaces per level of indentation
  - spaces around operators: x = a + b * 2   xs |> map(f)   n -> n * 2
  - none inside brackets or around ..: f(x)   [1 2]   {name: "Ada"}   1..10
  - a pipeline written on several lines: one step per line
      total = prices
        |> filter(fn(p) = p > 10)
        |> sum
  - a type written on several lines: one variant per line
      type Shape =
        | Circle(radius)
        | Rect(width height)
  - no commas between elements, as in REBOL: [1 2]   f(a b)   print(x y);
    a space separates them: [x -1] is two values, [x - 1] one
  - a function written on one line stays on one line:
      xs |> map(fn(x) = x * 2)
    on several lines, its statements go one level deeper than `fn`
  - one statement per line (no `;`), and `end` on its own line
  - a blank line around a definition written on several lines; never two
    blank lines in a row
  - every comment is kept; the comments at the end of consecutive lines
    are aligned

Line breaks are kept where the language allows a choice, and long lines are
kept as written. The formatter never changes what a program does: a file with
a syntax error is left as it is, and the error is shown."#;

const FMT_FR: &str = r#"MISE EN FORME : rythme fmt

`rythme fmt` donne au code la mise en forme officielle de Rythme : tous les
programmes se ressemblent, et personne n'a à discuter des espaces.

  rythme fmt bonjour.ry          mettre en forme un fichier (il est réécrit)
  rythme fmt .                   tous les fichiers .ry d'un dossier et de ses
                                 sous-dossiers
  rythme fmt --check .           vérifier seulement : liste les fichiers à
                                 mettre en forme et échoue (code de sortie 1)
                                 s'il y en a, pour l'intégration continue
  rythme fmt - < bonjour.ry      lit le code, écrit le résultat

Le style
  - 2 espaces par niveau d'indentation
  - des espaces autour des opérateurs : x = a + b * 2   xs |> map(f)   n -> n * 2
  - aucun dans les crochets ni autour de .. : f(x)   [1 2]   {nom: "Ada"}   1..10
  - un enchaînement écrit sur plusieurs lignes : une étape par ligne
      total = prix
        |> filter(fn(p) = p > 10)
        |> sum
  - un type écrit sur plusieurs lignes : une variante par ligne
      type Forme =
        | Cercle(rayon)
        | Rect(largeur hauteur)
  - pas de virgules entre les éléments, comme en REBOL : [1 2]   f(a b)   print(x y) ;
    une espace les sépare : [x -1] fait deux valeurs, [x - 1] une seule
  - une fonction écrite sur une ligne reste sur une ligne :
      xs |> map(fn(x) = x * 2)
    sur plusieurs lignes, ses instructions vont un niveau plus loin que `fn`
  - une instruction par ligne (pas de `;`), et `end` sur sa propre ligne
  - une ligne vide autour d'une définition écrite sur plusieurs lignes ;
    jamais deux lignes vides de suite
  - chaque commentaire est gardé ; les commentaires en fin de lignes
    consécutives sont alignés

Les retours à la ligne sont gardés là où le langage laisse le choix, et les
lignes longues sont gardées telles quelles. La mise en forme ne change jamais
ce que fait un programme : un fichier avec une erreur de syntaxe est laissé
tel quel, et l'erreur est affichée."#;

const DOC_EN: &str = r#"DOCUMENTATION: rythme doc

`rythme doc` writes the documentation of your code from its `##` comments,
its types and the definitions of its functions.

  rythme doc geometry.ry         Markdown on the screen
  rythme doc .                   every .ry file of a folder and its subfolders
  rythme doc --html geometry.ry  one web page, which needs nothing else
  rythme doc . --out doc.html    written to a file (.html gives the web page)

Write a `##` comment just above what it documents:

  ## Shapes and their areas.      <- at the top, followed by a blank line:
                                     it describes the whole file
  ## A shape to draw.
  type Shape = Circle(radius) | Rect(width height)

  ## The area of a shape. See `len` and `area`.
  fn area(Circle(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

What is written
  - for each file: its description, the files it uses (documented too),
    its types, its functions (the first line of every definition), its
    values and the names of its tests
  - names starting with `_` are left out: they stay inside their file
  - a name between backticks in a comment, like `area` or `len(list)`,
    becomes a link to its documentation; after `use geometry`,
    `geometry.area` leads to `area` in geometry.ry; the built-in functions
    named this way are explained at the end
  - the titles are in the language of the messages (`--lang fr`)

In a comment, a blank `##` line starts a new paragraph, and lines starting
with `- ` make a list."#;

const DOC_FR: &str = r#"DOCUMENTATION : rythme doc

`rythme doc` écrit la documentation de votre code à partir de ses
commentaires `##`, de ses types et des définitions de ses fonctions.

  rythme doc geometrie.ry         du Markdown à l'écran
  rythme doc .                    tous les fichiers .ry d'un dossier et de
                                  ses sous-dossiers
  rythme doc --html geometrie.ry  une page web, qui n'a besoin de rien d'autre
  rythme doc . --out doc.html     écrit dans un fichier (.html donne la page web)

Écrivez un commentaire `##` juste au-dessus de ce qu'il documente :

  ## Des formes et leurs aires.   <- en haut, suivi d'une ligne vide :
                                     il décrit tout le fichier
  ## Une forme à dessiner.
  type Forme = Cercle(rayon) | Rect(largeur hauteur)

  ## L'aire d'une forme. Voir `len` et `aire`.
  fn aire(Cercle(r)) = pi * r * r
  fn aire(Rect(l h)) = l * h

Ce qui est écrit
  - pour chaque fichier : sa description, les fichiers qu'il utilise
    (documentés eux aussi), ses types, ses fonctions (la première ligne de
    chaque définition), ses valeurs et les noms de ses tests
  - les noms qui commencent par `_` sont laissés de côté : ils restent à
    l'intérieur de leur fichier
  - un nom entre accents graves dans un commentaire, comme `aire` ou
    `len(liste)`, devient un lien vers sa documentation ; après `use
    geometrie`, `geometrie.aire` mène à `aire` dans geometrie.ry ; les
    fonctions intégrées citées ainsi sont expliquées à la fin
  - les titres sont dans la langue des messages (`--lang fr`)

Dans un commentaire, une ligne `##` vide commence un nouveau paragraphe, et
les lignes qui commencent par `- ` forment une liste."#;

// ----- error explanations -----------------------------------------------

/// Long explanation of an error or warning code.
pub fn explain(code: &str) -> Option<String> {
    let text = explanation(code).map(|(en, fr)| pick(en, fr))?;
    Some(match notes::note(&code.trim().to_uppercase()) {
        Some(note) => format!("{text}\n\n{note}"),
        None => text.to_string(),
    })
}

/// The same in a given language, without changing the current one: the website
/// renders its reference in every language at once.
pub fn explain_in(lang: crate::lang::Lang, code: &str) -> Option<&'static str> {
    explanation(code).map(|(en, fr)| crate::lang::pick_in(lang, en, fr))
}

/// The title of a code, from the first line of its explanation:
/// "Syntax error" for `E001`.
pub fn code_title(code: &str) -> Option<String> {
    let text = explain(code)?;
    let first = text.lines().next()?;
    Some(first.split_once(" — ").map_or(first, |(_, t)| t).trim().to_string())
}

/// The explanation of an error code, in English and French.
fn explanation(code: &str) -> Option<(&'static str, &'static str)> {
    let code = code.trim().to_uppercase();
    Some(match code.as_str() {
        "E001" => (
            r#"E001 — Syntax error

The code does not follow the grammar of Rythme at this place. The message
says what was expected. Frequent causes:
  - a missing `)`, `]` or `}`
  - `then` or `else` missing in an `if`, or the `end` of a block
  - braces { } used for a block (Rythme uses a new line and `end`)
  - a keyword from another language (let, def, elif, null...)

Wrong:   if x > 0 { print(x) }
Right:   if x > 0 then print(x) else print("not positive")"#,
            r#"E001 — Erreur de syntaxe

Le code ne suit pas la grammaire de Rythme à cet endroit. Le message dit ce
qui était attendu. Causes fréquentes :
  - un `)`, `]` ou `}` manquant
  - `then` ou `else` manquant dans un `if`, ou le `end` d'un bloc
  - des accolades { } pour un bloc (Rythme utilise une nouvelle ligne et `end`)
  - un mot-clé d'un autre langage (let, def, elif, null...)

Faux :   if x > 0 { print(x) }
Juste :  if x > 0 then print(x) else print("pas positif")"#,
        ),
        "E002" => (
            r#"E002 — Text never closed

A text starts with " and must end with " on the same text. A `{` inside a
text starts an insertion and must be closed by `}`.

Wrong:   print("hello)
Right:   print("hello")
To write a brace in a text: "\{not inserted\}""#,
            r#"E002 — Texte jamais fermé

Un texte commence par " et doit finir par ". Une `{` dans un texte commence
une insertion et doit être fermée par `}`.

Faux :   print("bonjour)
Juste :  print("bonjour")
Pour écrire une accolade dans un texte : "\{pas inséré\}""#,
        ),
        "E003" => (
            r#"E003 — Unknown name

This name is not defined at this place. Check the spelling (uppercase and
lowercase letters are different), and that the name is defined before it is
used. Inside a function, the parameters and the names defined above are
visible, and local functions written one right after the other see each
other; at the top level, all functions are visible everywhere.

Wrong:   print(lenght([1 2]))
Right:   print(len([1 2]))

A text goes between quotes, and a name for a value starts with a small
letter: capitals are for types and their cases.

Wrong:   print(Zoe)              MAX = 3
Right:   print("Zoe")            max_size = 3

Rythme suggests the closest existing name when there is one, and the file
that defines it when it is another file of the folder:

  use geometry                   # then
  print(geometry.area(2))        # not area(2)

A name starting with `_` is private to its file: other files cannot use it."#,
            r#"E003 — Nom inconnu

Ce nom n'est pas défini à cet endroit. Vérifiez l'orthographe (majuscules et
minuscules sont différentes), et que le nom est défini avant d'être utilisé.
Dans une fonction, les paramètres et les noms définis au-dessus sont
visibles, et des fonctions locales écrites les unes juste après les autres
se voient entre elles ; au premier niveau, toutes les fonctions sont
visibles partout.

Faux :   print(lenght([1 2]))
Juste :  print(len([1 2]))

Un texte s'écrit entre guillemets, et le nom d'une valeur commence par une
minuscule : les majuscules sont pour les types et leurs cas.

Faux :   print(Zoe)              MAX = 3
Juste :  print("Zoe")            taille_max = 3

Rythme propose le nom existant le plus proche quand il y en a un, et le
fichier qui le définit quand c'est un autre fichier du dossier :

  use geometrie                  # puis
  print(geometrie.aire(2))       # et non aire(2)

Un nom qui commence par `_` est privé à son fichier : les autres fichiers ne
peuvent pas l'utiliser."#,
        ),
        "E004" => (
            r#"E004 — Wrong number of arguments

The function is called with more or fewer values than it takes. Remember that
with `|>`, the value on the left is the first argument.

Wrong:   fn add(a b) = a + b
         add(1)
Right:   add(1 2)
Also right:  1 |> add(2)

A parameter with a default value can be left out:
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NAME` shows how to call a built-in function."#,
            r#"E004 — Mauvais nombre d'arguments

La fonction est appelée avec plus ou moins de valeurs qu'elle n'en prend.
Avec `|>`, la valeur de gauche est le premier argument.

Faux :   fn ajouter(a b) = a + b
         ajouter(1)
Juste :  ajouter(1 2)
Juste aussi :  1 |> ajouter(2)

Un paramètre qui a une valeur par défaut peut manquer :
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NOM` montre comment appeler une fonction intégrée."#,
        ),
        "E005" => (
            r#"E005 — Wrong kind of value

The operation does not work with this kind of value.

Wrong:   "3" * 2                  ("3" is a text)
Right:   int("3") * 2             (convert it first)
Wrong:   "adult: " + true
Right:   "adult: {true}"          (insert the value in the text)

Only `+` joins a text and a number, into a text: "age: " + 36 is "age: 36",
and "1" + 1 is "11". So "Total: " + a + b glues a, then b: to add them
first, write "Total: {a + b}".

Conditions must be true or false:
Wrong:   if len(list) then ... else ...
Right:   if len(list) > 0 then ... else ...

When the kinds of the values are certain, `rythme check` finds this mistake
before the program runs, even in code that does not run every time, and in
the calls that give a function what it cannot use: `area("big")` when
`area(side)` computes `side * side`."#,
            r#"E005 — Mauvaise sorte de valeur

L'opération ne fonctionne pas avec cette sorte de valeur.

Faux :   "3" * 2                  ("3" est un texte)
Juste :  int("3") * 2             (le convertir d'abord)
Faux :   "majeur : " + true
Juste :  "majeur : {true}"        (insérer la valeur dans le texte)

Seul `+` assemble un texte et un nombre, en un texte : "âge : " + 36 donne
"âge : 36", et "1" + 1 donne "11". Ainsi "Total : " + a + b colle a, puis b :
pour les additionner d'abord, écrivez "Total : {a + b}".

Les conditions doivent être true ou false :
Faux :   if len(liste) then ... else ...
Juste :  if len(liste) > 0 then ... else ...

Quand la nature des valeurs est certaine, `rythme check` trouve cette erreur
avant l'exécution, même dans du code qui ne s'exécute pas à chaque fois, et
dans les appels qui donnent à une fonction ce qu'elle ne peut pas utiliser :
`aire("grand")` quand `aire(cote)` calcule `cote * cote`."#,
        ),
        "E006" => (
            r#"E006 — No case matches

None of the cases of a `match` (or of the definitions of a function, or the
pattern of a definition like `[a b] = list`) accepts this value.

Wrong:   fn name(1) = "one"
         name(2)
Right:   fn name(1) = "one"
         fn name(_) = "another number"

`rythme check` warns about forgotten cases before running (W002). When the
kind of the value is certain, it also reports, before running, a case that
can never fit it: `[first ..rest]` for a Text, `Circle(r)` for a number."#,
            r#"E006 — Aucun cas ne correspond

Aucun des cas d'un `match` (ou des définitions d'une fonction, ou le motif
d'une définition comme `[a b] = liste`) n'accepte cette valeur.

Faux :   fn nom(1) = "un"
         nom(2)
Juste :  fn nom(1) = "un"
         fn nom(_) = "un autre nombre"

`rythme check` prévient des cas oubliés avant l'exécution (W002). Quand la
nature de la valeur est certaine, il signale aussi, avant l'exécution, un cas
qui ne peut jamais lui convenir : `[premier ..reste]` pour un Text,
`Cercle(r)` pour un nombre."#,
        ),
        "E007" => (
            r#"E007 — Index out of range

Positions in a list or a text go from 0 to length - 1 (and -1 is the last).

Wrong:   [10 20][2]
Right:   [10 20][1]               # 20
Safe:    get([10 20] 2)         # None, never an error"#,
            r#"E007 — Indice hors limites

Les positions dans une liste ou un texte vont de 0 à longueur - 1 (et -1 est
le dernier).

Faux :   [10 20][2]
Juste :  [10 20][1]               # 20
Sûr :    get([10 20] 2)         # None, jamais d'erreur"#,
        ),
        "E008" => (
            r#"E008 — Division by zero

Dividing by zero has no meaning. Check the divisor before, or return a Result.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
            r#"E008 — Division par zéro

Diviser par zéro n'a pas de sens. Vérifiez le diviseur avant, ou renvoyez un
Result.

  fn diviser(a b) = if b == 0 then Err("division par zéro") else Ok(a / b)"#,
        ),
        "E009" => (
            r#"E009 — Not a function

Parentheses after a value call it, but only functions can be called.

Wrong:   x = 5
         x(3)
Wrong:   None()                   (None is a value)
Right:   None
To multiply, write it:  2 * (x + 1)"#,
            r#"E009 — Pas une fonction

Des parenthèses après une valeur l'appellent, mais seules les fonctions
peuvent être appelées.

Faux :   x = 5
         x(3)
Faux :   None()                   (None est une valeur)
Juste :  None
Pour multiplier, écrivez-le :  2 * (x + 1)"#,
        ),
        "E010" => (
            r#"E010 — Unknown field

The record (or the constructor) has no field with this name; or the dict
has no such key (`dict[key]`).

Wrong:   {name: "Ada"}.nmae
Right:   {name: "Ada"}.name
Safe:    get(record "name")     # an Option, never an error
         get(dict key)          # the same for a dict

When the fields of the record are certain, `rythme check` finds this mistake
before the program runs, and suggests the closest field."#,
            r#"E010 — Champ inconnu

L'enregistrement (ou le constructeur) n'a pas de champ de ce nom ; ou le
dictionnaire n'a pas cette clé (`dico[clé]`).

Faux :   {nom: "Ada"}.nmo
Juste :  {nom: "Ada"}.nom
Sûr :    get(enregistrement "nom")   # une Option, jamais d'erreur
         get(dico clé)               # de même pour un dictionnaire

Quand les champs de l'enregistrement sont certains, `rythme check` trouve
cette erreur avant l'exécution, et propose le champ le plus proche."#,
        ),
        "E011" => (
            r#"E011 — Already defined, or changed from a function

A name can be given a new value (`x = x + 1`, `x += 1`), with two limits:

  - a function, a type or a used file keeps its name: nothing else can take
    it;
  - a function cannot change a name defined outside of it. It gives the new
    value back, and the code that calls it keeps it.

Wrong:   score = 0
         fn hit()
           score = score + 1     # `score` is outside of `hit`
         end
Right:   fn hit(score) = score + 1
         score = hit(score)

A function keeps nothing from one call to the next: a counter stays in the
code that calls it.
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2

A loop is not a function: `for` and `while` do change the names of the code
they are in.
  total = 0
  for x in [1 2 3] do total += x

For a function with several cases, write the definitions one right after the
other:
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

The name given to a used file (`use geometry`, `use ... as geo`) cannot name
anything else in the file; and two files used with quotes (`use "a.ry"`)
cannot define the same name: use them by their names instead
(`use a`, then `a.area`)."#,
            r#"E011 — Déjà défini, ou changé depuis une fonction

Un nom peut recevoir une nouvelle valeur (`x = x + 1`, `x += 1`), avec deux
limites :

  - une fonction, un type ou un fichier utilisé garde son nom : rien d'autre
    ne peut le prendre ;
  - une fonction ne peut pas changer un nom défini en dehors d'elle. Elle
    renvoie la nouvelle valeur, et le code qui l'appelle la garde.

Faux :   compte = 0
         fn toucher()
           compte = compte + 1   # `compte` est en dehors de `toucher`
         end
Juste :  fn toucher(compte) = compte + 1
         compte = toucher(compte)

Une fonction ne garde rien d'un appel à l'autre : un compteur reste dans le
code qui l'appelle.
  fn suivant(n) = n + 1
  n = suivant(0)
  n = suivant(n)                 # 2

Une boucle n'est pas une fonction : `for` et `while` changent bien les noms
du code où elles se trouvent.
  total = 0
  for x in [1 2 3] do total += x

Pour une fonction à plusieurs cas, écrivez les définitions les unes juste
après les autres :
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Le nom donné à un fichier utilisé (`use geometrie`, `use ... as geo`) ne peut
rien nommer d'autre dans le fichier ; et deux fichiers utilisés avec des
guillemets (`use "a.ry"`) ne peuvent pas définir le même nom : utilisez-les
plutôt par leur nom (`use a`, puis `a.aire`)."#,
        ),
        "E012" => (
            r#"E012 — Number too large (no longer given)

Whole numbers (Int) have no limit any more: they grow as needed, and stay
exact. Earlier versions of Rythme stopped with this error beyond 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (a Float is approximate)

Only a whole number of more than 100000 digits stops the program, with
E023: it is usually a calculation that grows without end."#,
            r#"E012 — Nombre trop grand (plus donnée)

Les nombres entiers (Int) n'ont plus de limite : ils grandissent autant que
nécessaire, et restent exacts. Les versions précédentes de Rythme
s'arrêtaient avec cette erreur au-delà de 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (un Float est approché)

Seul un nombre entier de plus de 100000 chiffres arrête le programme, avec
E023 : c'est en général un calcul qui grandit sans fin."#,
        ),
        "E013" => (
            r#"E013 — unwrap found no value

`unwrap(x)` takes the value out of Some(...) or Ok(...), and stops the
program on None or Err(...). Handle the missing case instead:

  match get(list 5)
    Some(x) -> x
    None -> 0
  end
or simply:  unwrap_or(get(list 5) 0)"#,
            r#"E013 — unwrap n'a pas trouvé de valeur

`unwrap(x)` sort la valeur de Some(...) ou Ok(...), et arrête le programme
sur None ou Err(...). Traitez plutôt le cas manquant :

  match get(liste 5)
    Some(x) -> x
    None -> 0
  end
ou simplement :  unwrap_or(get(liste 5) 0)"#,
        ),
        "E014" => (
            r#"E014 — Too many nested calls

A function calls itself (or others) too many times without finishing.
Either it never reaches its base case, or it goes through too many values:
use a loop, or make the recursive call the very last thing the function
does (a tail call). Neither has a limit.

Limited:     fn add([]) = 0
             fn add([x ..rest]) = x + add(rest)       # + happens after
No limit:    total = 0
             for x in xs do total += x
No limit:    fn add([] acc) = acc
             fn add([x ..rest] acc) = add(rest acc + x)
Simplest:    sum(xs)  or  fold(xs 0 fn(a x) = a + x)"#,
            r#"E014 — Trop d'appels imbriqués

Une fonction s'appelle elle-même (ou d'autres) trop de fois sans finir. Soit
elle n'atteint jamais son cas de base, soit elle parcourt trop de valeurs :
utilisez une boucle, ou faites de l'appel récursif la toute dernière chose que
fait la fonction (un appel terminal). Ni l'une ni l'autre n'a de limite.

Limité :      fn somme([]) = 0
              fn somme([x ..reste]) = x + somme(reste)       # le + vient après
Sans limite : total = 0
              for x in xs do total += x
Sans limite : fn somme([] acc) = acc
              fn somme([x ..reste] acc) = somme(reste acc + x)
Plus simple : sum(xs)  ou  fold(xs 0 fn(a x) = a + x)"#,
        ),
        "E015" => (
            r#"E015 — Assertion failed

`assert(condition)` or `assert_eq(actual expected)` found that something is
not as expected. In a test, this means the test fails: the message shows the
values to compare.

`rythme check` finds before running an `assert_eq` that can never pass,
because its two values are of kinds that are never equal:
Wrong:   assert_eq(parse_int("3") 3)      # a Result is never an Int
Right:   assert_eq(parse_int("3") Ok(3))

`check_all(property generator)` reports E015 too when a value makes the
property false: it shows the simplest value found, and the seed that gave it
(the same values come back on every run; `rythme test --seed N` tries others)."#,
            r#"E015 — Assertion échouée

`assert(condition)` ou `assert_eq(obtenu attendu)` a constaté que quelque
chose n'est pas comme prévu. Dans un test, cela veut dire que le test échoue :
le message montre les valeurs à comparer.

`rythme check` trouve avant l'exécution un `assert_eq` qui ne peut jamais
réussir, parce que ses deux valeurs sont de natures jamais égales :
Faux :   assert_eq(parse_int("3") 3)      # un Result n'est jamais un Int
Juste :  assert_eq(parse_int("3") Ok(3))

`check_all(propriété générateur)` signale aussi E015 quand une valeur rend la
propriété fausse : il montre la valeur la plus simple trouvée, et la graine qui
l'a donnée (les mêmes valeurs reviennent à chaque lancement ;
`rythme test --seed N` en essaie d'autres)."#,
        ),
        "E016" => (
            r#"E016 — Wrong use of ?, return, break or continue

`x?` takes the value out of Some(...) or Ok(...); on None or Err(...), it makes
the current function return it immediately. So it only works inside a
function, on an Option or a Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return value` leaves a function too, so it is only written inside one.
Outside of a function, the code runs to its last line: put what must not
always run in an `if`.

`break` and `continue` are about the loop around them, `for` or `while`. A
function is not one: the function given to `each` or `map` cannot leave them.
  for x in xs do
    if x < 0 then break
    print(x)
  end"#,
            r#"E016 — Mauvaise utilisation de ?, return, break ou continue

`x?` sort la valeur de Some(...) ou Ok(...) ; sur None ou Err(...), il fait
immédiatement renvoyer cette valeur par la fonction en cours. Il ne marche
donc que dans une fonction, sur une Option ou un Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return valeur` quitte aussi une fonction : il ne s'écrit donc que dans une
fonction. En dehors, le code s'exécute jusqu'à sa dernière ligne : mettez
dans un `if` ce qui ne doit pas toujours s'exécuter.

`break` et `continue` concernent la boucle qui les entoure, `for` ou `while`.
Une fonction n'en est pas une : celle donnée à `each` ou à `map` ne peut pas
les quitter.
  for x in xs do
    if x < 0 then break
    print(x)
  end"#,
        ),
        "E017" => (
            r#"E017 — File problem

A file could not be read, or a file given to `use` was not found, or files
use each other in a circle. Paths in `use` are relative to the folder of the
file that contains the `use`. Programs are text files saved in UTF-8 (the
usual choice of editors).

`input()` also stops with this error when there is nothing more to read:
the keyboard input was closed (Ctrl-D), or the text sent to the program
(`rythme prog.ry < answers.txt`) has no more lines."#,
            r#"E017 — Problème de fichier

Un fichier n'a pas pu être lu, ou un fichier donné à `use` est introuvable,
ou des fichiers s'utilisent les uns les autres en cercle. Les chemins de
`use` sont relatifs au dossier du fichier qui contient le `use`. Les
programmes sont des fichiers texte enregistrés en UTF-8 (le choix habituel
des éditeurs).

`input()` s'arrête aussi avec cette erreur quand il n'y a plus rien à lire :
la saisie au clavier a été fermée (Ctrl-D), ou le texte envoyé au programme
(`rythme prog.ry < reponses.txt`) n'a plus de lignes."#,
        ),
        "E025" => (
            r#"E025 — Project or package problem

The `rythme.toml` of the project (or the `rythme.lock` written by
`rythme install`) cannot be read, a dependency is not installed,
`rythme install` cannot download one, or the package index (`rythme
search`, `add`, `publish`) cannot be read or does not have what was asked.
There is no public registry for now: a dependency with a `version` needs a
registry or an index that you choose.
A `rythme.toml` looks like this:

  name = "hello"                 # a Rythme name in lower case
  version = "0.1.0"              # three numbers
  entry = "src/main.ry"          # the program (this one by default)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  geometry = { version = "^1.2.0" }   # from a registry

Every value is a text, in quotes. A dependency from git needs a fixed
version, a `tag` or a `commit`, and the program `git`
(https://git-scm.com). After a change of `[dependencies]`, run
`rythme install` in the folder of the project. More: `rythme help projects`
and `rythme help packages`."#,
            r#"E025 — Problème de projet ou de paquet

Le `rythme.toml` du projet (ou le `rythme.lock` écrit par `rythme install`)
ne peut pas être lu, une dépendance n'est pas installée, `rythme install`
ne peut pas en télécharger une, ou l'index des paquets (`rythme search`,
`add`, `publish`) ne peut pas être lu ou n'a pas ce qui est demandé. Il n'y a
pas de registre public pour l'instant : une dépendance avec une `version` a
besoin d'un registre ou d'un index que vous choisissez. Un `rythme.toml`
ressemble à ceci :

  name = "bonjour"               # un nom Rythme en minuscules
  version = "0.1.0"              # trois nombres
  entry = "src/main.ry"          # le programme (celui-ci par défaut)

  [dependencies]
  mathlib = { git = "https://github.com/quelqu-un/mathlib", tag = "v1.0.0" }
  outils = { path = "../outils" }
  geometrie = { version = "^1.2.0" }  # depuis un registre

Chaque valeur est un texte, entre guillemets. Une dépendance venant de git
a besoin d'une version fixe, un `tag` ou un `commit`, et du programme `git`
(https://git-scm.com). Après un changement de `[dependencies]`, lancez
`rythme install` dans le dossier du projet. Plus : `rythme help projects`
et `rythme help packages`."#,
        ),
        "E018" => (
            r#"E018 — Unexpected character

This character has no meaning in Rythme here. Texts use straight double
quotes "...", powers use **, and comments start with #."#,
            r#"E018 — Caractère inattendu

Ce caractère n'a pas de sens en Rythme ici. Les textes utilisent des
guillemets droits "...", les puissances **, et les commentaires commencent
par #."#,
        ),
        "E019" => (
            r#"E019 — if without else

An `if` without `else` is for doing something, or nothing:

  if x > 0 then print("positive")

When its value is used, it needs both cases, so that there is always one:

Wrong:   sign = if x > 0 then "positive"
Right:   sign = if x > 0 then "positive" else "negative"

The last line of a function is its value too:

Wrong:   fn sign(x)
           if x > 0 then "positive"
         end
Right:   fn sign(x)
           if x > 0 then "positive" else "negative"
         end

On several lines, an `if` is closed by `end`:

  if x > 0 then
    print("positive")
  else if x == 0 then
    print("zero")
  else
    print("negative")
  end"#,
            r#"E019 — if sans else

Un `if` sans `else` sert à faire quelque chose, ou rien :

  if x > 0 then print("positif")

Quand sa valeur est utilisée, il lui faut les deux cas, pour qu'il y en ait
toujours une :

Faux :   signe = if x > 0 then "positif"
Juste :  signe = if x > 0 then "positif" else "négatif"

La dernière ligne d'une fonction est aussi sa valeur :

Faux :   fn signe(x)
           if x > 0 then "positif"
         end
Juste :  fn signe(x)
           if x > 0 then "positif" else "négatif"
         end

Sur plusieurs lignes, un `if` est fermé par `end` :

  if x > 0 then
    print("positif")
  else if x == 0 then
    print("zéro")
  else
    print("négatif")
  end"#,
        ),
        "E020" => (
            r#"E020 — Missing end

A function written on several lines, a `match`, a `do` block, or a loop or
an `if` whose body is on the following lines must finish with `end` on its
own line.

  fn greet(name)
    print("Hello {name}")
  end

  for x in [1 2 3] do
    print(x)
  end

On one line, a loop or an `if` is complete without it:
  for x in [1 2 3] do print(x)"#,
            r#"E020 — Il manque end

Une fonction écrite sur plusieurs lignes, un `match`, un bloc `do`, ou une
boucle ou un `if` dont le corps est sur les lignes suivantes doit se
terminer par `end` sur sa propre ligne.

  fn saluer(nom)
    print("Bonjour {nom}")
  end

  for x in [1 2 3] do
    print(x)
  end

Sur une ligne, une boucle ou un `if` est complet sans lui :
  for x in [1 2 3] do print(x)"#,
        ),
        "E021" => (
            r#"E021 — Program stopped by fail

The program called `fail(message)`, which stops everything. For errors that
the caller could handle, return Err(message) instead."#,
            r#"E021 — Programme arrêté par fail

Le programme a appelé `fail(message)`, qui arrête tout. Pour les erreurs que
l'appelant pourrait traiter, renvoyez plutôt Err(message)."#,
        ),
        "E022" => (
            r#"E022 — Impossible conversion

The text does not contain a number. When the text comes from a user or a
file, use the safe versions, which give a Result:

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
            r#"E022 — Conversion impossible

Le texte ne contient pas un nombre. Quand le texte vient d'un utilisateur ou
d'un fichier, utilisez les versions sûres, qui donnent un Result :

  match parse_int(input("Âge ? "))
    Ok(age) -> print("L'an prochain : {age + 1}")
    Err(e) -> print(e)
  end"#,
        ),
        "E023" => (
            r#"E023 — Invalid value

The function received a value of the right kind, but outside of what it
accepts: a negative count, the minimum of an empty list, the square root of
a negative number, a date that does not exist (30 February), a range, a
list or a text too large, a whole number of more than 100000 digits... The
message explains the limit.

Tasks have it too: a cancelled task has no result, a closed channel receives
nothing, and a wait that nothing can end is an error, not a program that
never answers. The task that sends in a channel calls `close(channel)` when
it has finished."#,
            r#"E023 — Valeur invalide

La fonction a reçu une valeur de la bonne sorte, mais en dehors de ce qu'elle
accepte : un nombre négatif d'éléments, le minimum d'une liste vide, la
racine carrée d'un nombre négatif, une date qui n'existe pas (30 février),
un intervalle, une liste ou un texte trop grand, un nombre entier de plus de
100000 chiffres... Le message explique la limite.

Les tâches l'ont aussi : une tâche annulée n'a pas de résultat, un canal fermé
ne reçoit rien, et une attente que rien ne peut finir est une erreur, pas un
programme qui ne répond jamais. La tâche qui envoie dans un canal appelle
`close(canal)` quand elle a fini."#,
        ),
        "E026" => (
            r#"E026 — Invalid regex

A regex (a regular expression, given to `matches`, `find_all`, `split_by`,
`replace_all`...) breaks one of its rules, or the replacement of
`replace_all` uses a group that does not exist. The message shows where.

Wrong:   find_all(text "([0-9]+")       # the `(` is never closed
Right:   find_all(text "([0-9]+)")
Wrong:   split_by(text "*")             # `*` repeats nothing
Right:   split_by(text "[*]")           # the sign * itself, in brackets
Wrong:   replace_all(date "(\\d+)-(\\d+)" "$3")    # only 2 groups
Right:   replace_all(date "(\\d+)-(\\d+)" "$2/$1")

In a Rythme text, a backslash is written twice ("\\d") and braces are
written \{ and \} ("[0-9]\{4\}"). `rythme help regex` shows everything a
regex can say. When the regex is written in the code, `rythme check` finds
the mistake before running."#,
            r#"E026 — Regex invalide

Une regex (une expression régulière, donnée à `matches`, `find_all`,
`split_by`, `replace_all`...) ne respecte pas une de ses règles, ou le
remplacement de `replace_all` utilise un groupe qui n'existe pas. Le message
montre où.

Faux :   find_all(texte "([0-9]+")      # la `(` n'est jamais fermée
Juste :  find_all(texte "([0-9]+)")
Faux :   split_by(texte "*")            # `*` ne répète rien
Juste :  split_by(texte "[*]")          # le signe * lui-même, entre crochets
Faux :   replace_all(date "(\\d+)-(\\d+)" "$3")    # seulement 2 groupes
Juste :  replace_all(date "(\\d+)-(\\d+)" "$2/$1")

Dans un texte Rythme, la barre oblique inverse s'écrit deux fois ("\\d") et
les accolades \{ et \} ("[0-9]\{4\}"). `rythme help regex` montre tout ce
qu'une regex peut dire. Quand la regex est écrite dans le code,
`rythme check` trouve l'erreur avant de lancer le programme."#,
        ),
        "E029" => (
            r#"E029 — A broken promise

A function can promise something: `requires` says what it needs, `ensures`
what its result is. A loop keeps an `invariant`, and a type can have a
condition, after `where`. The program checks these promises while it runs,
and stops at the first one that is false.

`requires` is false:   the call gives a wrong value: look at the call.
`ensures` is false:    the function gives a wrong result: look at the function.
`invariant` is false:  the loop does something else than what was thought.
`where` is false:      this value of the type cannot exist.

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Wrong:   print(half(3))                # 3 is not even
Right:   print(half(4))

When the value comes from outside (typed by a person, read in a file), look
at it before: `if n % 2 == 0 then half(n) else ...`

More: `rythme help promises`."#,
            r#"E029 — Une promesse rompue

Une fonction peut promettre quelque chose : `requires` dit ce qu'il lui faut,
`ensures` ce que vaut son résultat. Une boucle garde un `invariant`, et un type
peut avoir une condition, après `where`. Le programme vérifie ces promesses
pendant qu'il tourne, et s'arrête à la première qui est fausse.

`requires` est faux :   l'appel donne une mauvaise valeur : regardez l'appel.
`ensures` est faux :    la fonction donne un mauvais résultat : regardez la fonction.
`invariant` est faux :  la boucle ne fait pas ce qu'on croyait.
`where` est faux :      cette valeur du type ne peut pas exister.

fn moitie(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Faux :   print(moitie(3))              # 3 n'est pas pair
Juste :  print(moitie(4))

Quand la valeur vient de l'extérieur (tapée par quelqu'un, lue dans un
fichier), regardez-la avant : `if n % 2 == 0 then moitie(n) else ...`

Plus : `rythme help promises`."#,
        ),
        "E028" => (
            r#"E028 — A way of writing removed in Rythme 3.0

Rythme 3.0 has one way to write each thing. The other ways, borrowed from
Ruby, were removed; each one gives this error, which shows what to write,
and `rythme fix file.ry` rewrites them all.

Removed:  "Hello #{name}"                Write:  "Hello {name}"
Removed:  unless done then a else b      Write:  if not done then a else b
Removed:  print "hi"   print x y         Write:  print("hi")   print(x y)
Removed:  xs.map do |x| x * 2 end        Write:  xs.map(fn(x) = x * 2)
Removed:  xs.filter { |x| x > 2 }        Write:  xs.filter(fn(x) = x > 2)
Removed:  xs.each do |x| ... end         Write:  for x in xs do ... end

A function without a name is always `fn(x) = ...` (or `fn(x)`, its lines,
then `end`), given inside the parentheses of the call; a call always has
parentheses. Chains stay: `xs.filter(is_even).sum` and
`xs |> filter(is_even) |> sum` are the same.

More: `rythme help syntax`."#,
            r#"E028 — Une façon d'écrire retirée dans Rythme 3.0

Rythme 3.0 a une seule façon d'écrire chaque chose. Les autres, venues de
Ruby, ont été retirées ; chacune donne cette erreur, qui montre quoi écrire,
et `rythme fix fichier.ry` les réécrit toutes.

Retiré :  "Bonjour #{nom}"               Écrivez :  "Bonjour {nom}"
Retiré :  unless fini then a else b      Écrivez :  if not fini then a else b
Retiré :  print "salut"   print x y      Écrivez :  print("salut")   print(x y)
Retiré :  xs.map do |x| x * 2 end        Écrivez :  xs.map(fn(x) = x * 2)
Retiré :  xs.filter { |x| x > 2 }        Écrivez :  xs.filter(fn(x) = x > 2)
Retiré :  xs.each do |x| ... end         Écrivez :  for x in xs do ... end

Une fonction sans nom s'écrit toujours `fn(x) = ...` (ou `fn(x)`, ses
lignes, puis `end`), donnée entre les parenthèses de l'appel ; un appel a
toujours des parenthèses. Les enchaînements restent : `xs.filter(is_even).sum`
et `xs |> filter(is_even) |> sum` sont la même chose.

Plus : `rythme help syntax`."#,
        ),
        "E027" => (
            r#"E027 — A type written in the code does not fit

A type written in the code, after `:` or `->`, is a promise that
`rythme check` verifies before running: a value that surely has another type
is reported where it is given. The type must also exist.

Wrong:   total: Float = 0              # 0 is an Int
Right:   total: Float = 0.0
Wrong:   fn area(w: Int h: Int) -> Int = w * h
         area(2 "3")                  # "3" is a Text
Right:   area(2 3)
Wrong:   fn label(n: Int) -> Text = n  # gives an Int
Right:   fn label(n: Int) -> Text = text(n)
Wrong:   fn twice(x: int) = x * 2      # type names start with an uppercase letter
Right:   fn twice(x: Int) = x * 2
Wrong:   fn depth(t: Tree(Int Text))  # type Tree(a) takes one type
Right:   fn depth(t: Tree(Int))

Written types are optional: removing one never changes what a program does.
More: `rythme help types`."#,
            r#"E027 — Un type écrit dans le code ne correspond pas

Un type écrit dans le code, après `:` ou `->`, est une promesse que
`rythme check` vérifie avant l'exécution : une valeur qui a sûrement un
autre type est signalée là où elle est donnée. Le type doit aussi exister.

Faux :   total: Float = 0              # 0 est un Int
Juste :  total: Float = 0.0
Faux :   fn aire(l: Int h: Int) -> Int = l * h
         aire(2 "3")                  # "3" est un Text
Juste :  aire(2 3)
Faux :   fn etiquette(n: Int) -> Text = n   # donne un Int
Juste :  fn etiquette(n: Int) -> Text = text(n)
Faux :   fn double(x: int) = x * 2     # les noms de types commencent par une majuscule
Juste :  fn double(x: Int) = x * 2
Faux :   fn profondeur(t: Arbre(Int Text))  # type Arbre(a) prend un seul type
Juste :  fn profondeur(t: Arbre(Int))

Les types écrits sont facultatifs : en retirer un ne change jamais ce que
fait un programme. Plus : `rythme help types`."#,
        ),
        "E024" => (
            r#"E024 — A value is lost

A line computes a value, but nothing uses it: only the last line of a block
gives its value, so the result is simply lost.

Wrong:   total = price
         - discount              # a new line: this is a separate statement
Right:   total = price -
           discount              # end the line with the operator to continue
Wrong:   x + 1                   # does not change x
Right:   x = x + 1               # or x += 1
To show a value, print it:  print(x + 1)"#,
            r#"E024 — Une valeur est perdue

Une ligne calcule une valeur, mais rien ne l'utilise : seule la dernière
ligne d'un bloc donne sa valeur, donc le résultat est simplement perdu.

Faux :   total = prix
         - remise                # une nouvelle ligne : c'est une instruction à part
Juste :  total = prix -
           remise                # finissez la ligne par l'opérateur pour continuer
Faux :   x + 1                   # ne modifie pas x
Juste :  x = x + 1               # ou x += 1
Pour afficher une valeur, affichez-la :  print(x + 1)"#,
        ),
        "W001" => (
            r#"W001 — Unused name

A name is defined but never used. It is often a typo or a forgotten step.
If it is on purpose, start the name with `_`: `_unused = ...`.

A function cannot change a name defined outside of it: it gives the new
value back.

Wrong:   fn add_one(n)
           n = n + 1             # lost when the function ends
         end
Right:   fn add_one(n) = n + 1
         count = add_one(count)"#,
            r#"W001 — Nom inutilisé

Un nom est défini mais jamais utilisé. C'est souvent une faute de frappe ou
une étape oubliée. Si c'est voulu, commencez le nom par `_` : `_inutile = ...`.

Une fonction ne peut pas changer un nom du dehors : elle renvoie la nouvelle
valeur.

Faux :   fn plus_un(n)
           n = n + 1             # perdu à la fin de la fonction
         end
Juste :  fn plus_un(n) = n + 1
         total = plus_un(total)"#,
        ),
        "W002" => (
            r#"W002 — Forgotten case

A `match` (or a function with several definitions) does not handle every
possible value. The message lists what is missing. If that value comes, the
program will stop with E006.

  type Light = Red | Orange | Green
  fn next(Red) = Green
  fn next(Green) = Orange
  # W002: `next` does not handle `Orange`. Add the missing definition:
  fn next(Orange) = Red"#,
            r#"W002 — Cas oublié

Un `match` (ou une fonction à plusieurs définitions) ne traite pas toutes
les valeurs possibles. Le message liste ce qui manque. Si cette valeur
arrive, le programme s'arrêtera avec E006.

  type Feu = Rouge | Orange | Vert
  fn suivant(Rouge) = Vert
  fn suivant(Vert) = Orange
  # W002 : `suivant` ne traite pas `Orange`. Ajoutez la définition manquante :
  fn suivant(Orange) = Rouge"#,
        ),
        "W003" => (
            r#"W003 — Built-in function hidden

You defined a name that already belongs to a built-in function. In your file,
the name now means your definition. Choose another name to keep both."#,
            r#"W003 — Fonction intégrée masquée

Vous avez défini un nom qui appartient déjà à une fonction intégrée. Dans
votre fichier, le nom désigne maintenant votre définition. Choisissez un
autre nom pour garder les deux."#,
        ),
        "W004" => (
            r#"W004 — Case never reached

Cases are tried in order, and a value goes to the first one that fits. A
case (or a definition of a function) can never be used when:
  - a case before it accepts everything (`_`, or a plain name): put that
    one last;
  - a case before it already handles the same values: `1 -> ...` twice;
  - the value can never have this shape: a Text never matches a list
    pattern like `[first ..rest]`, a number never matches `Some(x)`;
  - a range is empty: `9..1` holds no number, write `1..9`.

  match name                     # `name` is a Text
    [first ..] -> first         # W004: a Text is not a list
    _ -> "?"
  end
To look at the characters of a text, use `chars(name)`."#,
            r#"W004 — Cas jamais atteint

Les cas sont essayés dans l'ordre, et une valeur va au premier qui lui
convient. Un cas (ou une définition d'une fonction) ne peut jamais servir
quand :
  - un cas avant lui accepte tout (`_`, ou un simple nom) : mettez celui-ci
    en dernier ;
  - un cas avant lui traite déjà les mêmes valeurs : `1 -> ...` deux fois ;
  - la valeur ne peut jamais avoir cette forme : un Text ne correspond
    jamais à un motif de liste comme `[premier ..reste]`, un nombre jamais
    à `Some(x)` ;
  - un intervalle est vide : `9..1` ne contient aucun nombre, écrivez `1..9`.

  match nom                      # `nom` est un Text
    [premier ..] -> premier     # W004 : un Text n'est pas une liste
    _ -> "?"
  end
Pour parcourir les caractères d'un texte, utilisez `chars(nom)`."#,
        ),
        "W005" => (
            r#"W005 — Unknown function after a dot

`value.name(args)` calls the function `name(value args)`, or the field `name`
of a record. No function has this name, and no record of the file has such a
field: it is probably a typo.

Wrong:   fn size(xs) = xs.lenght()
Right:   fn size(xs) = xs.len()"#,
            r#"W005 — Fonction inconnue après un point

`valeur.nom(args)` appelle la fonction `nom(valeur args)`, ou le champ `nom`
d'un enregistrement. Aucune fonction ne porte ce nom, et aucun enregistrement
du fichier n'a un tel champ : c'est sans doute une faute de frappe.

Faux :   fn taille(xs) = xs.lenght()
Juste :  fn taille(xs) = xs.len()"#,
        ),
        "W006" => (
            r#"W006 — Comparison always false

Values of different kinds are never equal: Rythme never converts them
silently. When `x` is a number, `x == "1"` is always false and `x != "1"`
always true. It is often a forgotten conversion, or a value inside an Option
compared as if it were outside.

Wrong:   if age == "3" then ...              (a number and a text)
Right:   if age == 3 then ...
Wrong:   get(scores "ada") == 19            (an Option and a number)
Right:   get(scores "ada") == Some(19)
Right:   unwrap_or(get(scores "ada") 0) == 19"#,
            r#"W006 — Comparaison toujours fausse

Des valeurs de natures différentes ne sont jamais égales : Rythme ne les
convertit jamais en silence. Quand `x` est un nombre, `x == "1"` est
toujours faux et `x != "1"` toujours vrai. C'est souvent une conversion
oubliée, ou une valeur dans une Option comparée comme si elle était dehors.

Faux :   if nombre == "3" then ...           (un nombre et un texte)
Juste :  if nombre == 3 then ...
Faux :   get(notes "ada") == 19             (une Option et un nombre)
Juste :  get(notes "ada") == Some(19)
Juste :  unwrap_or(get(notes "ada") 0) == 19"#,
        ),
        "W007" => (
            r#"W007 — Test that can never fail

A test fails only when it stops with an error, or when it ends with `false`,
`None` or `Err(...)`. A test that only computes or prints a value with
functions that never stop, and never compares it with what is expected,
can never fail: it checks nothing.

Wrong:   test "length" = len([1 2])
Wrong:   test "length" = print(len([1 2]))
Right:   test "length" = assert_eq(len([1 2]) 2)
Right:   test "length" = len([1 2]) == 2"#,
            r#"W007 — Test qui ne peut jamais échouer

Un test n'échoue que s'il s'arrête sur une erreur, ou s'il finit par
`false`, `None` ou `Err(...)`. Un test qui ne fait que calculer ou afficher
une valeur avec des fonctions qui ne s'arrêtent jamais, sans la comparer à
ce qui est attendu, ne peut jamais échouer : il ne vérifie rien.

Faux :   test "longueur" = len([1 2])
Faux :   test "longueur" = print(len([1 2]))
Juste :  test "longueur" = assert_eq(len([1 2]) 2)
Juste :  test "longueur" = len([1 2]) == 2"#,
        ),
        "W008" => (
            r#"W008 — Result lost

Values never change in Rythme: `push(list 4)` does not add 4 to `list`, it
gives a new list. A line that only calls such a function, and does nothing
with what it gives, does nothing at all.

Wrong:   push(numbers 4)               # `numbers` is unchanged
Right:   numbers = push(numbers 4)     # the name gets the new list
Wrong:   name.upper()
Right:   print(name.upper())

An error can be lost too: `write_file` gives `Err(message)` when it fails,
and does not stop the program. So can the error of a task (`async fn`) that
is never awaited.

Wrong:   write_file("a.txt" "hi")            # nothing says that it failed
Right:   unwrap(write_file("a.txt" "hi"))    # stops, and says why
On purpose:   _ = write_file("a.txt" "hi")"#,
            r#"W008 — Résultat perdu

Les valeurs ne changent jamais en Rythme : `push(liste 4)` n'ajoute pas 4
à `liste`, il donne une nouvelle liste. Une ligne qui ne fait qu'appeler une
telle fonction, sans rien faire de ce qu'elle donne, ne fait rien du tout.

Faux :   push(nombres 4)               # `nombres` ne change pas
Juste :  nombres = push(nombres 4)     # le nom reçoit la nouvelle liste
Faux :   nom.upper()
Juste :  print(nom.upper())

Une erreur peut aussi se perdre : `write_file` donne `Err(message)` quand il
échoue, et n'arrête pas le programme. L'erreur d'une tâche (`async fn`)
jamais attendue se perd aussi.

Faux :   write_file("a.txt" "salut")            # rien ne dit qu'il a échoué
Juste :  unwrap(write_file("a.txt" "salut"))    # s'arrête, et dit pourquoi
Exprès :  _ = write_file("a.txt" "salut")"#,
        ),
        "W009" => (
            r#"W009 — A function shown instead of its value

A function shown in a text or printed appears as `<fn name>`. To show what
it gives, call it, with parentheses, even when it takes no argument.

  fn greeting() = "hello"
Wrong:   print("{greeting}")          # shows <fn greeting>
Right:   print("{greeting()}")        # shows hello"#,
            r#"W009 — Une fonction affichée au lieu de sa valeur

Une fonction affichée dans un texte ou par `print` apparaît comme
`<fn nom>`. Pour afficher ce qu'elle donne, appelez-la, avec des
parenthèses, même quand elle ne prend pas d'argument.

  fn salut() = "bonjour"
Faux :   print("{salut}")             # affiche <fn salut>
Juste :  print("{salut()}")           # affiche bonjour"#,
        ),
        "W010" => (
            r#"W010 — Ranges that overlap

A range pattern `a..b` matches the numbers from `a` to `b`, both included.
When two ranges of a `match` (or of the definitions of a function) share
numbers, these numbers always go to the first one: the second never sees
them. It is often an end written twice.

Wrong:   match age
           0..18 -> "young"
           18..65 -> "adult"         # W010: 18 goes to "young"
           _ -> "senior"
         end
Right:   0..17 -> "young"
         18..64 -> "adult"
For decimal numbers, which fall between 17 and 18, compare instead:
  a if a < 18 -> "young""#,
            r#"W010 — Des intervalles qui se chevauchent

Un motif d'intervalle `a..b` correspond aux nombres de `a` à `b`, les deux
inclus. Quand deux intervalles d'un `match` (ou des définitions d'une
fonction) ont des nombres en commun, ces nombres vont toujours au premier :
le second ne les voit jamais. C'est souvent un bout écrit deux fois.

Faux :   match age
           0..18 -> "jeune"
           18..65 -> "adulte"        # W010 : 18 va à "jeune"
           _ -> "senior"
         end
Juste :  0..17 -> "jeune"
         18..64 -> "adulte"
Pour des nombres décimaux, qui tombent entre 17 et 18, comparez plutôt :
  a if a < 18 -> "jeune""#,
        ),
        "W011" => (
            r#"W011 — Index or subtraction instead of a call

A call always has parentheses. When the file gives `show` a value somewhere
(with `=`, as a parameter of a function, or in a pattern), `show [1]` is an
index and `show -1` a subtraction, everywhere in the file, even where `show`
is a function. The value may be given far away, to a parameter of another
function.

Wrong:   fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011: an index of the function
Right:   fn one() = show([1])
Or give the parameter another name: fn twice(n) = n * 2"#,
            r#"W011 — Indice ou soustraction au lieu d'un appel

Un appel a toujours des parenthèses. Quand le fichier donne une valeur à
`montre` quelque part (avec `=`, comme paramètre d'une fonction, ou dans un
motif), `montre [1]` est un indice et `montre -1` une soustraction, partout
dans le fichier, même là où `montre` est une fonction. La valeur peut être
donnée loin, à un paramètre d'une autre fonction.

Faux :   fn montre(xs) = print(xs)
         fn double(montre) = montre * 2
         fn un() = montre [1]        # W011 : un indice de la fonction
Juste :  fn un() = montre([1])
Ou donnez un autre nom au paramètre : fn double(n) = n * 2"#,
        ),
        "W012" => (
            r#"W012 — A space between values

In a list, a record or the arguments of a call, a space separates the
values, with or without commas: a space before `-x`, `[` or `(` starts a new
value. `[1 -2]` is two numbers, `[[1] [2]]` two lists, `[f (x)]` a function
and a value. Without the space, or with spaces on both sides of `-`, it is
one value: `x - 1`, `x-1`, `xs[0]`, `f(x)`.

Elsewhere there is only one value: `y = x -1` subtracts, `xs [0]` is an
index and `f (x)` a call, but they look like two values. `rythme fix`
writes them `x - 1`, `xs[0]` and `f(x)`.

In a list or a call, the warning points at a function followed by a value
in parentheses, surely a call written with a space, and at a space that
separates two values where the others are separated by commas: before
Rythme 2.2, `[x -1, 2]` subtracted.

Wrong:   y = x -1                    # W012: subtracts, looks like two values
         print([f (2)])              # W012: f is not called
         total = sum([a -b, c])      # W012: three values
Right:   y = x - 1
         print([f(2)])
         total = sum([a - b, c])"#,
            r#"W012 — Une espace entre des valeurs

Dans une liste, un enregistrement ou les arguments d'un appel, une espace
sépare les valeurs, avec ou sans virgules : une espace avant `-x`, `[` ou `(`
commence une nouvelle valeur. `[1 -2]` fait deux nombres, `[[1] [2]]` deux
listes, `[f (x)]` une fonction et une valeur. Sans l'espace, ou avec des
espaces des deux côtés de `-`, c'est une seule valeur : `x - 1`, `x-1`,
`xs[0]`, `f(x)`.

Ailleurs, il n'y a qu'une valeur : `y = x -1` soustrait, `xs [0]` est un
indice et `f (x)` un appel, mais ils ressemblent à deux valeurs.
`rythme fix` les écrit `x - 1`, `xs[0]` et `f(x)`.

Dans une liste ou un appel, l'avertissement montre une fonction suivie
d'une valeur entre parenthèses, sûrement un appel écrit avec une espace, et
une espace qui sépare deux valeurs là où les autres sont séparées par des
virgules : avant Rythme 2.2, `[x -1, 2]` soustrayait.

Faux :   y = x -1                    # W012 : soustrait, ressemble à deux valeurs
         print([f (2)])              # W012 : f n'est pas appelée
         total = sum([a -b, c])      # W012 : trois valeurs
Juste :  y = x - 1
         print([f(2)])
         total = sum([a - b, c])"#,
        ),
        "W013" => (
            r#"W013 — A line outside the `else`

On several lines, `end` closes an `if`. Without it, each branch holds one
expression: a second line under the `else` is not part of it, and runs in
every case, even when the condition is true.

Wrong:   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")      # W013: also shown to adults
Right:   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")
         end

If the line does come after the `if`, align it with the `if`."#,
            r#"W013 — Une ligne en dehors du `else`

Sur plusieurs lignes, `end` ferme un `if`. Sans lui, chaque branche tient en
une expression : une deuxième ligne sous le `else` n'en fait pas partie, et
s'exécute dans tous les cas, même quand la condition est vraie.

Faux :   if age >= 18 then
           print("majeur")
         else
           print("mineur")
           print("entrée interdite")   # W013 : affiché aussi aux majeurs
Juste :  if age >= 18 then
           print("majeur")
         else
           print("mineur")
           print("entrée interdite")
         end

Si la ligne vient bien après le `if`, alignez-la avec le `if`."#,
        ),
        "W014" => (
            r#"W014 — A command written for a shell

`run` and `ask` start a program themselves, without a shell: `|`, `>`, `&&`
or `$HOME` are then plain text, given to the program as they are. A text that
comes from somewhere else can so never start anything by itself.

Wrong:   run("ls | wc -l")              # W014: `ls` looks for a file named `|`
Right:   run(["sh" "-c" "ls | wc -l"])  # a shell reads the command
Or do it in Rythme:
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

To give such a character to the program on purpose, put it between quotes, or
write the command as a list: run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
            r#"W014 — Une commande écrite pour un shell

`run` et `ask` lancent un programme eux-mêmes, sans shell : `|`, `>`, `&&` ou
`$HOME` sont alors de simples textes, donnés tels quels au programme. Un texte
venu d'ailleurs ne peut ainsi jamais rien lancer tout seul.

Faux :   run("ls | wc -l")              # W014 : `ls` cherche un fichier nommé `|`
Juste :  run(["sh" "-c" "ls | wc -l"])  # un shell lit la commande
Ou faites-le en Rythme :
         len(unwrap(list_folder(".")))
         unwrap(write_file("liste.txt" unwrap(run("ls"))))

Pour donner exprès un tel caractère au programme, mettez-le entre guillemets,
ou écrivez la commande en liste : run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
        ),
        _ => return None,
    })
}

/// Every fixed text that [`pick`] translates while running (help pages,
/// explanations, keywords, functions, months): `tests/i18n.rs` looks for each
/// one in every catalog, with those of `exercise`. The texts given to `t!` are found in the sources.
#[doc(hidden)]
pub fn fixed_texts() -> Vec<&'static str> {
    let mut texts: Vec<&'static str> = TOPICS.iter().map(|(name, _)| topic_texts(name).0).filter(|t| !t.is_empty()).collect();
    texts.push(WRITTEN_EN);
    texts.extend(CODES.iter().filter_map(|c| explanation(c)).map(|(en, _)| en));
    texts.extend(KEYWORD_DOCS.iter().map(|k| k.1));
    texts.extend(BUILTINS.iter().map(|b| b.en));
    texts.extend(builtins::date::MONTHS_EN);
    texts.extend(more::fixed_texts());
    texts.extend(notes::fixed_texts());
    texts
}

pub const CODES: &[&str] = &[
    "E001", "E002", "E003", "E004", "E005", "E006", "E007", "E008", "E009", "E010", "E011", "E012", "E013", "E014", "E015", "E016", "E017",
    "E018", "E019", "E020", "E021", "E022", "E023", "E024", "E025", "E026", "E027", "E028", "E029", "W001", "W002", "W003", "W004", "W005",
    "W006", "W007", "W008", "W009", "W010", "W011", "W012", "W013", "W014",
];
