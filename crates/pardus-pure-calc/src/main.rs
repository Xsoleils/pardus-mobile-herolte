//! Pardus Pure Hesap — Native Rust + GTK4 thumb-first mobile Calculator.

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Grid, Label, Orientation,
};
use pardus_pure_core::theme::APP_GTK4_CSS;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct CalcState {
    acc: Option<f64>,
    op: Option<char>,
    cur: String,
    fresh: bool,
}

impl CalcState {
    fn display(&self) -> String {
        if self.cur.is_empty() {
            "0".into()
        } else {
            self.cur.clone()
        }
    }

    fn press(&mut self, key: &str) {
        match key {
            "C" => {
                *self = Self::default();
            }
            "⌫" => {
                self.cur.pop();
            }
            "+" | "−" | "×" | "÷" => {
                let val: f64 = self.cur.parse().unwrap_or(0.0);
                if let (Some(a), Some(op)) = (self.acc, self.op) {
                    self.acc = Some(eval_bin(a, val, op));
                } else {
                    self.acc = Some(val);
                }
                self.op = key.chars().next();
                self.fresh = true;
            }
            "=" => {
                if let (Some(a), Some(op)) = (self.acc, self.op) {
                    let b: f64 = self.cur.parse().unwrap_or(0.0);
                    let res = eval_bin(a, b, op);
                    self.cur = format_num(res);
                    self.acc = None;
                    self.op = None;
                    self.fresh = true;
                }
            }
            "%" => {
                let v: f64 = self.cur.parse().unwrap_or(0.0);
                self.cur = format_num(v / 100.0);
            }
            "." => {
                if self.fresh {
                    self.cur = "0.".into();
                    self.fresh = false;
                } else if !self.cur.contains('.') {
                    if self.cur.is_empty() {
                        self.cur.push('0');
                    }
                    self.cur.push('.');
                }
            }
            d => {
                if self.fresh {
                    self.cur.clear();
                    self.fresh = false;
                }
                if self.cur == "0" {
                    self.cur.clear();
                }
                self.cur.push_str(d);
            }
        }
    }
}

fn eval_bin(a: f64, b: f64, op: char) -> f64 {
    match op {
        '+' => a + b,
        '−' => a - b,
        '×' => a * b,
        '÷' => {
            if b.abs() < f64::EPSILON {
                f64::NAN
            } else {
                a / b
            }
        }
        _ => b,
    }
}

fn format_num(v: f64) -> String {
    if !v.is_finite() {
        return "Hata".into();
    }
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.6}", v)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    provider.load_from_data(APP_GTK4_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let state = Rc::new(RefCell::new(CalcState::default()));
    let root = GtkBox::new(Orientation::Vertical, 10);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(14);
    root.set_margin_end(14);

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    root.append(&spacer);

    let expr_lbl = Label::new(Some(""));
    expr_lbl.set_xalign(1.0);
    expr_lbl.add_css_class("calc-expr");
    root.append(&expr_lbl);

    let disp_lbl = Label::new(Some("0"));
    disp_lbl.set_xalign(1.0);
    disp_lbl.add_css_class("calc-display");
    root.append(&disp_lbl);

    let grid = Grid::new();
    grid.set_row_spacing(10);
    grid.set_column_spacing(10);
    grid.set_row_homogeneous(true);
    grid.set_column_homogeneous(true);

    let rows = [
        ["C", "⌫", "%", "÷"],
        ["7", "8", "9", "×"],
        ["4", "5", "6", "−"],
        ["1", "2", "3", "+"],
        ["0", ".", "00", "="],
    ];

    for (r, row) in rows.iter().enumerate() {
        for (c, &key) in row.iter().enumerate() {
            let btn = Button::with_label(key);
            btn.add_css_class("calc-key");
            if matches!(key, "C" | "⌫" | "%" | "÷" | "×" | "−" | "+") {
                btn.add_css_class("calc-key-op");
            } else if key == "=" {
                btn.add_css_class("calc-key-eq");
            }

            let st = Rc::clone(&state);
            let dl = disp_lbl.clone();
            let el = expr_lbl.clone();
            let k = key.to_string();
            btn.connect_clicked(move |_| {
                let mut s = st.borrow_mut();
                s.press(&k);
                dl.set_text(&s.display());
                let expr = match (s.acc, s.op) {
                    (Some(a), Some(op)) => format!("{} {}", format_num(a), op),
                    _ => String::new(),
                };
                el.set_text(&expr);
            });
            grid.attach(&btn, c as i32, r as i32, 1, 1);
        }
    }
    root.append(&grid);

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Pardus Hesap")
        .decorated(false)
        .default_width(480)
        .default_height(780)
        .child(&root)
        .build();
    win.present();
}

fn main() {
    let app = Application::builder()
        .application_id("tr.org.pardus.PureCalc")
        .build();
    app.connect_activate(build_ui);
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_evaluates_basic_ops() {
        let mut s = CalcState::default();
        s.press("1");
        s.press("2");
        s.press("+");
        s.press("8");
        s.press("=");
        assert_eq!(s.display(), "20");
    }
}
