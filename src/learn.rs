//! `rythme learn`: the course, one small idea at a time. Each lesson shows a
//! few lines of code, then asks for a few more, which it runs and corrects at
//! once. Without a terminal, every lesson is printed with its answer.

use std::io::{BufRead, IsTerminal, Write};

use crate::ast::{ExprKind, Item, Stmt};
use crate::driver::Driver;
use crate::interp::Mode;
use crate::io;
use crate::lang::pick;

/// One lesson. Its texts, and the names in its code, are in the language of
/// the messages.
pub struct Lesson {
    pub title: String,
    pub text: String,
    /// What it shows, with what each program prints after `#`.
    pub example: &'static str,
    /// Code written before what is typed: names to use.
    pub given: &'static str,
    pub task: String,
    /// What the answer prints; empty: anything.
    pub prints: &'static str,
    pub answer: &'static str,
}

pub fn lessons() -> Vec<Lesson> {
    let lesson = |title, text, example, given, task, prints, answer| Lesson { title, text, example, given, task, prints, answer };
    vec![
        lesson(
            t!("Show something", "Afficher"),
            t!("`print` shows a value. A text goes between quotes.", "`print` affiche une valeur. Un texte se met entre guillemets."),
            pick("print(\"Hello\")            # Hello", "print(\"Bonjour\")          # Bonjour"),
            "",
            t!("show your first name", "affichez votre prénom"),
            "",
            "print(\"Ada\")",
        ),
        lesson(
            t!("Calculate", "Calculer"),
            t!("The signs are `+`, `-`, `*` (times) and `/` (divided by).", "Les signes sont `+`, `-`, `*` (fois) et `/` (divisé par)."),
            "print(2 + 3)              # 5\nprint(10 / 4)             # 2.5",
            "",
            t!("show 12 times 12", "affichez 12 fois 12"),
            "144",
            "print(12 * 12)",
        ),
        lesson(
            t!("Give a name", "Donner un nom"),
            t!("`=` gives a name to a value. The name is then used in its place.", "`=` donne un nom à une valeur. Le nom s'utilise ensuite à sa place."),
            "age = 20\nprint(age + 1)            # 21",
            pick("price = 5", "prix = 5"),
            t!("show 3 times `price`", "affichez 3 fois `prix`"),
            "15",
            pick("print(price * 3)", "print(prix * 3)"),
        ),
        lesson(
            t!("Change a value", "Changer une valeur"),
            t!(
                "`=` again gives the name a new value. `+=` adds to it, `-=` takes away from it.",
                "`=` à nouveau donne au nom une nouvelle valeur. `+=` lui ajoute, `-=` lui enlève."
            ),
            "score = 10\nscore = score + 5\nscore += 1\nprint(score)              # 16",
            pick("lives = 3", "vies = 3"),
            t!("take 1 away from `lives`, then show it", "enlevez 1 à `vies`, puis affichez-le"),
            "2",
            pick("lives -= 1\nprint(lives)", "vies -= 1\nprint(vies)"),
        ),
        lesson(
            t!("Join texts", "Assembler des textes"),
            t!(
                "`+` joins a text with another text or a number. Inside a text, braces insert a value.",
                "`+` assemble un texte avec un autre texte ou un nombre. Dans un texte, des accolades insèrent une valeur."
            ),
            pick("age = 20\nprint(\"Age: \" + age)       # Age: 20\nprint(\"Age: {age}\")        # Age: 20\nprint(\"Total: {2 + 3}\")    # Total: 5", "age = 20\nprint(\"Âge : \" + age)      # Âge : 20\nprint(\"Âge : {age}\")       # Âge : 20\nprint(\"Total : {2 + 3}\")   # Total : 5"),
            pick("name = \"Ada\"", "nom = \"Ada\""),
            t!("with `name`, show `Hello Ada!`", "avec `nom`, affichez `Bonjour Ada !`"),
            pick("Hello Ada!", "Bonjour Ada !"),
            pick("print(\"Hello {name}!\")", "print(\"Bonjour {nom} !\")"),
        ),
        lesson(
            t!("Choose", "Choisir"),
            t!(
                "`if` does something only when a condition is true, and `else` says what to do otherwise. On several lines, close it with `end`.",
                "`if` ne fait quelque chose que si une condition est vraie, et `else` dit quoi faire sinon. Sur plusieurs lignes, fermez-le avec `end`."
            ),
            pick("age = 20\nif age >= 18 then print(\"adult\")     # adult\n\nif age >= 65 then\n  print(\"senior\")\nelse\n  print(\"not yet\")                   # not yet\nend", "age = 20\nif age >= 18 then print(\"majeur\")    # majeur\n\nif age >= 65 then\n  print(\"senior\")\nelse\n  print(\"pas encore\")                # pas encore\nend"),
            "n = 7",
            t!("show `big` if `n` is greater than 5, and `small` otherwise", "affichez `grand` si `n` est plus grand que 5, et `petit` sinon"),
            pick("big", "grand"),
            pick("if n > 5 then print(\"big\") else print(\"small\")", "if n > 5 then print(\"grand\") else print(\"petit\")"),
        ),
        lesson(
            t!("Make a list", "Faire une liste"),
            t!(
                "A list goes between brackets, with spaces between its values. After a value, a dot gives it to a function.",
                "Une liste se met entre crochets, avec des espaces entre ses valeurs. Après une valeur, un point la donne à une fonction."
            ),
            "xs = [3 1 2]\nprint(xs.len)             # 3\nprint(xs.sort)            # [1 2 3]",
            pick("marks = [12 8 15]", "notes = [12 8 15]"),
            t!("show the sum of `marks` (the function is called `sum`)", "affichez la somme de `notes` (la fonction s'appelle `sum`)"),
            "35",
            pick("print(marks.sum)", "print(notes.sum)"),
        ),
        lesson(
            t!("Repeat", "Répéter"),
            t!(
                "`for` does the same thing for each value of a list. `1..3` is the list `[1 2 3]`. On several lines, close it with `end`.",
                "`for` fait la même chose pour chaque valeur d'une liste. `1..3` est la liste `[1 2 3]`. Sur plusieurs lignes, fermez-le avec `end`."
            ),
            pick("for x in [1 2] do print(x * 10)     # 10, then 20\n\ntotal = 0\nfor x in [1 2 3] do\n  total += x\nend\nprint(total)                        # 6", "for x in [1 2] do print(x * 10)     # 10, puis 20\n\ntotal = 0\nfor x in [1 2 3] do\n  total += x\nend\nprint(total)                        # 6"),
            "",
            t!("show the numbers from 1 to 5, one per line", "affichez les nombres de 1 à 5, un par ligne"),
            "1\n2\n3\n4\n5",
            "for x in 1..5 do print(x)",
        ),
        lesson(
            t!("Repeat while", "Répéter tant que"),
            t!(
                "`while` repeats as long as a condition is true. Something must change in the loop, or it never stops. `break` leaves the loop at once.",
                "`while` répète tant qu'une condition est vraie. Quelque chose doit changer dans la boucle, sinon elle ne s'arrête jamais. `break` quitte la boucle aussitôt."
            ),
            pick("n = 3\nwhile n > 0 do\n  print(n)                # 3, then 2, then 1\n  n -= 1\nend\n\nwhile true do\n  n += 1\n  if n * n > 50 then break\nend\nprint(n)                  # 8", "n = 3\nwhile n > 0 do\n  print(n)                # 3, puis 2, puis 1\n  n -= 1\nend\n\nwhile true do\n  n += 1\n  if n * n > 50 then break\nend\nprint(n)                  # 8"),
            "n = 1",
            t!("double `n` while it is less than 100, then show it", "doublez `n` tant qu'il est plus petit que 100, puis affichez-le"),
            "128",
            "while n < 100 do n *= 2\nprint(n)",
        ),
        lesson(
            t!("Write a function", "Écrire une fonction"),
            t!("`fn` gives a name to a calculation, to use it again. Between its parentheses, `n = 2` is the value of `n` for the calls that leave it out.", "`fn` donne un nom à un calcul, pour le réutiliser. Entre ses parenthèses, `n = 2` est la valeur de `n` pour les appels qui ne le donnent pas."),
            pick("fn double(x) = x * 2\nprint(double(4))          # 8\n\nfn times(x n = 2) = x * n\nprint(times(4))           # 8\nprint(times(4 10))        # 40", "fn double(x) = x * 2\nprint(double(4))          # 8\n\nfn fois(x n = 2) = x * n\nprint(fois(4))            # 8\nprint(fois(4 10))         # 40"),
            "",
            t!("write a function `triple`, and show `triple(7)`", "écrivez une fonction `triple`, et affichez `triple(7)`"),
            "21",
            "fn triple(x) = x * 3\nprint(triple(7))",
        ),
        lesson(
            t!("Change a whole list", "Changer toute une liste"),
            t!(
                "`map` makes a new list by giving each value to a function; `filter` keeps some of the values.",
                "`map` fait une nouvelle liste en donnant chaque valeur à une fonction ; `filter` garde certaines des valeurs."
            ),
            "xs = [1 2 3 4]\nprint(xs.map(fn(x) = x * 2))        # [2 4 6 8]\nprint(xs.filter(fn(x) = x > 2))     # [3 4]",
            "xs = [1 2 3 4]",
            t!("show the list of `xs` with 10 added to each value", "affichez la liste `xs` avec 10 ajouté à chaque valeur"),
            "[11 12 13 14]",
            "print(xs.map(fn(x) = x + 10))",
        ),
        lesson(
            t!("Describe a thing", "Décrire une chose"),
            t!("A record holds values with a name. A dot reads one of them, or gives it a new value.", "Un enregistrement contient des valeurs qui ont un nom. Un point lit l'une d'elles, ou lui en donne une nouvelle."),
            pick("ada = {name: \"Ada\" age: 36}\nada.age += 1\nprint(ada.age)            # 37", "ada = {nom: \"Ada\" age: 36}\nada.age += 1\nprint(ada.age)            # 37"),
            pick("game = {lives: 3 score: 10}", "jeu = {vies: 3 score: 10}"),
            t!("add 5 to the score of `game`, then show it", "ajoutez 5 au score de `jeu`, puis affichez-le"),
            "15",
            pick("game.score += 5\nprint(game.score)", "jeu.score += 5\nprint(jeu.score)"),
        ),
        lesson(
            t!("When there is nothing", "Quand il n'y a rien"),
            t!(
                "The first value of an empty list does not exist: `first` gives `None`, or `Some(value)`. `unwrap_or` takes the value inside, or another one.",
                "La première valeur d'une liste vide n'existe pas : `first` donne `None`, ou `Some(valeur)`. `unwrap_or` prend la valeur qui est dedans, ou une autre."
            ),
            "print([5 6].first)                  # Some(5)\nprint([5 6].first.unwrap_or(0))     # 5",
            "xs = []",
            t!("show the first value of `xs`, or 0 if there is none", "affichez la première valeur de `xs`, ou 0 s'il n'y en a pas"),
            "0",
            "print(xs.first.unwrap_or(0))",
        ),
        lesson(
            t!("All together", "Tout ensemble"),
            t!("You know enough to write a real program.", "Vous en savez assez pour écrire un vrai programme."),
            pick("people = [{name: \"Ada\" age: 36} {name: \"Tom\" age: 9}]\nfor p in people do\n  if p.age < 18 then print(p.name)  # Tom\nend", "gens = [{nom: \"Ada\" age: 36} {nom: \"Tom\" age: 9}]\nfor p in gens do\n  if p.age < 18 then print(p.nom)   # Tom\nend"),
            pick("people = [{name: \"Ada\" age: 36} {name: \"Tom\" age: 9} {name: \"Zoe\" age: 41}]", "gens = [{nom: \"Ada\" age: 36} {nom: \"Tom\" age: 9} {nom: \"Zoé\" age: 41}]"),
            t!("show the name of each person older than 30, one per line", "affichez le nom de chaque personne de plus de 30 ans, un par ligne"),
            pick("Ada\nZoe", "Ada\nZoé"),
            pick("for p in people do\n  if p.age > 30 then print(p.name)\nend", "for p in gens do\n  if p.age > 30 then print(p.nom)\nend"),
        ),
    ]
}

