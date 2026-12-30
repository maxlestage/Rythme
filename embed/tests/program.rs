//! `Program`: what the C functions, Java and Swift all go through.

use rythme_embed::{Options, Program};

fn open(source: &str, options: &str) -> Program {
    let (program, answer) = Program::open(source, Options::read(options).unwrap());
    program.unwrap_or_else(|| panic!("{answer}"))
}

fn refused(source: &str) -> String {
    let (program, answer) = Program::open(source, Options::default());
    assert!(program.is_none(), "{answer}");
    answer
}

const EN: &str = r#"{"language": "en"}"#;

#[test]
fn values_go_and_come_back_as_json() {
    let p = open("fn same(x) = x\nfn two(a b = 5) = [a b]\nfn none() = ()\ntype T = A | B(x)\nfn made(n) = if n == 0 then A else B(n)", EN);
    for value in [r#"{"a": [1, 2.5, "é😀\n", true, null], "b": {}}"#, "123456789012345678901234567890", "[]", "-0.5"] {
        assert_eq!(p.call("same", &format!("[{value}]")), format!(r#"{{"value":{value},"output":""}}"#));
    }
    assert_eq!(p.call("two", "[1]"), r#"{"value":[1, 5],"output":""}"#);
    assert!(p.call("two", "[]").contains(r#""code":"E004""#), "{}", p.call("two", "[]"));
    assert!(p.call("two", "{}").contains("must be a JSON array"));
    assert!(p.call("two", "[1").contains("must be a JSON array: "));
    assert!(p.call("three", "").contains("no function `three`"));
    let p = open("fn half(n) = if n % 2 == 0 then Ok(n / 2) else Err(\"{n} is odd\")\ntype T = A | B(x)\nfn made(n) = if n == 0 then A else B(n)\nfn none() = ()\nfn two(a b) = [a b]", EN);
    assert_eq!(p.call("half", "[4]"), r#"{"value":2.0,"output":""}"#);
    assert_eq!(p.call("half", "[3]"), r#"{"output":"","error":{"code":null,"message":"3 is odd","text":"error: 3 is odd\n"}}"#);
    // What JSON cannot say is an error, and the program goes on.
    println!("{}\n{}\n{}", p.call("none", ""), p.call("made", "[0]"), p.call("made", "[1]"));
    assert_eq!(p.call("two", "[1, 2]"), r#"{"value":[1, 2],"output":""}"#);
}

#[test]
fn the_output_and_the_errors_are_in_the_answers() {
    let (p, first) = Program::open("print(\"a\" 1)\nfn f(x) = print(x)\nfn g(x) = [1][x]", Options::read(EN).unwrap());
    assert_eq!(first, r#"{"output":"a 1\n","warnings":[]}"#);
    let p = p.unwrap();
    assert_eq!(p.call("f", "[[1, \"b\"]]"), r#"{"value":null,"output":"[1 \"b\"]\n"}"#);
    let error = p.call("g", "[4]");
    assert!(error.contains(r#""code":"E007""#) && error.contains(r#""line":3,"column":15"#), "{error}");
    assert_eq!(p.call("g", "[0]"), r#"{"value":1,"output":""}"#);

    assert!(refused("print(1 +\n").contains(r#""code":"E001""#));
    let stopped = refused("print(1)\nprint([1][3])\nprint(2)");
    assert!(stopped.contains(r#""output":"1\n""#) && stopped.contains("E007"), "{stopped}");
    let (_, warned) = Program::open("fn f(x)\n  y = 1\n  2\nend", Options::read(EN).unwrap());
    assert!(warned.contains(r#""warnings":[{"code":"W001""#), "{warned}");
}

#[test]
fn a_program_cannot_block_nor_stop_the_application() {
    let p = open(
        "fn turn(n) = turn(n + 1)\nfn deep(n) = 1 + deep(n + 1)\nfn stop() = exit(3)\nfn ok() = 1\nfn ask_it() = input()",
        r#"{"calls": 100000, "language": "en"}"#,
    );
    assert!(p.call("turn", "[0]").contains("error"));
    assert_eq!(p.call("ok", ""), r#"{"value":1,"output":""}"#);
    assert!(p.call("deep", "[0]").contains("E014"), "{}", p.call("deep", "[0]"));
    assert!(p.call("stop", "").contains("E021"));
    assert!(p.call("ask_it", "").contains("error"));
    assert_eq!(p.call("ok", ""), r#"{"value":1,"output":""}"#);
}

#[test]
fn files_only_when_the_application_says_so() {
    let source = "fn f(path) = is_ok(read_file(path))";
    let here = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let ask = format!("[{here:?}]");
    assert!(open(source, EN).call("f", &ask).contains("false"));
    assert_eq!(open(source, r#"{"files": true}"#).call("f", &ask), r#"{"value":true,"output":""}"#);
    let folder = std::env::temp_dir().join(format!("rythme-embed-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("other.ry"), "fn double(x) = x * 2\n").unwrap();
    let options = format!("{{\"folder\": {:?}, \"name\": \"app.ry\"}}", folder.to_str().unwrap());
    assert_eq!(open("use \"other.ry\"\nfn f(x) = double(x)", &options).call("f", "[4]"), r#"{"value":8,"output":""}"#);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn tasks_and_draws() {
    let source = "async fn slow(n) = sum(1..n)\nfn all(n) = await_all(map(1..n slow))\nasync fn twice(n) = slow(n)\nfn draw() = random()\nstart = 7\nasync fn far(n) = n + start";
    let p = open(source, EN);
    assert_eq!(p.call("slow", "[10]"), r#"{"value":55,"output":""}"#);
    assert_eq!(p.call("all", "[4]"), r#"{"value":[1, 3, 6, 10],"output":""}"#);
    assert_eq!(p.call("far", "[1]"), r#"{"value":8,"output":""}"#);
    // A task has the limits of its program, and what it prints is in the answer.
    let source = "async fn say(n)\n  print(n)\n  n\nend\nfn both() = await_all([say(1) say(2)])\nasync fn stop() = exit(3)\nasync fn turn(n) = turn_on(n)\nfn turn_on(n) = turn_on(n + 1)\nasync fn read(p) = is_ok(read_file(p))";
    let q = open(source, r#"{"language": "en", "calls": 100000}"#);
    // (Two tasks at the same time: either may print first.)
    let both = q.call("both", "");
    let answer = |output: &str| format!(r#"{{"value":[1, 2],"output":"{output}"}}"#);
    assert!([answer(r"1\n2\n"), answer(r"2\n1\n")].contains(&both), "{both}");
    assert!(q.call("stop", "").contains("E021"));
    assert!(q.call("turn", "[0]").contains("made more calls than allowed"), "{}", q.call("turn", "[0]"));
    assert_eq!(q.call("read", "[\"Cargo.toml\"]"), r#"{"value":false,"output":""}"#);

    let seeded = |_| open(source, r#"{"seed": 5}"#).call("draw", "");
    assert_eq!(seeded(0), seeded(1));
}

#[test]
fn many_programs_and_many_threads() {
    let p = open("fn add(a b) = a + b\nfn name() = \"first\"", EN);
    let q = open("fn name() = \"second\"", r#"{"language": "en"}"#);
    std::thread::scope(|s| {
        for t in 0..8 {
            let (p, q) = (&p, &q);
            s.spawn(move || {
                for i in 0..200 {
                    assert_eq!(p.call("add", &format!("[{t}, {i}]")), format!(r#"{{"value":{},"output":""}}"#, t + i));
                    assert_eq!(q.call("name", ""), r#"{"value":"second","output":""}"#);
                }
            });
        }
    });
    for _ in 0..100 {
        drop(open("x = 1", EN));
    }
}

#[test]
fn wrong_options_are_said() {
    for (options, why) in [
        ("[]", "must be a JSON object"),
        ("{", ""),
        (r#"{"colour": 1}"#, "no option `colour`"),
        (r#"{"language": "xx"}"#, "no language `xx`"),
        (r#"{"calls": -1}"#, "`calls` must be a whole number"),
        (r#"{"files": 1}"#, "`files` must be true or false"),
        (r#"{"name": 1}"#, "`name` must be a text"),
    ] {
        let said = Options::read(options).err().unwrap_or_else(|| panic!("{options}"));
        assert!(said.contains(why), "{said}");
    }
    assert!(Options::read(r#"{"name": null, "seed": 3}"#).is_ok());
}

/// The program of docs/embed.md and docs/embed.fr.md, and what the application has no use for.
#[test]
fn what_the_documentation_says() {
    for (doc, f, a, b, code) in [("embed.md", "price", "price", "count", "SUMMER"), ("embed.fr.md", "prix", "prix", "nombre", "ETE")] {
        let text = std::fs::read_to_string(format!("{}/../docs/{doc}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let source = text.split("```rythme\n").nth(1).unwrap().split("```").next().unwrap();
        let p = open(source, EN);
        let ask = format!("[[{{\"{a}\": 3, \"{b}\": 2}}, {{\"{a}\": 4, \"{b}\": 1}}], \"{code}\"]");
        assert_eq!(p.call(f, &ask), r#"{"value":9.0,"output":""}"#);
    }
    let source = "fn a() = input()\nfn b() = play({width: 9 height: 9} 0 (fn(s e) = s) (fn(s) = []))\nfn c() = unwrap(http_get(\"https://example.com\"))\nx = [1]\nfn d() = x";
    let p = open(source, EN);
    for f in ["a", "b", "c"] {
        println!("{f}: {}", p.call(f, ""));
    }
    assert_eq!(p.call("d", ""), r#"{"value":[1],"output":""}"#);
}
