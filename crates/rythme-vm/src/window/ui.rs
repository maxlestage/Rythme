//! The widgets of `app`: labels, buttons, text fields, checkboxes, lists,
//! and rows and columns to place them. `view(state)` gives a tree of them
//! each time the state changes; this module places them (`layout`), draws
//! them with the rasterizer (`paint`), and turns a click or a key into the
//! message of the widget concerned (`click`, `typed`, `key`). The only state
//! kept here is what the program does not hold: which text field has the
//! keyboard (`Ui::focus`) and where the mouse is.

use super::raster::{text_size, Canvas, Color, Shape};
use crate::value::Value;

/// The height of texts, in pixels.
pub const FONT: u32 = 16;
/// Space around the whole view, and between two widgets of a row or a column.
pub const PADDING: f64 = 16.0;
pub const GAP: f64 = 10.0;
/// The height of buttons and text fields.
const CONTROL: f64 = 32.0;
const FIELD_WIDTH: f64 = 240.0;
const BOX: f64 = 20.0;
const ROW: f64 = 28.0;

pub const BACKGROUND: Color = Color::rgb(245, 245, 247);
const INK: Color = Color::rgb(29, 29, 31);
const FAINT: Color = Color::rgb(142, 142, 147);
const BORDER: Color = Color::rgb(199, 199, 204);
const SURFACE: Color = Color::rgb(255, 255, 255);
const ACCENT: Color = Color::rgb(10, 132, 255);
const HOVER: Color = Color::rgb(232, 241, 255);

#[derive(Clone)]
pub enum Widget {
    Label {
        text: String,
        color: Color,
    },
    /// `message` is sent to `update` when it is clicked.
    Button {
        text: String,
        message: Value,
        width: Option<f64>,
    },
    /// `on_change(new text)` is the message of each change; `on_enter` the one of the Enter key.
    TextField {
        value: String,
        on_change: Value,
        on_enter: Option<Value>,
        width: f64,
        placeholder: String,
    },
    Checkbox {
        text: String,
        checked: bool,
        message: Value,
    },
    /// `on_select(position)` is the message of a click on an item.
    ListBox {
        items: Vec<String>,
        selected: Option<usize>,
        on_select: Value,
        width: Option<f64>,
    },
    Row(Vec<Widget>),
    Column(Vec<Widget>),
}

/// A widget placed in the window: its rectangle and its path (the positions
/// of the children followed from the root).
#[derive(Clone)]
pub struct Placed<'a> {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub widget: &'a Widget,
    pub path: Vec<usize>,
}

impl Placed<'_> {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

fn text_width(text: &str) -> f64 {
    text_size(text, FONT).0 as f64
}

/// The width and height a widget takes.
pub fn measure(w: &Widget) -> (f64, f64) {
    match w {
        Widget::Label { text, .. } => {
            let (tw, th) = text_size(text, FONT);
            (tw as f64, (th as f64).max(24.0))
        }
        Widget::Button { text, width, .. } => (width.unwrap_or(text_width(text) + 28.0), CONTROL),
        Widget::TextField { width, .. } => (*width, CONTROL),
        Widget::Checkbox { text, .. } => (BOX + 8.0 + text_width(text), 24.0),
        Widget::ListBox { items, width, .. } => {
            let widest = items.iter().map(|i| text_width(i)).fold(0.0, f64::max) + 20.0;
            (width.unwrap_or(widest.max(FIELD_WIDTH)), ROW * items.len().max(1) as f64 + 2.0)
        }
        Widget::Row(children) => {
            let sizes: Vec<(f64, f64)> = children.iter().map(measure).collect();
            let w = sizes.iter().map(|s| s.0).sum::<f64>() + GAP * sizes.len().saturating_sub(1) as f64;
            (w, sizes.iter().map(|s| s.1).fold(0.0, f64::max))
        }
        Widget::Column(children) => {
            let sizes: Vec<(f64, f64)> = children.iter().map(measure).collect();
            let h = sizes.iter().map(|s| s.1).sum::<f64>() + GAP * sizes.len().saturating_sub(1) as f64;
            (sizes.iter().map(|s| s.0).fold(0.0, f64::max), h)
        }
    }
}

/// Every widget of the tree with its place, parents before their children.
pub fn layout(root: &Widget) -> Vec<Placed<'_>> {
    let mut out = Vec::new();
    place(root, PADDING, PADDING, Vec::new(), &mut out);
    out
}

