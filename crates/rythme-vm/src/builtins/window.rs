//! The functions of windows, in the style of Elm: a program is a state, a
//! function `update(state event)` that gives the next state, and a function
//! that gives what to show (`draw(state)`, a list of shapes, for `play`;
//! `view(state)`, widgets, for `app`). Nothing changes in place: the window
//! loop calls these functions and keeps the last state.
//!
//! Shapes and widgets are plain records (`rect(0 0 10 10 :red)` is
//! `{shape: :rect x: 0 ...}`), so that a program can make, change and test
//! them like any value. They are drawn by `crates/rythme-vm/src/window/`. With `events` in
//! the settings, or the variable `RYTHME_SCREENSHOT`, `play` and `app` run
//! without a window, on those events: tests, the playground and builds
//! without the feature `window` use them.

use std::time::{Duration, Instant};

use super::*;
use crate::window::host::{Input, Key, Window};
use crate::window::png;
use crate::window::raster::{Canvas, Color, Shape, MAX_SIDE};
use crate::window::ui::{self, Action, Ui, Widget};

// ----- values ------------------------------------------------------------

fn sym(s: &str) -> Value {
    Value::Symbol(crate::symbol::Sym::new(s))
}

fn is_sym(v: &Value, name: &str) -> bool {
    matches!(v, Value::Symbol(s) if &*s.name() == name)
}

fn rec(fields: Vec<(&str, Value)>) -> Value {
    let mut r = Record::new();
    for (k, v) in fields {
        r.set(Rc::from(k), v);
    }
    Value::Record(Rc::new(r))
}

fn point(x: f64, y: f64) -> Value {
    rec(vec![("x", Value::Int(x.floor() as i64)), ("y", Value::Int(y.floor() as i64))])
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Int(n) => Some(*n as f64),
        Value::Float(x) => Some(*x),
        Value::Big(n) => Some(n.to_f64()),
        _ => None,
    }
}

fn key_value(k: &Key) -> Value {
    match k {
        Key::Char(c) => Value::text(&c.to_string()),
        Key::Named(n) => sym(n),
    }
}

/// A color: `:red`, `"#ff8800"` (or `"red"`), `{r g b}` with `a` for the opacity.
fn color_of(v: &Value) -> Option<Color> {
    match v {
        Value::Symbol(s) => Color::named(&s.name()),
        Value::Text(t) => Color::parse_hex(t).or_else(|| Color::named(t)),
        Value::Record(r) => {
            let part = |k: &str| match r.get(k).map(num) {
                Some(Some(x)) if (0.0..=255.0).contains(&x) => Some(Some(x.round() as u8)),
                Some(_) => None,
                None => Some(None),
            };
            let (r_, g, b, a) = (part("r")??, part("g")??, part("b")??, part("a")?);
            Some(Color { r: r_, g, b, a: a.unwrap_or(255) })
        }
        _ => None,
    }
}

fn bad_color(f: &str, v: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E023", t!("`{f}`: {} is not a color", "`{f}` : {} n'est pas une couleur", v.describe()))
        .at(span)
        .help(t!(
            "a color is a name (`:red`, `:light_blue`...), a text `\"#ff8800\"`, or a record `{{r: 255 g: 136 b: 0}}` (with `a` for the opacity, from 0 to 255)",
            "une couleur est un nom (`:red`, `:light_blue`...), un texte `\"#ff8800\"`, ou un enregistrement `{{r: 255 g: 136 b: 0}}` (avec `a` pour l'opacité, de 0 à 255)"
        ))
        .note(t!("the names of colors: {}", "les noms de couleurs : {}", Color::NAMES.join(", ")))
        .boxed()
}

fn color_arg(a: &[Value], i: usize, f: &str, span: Span) -> Fallible<Value> {
    match a.get(i) {
        None => Ok(sym("black")),
        Some(v) if color_of(v).is_some() => Ok(v.clone()),
        Some(v) => Err(bad_color(f, v, span)),
    }
}

fn number_arg(a: &[Value], i: usize, f: &str, span: Span) -> Fallible<Value> {
    number(a, i, f, span)?;
    Ok(a[i].clone())
}

// ----- shapes ------------------------------------------------------------

