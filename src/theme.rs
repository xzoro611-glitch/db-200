use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub bg: String,
    pub panel: String,
    pub text: String,
    pub accent: String,
}

impl Theme {
    fn new(name: &str, bg: &str, panel: &str, text: &str, accent: &str) -> Self {
        Self { name: name.into(), bg: bg.into(), panel: panel.into(), text: text.into(), accent: accent.into() }
    }
    pub fn css_vars(&self) -> String {
        format!("--bg:{};--panel:{};--text:{};--accent:{}", self.bg, self.panel, self.text, self.accent)
    }
}

pub fn builtin() -> Vec<Theme> {
    vec![
        Theme::new("Deep sea", "#0d2229", "#16343d", "#e6f4f1", "#1f9e89"),
        Theme::new("Daylight", "#f5f7fb", "#ffffff", "#17202e", "#2563c9"),
        Theme::new("Plum", "#24142b", "#38203f", "#f8eafa", "#c2479a"),
    ]
}
