//! Windows without a window: the shapes and the widgets drawn pixel by pixel
//! (`render`, `pixel`), the clicks and the keys of `app` and the frames of
//! `play` replayed from `events`, and the examples of `examples/window/`
//! drawn by `RYTHME_SCREENSHOT`.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{fails, ok, Run};

/// Runs `rythme` with `RYTHME_SCREENSHOT` set to a file of its own.
fn screenshot(args: &[&str], name: &str) -> (Run, PathBuf) {
    let file = std::env::temp_dir().join(format!("rythme-window-{name}-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(args)
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("RYTHME_SCREENSHOT", &file)
        .output()
        .expect("run rythme");
    let run = Run {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code().unwrap_or(-1),
    };
    (run, file)
}

fn example(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/window").join(name).to_string_lossy().into_owned()
}

#[test]
fn shapes_are_drawn_pixel_by_pixel() {
    // A red square of 2 × 2 at (1, 1) on white: 4 red pixels, the rest white.
    ok(
        "img = render(4 4 [rect(1 1 2 2 :red)])\nprint(img.width img.height len(img.pixels) pixel(img 1 1) pixel(img 2 2) pixel(img 3 3) pixel(img 0 1))",
        "4 4 16 Some(\"#e62937\") Some(\"#e62937\") Some(\"#ffffff\") Some(\"#ffffff\")",
    );
    ok("print(pixel(render(4 4 []) 4 0) pixel(render(4 4 []) 0 -1))", "None None");
    // Colors written three ways, and a half-transparent one over white.
    ok(
        "img = render(3 1 [rect(0 0 1 1 \"#ff8800\") rect(1 0 1 1 {r: 0 g: 128 b: 255}) rect(2 0 1 1 {r: 0 g: 0 b: 0 a: 128})])\nprint([0 1 2] |> map(fn(x) = pixel(img x 0)))",
        "[Some(\"#ff8800\"), Some(\"#0080ff\"), Some(\"#7f7f7f\")]",
    );
    // An outline keeps its middle; a circle covers its center, not the corners of its square.
    ok(
        "img = render(10 10 [{..rect(0 0 10 10 :blue) fill: false thickness: 2} circle(5 5 2 :black)])\nprint(pixel(img 0 0) pixel(img 1 5) pixel(img 2 2) pixel(img 5 5) pixel(img 3 3))",
        "Some(\"#0079f1\") Some(\"#0079f1\") Some(\"#ffffff\") Some(\"#000000\") Some(\"#ffffff\")",
    );
    // A line from corner to corner, a triangle, and nested lists of shapes.
    ok(
        "img = render(5 5 [[polygon([[5 0] [5 5] [0 5]] :green)] [[line(0 0 4 4 :black)]]])\nprint(pixel(img 2 2) pixel(img 4 1) pixel(img 1 0) pixel(img 4 4))",
        "Some(\"#000000\") Some(\"#009e2f\") Some(\"#ffffff\") Some(\"#000000\")",
    );
    // The text `I`, 8 pixels high: its bar at the top, from x = 1 to 4.
    ok(
        "img = render(8 8 [text_at(0 0 \"I\" :black 8)])\nprint((0..7) |> map(fn(x) = if pixel(img x 0) == Some(\"#000000\") then 1 else 0))",
        "[0, 1, 1, 1, 1, 0, 0, 0]",
    );
    // The same drawing always gives the same checksum, and another one another.
    ok(
        "a = render(50 50 [circle(25 25 20 :red)])\nb = render(50 50 [circle(25 25 20 :red)])\nc = render(50 50 [circle(25 25 19 :red)])\nprint(a.checksum == b.checksum a.checksum == c.checksum len(a.checksum))",
        "true false 64",
    );
    fails("render(10 10 [1 2])", "E023");
    fails("render(10 10 [{shape: :rect x: 1}])", "E023");
    fails("render(0 10 [])", "E023");
    fails("rect(0 0 10 10 :not_a_color)", "E023");
    fails("rect(0 0 10 10 \"#12345\")", "E023");
    fails("rect(\"0\" 0 10 10)", "E005");
    fails("polygon([[0 0] [1]])", "E023");
}

#[test]
fn widgets_are_laid_out_and_drawn() {
    // A label at (16, 16), a button under it (at y = 50, 32 high), on the light background.
    ok(
        "img = render(200 100 [label(\"Hi\") button(\"OK\" :ok)])\nprint(pixel(img 2 2) pixel(img 16 50) pixel(img 20 60))",
        "Some(\"#f5f5f7\") Some(\"#c7c7cc\") Some(\"#ffffff\")",
    );
    // A checked checkbox is blue; a selected item of a list too.
    ok(
        "img = render(300 200 [checkbox(\"a\" true :t) list_box([\"x\" \"y\"] 1 fn(i) = i)])\nprint(pixel(img 18 20) pixel(img 200 50 + 29 + 10))",
        "Some(\"#0a84ff\") Some(\"#0a84ff\")",
    );
}

/// A counter: `+` adds one, `-` takes one away, `Reset` comes back to 0.
const COUNTER: &str = "fn step(n message) = match message\n  :more -> n + 1\n  :less -> n - 1\n  :reset -> 0\n  :stop -> :quit\nend\n\
fn view(n) = [label(\"Count: {n}\") row([button(\"+\" :more) button(\"-\" :less)]) button(\"Reset\" :reset) button(\"Stop\" :stop)]\n";

#[test]
fn a_click_sends_the_message_of_the_widget_under_it() {
    // The buttons of the row are at y = 50 to 82: `+` from x = 16 to 60, `-` from 70 to 114.
    let run = |events: &str| format!("{COUNTER}print(app({{events: [{events}]}} 0 step view))");
    ok(&run("{click: {x: 20 y: 60}} {click: {x: 20 y: 60}} {click: {x: 80 y: 70}} {click: {x: 20 y: 60}}"), "Ok(2)");
    // Between the buttons, on the label, outside of everything: nothing.
    ok(&run("{click: {x: 65 y: 60}} {click: {x: 20 y: 20}} {click: {x: 400 y: 300}}"), "Ok(0)");
    // `Reset` is the next line (y = 92), `Stop` the one after it (134): `:quit` stops the replay.
    ok(
        &run("{click: {x: 20 y: 60}} {click: {x: 20 y: 100}} {click: {x: 20 y: 60}} {click: {x: 20 y: 140}} {click: {x: 20 y: 60}}"),
        "Ok(1)",
    );
    fails(&run("{wave: 1}"), "E023");
    fails(&format!("{COUNTER}app({{events: [], heigth: 3}} 0 step view)"), "E023");
}

#[test]
fn the_keyboard_goes_to_the_clicked_text_field() {
    let program = "type Msg = Edit(text) | Add | Pick(i)\n\
fn step(s m) = match m\n  Edit(t) -> {..s draft: t}\n  Add -> {..s draft: \"\" items: s.items + [s.draft]}\n  Pick(i) -> {..s picked: i}\nend\n\
fn view(s) = [text_field(s.draft Edit Add) list_box(s.items s.picked Pick)]\n\
start = {draft: \"\" items: [] picked: -1}\n";
    // Typing before a click goes nowhere; after it, to the field. Backspace takes the last character away, Enter adds.
    let events = "{text: \"lost\"} {click: {x: 30 y: 30}} {text: \"milk\"} {key: \"s\"} {key: :backspace} {key: :enter} {text: \"tea\"} {key: :enter}";
    ok(
        &format!("{program}print(app({{events: [{events}]}} start step view))"),
        "Ok({draft: \"\", items: [\"milk\", \"tea\"], picked: -1})",
    );
    // The list is under the field (y = 58): its second item from y = 87.
    let events = "{click: {x: 30 y: 30}} {text: \"a\"} {key: :enter} {text: \"b\"} {key: :enter} {click: {x: 30 y: 95}}";
    ok(&format!("{program}print(app({{events: [{events}]}} start step view).map(fn(s) = s.picked))"), "Ok(1)");
}

#[test]
fn the_game_loop_runs_on_events() {
    let game = "fn step(g e) = match e\n  {key: :left} -> {..g x: g.x - 10}\n  {key: :escape} -> :quit\n  {tick keys} -> {..g x: g.x + round(tick * 60) * len(keys) ticks: g.ticks + 1}\n  {click} -> {..g x: click.x}\n  _ -> g\nend\nfn draw(g) = [circle(g.x 50 5 :red)]\n";
    let run = |events: &str| format!("{game}print(play({{fps: 30 events: [{events}]}} {{x: 100 ticks: 0}} step draw))");
    // `:tick` is one frame (1/30 s here) with no key held.
    ok(&run(":tick {key: :left} :tick"), "Ok({x: 90, ticks: 2})");
    ok(&run("{tick: 0.5 keys: [:right]} {click: {x: 7 y: 8}}"), "Ok({x: 7, ticks: 1})");
    ok(&run("{key: :left} {key: :escape} {key: :left}"), "Ok({x: 90, ticks: 0})");
    ok(&run(""), "Ok({x: 100, ticks: 0})");
    // `draw` is called on the last state: a wrong shape is found.
    fails(&format!("{game}play({{events: []}} {{x: 1 ticks: 0}} step fn(g) = [1])"), "E023");
    fails(&format!("{game}play({{events: [:tick] fps: 0}} {{x: 1 ticks: 0}} step draw)"), "E023");
    fails(&format!("{game}play({{events: [:tick]}} {{x: 1 ticks: 0}} fn(g) = g draw)"), "E004");
}

#[test]
fn without_a_screen_a_window_is_an_err() {
    // Only where no window can open: never on a desktop, nor on the macOS and Windows machines of CI.
    if !cfg!(target_os = "linux") || std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return;
    }
    let r = common::rythme(&["-e", "print(play({} 0 fn(s e) = s, fn(s) = []))\nprint(app({} 0 fn(s m) = s, fn(s) = []))"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let lines: Vec<&str> = r.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{}", r.stdout);
    for line in lines {
        assert!(
            line.starts_with("Err(\"the window could not be opened") || line.starts_with("Err(\"this build of Rythme has no windows"),
            "{line}"
        );
    }
}

#[test]
fn examples_are_drawn_without_a_window() {
    let (run, file) = screenshot(&[&example("pong.ry")], "pong");
    assert_eq!((run.code, run.stdout.as_str(), run.stderr.as_str()), (0, "Score: 0 - 0\n", ""));
    let pong = rythme::window::png::decode(&std::fs::read(&file).unwrap());
    assert_eq!((pong.width, pong.height), (640, 400));
    let at = |x: u32, y: u32| pong.pixels[(y * pong.width + x) as usize];
    // The navy background, the yellow ball in the middle, the white paddles.
    assert_eq!(at(5, 5), 0x000080);
    assert_eq!(at(320, 200), 0xFDD835);
    assert_eq!(at(35, 200), 0xFFFFFF);
    assert_eq!(at(604, 200), 0xFFFFFF);
    // The same frame every time.
    let (_, again) = screenshot(&[&example("pong.ry")], "pong-again");
    assert_eq!(std::fs::read(&again).unwrap(), std::fs::read(&file).unwrap());

    let (run, file) = screenshot(&[&example("todo.ry")], "todo");
    assert_eq!((run.code, run.stdout.as_str(), run.stderr.as_str()), (0, "2 task(s)\n", ""));
    let todo = rythme::window::png::decode(&std::fs::read(&file).unwrap());
    assert_eq!((todo.width, todo.height), (420, 320));
    // The first task is done: its box is blue; the second one's is white.
    let at = |x: u32, y: u32| todo.pixels[(y * todo.width + x) as usize];
    assert_eq!(at(18, 100), 0x0A84FF);
    assert_eq!(at(18, 142), 0xFFFFFF);
    for f in ["pong.ry", "todo.ry"] {
        let r = common::rythme(&["check", &example(f)]);
        assert!(r.stdout.contains("no problems found"), "{f}: {}{}", r.stdout, r.stderr);
    }
}

#[test]
fn the_sandbox_opens_no_window() {
    let file = std::env::temp_dir().join(format!("rythme-window-sandbox-{}.ry", std::process::id()));
    std::fs::write(&file, "print(play({} 0 fn(s e) = s, fn(s) = []))\nprint(app({} 0 fn(s m) = s, fn(s) = []))\n").unwrap();
    let r = common::rythme(&["run", "--sandbox", file.to_str().unwrap()]);
    let _ = std::fs::remove_file(&file);
    assert_eq!(r.stdout.matches("not available in the sandbox").count(), 2, "{}{}", r.stdout, r.stderr);
}

#[test]
fn names_from_other_libraries_get_a_hint() {
    for (name, rythme_name) in
        [("fillRect(0 0 1 1)", "rect"), ("ellipse(1 1 2)", "circle"), ("mainloop()", "app"), ("Button(\"OK\")", "button")]
    {
        let r = common::rythme(&["-e", name]);
        assert!(r.stderr.contains(&format!("in Rythme, this is called `{rythme_name}`")), "{name}: {}", r.stderr);
    }
}

#[test]
fn a_program_keeps_its_own_label_row_and_play() {
    // Common words that came with windows: a program that defines them is not warned, and its definition wins.
    let r = common::rythme(&["-e", "fn label(x) = \"<{x}>\"\nrow = 3\nfn play(n) = n * 2\nprint(label(row) play(row))"]);
    assert_eq!((r.code, r.stdout.as_str(), r.stderr.as_str()), (0, "<3> 6\n", ""));
    // `update` is not one of them: it was a built-in function before.
    common::warns("fn update(s e) = s\nprint(1)", "W003");
}
