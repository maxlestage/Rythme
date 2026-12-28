//! The `rythme` command: help, explain, check, test.

mod common;

use common::rythme;

#[test]
fn help_overview_and_topics() {
    // `rythme help` is short: what a newcomer needs, and how to see the rest.
    for args in [&["help"][..], &["--help"], &["-h"]] {
        let r = rythme(args);
        assert_eq!(r.code, 0);
        assert!(r.stdout.lines().count() <= 20, "{}", r.stdout);
        for line in ["rythme file.ry", "rythme learn", "rythme new NAME", "rythme test", "essentials", "rythme help --all"] {
            assert!(r.stdout.contains(line), "{line}: {}", r.stdout);
        }
        assert!(!r.stdout.contains("rythme mcp"), "{}", r.stdout);
    }
    // `--all`: every command and topic, as before.
    for args in [&["help", "--all"][..], &["--help", "--all"]] {
        let r = rythme(args);
        assert_eq!(r.code, 0);
        for line in ["rythme check", "rythme mcp", "  essentials  ", "  rebol       ", "rythme completions SHELL"] {
            assert!(r.stdout.contains(line), "{line}: {}", r.stdout);
        }
    }
    // `all` stays the function.
    assert!(rythme(&["help", "all"]).stdout.starts_with("all(list f)"));
    for lang in ["fr", "es", "de", "pt", "zh", "it", "ja"] {
        let short = common::rythme_lang(lang, &["help"]).stdout;
        assert!(short.lines().count() <= 20 && short.contains("rythme help --all"), "{lang}: {short}");
    }
    for topic in [
        "start",
        "essentials",
        "syntax",
        "functions",
        "lists",
        "text",
        "records",
        "types",
        "match",
        "errors",
        "functional",
        "tests",
        "exercises",
        "modules",
        "system",
        "projects",
        "dates",
        "regex",
        "csv",
        "random",
        "repl",
        "fmt",
        "doc",
        "steps",
        "debug",
        "profile",
        "editors",
        "ruby",
        "python",
        "javascript",
        "builtins",
    ] {
        let r = rythme(&["help", topic]);
        assert_eq!(r.code, 0, "topic {topic}");
        assert!(r.stdout.len() > 100, "topic {topic} is too short");
    }
    let r = rythme(&["help", "map"]);
    assert!(r.stdout.contains("map(list f)") && r.stdout.contains("Example"));
    let r = rythme(&["help", "foldl"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("`fold`"));
    // A name removed in Rythme 2.0 names the function to use.
    let r = rythme(&["help", "reduce"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("`reduce` was removed in Rythme 2.0: use `fold`"), "{}", r.stderr);
    let r = rythme(&["help", "fold"]);
    assert!(!r.stdout.contains("reduce"), "{}", r.stdout);
    let r = rythme(&["help", "ruby"]);
    assert!(r.stdout.starts_with("COMING FROM RUBY"), "{}", r.stdout);
    let r = common::rythme_lang("fr", &["help", "ruby"]);
    assert!(r.stdout.starts_with("VENIR DE RUBY"), "{}", r.stdout);
    for name in ["javascript", "js", "typescript"] {
        let r = rythme(&["help", name]);
        assert!(r.stdout.starts_with("COMING FROM JAVASCRIPT") && r.stdout.contains("find_last"), "{}", r.stdout);
    }
    // The list of every function starts with the essentials, and keeps the
    // names of other languages in their own topics.
    let r = rythme(&["help", "builtins"]);
    assert!(r.stdout.contains("\nEssentials (with an example each: rythme help essentials)\n  print(value ...)"), "{}", r.stdout);
    assert!(!r.stdout.contains("upcase") && !r.stdout.contains("probe"), "{}", r.stdout);
    assert!(r.stdout.contains("rythme help ruby, rythme help rebol, rythme help javascript"), "{}", r.stdout);
    assert_eq!(r.stdout.matches("\n  map(list f) ").count(), 1, "{}", r.stdout);
    for b in rythme::builtins::BUILTINS {
        assert!(r.stdout.contains(&format!("\n  {} ", b.sig)), "{}", b.name);
    }
}

/// What a beginner types after `rythme help`, in English and in French,
/// leads to the page that answers.
#[test]
fn help_finds_everyday_words() {
    let first = |lang, word: &str| {
        let r = common::rythme_lang(lang, &["help", word]);
        assert_eq!(r.code, 0, "{word}: {}", r.stderr);
        r.stdout.lines().next().unwrap_or("").to_string()
    };
    for (word, start) in [
        ("json", "JSON, the format of data on the web"),
        ("file", "FILES AND THE SYSTEM"),
        ("io", "FILES AND THE SYSTEM"),
        ("files", "SEVERAL FILES"),
        ("python", "COMING FROM PYTHON"),
        ("Python", "COMING FROM PYTHON"),
        ("strings", "TEXT"),
        ("loop", "LOOPS, AND THE FUNCTIONS THAT REPLACE THEM"),
        ("number", "ESSENTIALS: WHAT MOST PROGRAMS NEED"),
        ("closure", "FUNCTIONS"),
        ("scope", "FUNCTIONS"),
        ("format", "format(value spec)"),
        ("align", "format(value spec)"),
        ("fmt", "FORMATTING: rythme fmt"),
        ("sorting", "sort(list)"),
        ("tasks", "async  (keyword)"),
        ("promise", "async  (keyword)"),
        ("parallel", "async  (keyword)"),
    ] {
        assert_eq!(first("en", word), start, "{word}");
    }
    for (word, start) in [
        ("boucle", "LES BOUCLES, ET LES FONCTIONS QUI LES REMPLACENT"),
        ("fonction", "FONCTIONS"),
        ("fichier", "FICHIERS ET SYSTÈME"),
        ("variable", "L'ESSENTIEL : CE DONT LA PLUPART DES PROGRAMMES ONT BESOIN"),
        ("nombres", "L'ESSENTIEL : CE DONT LA PLUPART DES PROGRAMMES ONT BESOIN"),
        ("calcul", "L'ESSENTIEL : CE DONT LA PLUPART DES PROGRAMMES ONT BESOIN"),
        ("si", "if  (mot-clé)"),
        ("condition", "if  (mot-clé)"),
        ("pour", "for  (mot-clé)"),
        ("tant que", "while  (mot-clé)"),
        ("demander", "input(prompt)"),
        ("question", "input(prompt)"),
        ("arrondir", "round(x digits)"),
        ("json", "JSON, le format des données du web"),
    ] {
        assert_eq!(first("fr", word), start, "{word}");
    }
    // `help files` says where reading a file is explained.
    assert!(rythme(&["help", "files"]).stdout.contains("rythme help system"));
    // The page of JSON alone, in every language.
    for lang in ["en", "fr", "es", "de", "pt", "zh", "it", "ja"] {
        let page = common::rythme_lang(lang, &["help", "json"]).stdout;
        assert!(page.starts_with("JSON") && page.contains("parse_json(") && page.contains("to_json("), "{lang}: {page}");
    }
}

/// No page: an answer all the same, and never a name that has nothing in common.
#[test]
fn an_unknown_topic_gets_a_useful_answer() {
    let unknown = |word: &str| {
        let r = rythme(&["help", word]);
        assert_eq!(r.code, 2, "{word}: {}", r.stdout);
        r.stderr
    };
    assert!(unknown("elif").contains("\nwrite `else if`\ncoming from Python? `rythme help python`\n"));
    assert!(unknown("switch").contains("\nuse `match`"));
    assert!(unknown("timeout").contains("\nthere is no race and no time limit for tasks"));
    assert!(unknown("race").contains("\nthere is no race and no time limit for tasks"));
    assert!(unknown("case").contains("\nFunctions with this word: `equals_ignore_case`, `snake_case`"));
    // Still there: the names of other languages, and the typos.
    assert!(unknown("range").contains("write a range with `..`"));
    assert!(unknown("lenth").contains("Did you mean `len`?"));
    assert!(unknown("prnit").contains("Did you mean `print`?"));
    assert!(!unknown("pjson").contains("Did you mean"));
}

/// A word leads to one page: no alias is in two topics.
#[test]
fn a_word_leads_to_one_page() {
    let mut seen = std::collections::HashMap::new();
    for (topic, aliases) in rythme::help::TOPICS {
        for word in std::iter::once(topic).chain(*aliases) {
            assert_eq!(*word, word.to_lowercase());
            if let Some(other) = seen.insert(*word, *topic) {
                panic!("`{word}` is in `{other}` and in `{topic}`");
            }
        }
    }
}

/// A counter kept in a function (E011): where it stays instead.
#[test]
fn a_counter_stays_out_of_the_function() {
    for (lang, says, code) in [
        ("en", "A function keeps nothing from one call to the next", "fn next(n) = n + 1\n  n = next(0)\n  n = next(n) "),
        ("fr", "Une fonction ne garde rien d'un appel à l'autre", "fn suivant(n) = n + 1\n  n = suivant(0)\n  n = suivant(n) "),
    ] {
        for page in ["E011", "functions"] {
            let text = common::rythme_lang(lang, &["help", page]).stdout;
            assert!(text.contains(says) && text.contains(code), "{lang} {page}: {text}");
        }
        assert_eq!(rythme(&["-e", &format!("{code}\nprint(n)").replace("\n  ", "\n")]).stdout, "2\n");
    }
    // The other trap of a beginner: `+` from left to right.
    assert!(rythme(&["explain", "E005"]).stdout.contains("\"Total: {a + b}\""));
}

/// What `rythme help python` writes in Rythme works.
#[test]
fn the_page_for_python_is_right() {
    let page = rythme(&["help", "python"]).stdout;
    // As short as the page for JavaScript.
    assert!(page.lines().count() <= rythme(&["help", "javascript"]).stdout.lines().count(), "{page}");
    for (code, prints) in [
        ("map(xs fn(x) = x * 2)", "[2 4 6]"),
        ("filter(xs fn(x) = x > 1)", "[2 3]"),
        ("contains(xs x)", "true"),
        ("not contains(xs x)", "false"),
        ("text(x 2)", "2.00"),
        ("format(n \">8\")", "       3"),
        ("split(s \",\")", "[\"b\" \"a\"]"),
        ("xs[-1]", "3"),
        ("slice(xs 1 3)", "[2 3]"),
        ("dict([[\"Ada\" 36]])", "dict(\"Ada\" => 36)"),
        ("unwrap_or(get(d k) 0)", "0"),
    ] {
        assert!(page.contains(code), "{code}: {page}");
        let r = rythme(&["-e", &format!("xs = [1 2 3]\nx = 2\nn = 3\ns = \"b,a\"\nd = dict()\nk = \"k\"\nprint({code})")]);
        assert_eq!(r.stdout, format!("{prints}\n"), "{code}: {}", r.stderr);
    }
    let r = rythme(&["-e", "a = 1\nb = 2\n[a b] = [b a]\nx = None\nn = 0\nfor i in 0..n - 1 do print(i)\nprint(a b x == None)"]);
    assert_eq!(r.stdout, "2 1 true\n", "{}", r.stderr);
}

/// The first pages show how to ask for a text and for a number, and how to
/// write a price.
#[test]
fn the_first_pages_ask_and_show_numbers() {
    for (lang, topic, line) in [
        ("en", "start", "age = int(input(\"Your age? \"))"),
        ("fr", "start", "nom = input(\"Votre nom ? \")"),
        ("en", "essentials", "age = int(input(\"Age? \"))"),
        ("fr", "essentials", "text(2.5 2)                    # \"2.50\""),
        ("en", "input", "`age = int(input(\"Your age? \"))`"),
        ("fr", "int", "int(\"45.50\")               # 45"),
        ("en", "round", "`text(x 2)`"),
        ("fr", "sort", "les lettres accentuées après z"),
        ("en", "read", "`write_file` writes it back"),
        ("en", "for", "to skip some, use a `while`"),
        ("fr", "dicts", "Elles sont toujours triées"),
        ("en", "dicts", "dict(k => v ...) and\nset(a b ...)"),
        ("en", "system", "split_path(\"C:\\\\Users\\\\ada\")           # [\"C:\\\\\" \"Users\" \"ada\"]"),
        ("fr", "json", "None | Some(None) -> 0"),
        ("en", "javascript", "a timeout, AbortController     await_for(task seconds)"),
    ] {
        let page = common::rythme_lang(lang, &["help", topic]).stdout;
        assert!(page.contains(line), "{lang} {topic}: {line}\n{page}");
    }
    let r =
        rythme(&["-e", "print(split_path(\"C:\\\\Users\\\\ada\") text(2.5 2) int(\"45.50\"))\nprint(dict([[\"Alan\" 41] [\"Ada\" 36]]))"]);
    assert_eq!(r.stdout, "[\"C:\\\\\" \"Users\" \"ada\"] 2.50 45\ndict(\"Ada\" => 36 \"Alan\" => 41)\n", "{}", r.stderr);
    let r = rythme(&["-e", "for t in [\"\\{}\" \"\\{\\\"age\\\": null}\" \"\\{\\\"age\\\": 7}\"] do\n  print(match get(unwrap(parse_json(t)) \"age\")\n    None | Some(None) -> 0\n    Some(age) -> age\n  end)\nend"]);
    assert_eq!(r.stdout, "0\n0\n7\n", "{}", r.stderr);
}

/// `rythme help essentials` shows each function of `builtins::ESSENTIALS`,
/// with an example, and only those (with `is_even` and `is_odd` as arguments).
#[test]
fn the_essentials_are_the_functions_of_their_topic() {
    let essentials = rythme::builtins::ESSENTIALS;
    assert!((25..=35).contains(&essentials.len()));
    for name in essentials {
        assert!(rythme::builtins::BUILTINS.iter().any(|b| b.name == *name), "{name} is not a built-in function");
        assert!(rythme::builtins::removed(name).is_none(), "{name}");
    }
    for lang in ["en", "fr", "es", "de", "pt", "zh", "it", "ja"] {
        let text = common::rythme_lang(lang, &["help", "essentials"]).stdout;
        let mut called = std::collections::BTreeSet::new();
        for line in text.lines().filter(|l| l.starts_with("  ")) {
            let code = line.split(" # ").next().unwrap_or(line);
            // `name(`, not inside a longer name (`input(` is no call of `put`).
            for b in rythme::builtins::BUILTINS {
                let call = format!("{}(", b.name);
                let called_here = code.match_indices(&call).any(|(at, _)| !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
                if called_here {
                    called.insert(b.name);
                }
            }
        }
        let wanted: std::collections::BTreeSet<&str> = essentials.iter().copied().collect();
        assert_eq!(called, wanted, "{lang}");
    }
    let r = common::rythme_lang("fr", &["help", "essentiel"]);
    assert!(r.stdout.starts_with("L'ESSENTIEL"), "{}", r.stdout);
}

#[test]
fn every_builtin_is_documented_in_both_languages() {
    for b in rythme::builtins::BUILTINS {
        assert!(!b.en.is_empty() && !b.fr.is_empty() && !b.example.is_empty(), "{}", b.name);
        assert!(b.sig.starts_with(b.name), "{}", b.name);
    }
}

#[test]
fn every_error_code_is_explained() {
    for code in rythme::help::CODES {
        let r = rythme(&["explain", code]);
        assert_eq!(r.code, 0, "{code}");
        assert!(r.stdout.starts_with(code), "{code}");
        let r = common::rythme_lang("fr", &["explain", code]);
        assert!(r.stdout.starts_with(code), "{code} (fr)");
    }
}

/// The mistakes shown by `rythme explain` still give the code they explain.
#[test]
fn the_mistakes_of_the_explanations_give_their_code() {
    let dir = std::env::temp_dir().join(format!("rythme-explain-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("wrong.ry");
    for (code, wrong) in [
        ("E001", "x = 1\nif x > 0 { print(x) }"),
        ("E001", "print((1 + 2)"),
        ("E002", "print(\"hello)"),
        ("E003", "print(lenght([1 2]))"),
        ("E003", "print(Zoe)"),
        ("E003", "MAX = 3"),
        ("E004", "fn add(a b) = a + b\nadd(1)"),
        ("E005", "print(\"3\" * 2)"),
        ("E005", "print(\"adult: \" + true)"),
        ("E006", "fn name(1) = \"one\"\nname(2)"),
        ("E007", "print([10 20][2])"),
        ("E009", "None()"),
        ("E010", "print({name: \"Ada\"}.nmae)"),
        ("E011", "score = 0\nfn hit()\n  score = score + 1\nend\nhit()"),
        ("E013", "unwrap(get([1] 5))"),
        ("E014", "fn add([]) = 0\nfn add([x ..rest]) = x + add(rest)\nprint(add(1..3000000))"),
        ("E015", "test \"a\" = assert_eq(parse_int(\"3\") 3)"),
        ("E016", "x = parse_int(\"3\")?"),
        ("E019", "x = 1\nsign = if x > 0 then \"positive\"\nprint(sign)"),
        ("E020", "for x in [1 2 3] do\n  print(x)"),
        ("E024", "price = 3\ntotal = price\n- 1\nprint(total)"),
        ("E026", "print(split_by(\"a\" \"*\"))"),
        ("E027", "total: Float = 0"),
        ("E028", "print \"hi\""),
        ("W001", "fn add_one(n)\n  n = n + 1\nend\nadd_one(1)"),
        ("W002", "type Light = Red | Orange | Green\nfn next(Red) = Green\nfn next(Green) = Orange"),
        ("W004", "name = \"Ada\"\nx = match name\n  [first ..] -> first\n  _ -> \"?\"\nend\nprint(x)"),
        ("W005", "fn size(xs) = xs.lenght()"),
        ("W006", "age = 3\nif age == \"3\" then print(1)"),
        ("W007", "test \"length\" = len([1 2])"),
        ("W008", "numbers = [1]\npush(numbers 4)\nprint(numbers)"),
        ("W009", "fn greeting() = \"hello\"\nprint(\"{greeting}\")"),
        ("W010", "fn f(age) = match age\n  0..18 -> 1\n  18..65 -> 2\n  _ -> 3\nend\nprint(f(1))"),
        ("W011", "fn show(xs) = print(xs)\nfn twice(show) = show * 2\nfn one() = show [1]"),
        ("W012", "x = 3\ny = x -1\nprint(y)"),
        ("W012", "a = 1\nb = 2\nc = 3\nprint(sum([a -b, c]))"),
        ("W013", "age = 2\nif age >= 18 then\n  print(1)\nelse\n  print(2)\n  print(3)"),
        // (Checked only: `f` is never called.)
        ("W014", "fn f() = run(\"ls | wc -l\")"),
    ] {
        std::fs::write(&file, format!("{wrong}\n")).unwrap();
        let r = rythme(&[file.to_str().unwrap()]);
        assert!(r.stderr.contains(&format!("[{code}]")), "{code}\n{wrong}\n{}", r.stderr);
        // Never a code without its page.
        assert!(rythme(&["explain", code]).stdout.starts_with(code));
    }
    let _ = std::fs::remove_dir_all(&dir);
    let page = rythme(&["explain", "E001"]).stdout;
    assert!(page.contains("the `end` of a block") && !page.contains("or `,`"), "{page}");
}

/// A help shows Rythme code without commas between the values.
#[test]
fn helps_show_code_without_commas() {
    for (code, new) in [
        ("print([1 2][5])", "`get(x 5)`"),
        ("dict([1 2])", "[key value] pairs"),
        ("add_days({year: 2023 month: 2 day: 29} 1)", "`{year: 2024 month: 2 day: 29}`"),
        ("print([1 2].foo())", "`foo(value ...)`"),
        ("print((1, 2))", "`{x: a y: b}`"),
        ("dict([[\"a\" => 1]])", "`dict([[key value] ...])`"),
    ] {
        let r = rythme(&["-e", code]);
        assert!(r.stderr.contains(new), "{code}: expected {new}\n{}", r.stderr);
    }
    // The examples of the help are the same in every language.
    for lang in ["en", "fr", "es", "de", "pt", "zh", "it", "ja"] {
        let r = common::rythme_lang(lang, &["help", "parse_date"]);
        assert!(r.stdout.contains("parse_date(\"2023-02-29\")   # Err(...)"), "{lang}: {}", r.stdout);
    }
}

#[test]
fn the_help_of_steps_and_of_the_interactive_mode() {
    let r = rythme(&["steps", "--help"]);
    assert!(r.stdout.contains("Without an expression, the steps of the whole file"), "{}", r.stdout);
    assert!(rythme(&["help", "repl"]).stdout.contains(":names "));
    assert!(common::rythme_lang("fr", &["help", "repl"]).stdout.contains(":noms "));
}

/// A recursion that never ends stops with E014, whatever it goes through:
/// the stack of the machine is never full.
#[test]
fn a_recursion_without_end_always_stops() {
    let programs = [
        "fn f(n) = 1 + f(n + 1)",
        "fn f(n a = 1) = 1 + f(n + 1)",
        "fn g(n) = f(n)\nfn f(n a = 1) = 1 + g(n + 1)",
        "fn f(n a = f(n)) = a",
        "fn g(n) = n > 0 and f(n)\nfn f(n) = [g(n)][0]",
        "fn f(n) = map([n] f)",
        "fn f(n a = 0) = fold([n] a f)",
        "fn f(n) = sort_by([n n] f)",
        "fn f(n) = {a: n f: f}.f(1) + 1",
        "fn f(n) = \"a{f(n)}\"",
        "fn f(n)\n  fn a(k) = 1 + b(k)\n  fn b(k c = a(k)) = c\n  a(n)\nend",
    ];
    std::thread::scope(|s| {
        for part in programs.chunks(3) {
            s.spawn(move || {
                for p in part {
                    let r = rythme(&["eval", &format!("{p}\nprint(f(1))")]);
                    assert!(r.stderr.contains("error[E014]: too many nested calls"), "{p}\n{}", r.stderr);
                }
            });
        }
    });
}

#[test]
fn every_error_code_used_in_the_sources_is_explained() {
    // The sources, folders included.
    let mut todo = common::sources();
    while let Some(path) = todo.pop() {
        if path.is_dir() {
            todo.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, _) in text.match_indices("(\"E0").chain(text.match_indices("(\"W0")) {
            let code = &text[i + 2..i + 6];
            assert!(rythme::help::CODES.contains(&code), "{code} has no explanation");
        }
    }
}

#[test]
fn check_command() {
    let dir = std::env::temp_dir().join(format!("rythme-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.ry");
    std::fs::write(&good, "fn f(x) = x\nprint(f(1))\n").unwrap();
    let bad = dir.join("bad.ry");
    std::fs::write(&bad, "print(f(1))\nprint(g(2))\n").unwrap();
    let r = rythme(&["check", good.to_str().unwrap()]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("no problems found"));
    assert!(!r.stdout.lines().any(|l| l.trim() == "1"), "check must not run the program");
    let r = rythme(&["check", bad.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert_eq!(r.stderr.matches("error[E003]").count(), 2, "all errors are reported at once:\n{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_command_reports_failures() {
    let dir = std::env::temp_dir().join(format!("rythme-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("t.ry");
    std::fs::write(&file, "test \"good\" = assert_eq(1 + 1 2)\ntest \"bad\" = assert_eq(1 + 1 3)\ntest \"false\" = 1 > 2\n").unwrap();
    let r = rythme(&["test", file.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("1 passed, 2 failed"), "{}", r.stdout);
    assert!(r.stderr.contains("expected: 3"), "{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn modules_and_missing_files() {
    let dir = std::env::temp_dir().join(format!("rythme-use-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lib.ry"), "fn triple(x) = x * 3\nprint(\"lib loaded\")\n").unwrap();
    std::fs::write(dir.join("main.ry"), "use \"lib.ry\"\nuse \"lib\"\nprint(triple(5))\n").unwrap();
    std::fs::write(dir.join("broken.ry"), "use \"lbi.ry\"\n").unwrap();
    std::fs::write(dir.join("a.ry"), "use \"b.ry\"\n").unwrap();
    std::fs::write(dir.join("b.ry"), "use \"a.ry\"\n").unwrap();
    let r = rythme(&[dir.join("main.ry").to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "lib loaded\n15\n", "a file runs only once");
    let r = rythme(&[dir.join("broken.ry").to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("E017") && r.stderr.contains("lib.ry"), "{}", r.stderr);
    let r = rythme(&[dir.join("a.ry").to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("E017"), "{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn script_arguments_and_unknown_commands() {
    let dir = std::env::temp_dir().join(format!("rythme-args-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("args.ry");
    std::fs::write(&file, "print(args())\n").unwrap();
    let r = rythme(&[file.to_str().unwrap(), "a", "b"]);
    assert_eq!(r.stdout, "[\"a\" \"b\"]\n");
    let r = rythme(&["chek", "x.ry"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("rythme check"), "{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn repl_keeps_definitions() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"fn sq(x) = x * x\nsq(12)\nx = 1\nx = 2\nfn f(n)\n  n + x\nend\nf(1)\n:names\n:quit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("144"), "{stdout}");
    assert!(stdout.contains("\n3\n"), "a multi-line definition and a redefinition work in the REPL: {stdout}");
    assert!(stdout.contains("f  sq  x"), "{stdout}");
}

#[test]
fn editor_grammar_knows_every_builtin() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("editors/vscode/syntaxes/rythme.tmLanguage.json");
    let grammar = std::fs::read_to_string(path).unwrap();
    for b in rythme::builtins::BUILTINS {
        assert!(
            grammar.contains(&format!("|{}|", b.name))
                || grammar.contains(&format!("({}|", b.name))
                || grammar.contains(&format!("|{})", b.name)),
            "{} is missing from the VS Code grammar",
            b.name
        );
    }
}

#[test]
fn tree_sitter_grammar_knows_every_keyword() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("editors");
    let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
    let grammar = read("tree-sitter-rythme/grammar.js");
    let line = grammar.lines().find(|l| l.starts_with("const KEYWORDS = [")).expect("KEYWORDS in grammar.js");
    let listed: Vec<&str> = line.split('\'').skip(1).step_by(2).collect();
    assert_eq!(listed, rythme::lexer::KEYWORDS, "the KEYWORDS of grammar.js");
    let queries =
        ["tree-sitter-rythme/queries/highlights.scm", "zed/languages/rythme/highlights.scm", "helix/queries/rythme/highlights.scm"];
    for q in queries {
        let text = read(q);
        for k in rythme::lexer::KEYWORDS.iter().filter(|k| !matches!(**k, "true" | "false")) {
            assert!(text.contains(&format!("\"{k}\"")), "`{k}` has no color in {q}");
        }
    }
}

/// A folder of its own for one test, removed first.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rythme-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn every_command_has_a_help_in_every_language() {
    for cmd in
        ["run", "profile", "check", "test", "fmt", "fix", "steps", "debug", "dap", "exercise", "learn", "help", "explain", "-e", "repl"]
    {
        for flag in ["--help", "-h"] {
            let r = rythme(&[cmd, flag]);
            assert_eq!(r.code, 0, "{cmd} {flag}: {}", r.stderr);
            assert!(r.stdout.starts_with(&format!("rythme {cmd}")), "{cmd} {flag}:\n{}", r.stdout);
            assert!(r.stdout.contains("--lang CODE"), "{cmd} {flag}:\n{}", r.stdout);
        }
    }
    for cmd in ["version", "completions", "man", "upgrade", "search", "info", "add", "update", "publish", "build", "new", "install"] {
        assert!(rythme(&[cmd, "--help"]).stdout.starts_with(&format!("rythme {cmd}")), "{cmd}");
    }
    let r = common::rythme_lang("fr", &["test", "--help"]);
    assert!(r.stdout.contains("lancer les tests d'un fichier ou d'un dossier"), "{}", r.stdout);
    let r = common::rythme_lang("zh", &["run", "--help"]);
    assert!(r.stdout.contains("运行程序"), "{}", r.stdout);
    let r = common::rythme_lang("it", &["run", "--help"]);
    assert!(r.stdout.contains("esegue un programma"), "{}", r.stdout);
    let r = common::rythme_lang("ja", &["run", "--help"]);
    assert!(r.stdout.contains("プログラムを実行する"), "{}", r.stdout);
    // Aliases in French, and options before the help.
    assert!(rythme(&["lancer", "--seed", "--help"]).stdout.starts_with("rythme run"));
    assert!(rythme(&["fmt", "--check", "--help"]).stdout.starts_with("rythme fmt"));
    // After the file, the words are the program's.
    let dir = scratch("help-after-file");
    let file = dir.join("args.ry");
    std::fs::write(&file, "print(args())\n").unwrap();
    let r = rythme(&["run", file.to_str().unwrap(), "--help"]);
    assert_eq!(r.stdout.trim(), "[\"--help\"]", "{}", r.stderr);
    let tested = dir.join("tested.ry");
    std::fs::write(&tested, "test \"its arguments\" = assert_eq(args(), [\"--help\"])\n").unwrap();
    let r = rythme(&["test", tested.to_str().unwrap(), "--", "--help"]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(!r.stdout.starts_with("rythme test"), "{}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
    // `rythme help` names the tools, and `rythme help CMD` shows the usage of a command.
    assert!(rythme(&["help", "--all"]).stdout.contains("rythme completions SHELL"));
    assert!(rythme(&["help", "check"]).stdout.starts_with("rythme check"));
    assert!(rythme(&["help", "upgrade"]).stdout.starts_with("rythme upgrade"));
    assert!(rythme(&["help", "build"]).stdout.starts_with("rythme build"));
    assert!(rythme(&["help", "--all"]).stdout.contains("rythme build FILE.ry"));
}

#[test]
fn programs_from_the_standard_input_and_folders_to_check() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let run = |args: &[&str], input: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(args)
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        (String::from_utf8_lossy(&out.stdout).into_owned(), out.status.code())
    };
    assert_eq!(run(&["run", "-", "a", "b"], "print(1 + 1 args())\n"), ("2 [\"a\" \"b\"]\n".into(), Some(0)));
    assert_eq!(run(&["-"], "print(\"stdin\")\n"), ("stdin\n".into(), Some(0)));
    assert_eq!(run(&["run", "--seed", "3", "-"], "print(random(1 1000) == random(1 1000))\n").1, Some(0));
    assert_eq!(run(&["run", "-"], "print(nope)\n").1, Some(1));
    // With --format json too: one document, the output kept in it.
    let (doc, code) = run(&["run", "--format", "json", "-", "a"], "print(args())\n");
    assert_eq!(code, Some(0));
    assert!(doc.contains("\"ok\":true") && doc.contains("\"stdout\":\"[\\\"a\\\"]\\n\""), "{doc}");
    let (doc, code) = run(&["run", "--format", "json", "-"], "print(nope)\n");
    assert_eq!(code, Some(1));
    assert!(doc.contains("\"ok\":false") && doc.contains("\"file\":\"<stdin>\""), "{doc}");

    let dir = scratch("check-folder");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("good.ry"), "print(1)\n").unwrap();
    std::fs::write(dir.join("sub/bad.ry"), "print(nope)\n").unwrap();
    let r = rythme(&["check", dir.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("good.ry: no problems found") && r.stdout.contains("bad.ry: 1 error(s)"), "{}", r.stdout);
    std::fs::remove_file(dir.join("sub/bad.ry")).unwrap();
    assert_eq!(rythme(&["check", dir.to_str().unwrap()]).code, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn version_upgrade_completions_and_manual_page() {
    assert_eq!(rythme(&["--version"]).stdout, format!("rythme {}\n", rythme::VERSION));
    let r = rythme(&["version", "--verbose"]);
    assert!(r.stdout.starts_with(&format!("rythme {}\n", rythme::VERSION)), "{}", r.stdout);
    assert!(r.stdout.contains(&format!("built-in functions: {}", rythme::builtins::BUILTINS.len())), "{}", r.stdout);
    assert!(r.stdout.contains("JSON output (--format json): version 1"), "{}", r.stdout);
    assert_eq!(rythme(&["version", "--bogus"]).code, 2);
    let r = rythme(&["upgrade"]);
    let install = if cfg!(windows) { "r2.dev/install.ps1 | iex" } else { "r2.dev/install.sh | sh" };
    assert!(r.stdout.contains("To install the latest version") && r.stdout.contains(install), "{}", r.stdout);
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let r = rythme(&["completions", shell]);
        assert_eq!(r.code, 0, "{shell}");
        for name in ["check", "completions", "lang"] {
            assert!(r.stdout.contains(name), "{shell}: {name}");
        }
    }
    assert_eq!(rythme(&["completions"]).code, 2);
    assert_eq!(rythme(&["completions", "tcsh"]).code, 2);
    // The bash script is valid bash, when bash is there to say so. Not on
    // Windows: `bash` there may be the stub of WSL, which fails without a
    // Linux installed, whatever the script.
    let bash = if cfg!(windows) {
        Err(std::io::ErrorKind::Unsupported.into())
    } else {
        std::process::Command::new("bash").args(["-n", "-c", &rythme(&["completions", "bash"]).stdout]).output()
    };
    if let Ok(out) = bash {
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let r = rythme(&["man"]);
    assert!(r.stdout.starts_with(".TH RYTHME 1"), "{}", r.stdout);
    for part in [".SH NAME", ".SH COMMANDS", ".SH EXIT STATUS", "rythme check"] {
        assert!(r.stdout.contains(part), "{part}");
    }
    assert!(common::rythme_lang("fr", &["man"]).stdout.contains(".SH COMMANDES"));
}

#[test]
fn lang_and_no_color_are_accepted_after_the_command() {
    let first = |args: &[&str]| {
        let r = rythme(args);
        (r.stdout + &r.stderr).lines().next().unwrap_or_default().to_string()
    };
    assert_eq!(first(&["help", "start", "--lang", "fr"]), "RYTHME EN UNE MINUTE");
    assert_eq!(first(&["help", "--lang=fr", "start"]), "RYTHME EN UNE MINUTE");
    assert_eq!(first(&["help", "--lang", "fr"]), first(&["--lang", "fr", "help"]));
    assert_eq!(first(&["explain", "--no-color", "E003", "--lang", "fr"]), "E003 — Nom inconnu");
    assert_eq!(first(&["check", "nofile.ry", "--lang", "fr"]), "erreur[E017]: fichier `nofile.ry` introuvable");
    assert_eq!(first(&["run", "--seed", "1", "--lang", "fr", "nofile.ry"]), "erreur[E017]: fichier `nofile.ry` introuvable");
    assert_eq!(first(&["-e", "--lang", "fr", "nope"]), "erreur[E003]: nom inconnu `nope`");
    assert!(first(&["help", "--lang", "xx"]).starts_with("unknown language `xx`: write `--lang` and one of en, fr"));
    assert!(first(&["help", "--lang"]).starts_with("`--lang` needs a language"));
    // The words of a program stay its own.
    let dir = scratch("lang-after");
    let file = dir.join("args.ry");
    std::fs::write(&file, "print(args())\ntest \"its arguments\" = assert_eq(args() [\"--lang\" \"fr\"])\n").unwrap();
    let file = file.to_str().unwrap();
    assert_eq!(first(&[file, "--lang", "fr"]), "[\"--lang\" \"fr\"]");
    assert_eq!(first(&["run", file, "--lang", "fr", "--no-color"]), "[\"--lang\" \"fr\" \"--no-color\"]");
    assert_eq!(first(&["-e", "print(args())", "--lang", "fr"]), "[\"--lang\" \"fr\"]");
    let r = rythme(&["test", file, "--", "--lang", "fr"]);
    assert!(r.code == 0 && r.stdout.contains("1 passed, 0 failed"), "{}{}", r.stdout, r.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn init_leads_to_new_and_build_says_what_is_inside() {
    let r = rythme(&["init"]);
    assert_eq!((r.code, r.stderr.lines().nth(1)), (2, Some("did you mean `rythme new`?")));
    assert_eq!(rythme(&["inof"]).stderr.lines().nth(1), Some("did you mean `rythme info`?"));
    let r = rythme(&["build", "--help"]);
    assert!(r.stdout.contains("\n  Only the Rythme files (`use`) are inside. The files that the program reads\n"), "{}", r.stdout);
}

/// The interactive mode in the folder `dir`: each step is a line to type, or
/// a file to write first (`Err`). Gives everything it printed.
fn session(dir: &std::path::Path, lang: &str, steps: &[Result<&str, (&str, &str)>]) -> String {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .current_dir(dir)
        .env("RYTHME_LANG", lang)
        .env("NO_COLOR", "1")
        .env("HOME", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines().map(|l| l.unwrap());
    let mut out = String::new();
    for step in steps {
        match step {
            Err((file, text)) => std::fs::write(dir.join(file), text).unwrap(),
            Ok(line) => {
                // `:lang` answers on one line: what came before it was printed by the step.
                input.write_all(format!("{line}\n:lang {lang}\n").as_bytes()).unwrap();
                input.flush().unwrap();
                for l in lines.by_ref().take_while(|l| !l.starts_with("Messages are now") && !l.starts_with("Les messages sont")) {
                    out.push_str(&l);
                    out.push('\n');
                }
            }
        }
    }
    drop(input);
    child.wait().unwrap();
    out.split_once('\n').map(|(_, rest)| rest.to_string()).unwrap_or_default()
}

#[test]
fn a_use_typed_again_reads_a_changed_file_again() {
    let dir = scratch("use-again");
    let out = session(
        &dir,
        "en",
        &[
            Err(("geo.ry", "fn area(w h) = w * h\n")),
            Ok("use geo"),
            Ok("geo.area(2 3)"),
            Err(("geo.ry", "print(\"geo runs\")\nfn area(w h) = w * h * 100\nfn vol(x) = x\n")),
            Ok("use geo"),
            Ok("[geo.area(2 3) geo.vol(1)]"),
            // Not changed: it does not run again.
            Ok("use geo"),
            // An error: the version before is kept.
            Err(("geo.ry", "fn area(w h) = w *\n")),
            Ok("use geo"),
            Ok("geo.area(2 3)"),
            Err(("geo.ry", "fn area(w h) = 7\n")),
            Ok("use geo"),
            Ok("geo.area(2 3)"),
        ],
    );
    assert_eq!(out, "6\n(read again after a change: geo.ry)\ngeo runs\n[600 1]\n600\n(read again after a change: geo.ry)\n7\n");
    // A file used by the file used, and another one that uses it too.
    let out = session(
        &dir,
        "fr",
        &[
            Err(("base.ry", "fn k() = 1\n")),
            Err(("a.ry", "use base\nfn f() = base.k()\n")),
            Err(("b.ry", "use base\nfn f() = base.k() * 10\n")),
            Ok("use a"),
            Ok("use b"),
            Err(("base.ry", "fn k() = 2\n")),
            Ok("use a"),
            Ok("[a.f() b.f()]"),
            Err(("a.ry", "fn f() = 7\n")),
            Ok("use a"),
            Ok("use b"),
            Ok("[a.f() b.f()]"),
        ],
    );
    assert_eq!(out, "(relu après un changement : a.ry, base.ry)\n[2 20]\n(relu après un changement : a.ry)\n[7 20]\n");
    // The new version stops while it runs: the version before is kept, and
    // the error comes back until the file is corrected.
    let first = "x = 1\ny = 1\ntype T = A(v)\nfn a() = 1\n";
    let out = session(
        &dir,
        "en",
        &[
            Err(("stop.ry", first)),
            Ok("use stop"),
            Ok("mine = [1 2]"),
            Err(("stop.ry", "x = 2\nz = [1][5]\ny = 2\nfn a() = 2\n")),
            Ok("use stop"),
            Ok("[stop.x stop.y stop.a() stop.A(4).v mine]"),
            Ok("use stop"),
            Ok("[stop.x stop.y stop.a()]"),
            Err(("stop.ry", "x = 3\ny = 3\nfn a() = 3\n")),
            Ok("use stop"),
            Ok("[stop.x stop.y stop.a()]"),
            // The input after the `use` stops: the new version stays.
            Err(("stop.ry", "x = 4\n")),
            Ok("use stop\n[1][5]"),
            Ok("stop.x"),
        ],
    );
    let (again, kept) = ("(read again after a change: stop.ry)\n", "(the old version is kept: stop.ry)\n");
    assert_eq!(out, format!("{again}{kept}[1 1 1 4 [1 2]]\n{again}{kept}[1 1 1]\n{again}[3 3 3]\n{again}4\n"));
    // `:load` again replaces the only function of a file, without adding a definition to it.
    let out = session(
        &dir,
        "en",
        &[Err(("one.ry", "fn g(x) = 1\n")), Ok(":load one"), Err(("one.ry", "fn g(x) = 2\n")), Ok(":load one"), Ok("g(0)")],
    );
    assert_eq!(out, "one.ry loaded\none.ry loaded\n2\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn commands_of_the_terminal_typed_in_the_interactive_mode() {
    let dir = scratch("already-in");
    let out = session(
        &dir,
        "en",
        &[
            Ok("rythme hello.ry"),
            Ok("rythme run hello.ry"),
            Ok("rythme explain E003"),
            Ok("rythme check hello.ry"),
            Ok("rythme"),
            // A name `rythme` is a name like another.
            Ok("rythme = 3"),
            Ok("rythme"),
        ],
    );
    let lines: Vec<&str> = out.lines().map(|l| l.strip_prefix("you are already in Rythme: type ").unwrap_or(l)).collect();
    let back = "or :quit to go back to the terminal";
    let expected = [
        format!(":load hello.ry, {back}"),
        format!(":load hello.ry, {back}"),
        format!(":explain E003, {back}"),
        ":quit to go back to the terminal, then `rythme check hello.ry`".into(),
        format!("some code, {back}"),
        "3".into(),
    ];
    assert_eq!(lines, expected);
    let out = session(&dir, "fr", &[Ok("rythme bonjour.ry")]);
    assert_eq!(out, "vous êtes déjà dans Rythme : tapez :load bonjour.ry, ou :quit pour revenir au terminal\n");
    let _ = std::fs::remove_dir_all(&dir);
}