/// `rythme learn`, or `rythme learn 5` to start at a lesson.
pub fn learn(first: usize) {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        play(&mut stdin.lock(), first);
        return;
    }
    let all = lessons();
    for (i, l) in all.iter().enumerate().skip(first.saturating_sub(1)) {
        show(l, i + 1, all.len());
        io::out_line(&format!("\n{}\n", indent(l.answer)));
    }
    what_next();
}

fn indent(code: &str) -> String {
    code.lines().map(|l| if l.is_empty() { String::new() } else { format!("  {l}") }).collect::<Vec<_>>().join("\n")
}

fn show(l: &Lesson, n: usize, of: usize) {
    io::out_line(&format!("── {n}/{of} · {} ──\n\n{}\n\n{}\n", l.title, wrap(&l.text), indent(l.example)));
    if !l.given.is_empty() {
        io::out_line(&format!("{}\n\n{}\n", t!("This is already written:", "Ceci est déjà écrit :"), indent(l.given)));
    }
    io::out_line(&wrap(&t!("Your turn: {}.", "À vous : {}.", l.task)));
}

/// The text on lines of at most 76 columns. A piece of code between two `
/// stays on one line.
pub fn wrap(text: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    let mut in_code = false;
    let between = |c: char| {
        in_code ^= c == '`';
        c == ' ' && !in_code
    };
    for word in text.split(between) {
        let w = crate::diagnostic::display_width(word);
        if width > 0 && width + 1 + w > 76 {
            out.push('\n');
            width = 0;
        } else if width > 0 {
            out.push(' ');
            width += 1;
        }
        out.push_str(word);
        width += w;
    }
    out
}

