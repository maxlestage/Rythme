//! Shows both forms of a program, file by file:
//!
//! ```text
//! cargo run -p rythme-ir --example dump -- file.ry
//! ```
//!
//! With `hir`, `mir` or `passes` after the file, only this one; with the names
//! of some passes after `passes`, only those (`passes fold dead`).

mod load;

use rythme::driver::{find_script, Driver};
use rythme::interp::Interp;
use rythme_ir::pass::{self, PASSES};

/// A program may be nested deeply: the forms are read with recursion.
const STACK: usize = 1 << 30;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let run = std::thread::Builder::new().stack_size(STACK).spawn(move || dump(&args)).expect("a thread");
    std::process::exit(run.join().unwrap_or(101));
}

fn dump(args: &[String]) -> i32 {
    let (file, part) = (args.first(), args.get(1).map(String::as_str));
    let chosen: Vec<_> = PASSES.into_iter().filter(|p| args.len() < 3 || args[2..].iter().any(|a| a == p.0)).collect();
    let known = |a: &String| PASSES.iter().any(|p| a == p.0);
    let (Some(file), None | Some("hir" | "mir" | "passes"), true) = (file, part, args.iter().skip(2).all(known)) else {
        eprintln!("dump FILE.ry [hir|mir|passes [{}]]", PASSES.map(|p| p.0).join("|"));
        return 2;
    };
    let path = match find_script(file) {
        Ok(path) => path,
        Err(d) => {
            eprintln!("{}", d.render(false));
            return 1;
        }
    };
    let mut driver = Driver::new();
    // (It shows the errors of the program itself.)
    let Some(m) = driver.load_file(&path) else { return 1 };
    let files = load::files(&mut driver, &m);
    let forms = match load::hir(&files, &Interp::new()) {
        Ok(forms) => forms,
        Err(rythme_ir::Unsupported(what, span)) => {
            eprintln!("{}: not supported yet: {what}", rythme::source::location(span));
            return 1;
        }
    };
    let show = |title: &str, name: &str, text: String| {
        if part.is_none_or(|p| p == name) {
            println!("== {title}\n\n{text}");
        }
    };
    for (file, hir) in files.iter().zip(&forms) {
        if files.len() > 1 {
            println!("==== {}\n", file.module.file);
        }
        show("HIR", "hir", rythme_ir::show::hir(hir));
        let mut mir = rythme_ir::mir(hir);
        show("MIR", "mir", rythme_ir::show::mir(&mir));
        pass::run(&mut mir, &chosen);
        show("MIR after the passes", "passes", rythme_ir::show::mir(&mir));
    }
    0
}