fn place<'a>(w: &'a Widget, x: f64, y: f64, path: Vec<usize>, out: &mut Vec<Placed<'a>>) {
    let (width, height) = measure(w);
    out.push(Placed { x, y, w: width, h: height, widget: w, path: path.clone() });
    match w {
        Widget::Row(children) => {
            let mut cx = x;
            for (i, c) in children.iter().enumerate() {
                let (cw, ch) = measure(c);
                // Centered in the height of the row: a label beside a field is on its line.
                place(c, cx, y + ((height - ch) / 2.0).floor(), [path.clone(), vec![i]].concat(), out);
                cx += cw + GAP;
            }
        }
        Widget::Column(children) => {
            let mut cy = y;
            for (i, c) in children.iter().enumerate() {
                place(c, x, cy, [path.clone(), vec![i]].concat(), out);
                cy += measure(c).1 + GAP;
            }
        }
        _ => {}
    }
}

/// What the program keeps of the window beside its state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ui {
    /// The path of the text field that receives the keys.
    pub focus: Option<Vec<usize>>,
    pub mouse: Option<(f64, f64)>,
}

/// What an action of the user asks.
#[derive(Clone)]
pub enum Action {
    /// Send this message to `update`.
    Send(Value),
    /// Send the message that this function gives for this value.
    Call(Value, Value),
}

impl PartialEq for Action {
    fn eq(&self, other: &Action) -> bool {
        match (self, other) {
            (Action::Send(a), Action::Send(b)) => a.equals(b),
            (Action::Call(f, x), Action::Call(g, y)) => f.equals(g) && x.equals(y),
            _ => false,
        }
    }
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::Send(m) => write!(f, "Send({})", m.repr()),
            Action::Call(g, x) => write!(f, "Call({}, {})", g.repr(), x.repr()),
        }
    }
}

/// The widget at a point, the deepest one.
fn hit<'a, 'b>(placed: &'b [Placed<'a>], x: f64, y: f64) -> Option<&'b Placed<'a>> {
    placed.iter().rev().find(|p| !matches!(p.widget, Widget::Row(_) | Widget::Column(_)) && p.contains(x, y))
}

fn find<'a, 'b>(placed: &'b [Placed<'a>], path: &[usize]) -> Option<&'b Placed<'a>> {
    placed.iter().find(|p| p.path == path)
}

impl Ui {
    /// Forgets the focus if its text field is gone from the view.
    pub fn refresh(&mut self, placed: &[Placed]) {
        if let Some(path) = &self.focus {
            if !find(placed, path).is_some_and(|p| matches!(p.widget, Widget::TextField { .. })) {
                self.focus = None;
            }
        }
    }

    /// A click at (`x`, `y`): the message of the widget there, if any. A
    /// click on a text field gives it the keyboard.
    pub fn click(&mut self, placed: &[Placed], x: f64, y: f64) -> Option<Action> {
        let target = hit(placed, x, y);
        self.focus = target.filter(|p| matches!(p.widget, Widget::TextField { .. })).map(|p| p.path.clone());
        match target?.widget {
            Widget::Button { message, .. } | Widget::Checkbox { message, .. } => Some(Action::Send(message.clone())),
            Widget::ListBox { items, on_select, .. } => {
                let p = target?;
                let i = ((y - p.y - 1.0) / ROW).floor();
                (i >= 0.0 && (i as usize) < items.len()).then(|| Action::Call(on_select.clone(), Value::Int(i as i64)))
            }
            _ => None,
        }
    }

    fn focused<'a>(&self, placed: &[Placed<'a>]) -> Option<&'a Widget> {
        find(placed, self.focus.as_ref()?).map(|p| p.widget)
    }

    /// Text typed on the keyboard: the new text of the focused field.
    pub fn typed(&self, placed: &[Placed], text: &str) -> Option<Action> {
        match self.focused(placed)? {
            Widget::TextField { value, on_change, .. } => Some(Action::Call(on_change.clone(), Value::text(&format!("{value}{text}")))),
            _ => None,
        }
    }

    /// A key that is not a character (`backspace`, `enter`, `tab`, `escape`).
    pub fn key(&mut self, placed: &[Placed], key: &str) -> Option<Action> {
        if key == "tab" {
            let fields: Vec<&Vec<usize>> =
                placed.iter().filter(|p| matches!(p.widget, Widget::TextField { .. })).map(|p| &p.path).collect();
            let next = match self.focus.as_ref().and_then(|f| fields.iter().position(|p| *p == f)) {
                Some(i) => fields.get((i + 1) % fields.len()),
                None => fields.first(),
            };
            self.focus = next.map(|p| (*p).clone());
            return None;
        }
        if key == "escape" {
            self.focus = None;
            return None;
        }
        match (self.focused(placed)?, key) {
            (Widget::TextField { value, on_change, .. }, "backspace") => {
                let mut v = value.clone();
                v.pop()?;
                Some(Action::Call(on_change.clone(), Value::text(&v)))
            }
            (Widget::TextField { on_enter: Some(m), .. }, "enter") => Some(Action::Send(m.clone())),
            _ => None,
        }
    }

    /// Draws the widgets on a canvas cleared with the background.
    pub fn paint(&self, canvas: &mut Canvas, placed: &[Placed]) {
        let hovered = self.mouse.and_then(|(x, y)| hit(placed, x, y)).map(|p| p.path.clone());
        for p in placed {
            let hover = hovered.as_ref() == Some(&p.path);
            let focus = self.focus.as_ref() == Some(&p.path);
            paint_one(canvas, p, hover, focus, self.mouse);
        }
    }
}