/// What the program printed, or `None` if it stopped with an error (shown).
pub fn run(given: &str, code: &str) -> Option<String> {
    let mut driver = Driver::new();
    let cwd = std::env::current_dir().unwrap_or_default();
    // A `while` that never ends must not end the course.
    driver.interp.set_step_limit(1_000_000);
    let (done, all) = io::captured_by(|| {
        // Line 1 is the first line written: what is given, or what is typed.
        let given = if given.is_empty() { String::new() } else { format!("{given}\n") };
        let module = driver.load_source("<learn>", &format!("{given}{code}\n"), None, &cwd)?;
        driver.execute(&module, Mode::Run).ok()
    });
    let mut printed = String::new();
    let mut errors = false;
    for c in all.chars() {
        match c {
            io::ERR_START => errors = true,
            io::ERR_END => errors = false,
            _ => {
                if !errors {
                    printed.push(c);
                }
            }
        }
    }
    let mut shown: String = all.chars().filter(|c| !matches!(*c, io::ERR_START | io::ERR_END)).collect();
    if driver.interp.out_of_steps() {
        // Only the start of what an endless loop writes, and the message.
        let start: Vec<&str> = printed.lines().take(5).collect();
        let message = all.split(io::ERR_START).skip(1).map(|e| e.split(io::ERR_END).next().unwrap_or(e)).collect::<String>();
        let more = if printed.lines().nth(5).is_some() { "\n…" } else { "" };
        shown = format!("{}{more}\n{message}", start.join("\n"));
    }
    if !shown.trim().is_empty() {
        io::out_line(shown.trim_end());
    }
    done.map(|_| printed)
}