pub(super) fn rect(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "rect";
    let (x, y, w, h) = (number_arg(a, 0, f, span)?, number_arg(a, 1, f, span)?, number_arg(a, 2, f, span)?, number_arg(a, 3, f, span)?);
    let color = color_arg(a, 4, f, span)?;
    Ok(rec(vec![
        ("shape", sym("rect")),
        ("x", x),
        ("y", y),
        ("width", w),
        ("height", h),
        ("color", color),
        ("fill", Value::Bool(true)),
        ("thickness", Value::Int(1)),
    ]))
}

pub(super) fn circle(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "circle";
    let (x, y, r) = (number_arg(a, 0, f, span)?, number_arg(a, 1, f, span)?, number_arg(a, 2, f, span)?);
    let color = color_arg(a, 3, f, span)?;
    Ok(rec(vec![
        ("shape", sym("circle")),
        ("x", x),
        ("y", y),
        ("radius", r),
        ("color", color),
        ("fill", Value::Bool(true)),
        ("thickness", Value::Int(1)),
    ]))
}

pub(super) fn line(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "line";
    let (x1, y1) = (number_arg(a, 0, f, span)?, number_arg(a, 1, f, span)?);
    let (x2, y2) = (number_arg(a, 2, f, span)?, number_arg(a, 3, f, span)?);
    let color = color_arg(a, 4, f, span)?;
    Ok(rec(vec![("shape", sym("line")), ("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2), ("color", color), ("thickness", Value::Int(1))]))
}

pub(super) fn polygon(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "polygon";
    let points = list(a, 0, f, span)?;
    if points_of(&a[0]).is_none() {
        return Err(bad_points(f, span));
    }
    let color = color_arg(a, 1, f, span)?;
    Ok(rec(vec![
        ("shape", sym("polygon")),
        ("points", Value::List(points.clone())),
        ("color", color),
        ("fill", Value::Bool(true)),
        ("thickness", Value::Int(1)),
    ]))
}

fn bad_points(f: &str, span: Span) -> Box<Diagnostic> {
    invalid(
        t!(
            "`{f}` needs a list of points, each `[x y]` or `{{x y}}`: `[[0 0] [50 0] [25 40]]`",
            "`{f}` a besoin d'une liste de points, chacun `[x y]` ou `{{x y}}` : `[[0 0] [50 0] [25 40]]`"
        ),
        span,
    )
}

fn points_of(v: &Value) -> Option<Vec<(f64, f64)>> {
    let Value::List(l) = v else { return None };
    l.iter()
        .map(|p| match p {
            Value::List(xy) if xy.len() == 2 => Some((num(&xy.as_slice()[0])?, num(&xy.as_slice()[1])?)),
            Value::Record(r) => Some((num(r.get("x")?)?, num(r.get("y")?)?)),
            _ => None,
        })
        .collect()
}

pub(super) fn text_at(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "text_at";
    let (x, y) = (number_arg(a, 0, f, span)?, number_arg(a, 1, f, span)?);
    let content = match &a[2] {
        Value::Text(_) => a[2].clone(),
        v => Value::text(&v.display()),
    };
    let color = color_arg(a, 3, f, span)?;
    let size = if a.len() > 4 { size_arg(a, 4, f, span)? as i64 } else { ui::FONT as i64 };
    Ok(rec(vec![("shape", sym("text")), ("x", x), ("y", y), ("text", content), ("color", color), ("size", Value::Int(size))]))
}

/// The shapes of a picture: a shape, or a list of shapes and of lists of them.
fn shapes_of(v: &Value, f: &str, out: &mut Vec<Shape>, span: Span) -> Fallible<()> {
    match v {
        Value::List(l) => {
            for x in l.iter() {
                shapes_of(x, f, out, span)?;
            }
            Ok(())
        }
        Value::Record(r) if r.get("shape").is_some() => {
            out.push(shape_of(r, f, span)?);
            Ok(())
        }
        Value::Unit => Ok(()),
        v => Err(bad_shape(f, v, span)),
    }
}

fn bad_shape(f: &str, v: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "E023",
        t!(
            "`{f}` draws shapes, but got {}",
            "`{f}` dessine des formes, mais a reçu {}",
            v.describe()
        ),
    )
    .at(span)
    .help(t!(
        "give a list of shapes made by `rect`, `circle`, `line`, `polygon` and `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`",
        "donnez une liste de formes faites par `rect`, `circle`, `line`, `polygon` et `text_at` : `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`"
    ))
    .boxed()
}

fn shape_of(r: &Record, f: &str, span: Span) -> Fallible<Shape> {
    let whole = || Value::Record(Rc::new(r.clone()));
    let field = |k: &str| -> Fallible<f64> {
        match r.get(k) {
            Some(v) => num(v).ok_or_else(|| {
                invalid(
                    t!(
                        "`{f}`: the field `{k}` of a shape is a number, not {}",
                        "`{f}` : le champ `{k}` d'une forme est un nombre, pas {}",
                        v.describe()
                    ),
                    span,
                )
            }),
            None => Err(invalid(
                t!("`{f}`: this shape has no field `{k}`: {}", "`{f}` : cette forme n'a pas de champ `{k}` : {}", whole().describe()),
                span,
            )),
        }
    };
    let color = match r.get("color") {
        None => Color::rgb(0, 0, 0),
        Some(v) => color_of(v).ok_or_else(|| bad_color(f, v, span))?,
    };
    let fill = !matches!(r.get("fill"), Some(Value::Bool(false)));
    let thickness = r.get("thickness").and_then(num).unwrap_or(1.0).clamp(0.0, 1000.0);
    let kind = match r.get("shape") {
        Some(Value::Symbol(s)) => s.name(),
        _ => return Err(bad_shape(f, &whole(), span)),
    };
    Ok(match &*kind {
        "rect" => Shape::Rect { x: field("x")?, y: field("y")?, w: field("width")?, h: field("height")?, color, fill, thickness },
        "circle" => Shape::Circle { x: field("x")?, y: field("y")?, r: field("radius")?, color, fill, thickness },
        "line" => Shape::Line { x1: field("x1")?, y1: field("y1")?, x2: field("x2")?, y2: field("y2")?, color, thickness },
        "polygon" => {
            let points = r.get("points").and_then(points_of).ok_or_else(|| bad_points(f, span))?;
            Shape::Polygon { points, color, fill, thickness }
        }
        "text" => {
            let text = r.get("text").map(|v| v.display()).unwrap_or_default();
            let size = r.get("size").and_then(num).unwrap_or(ui::FONT as f64).clamp(1.0, 256.0) as u32;
            Shape::Text { x: field("x")?, y: field("y")?, text, color, size }
        }
        _ => return Err(bad_shape(f, &whole(), span)),
    })
}

// ----- widgets -----------------------------------------------------------

pub(super) fn label(_: &mut Interp, a: &[Value], _span: Span) -> Fallible<Value> {
    Ok(rec(vec![("widget", sym("label")), ("text", Value::text(&a[0].display()))]))
}

pub(super) fn button(_: &mut Interp, a: &[Value], _span: Span) -> Fallible<Value> {
    Ok(rec(vec![("widget", sym("button")), ("text", Value::text(&a[0].display())), ("message", a[1].clone())]))
}

pub(super) fn text_field(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let value = text(a, 0, "text_field", span)?;
    let on_change = func(a, 1, "text_field", span)?;
    let mut fields = vec![("widget", sym("text_field")), ("value", Value::text(value)), ("on_change", on_change)];
    if let Some(m) = a.get(2) {
        fields.push(("on_enter", m.clone()));
    }
    Ok(rec(fields))
}

pub(super) fn checkbox(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let Value::Bool(checked) = a[1] else { return Err(wrong("checkbox", 1, Expected::Bool, &a[1], span)) };
    Ok(rec(vec![
        ("widget", sym("checkbox")),
        ("text", Value::text(&a[0].display())),
        ("checked", Value::Bool(checked)),
        ("message", a[2].clone()),
    ]))
}

pub(super) fn list_box(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let items = list(a, 0, "list_box", span)?;
    let selected = selected_of(it, &a[1]).ok_or_else(|| bad_selected(span))?;
    let on_select = func(a, 2, "list_box", span)?;
    let shown: Vec<Value> = items.iter().map(|v| Value::text(&v.display())).collect();
    let selected = match selected {
        Some(i) => Value::Int(i as i64),
        None => Value::Int(-1),
    };
    Ok(rec(vec![("widget", sym("list_box")), ("items", Value::list(shown)), ("selected", selected), ("on_select", on_select)]))
}

/// The selected position of a list: a position (-1 for none), or an Option.
fn selected_of(it: &Interp, v: &Value) -> Option<Option<usize>> {
    match v {
        Value::Int(n) => Some(usize::try_from(*n).ok()),
        Value::Variant(var) => match it.wrap(v) {
            Wrap::None => Some(None),
            Wrap::Some => match var.fields.first() {
                Some(Value::Int(n)) => Some(usize::try_from(*n).ok()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn bad_selected(span: Span) -> Box<Diagnostic> {
    invalid(
        t!(
            "`list_box`: the selected item is a position (-1 or `None` for none), or `Some(position)`",
            "`list_box` : l'élément choisi est une position (-1 ou `None` pour aucun), ou `Some(position)`"
        ),
        span,
    )
}

pub(super) fn row(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let children = list(a, 0, "row", span)?;
    Ok(rec(vec![("widget", sym("row")), ("children", Value::List(children.clone()))]))
}

pub(super) fn column(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let children = list(a, 0, "column", span)?;
    Ok(rec(vec![("widget", sym("column")), ("children", Value::List(children.clone()))]))
}

fn is_widget(v: &Value) -> bool {
    match v {
        Value::Record(r) => r.get("widget").is_some(),
        Value::List(l) => l.iter().any(is_widget),
        _ => false,
    }
}

fn bad_widget(f: &str, v: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E023", t!("`{f}` shows widgets, but got {}", "`{f}` montre des widgets, mais a reçu {}", v.describe()))
        .at(span)
        .help(t!(
            "give widgets made by `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` and `column` (a list is a column)",
            "donnez des widgets faits par `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` et `column` (une liste est une colonne)"
        ))
        .boxed()
}

/// The tree of widgets of a view: a widget, or a list of them (a column).
fn widget_of(it: &Interp, v: &Value, f: &str, span: Span) -> Fallible<Widget> {
    let children =
        |l: &List| l.iter().filter(|c| !matches!(c, Value::Unit)).map(|c| widget_of(it, c, f, span)).collect::<Fallible<Vec<_>>>();
    let r = match v {
        Value::List(l) => return Ok(Widget::Column(children(l)?)),
        Value::Record(r) => r,
        _ => return Err(bad_widget(f, v, span)),
    };
    let text_of = |k: &str| r.get(k).map(|v| v.display()).unwrap_or_default();
    let width = r.get("width").and_then(num).map(|w| w.clamp(0.0, MAX_SIDE as f64));
    let message = |k: &str| r.get(k).cloned().ok_or_else(|| bad_widget(f, v, span));
    let kind = match r.get("widget") {
        Some(Value::Symbol(s)) => s.name(),
        _ => return Err(bad_widget(f, v, span)),
    };
    Ok(match &*kind {
        "label" => {
            let color = r.get("color").and_then(color_of).unwrap_or(Color::rgb(29, 29, 31));
            Widget::Label { text: text_of("text"), color }
        }
        "button" => Widget::Button { text: text_of("text"), message: message("message")?, width },
        "text_field" => Widget::TextField {
            value: text_of("value"),
            on_change: message("on_change")?,
            on_enter: r.get("on_enter").cloned(),
            width: width.unwrap_or(240.0),
            placeholder: text_of("placeholder"),
        },
        "checkbox" => Widget::Checkbox {
            text: text_of("text"),
            checked: matches!(r.get("checked"), Some(Value::Bool(true))),
            message: message("message")?,
        },
        "list_box" => {
            let items = match r.get("items") {
                Some(Value::List(l)) => l.iter().map(|v| v.display()).collect(),
                _ => return Err(bad_widget(f, v, span)),
            };
            let selected = r.get("selected").and_then(|s| selected_of(it, s)).flatten();
            Widget::ListBox { items, selected, on_select: message("on_select")?, width }
        }
        "row" | "column" => {
            let Some(Value::List(l)) = r.get("children") else { return Err(bad_widget(f, v, span)) };
            if &*kind == "row" {
                Widget::Row(children(l)?)
            } else {
                Widget::Column(children(l)?)
            }
        }
        _ => return Err(bad_widget(f, v, span)),
    })
}

// ----- pictures ------------------------------------------------------------

/// Draws a picture (shapes, or widgets) on a canvas.
fn paint(it: &Interp, picture: &Value, canvas: &mut Canvas, ui_state: &Ui, f: &str, span: Span) -> Fallible<()> {
    if is_widget(picture) {
        let root = widget_of(it, picture, f, span)?;
        ui_state.paint(canvas, &ui::layout(&root));
    } else {
        let mut shapes = Vec::new();
        shapes_of(picture, f, &mut shapes, span)?;
        for s in &shapes {
            canvas.draw(s);
        }
    }
    Ok(())
}

fn side(v: &Value, f: &str, what: &str, span: Span) -> Fallible<u32> {
    match v {
        Value::Int(n) if (1..=MAX_SIDE as i64).contains(n) => Ok(*n as u32),
        v => Err(invalid(
            t!(
                "`{f}`: the {what} is a whole number of pixels from 1 to {MAX_SIDE}, not {}",
                "`{f}` : la dimension `{what}` est un nombre entier de pixels de 1 à {MAX_SIDE}, pas {}",
                v.describe()
            ),
            span,
        )),
    }
}

fn image_value(canvas: &Canvas) -> Value {
    let mut sum = crate::sha256::Sha256::new();
    sum.update(&canvas.rgb_bytes());
    let pixels = canvas.pixels.iter().map(|&p| Value::Int(p as i64)).collect();
    rec(vec![
        ("width", Value::Int(canvas.width as i64)),
        ("height", Value::Int(canvas.height as i64)),
        ("pixels", Value::list(pixels)),
        ("checksum", Value::text(&sum.hex())),
    ])
}

fn canvas_of(v: &Value, f: &str, i: usize, span: Span) -> Fallible<Canvas> {
    let bad = || {
        invalid(
            t!("`{f}` needs an image made by `render`, not {}", "`{f}` a besoin d'une image faite par `render`, pas {}", v.describe()),
            span,
        )
    };
    let Value::Record(r) = v else { return Err(wrong(f, i, Expected::Record, v, span)) };
    let (Some(Value::Int(w)), Some(Value::Int(h)), Some(Value::List(pixels))) = (r.get("width"), r.get("height"), r.get("pixels")) else {
        return Err(bad());
    };
    if !(0..=MAX_SIDE as i64).contains(w) || !(0..=MAX_SIDE as i64).contains(h) || pixels.len() as i64 != w * h {
        return Err(bad());
    }
    let pixels = pixels
        .iter()
        .map(|p| match p {
            Value::Int(n) if (0..=0xFFFFFF).contains(n) => Some(*n as u32),
            _ => None,
        })
        .collect::<Option<Vec<u32>>>()
        .ok_or_else(bad)?;
    Ok(Canvas { width: *w as u32, height: *h as u32, pixels })
}

pub(super) fn render(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (w, h) = (side(&a[0], "render", "width", span)?, side(&a[1], "render", "height", span)?);
    let background = if is_widget(&a[2]) { ui::BACKGROUND } else { Color::rgb(255, 255, 255) };
    let mut canvas = Canvas::new(w, h, background);
    paint(it, &a[2], &mut canvas, &Ui::default(), "render", span)?;
    Ok(image_value(&canvas))
}

pub(super) fn pixel(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let canvas = canvas_of(&a[0], "pixel", 0, span)?;
    let (x, y) = (int(a, 1, "pixel", span)?, int(a, 2, "pixel", span)?);
    Ok(it.option(canvas.get(x, y).map(|c| Value::text(&c.hex()))))
}

pub(super) fn save_png(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let canvas = canvas_of(&a[0], "save_png", 0, span)?;
    let path = text(a, 1, "save_png", span)?;
    if let Some(e) = in_browser(it, "save_png", false) {
        return Ok(e);
    }
    Ok(match std::fs::write(path, png::encode(&canvas)) {
        Ok(()) => it.ok(Value::Unit),
        Err(e) => it.err(text_value(io_message(&e, path, false))),
    })
}

// ----- the loops -----------------------------------------------------------

struct Settings {
    width: u32,
    height: u32,
    title: String,
    fps: f64,
    background: Color,
    /// Events to replay instead of opening a window.
    events: Option<List>,
}

const SETTINGS: [&str; 6] = ["width", "height", "title", "fps", "background", "events"];

fn settings(a: &[Value], f: &str, size: (u32, u32), background: Color, span: Span) -> Fallible<Settings> {
    let r = record(a, 0, f, span)?;
    if let Some(k) = r.keys().iter().find(|k| !SETTINGS.contains(&&***k)) {
        let mut d = Diagnostic::error(
            "E023",
            t!(
                "`{f}` has no setting `{k}`: the settings are {}",
                "`{f}` n'a pas de réglage `{k}` : les réglages sont {}",
                SETTINGS.join(", ")
            ),
        )
        .at(span);
        if let Some(best) = crate::suggest::closest(k, SETTINGS.iter().copied()) {
            d = d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?"));
        }
        return Err(d.boxed());
    }
    let width = r.get("width").map(|v| side(v, f, "width", span)).transpose()?.unwrap_or(size.0);
    let height = r.get("height").map(|v| side(v, f, "height", span)).transpose()?.unwrap_or(size.1);
    let title = r.get("title").map(|v| v.display()).unwrap_or_else(|| "Rythme".into());
    let fps = match r.get("fps") {
        None => 60.0,
        Some(v) => match num(v) {
            Some(x) if (1.0..=240.0).contains(&x) => x,
            _ => {
                return Err(invalid(
                    t!(
                        "`{f}`: `fps` is a number of frames per second from 1 to 240, not {}",
                        "`{f}` : `fps` est un nombre d'images par seconde de 1 à 240, pas {}",
                        v.describe()
                    ),
                    span,
                ))
            }
        },
    };
    let background = match r.get("background") {
        None => background,
        Some(v) => color_of(v).ok_or_else(|| bad_color(f, v, span))?,
    };
    let events = match r.get("events") {
        None => None,
        Some(Value::List(l)) => Some(l.clone()),
        Some(v) => {
            return Err(invalid(
                t!("`{f}`: `events` is a list of events, not {}", "`{f}` : `events` est une liste d'événements, pas {}", v.describe()),
                span,
            ))
        }
    };
    Ok(Settings { width, height, title, fps, background, events })
}

/// Where to write the last frame, when `RYTHME_SCREENSHOT` asks for it: the
/// program then runs without a window, on the `events` of its settings.
fn screenshot(it: &Interp) -> Option<String> {
    if it.sandboxed {
        return None;
    }
    std::env::var("RYTHME_SCREENSHOT").ok().filter(|p| !p.is_empty())
}

fn write_screenshot(it: &mut Interp, path: &str, canvas: &Canvas) -> Option<Value> {
    std::fs::write(path, png::encode(canvas)).err().map(|e| it.err(text_value(io_message(&e, path, false))))
}

/// Calls `update(state event)`: `None` when it asks to stop (`:quit`).
fn step(it: &mut Interp, f: &str, update: &Value, state: &Value, event: Value, span: Span) -> Fallible<Option<Value>> {
    let next = call_given2(it, f, update, state.clone(), event, span)?;
    Ok(if is_sym(&next, "quit") { None } else { Some(next) })
}

fn tick(dt: f64, keys: &[Key]) -> Value {
    rec(vec![("tick", Value::Float(dt)), ("keys", Value::list(keys.iter().map(key_value).collect()))])
}

fn no_window(it: &mut Interp, e: String) -> Fallible<Value> {
    Ok(it.err(Value::text(&e)))
}

fn refuse_in_sandbox(it: &mut Interp, f: &str) -> Option<Value> {
    if !it.sandboxed {
        return None;
    }
    Some(it.err(Value::text(&t!(
        "`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot open a window. Give `events` to replay, or run it yourself: rythme file.ry",
        "`{f}` n'est pas disponible dans le bac à sable : un programme lancé par un outil (`--sandbox`) ne peut pas ouvrir de fenêtre. Donnez des `events` à rejouer, ou lancez-le vous-même : rythme fichier.ry"
    ))))
}

pub(super) fn play(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    crate::io::show_held();
    let f = "play";
    let s = settings(a, f, (640, 480), Color::rgb(255, 255, 255), span)?;
    let (update, draw) = (func(a, 2, f, span)?, func(a, 3, f, span)?);
    let mut state = a[1].clone();
    let frame = |it: &mut Interp, state: &Value| -> Fallible<Canvas> {
        let picture = call_given1(it, f, &draw, state.clone(), span)?;
        let mut canvas = Canvas::new(s.width, s.height, s.background);
        paint(it, &picture, &mut canvas, &Ui::default(), f, span)?;
        Ok(canvas)
    };
    let shot = screenshot(it);
    if s.events.is_some() || shot.is_some() {
        for e in s.events.iter().flat_map(|l| l.iter()) {
            let e = if is_sym(e, "tick") { tick(1.0 / s.fps, &[]) } else { e.clone() };
            match step(it, f, &update, &state, e, span)? {
                Some(next) => state = next,
                None => break,
            }
        }
        // The last frame is drawn, to check it even when no file is asked.
        let canvas = frame(it, &state)?;
        if let Some(e) = shot.and_then(|p| write_screenshot(it, &p, &canvas)) {
            return Ok(e);
        }
        return Ok(it.ok(state));
    }
    if let Some(e) = refuse_in_sandbox(it, f) {
        return Ok(e);
    }
    let mut window = match Window::open(&s.title, s.width, s.height) {
        Ok(w) => w,
        Err(e) => return no_window(it, e),
    };
    let period = Duration::from_secs_f64(1.0 / s.fps);
    let mut canvas = frame(it, &state)?;
    let (mut last, mut was_down, mut mouse) = (Instant::now(), false, None);
    loop {
        let start = Instant::now();
        let input: Input = window.frame(&canvas);
        if !input.open {
            return Ok(it.ok(state));
        }
        let mut events = Vec::new();
        events.extend(input.pressed.iter().map(|k| rec(vec![("key", key_value(k))])));
        events.extend(input.released.iter().map(|k| rec(vec![("key_up", key_value(k))])));
        if let Some((x, y)) = input.mouse {
            if mouse != Some((x.floor(), y.floor())) {
                events.push(rec(vec![("move", point(x, y))]));
            }
            if input.mouse_down && !was_down {
                events.push(rec(vec![("click", point(x, y))]));
            } else if !input.mouse_down && was_down {
                events.push(rec(vec![("release", point(x, y))]));
            }
            mouse = Some((x.floor(), y.floor()));
        }
        was_down = input.mouse_down;
        let now = Instant::now();
        events.push(tick(now.duration_since(last).as_secs_f64(), &input.down));
        last = now;
        for e in events {
            match step(it, f, &update, &state, e, span)? {
                Some(next) => state = next,
                None => return Ok(it.ok(state)),
            }
        }
        canvas = frame(it, &state)?;
        if let Some(rest) = period.checked_sub(start.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}

/// An application: its state, its view and the window's own state.
struct Running {
    state: Value,
    view: Value,
    ui: Ui,
}

impl Running {
    fn root(&self, it: &Interp, f: &str, span: Span) -> Fallible<Widget> {
        widget_of(it, &self.view, f, span)
    }

    /// Does what an action asks: `false` when `update` asked to stop.
    fn act(&mut self, it: &mut Interp, update: &Value, view: &Value, action: Action, f: &str, span: Span) -> Fallible<bool> {
        let message = match action {
            Action::Send(m) => m,
            Action::Call(g, x) => call_given1(it, f, &g, x, span)?,
        };
        match step(it, f, update, &self.state, message, span)? {
            Some(next) => self.state = next,
            None => return Ok(false),
        }
        self.view = call_given1(it, f, view, self.state.clone(), span)?;
        let root = self.root(it, f, span)?;
        self.ui.refresh(&ui::layout(&root));
        Ok(true)
    }

    /// What an event of a replay asks: `{click: {x y}}`, `{text: "..."}`, `{key: k}`, `{move: {x y}}`.
    fn replay(&mut self, it: &Interp, e: &Value, f: &str, span: Span) -> Fallible<Option<Action>> {
        let root = self.root(it, f, span)?;
        let placed = ui::layout(&root);
        let at = |v: &Value| match v {
            Value::Record(p) => Some((num(p.get("x")?)?, num(p.get("y")?)?)),
            _ => None,
        };
        let Value::Record(r) = e else { return Err(bad_event(f, e, span)) };
        if let Some(p) = r.get("click") {
            let (x, y) = at(p).ok_or_else(|| bad_event(f, e, span))?;
            return Ok(self.ui.click(&placed, x, y));
        }
        if let Some(p) = r.get("move") {
            self.ui.mouse = Some(at(p).ok_or_else(|| bad_event(f, e, span))?);
            return Ok(None);
        }
        match (r.get("text"), r.get("key")) {
            (Some(t), _) | (_, Some(t @ Value::Text(_))) => Ok(self.ui.typed(&placed, &t.display())),
            (_, Some(Value::Symbol(k))) => Ok(self.ui.key(&placed, &k.name())),
            _ => Err(bad_event(f, e, span)),
        }
    }
}

fn bad_event(f: &str, e: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E023", t!("`{f}` cannot replay the event {}", "`{f}` ne peut pas rejouer l'événement {}", e.describe()))
        .at(span)
        .help(t!(
            "the events of an app are `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hello\"}}`, `{{key: :enter}}` and `{{move: {{x: 10 y: 20}}}}`",
            "les événements d'une app sont `{{click: {{x: 10 y: 20}}}}`, `{{text: \"bonjour\"}}`, `{{key: :enter}}` et `{{move: {{x: 10 y: 20}}}}`"
        ))
        .boxed()
}

pub(super) fn app(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    crate::io::show_held();
    let f = "app";
    let s = settings(a, f, (480, 360), ui::BACKGROUND, span)?;
    let (update, view) = (func(a, 2, f, span)?, func(a, 3, f, span)?);
    let state = a[1].clone();
    let first = call_given1(it, f, &view, state.clone(), span)?;
    let mut app = Running { state, view: first, ui: Ui::default() };
    let frame = |it: &Interp, app: &Running| -> Fallible<Canvas> {
        let mut canvas = Canvas::new(s.width, s.height, s.background);
        paint(it, &app.view, &mut canvas, &app.ui, f, span)?;
        Ok(canvas)
    };
    let shot = screenshot(it);
    if s.events.is_some() || shot.is_some() {
        for e in s.events.iter().flat_map(|l| l.iter()) {
            if let Some(action) = app.replay(it, e, f, span)? {
                if !app.act(it, &update, &view, action, f, span)? {
                    break;
                }
            }
        }
        let canvas = frame(it, &app)?;
        if let Some(e) = shot.and_then(|p| write_screenshot(it, &p, &canvas)) {
            return Ok(e);
        }
        return Ok(it.ok(app.state));
    }
    if let Some(e) = refuse_in_sandbox(it, f) {
        return Ok(e);
    }
    let mut window = match Window::open(&s.title, s.width, s.height) {
        Ok(w) => w,
        Err(e) => return no_window(it, e),
    };
    // Applications wait for the user: a frame every 1/60 s, drawn again only when something changed.
    let period = Duration::from_secs_f64(1.0 / 60.0);
    let mut canvas = frame(it, &app)?;
    let mut was_down = false;
    loop {
        let start = Instant::now();
        let input = window.frame(&canvas);
        if !input.open {
            return Ok(it.ok(app.state));
        }
        let root = app.root(it, f, span)?;
        let placed = ui::layout(&root);
        let mut actions = Vec::new();
        let mut changed = input.mouse != app.ui.mouse;
        app.ui.mouse = input.mouse;
        if let Some((x, y)) = input.mouse.filter(|_| input.mouse_down && !was_down) {
            let before = app.ui.focus.clone();
            actions.extend(app.ui.click(&placed, x, y));
            changed |= app.ui.focus != before;
        }
        was_down = input.mouse_down;
        if !input.typed.is_empty() {
            actions.extend(app.ui.typed(&placed, &input.typed));
        }
        for k in &input.repeated {
            if let Key::Named(name) = k {
                let before = app.ui.focus.clone();
                actions.extend(app.ui.key(&placed, name));
                changed |= app.ui.focus != before;
            }
        }
        std::mem::drop(placed);
        // The text typed and each key change the field one after the other: one action per frame keeps them in order.
        for action in actions {
            changed = true;
            if !app.act(it, &update, &view, action, f, span)? {
                return Ok(it.ok(app.state));
            }
        }
        if changed {
            canvas = frame(it, &app)?;
        }
        if let Some(rest) = period.checked_sub(start.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::raster;

    #[test]
    fn colors_of_values() {
        assert_eq!(color_of(&sym("red")), Color::named("red"));
        assert_eq!(color_of(&Value::text("#ff8800")), Some(Color::rgb(255, 136, 0)));
        assert_eq!(color_of(&rec(vec![("r", Value::Int(1)), ("g", Value::Int(2)), ("b", Value::Float(3.0))])), Some(Color::rgb(1, 2, 3)));
        assert_eq!(color_of(&rec(vec![("r", Value::Int(1)), ("g", Value::Int(2))])), None);
        assert_eq!(color_of(&rec(vec![("r", Value::Int(300)), ("g", Value::Int(2)), ("b", Value::Int(3))])), None);
        assert_eq!(color_of(&sym("nope")), None);
        assert_eq!(raster::scale_of(16), 2);
    }
}
