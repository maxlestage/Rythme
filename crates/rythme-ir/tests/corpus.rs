//! Every program of the repository becomes a HIR, then a MIR, and stays right
//! after the passes.

mod common;

use rythme::interp::Interp;
use rythme_ir::{pass, resolve, verify};

#[test]
fn every_program_of_the_repository() {
    common::with_stack(|| {
        let programs = common::programs();
        assert!(programs.len() > 1100, "only {} programs found", programs.len());
        let mut promises = Vec::new();
        let (mut files, mut refused, mut bodies, mut before, mut after) = (0, Vec::new(), 0, 0, 0);
        for path in &programs {
            let mut d = common::quiet();
            let Some(m) = d.load_file(path) else {
                refused.push(path);
                continue;
            };
            let parts = common::load::files(&mut d, &m);
            let forms = match common::load::hir(&parts, &Interp::new()) {
                Ok(forms) => forms,
                Err(e) if e.0 == resolve::PROMISE => {
                    promises.push(path);
                    continue;
                }
                Err(e) => panic!("{}: {e:?}", path.display()),
            };
            for hir in &forms {
                verify::hir(hir).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let mut mir = rythme_ir::mir(hir);
                verify::mir(&mir).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                for one in pass::PASSES {
                    let mut mir = mir.clone();
                    pass::run(&mut mir, &[one]);
                    verify::mir(&mir).unwrap_or_else(|e| panic!("{}, {}: {e}", path.display(), one.0));
                }
                let count = |m: &rythme_ir::mir::Module| m.each_body().flat_map(|b| &b.blocks).map(|b| b.insts.len() + 1).sum::<usize>();
                before += count(&mir);
                pass::module(&mut mir);
                verify::mir(&mir).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                after += count(&mir);
                files += 1;
                bodies += mir.each_body().count();
            }
        }
        assert!(promises.len() * 20 < programs.len(), "{} programs with promises: {promises:?}", promises.len());
        // Those that show an error of the checker, on purpose.
        println!(
            "{} programs, {} refused by the checker, {} with promises, {files} files: {bodies} bodies, {before} instructions, {after} after the passes",
            programs.len(),
            refused.len(),
            promises.len()
        );
        assert!(refused.len() * 4 < programs.len(), "{} programs refused: {refused:?}", refused.len());
    });
}
