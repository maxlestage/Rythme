//! `rythme learn` in every language. Alone in its file: it changes the
//! language of the messages, which the other tests of a file would see.

use rythme::lang::{self, Lang};
use rythme::learn;

/// In each language, the names, the texts and the task of a lesson agree: its
/// example prints what it says, and its answer is right.
#[test]
fn every_lesson_is_right_in_every_language() {
    for l in Lang::all() {
        lang::set(l);
        for lesson in learn::lessons() {
            let at = format!("{}: {}", l.code(), lesson.title);
            rythme::io::capture();
            let example = learn::run("", lesson.example);
            let answer = learn::run(lesson.given, lesson.answer);
            rythme::io::take_captured();
            for line in example.unwrap_or_else(|| panic!("{at}: the example fails")).lines() {
                assert!(lesson.example.contains(line.trim()), "{at}: prints {line}");
            }
            assert!(learn::is_right(&lesson, &answer.unwrap_or_default()), "{at}: {}", lesson.answer);
            // A piece of code stays on one line.
            for line in learn::wrap(&lesson.text).lines().chain(learn::wrap(&lesson.task).lines()) {
                assert!(line.matches('`').count() % 2 == 0, "{at}: {line}");
            }
            // The names and the texts of the task are those of the code.
            for word in lesson.task.split('`').skip(1).step_by(2) {
                let found = [lesson.given, lesson.answer, lesson.prints].iter().any(|code| code.contains(word));
                assert!(found, "{at}: `{word}` of the task is not in the code");
            }
        }
    }
}