/// Is this what the lesson asks for?
pub fn is_right(l: &Lesson, printed: &str) -> bool {
    let printed = printed.trim_end();
    !printed.is_empty() && (l.prints.is_empty() || printed == l.prints)
}

/// The course, with what is typed read from `input`.
pub fn play(input: &mut dyn BufRead, first: usize) {
    let all = lessons();
    io::out_line(&wrap(&t!(
        "Type your code, then [Enter]. [Enter] alone shows the answer, `q` stops: `rythme learn 5` starts again at lesson 5.",
        "Tapez votre code, puis [Entrée]. [Entrée] seule montre la réponse, `q` arrête : `rythme learn 5` reprend à la leçon 5."
    )));
    io::out_line("");
    let mut told = false;
    for (i, l) in all.iter().enumerate().skip(first.saturating_sub(1)) {
        show(l, i + 1, all.len());
        loop {
            let Some(code) = read_code(input, &mut told) else {
                io::out_line("");
                return;
            };
            if code.trim() == "q" {
                return;
            }
            if code.trim().is_empty() {
                io::out_line(&format!("{}\n\n{}\n", t!("One answer:", "Une réponse :"), indent(l.answer)));
                let _ = run(l.given, l.answer);
                break;
            }
            match run(l.given, &code) {
                Some(printed) if is_right(l, &printed) => {
                    io::out_line(&format!("✓ {}", t!("Well done!", "Bravo !")));
                    break;
                }
                Some(printed) if printed.trim().is_empty() => {
                    io::out_line(&t!(
                        "Nothing is shown: use `print(...)`. Try again.",
                        "Rien ne s'affiche : utilisez `print(...)`. Essayez encore."
                    ));
                }
                Some(_) => {
                    let wanted = l.prints.replace('\n', " ⏎ ");
                    io::out_line(&t!(
                        "Not yet: it should show `{wanted}`. Try again.",
                        "Pas encore : cela devrait afficher `{wanted}`. Essayez encore."
                    ));
                }
                None => io::out_line(&t!("Try again.", "Essayez encore.")),
            }
        }
        io::out_line("");
    }
    what_next();
}

