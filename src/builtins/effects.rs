//! The functions that change something outside of the values.

use crate::diagnostic::Diagnostic;
use crate::source::Span;

/// The built-in functions with an effect, that a debugger's `print` refuses: they
/// change something outside of the values (output, files, input, chance).
pub(crate) fn has_effect(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "debug"
            | "input"
            | "input_lines"
            | "exit"
            | "write_file"
            | "append_file"
            | "create_folder"
            | "delete_file"
            | "copy_file"
            | "move_file"
            | "write_bytes"
            | "temp_folder"
            | "run"
            | "ask"
            | "random"
            | "shuffle"
            | "random_seed"
            | "random_normal"
            | "random_choice_weighted"
            | "train_test_split"
            | "http_get"
            | "http_post"
            | "http_request"
            // A web address is read from the network.
            | "read"
            | "sleep"
            | "uuid"
            | "serve"
            | "clear_screen"
            | "move_cursor"
            | "hide_cursor"
            | "show_cursor"
            | "draw_screen"
            | "read_key"
            | "read_key_timeout"
            // A window shows something and waits for the user; a PNG file is written.
            | "play"
            | "app"
            | "save_png"
    )
}

pub(crate) fn effect_refused(name: &str, span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "`{name}` has an effect: the debugger only computes values, without changing anything",
            "`{name}` a un effet : le débogueur ne fait que calculer des valeurs, sans rien changer"
        ),
    )
    .at(span)
    .boxed()
}