fn rect(c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, color: Color) {
    c.fill_rect(x, y, w, h, color);
}

fn frame(c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, color: Color, thickness: f64) {
    c.draw(&Shape::Rect { x, y, w, h, color, fill: false, thickness });
}

fn paint_one(c: &mut Canvas, p: &Placed, hover: bool, focus: bool, mouse: Option<(f64, f64)>) {
    let (x, y, w, h) = (p.x, p.y, p.w, p.h);
    let text_y = |height: f64| y + ((height - FONT as f64) / 2.0).floor();
    match p.widget {
        Widget::Label { text, color } => c.text(x, y + ((h - text_size(text, FONT).1 as f64) / 2.0).floor(), text, FONT, *color),
        Widget::Button { text, .. } => {
            rect(c, x, y, w, h, if hover { HOVER } else { SURFACE });
            frame(c, x, y, w, h, if hover { ACCENT } else { BORDER }, 1.0);
            let tx = x + ((w - text_width(text)) / 2.0).floor();
            c.text(tx, text_y(h), text, FONT, if hover { ACCENT } else { INK });
        }
        Widget::TextField { value, placeholder, .. } => {
            rect(c, x, y, w, h, SURFACE);
            frame(c, x, y, w, h, if focus { ACCENT } else { BORDER }, if focus { 2.0 } else { 1.0 });
            // The end of a text longer than the field: the place where one types.
            let room = ((w - 20.0) / (2.0 * 8.0)).max(0.0) as usize;
            let chars: Vec<char> = value.chars().collect();
            let shown: String = chars[chars.len().saturating_sub(room)..].iter().collect();
            if shown.is_empty() && !focus {
                let hint: String = placeholder.chars().take(room).collect();
                c.text(x + 10.0, text_y(h), &hint, FONT, FAINT);
            } else {
                c.text(x + 10.0, text_y(h), &shown, FONT, INK);
            }
            if focus {
                rect(c, x + 10.0 + text_width(&shown) + 1.0, y + 7.0, 2.0, h - 14.0, ACCENT);
            }
        }
        Widget::Checkbox { text, checked, .. } => {
            let by = y + ((h - BOX) / 2.0).floor();
            if *checked {
                rect(c, x, by, BOX, BOX, ACCENT);
                let white = Color::rgb(255, 255, 255);
                let line = |c: &mut Canvas, x1, y1, x2, y2| c.draw(&Shape::Line { x1, y1, x2, y2, color: white, thickness: 3.0 });
                line(c, x + 5.0, by + 10.0, x + 8.5, by + 14.0);
                line(c, x + 8.5, by + 14.0, x + 15.0, by + 6.0);
            } else {
                rect(c, x, by, BOX, BOX, SURFACE);
                frame(c, x, by, BOX, BOX, if hover { ACCENT } else { BORDER }, if hover { 2.0 } else { 1.0 });
            }
            c.text(x + BOX + 8.0, text_y(h), text, FONT, INK);
        }
        Widget::ListBox { items, selected, .. } => {
            rect(c, x, y, w, h, SURFACE);
            let under = mouse.filter(|_| hover).map(|(_, my)| ((my - y - 1.0) / ROW).floor() as i64);
            for (i, item) in items.iter().enumerate() {
                let ry = y + 1.0 + i as f64 * ROW;
                let (bg, ink) = if *selected == Some(i) {
                    (Some(ACCENT), Color::rgb(255, 255, 255))
                } else if under == Some(i as i64) {
                    (Some(HOVER), INK)
                } else {
                    (None, INK)
                };
                if let Some(bg) = bg {
                    rect(c, x + 1.0, ry, w - 2.0, ROW, bg);
                }
                let room = ((w - 20.0) / (2.0 * 8.0)).max(0.0) as usize;
                let shown: String = item.chars().take(room).collect();
                c.text(x + 10.0, ry + ((ROW - FONT as f64) / 2.0).floor(), &shown, FONT, ink);
            }
            frame(c, x, y, w, h, BORDER, 1.0);
        }
        Widget::Row(_) | Widget::Column(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbol::Sym;

    fn sym(s: &str) -> Value {
        Value::Symbol(Sym::new(s))
    }

    fn label(t: &str) -> Widget {
        Widget::Label { text: t.into(), color: INK }
    }

    fn view() -> Widget {
        Widget::Column(vec![
            label("Count: 3"),
            Widget::Row(vec![
                Widget::Button { text: "+".into(), message: sym("more"), width: None },
                Widget::Button { text: "-".into(), message: sym("less"), width: None },
            ]),
            Widget::TextField {
                value: "ab".into(),
                on_change: sym("edit"),
                on_enter: Some(sym("add")),
                width: 240.0,
                placeholder: String::new(),
            },
            Widget::Checkbox { text: "Done".into(), checked: false, message: sym("toggle") },
            Widget::ListBox { items: vec!["one".into(), "two".into()], selected: Some(0), on_select: sym("pick"), width: None },
        ])
    }

    #[test]
    fn widgets_are_placed_in_columns_and_rows() {
        let v = view();
        let placed = layout(&v);
        let at = |path: &[usize]| {
            let p = placed.iter().find(|p| p.path == path).unwrap();
            (p.x, p.y, p.w, p.h)
        };
        assert_eq!(at(&[0]), (16.0, 16.0, 128.0, 24.0));
        // The row is under the label: 16 + 24 + 10; its second button after the first and a gap.
        assert_eq!(at(&[1, 0]), (16.0, 50.0, 44.0, 32.0));
        assert_eq!(at(&[1, 1]), (70.0, 50.0, 44.0, 32.0));
        assert_eq!(at(&[2]), (16.0, 92.0, 240.0, 32.0));
        assert_eq!(at(&[3]), (16.0, 134.0, 92.0, 24.0));
        assert_eq!(at(&[4]), (16.0, 168.0, 240.0, 58.0));
    }

    #[test]
    fn a_click_sends_the_message_of_the_widget_under_it() {
        let v = view();
        let placed = layout(&v);
        let mut ui = Ui::default();
        assert_eq!(ui.click(&placed, 20.0, 60.0), Some(Action::Send(sym("more"))));
        assert_eq!(ui.click(&placed, 113.0, 81.0), Some(Action::Send(sym("less"))));
        // Between the two buttons, and on a label: nothing.
        assert_eq!(ui.click(&placed, 65.0, 60.0), None);
        assert_eq!(ui.click(&placed, 20.0, 20.0), None);
        assert_eq!(ui.click(&placed, 100.0, 140.0), Some(Action::Send(sym("toggle"))));
        // The second item of the list.
        assert_eq!(ui.click(&placed, 30.0, 168.0 + 1.0 + 28.0 + 5.0), Some(Action::Call(sym("pick"), Value::Int(1))));
        assert_eq!(ui.click(&placed, 30.0, 170.0), Some(Action::Call(sym("pick"), Value::Int(0))));
    }

    #[test]
    fn the_keyboard_goes_to_the_clicked_text_field() {
        let v = view();
        let placed = layout(&v);
        let mut ui = Ui::default();
        assert_eq!(ui.typed(&placed, "c"), None);
        assert_eq!(ui.click(&placed, 30.0, 100.0), None);
        assert_eq!(ui.focus, Some(vec![2]));
        assert_eq!(ui.typed(&placed, "c"), Some(Action::Call(sym("edit"), Value::text("abc"))));
        assert_eq!(ui.key(&placed, "backspace"), Some(Action::Call(sym("edit"), Value::text("a"))));
        assert_eq!(ui.key(&placed, "enter"), Some(Action::Send(sym("add"))));
        assert_eq!(ui.key(&placed, "escape"), None);
        assert_eq!(ui.focus, None);
        ui.key(&placed, "tab");
        assert_eq!(ui.focus, Some(vec![2]));
        // A view without the field forgets the focus.
        let other = label("gone");
        ui.refresh(&layout(&other));
        assert_eq!(ui.focus, None);
    }

    #[test]
    fn painting_draws_each_widget() {
        let v = view();
        let placed = layout(&v);
        let mut c = Canvas::new(300, 240, BACKGROUND);
        let ui = Ui { focus: Some(vec![2]), mouse: Some((20.0, 60.0)) };
        ui.paint(&mut c, &placed);
        // The hovered button is lit, the other one is white; the field has the blue border of the focus.
        assert_eq!(c.get(18, 52), Some(HOVER));
        assert_eq!(c.get(72, 52), Some(SURFACE));
        assert_eq!(c.get(17, 93), Some(ACCENT));
        // The selected item of the list is blue.
        assert_eq!(c.get(250, 175), Some(ACCENT));
    }
}