/// One line, or the lines of a block up to its `end`. `None` at the end of the
/// input. `told`: has `...`, which asks for the next line, been explained?
fn read_code(input: &mut dyn BufRead, told: &mut bool) -> Option<String> {
    let mut code = String::new();
    loop {
        io::out(if code.is_empty() { "> " } else { "... " });
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        if input.read_line(&mut line).unwrap_or(0) == 0 {
            return (!code.is_empty()).then_some(code);
        }
        let blank = line.trim().is_empty();
        code.push_str(&line);
        // Functions, new values, or a loop without `print` are only the start of the answer.
        let started = shows_nothing(&code);
        // An answer has no text on several lines: a quote is missing.
        if blank || open_text(&code) || !(crate::repl::incomplete(&code) || started) {
            return Some(code);
        }
        if !std::mem::replace(told, true) {
            io::out_line(&t!(
                "(this is not finished: go on, or type [Enter] alone to try it as it is)",
                "(ce n'est pas fini : continuez, ou tapez [Entrée] seule pour l'essayer tel quel)"
            ));
        }
    }
}

/// Does this code open a text that it never closes?
fn open_text(code: &str) -> bool {
    crate::lexer::lex(code, crate::source::add("<learn>", code)).is_err_and(|d| d.code == "E002")
}

/// Can this code show nothing by itself: functions, values given to names
/// (`n = 1`, `n -= 1`, `{name} = city`), then loops or branches that print
/// nothing?
fn shows_nothing(code: &str) -> bool {
    let Ok(items) = crate::lexer::lex(code, crate::source::add("<learn>", code)).and_then(crate::parser::parse) else {
        return false;
    };
    let shown = code.contains("print");
    !items.is_empty()
        && items.iter().enumerate().all(|(i, item)| match item {
            Item::Stmt(Stmt::Fn(_) | Stmt::Let(..)) | Item::Type(_) => true,
            Item::Stmt(Stmt::Expr(e)) if !shown => match e.kind {
                ExprKind::For(..) | ExprKind::While(..) => true,
                // Its value may be the whole answer, or it may give one to a name.
                ExprKind::If(..) | ExprKind::Match(..) => i > 0 || crate::check::code_changes(e, &|_| true),
                _ => false,
            },
            _ => false,
        })
}

fn what_next() {
    io::out_line(&t!(
        "That is the whole base of Rythme. Now:\n  write a program in a file, hello.ry, and run it: rythme hello.ry\n  ask a question in it:                            name = input(\"Your name? \")\n  ask for a number:                                age = int(input(\"Your age? \"))\n  try code line by line:                           rythme\n  practice with exercises:                         rythme exercise list\n  go further:                                      rythme help essentials",
        "Voilà toute la base de Rythme. Maintenant :\n  écrivez un programme dans un fichier, bonjour.ry, et lancez-le : rythme bonjour.ry\n  posez-y une question :                                           nom = input(\"Votre nom ? \")\n  demandez un nombre :                                             age = int(input(\"Votre âge ? \"))\n  essayez du code ligne par ligne :                                rythme\n  entraînez-vous avec des exercices :                              rythme exercise list\n  allez plus loin :                                                rythme help essentials"
    ));
}
