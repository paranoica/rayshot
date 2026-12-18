use std::path::{Path, PathBuf};

use crate::scene::Tool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Copy,
    CopyText,
    Save,
    SaveAs,
}

impl Button {
    pub const ALL: [Button; 4] = [Button::Copy, Button::CopyText, Button::Save, Button::SaveAs];

    pub fn name(self) -> &'static str {
        match self {
            Button::Copy => "copy",
            Button::CopyText => "copy-text",
            Button::Save => "save",
            Button::SaveAs => "save-as",
        }
    }

    pub fn from_name(name: &str) -> Option<Button> {
        Button::ALL.into_iter().find(|b| b.name() == name)
    }
}

pub const RECENT_MAX: usize = 5;
pub const BORDER_WIDTH_RANGE: (f32, f32) = (1.0, 8.0);
pub const DEFAULT_BORDER_WIDTH: f32 = 1.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Border {
    #[default]
    Dashed,
    Solid,
}

impl Border {
    pub fn name(self) -> &'static str {
        match self {
            Border::Dashed => "dashed",
            Border::Solid => "solid",
        }
    }

    pub fn from_name(name: &str) -> Option<Border> {
        match name {
            "dashed" => Some(Border::Dashed),
            "solid" => Some(Border::Solid),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub hidden: Vec<Tool>,
    pub hidden_buttons: Vec<Button>,
    pub color: Option<egui::Color32>,
    pub width: Option<f32>,
    pub recent: Vec<egui::Color32>,
    pub keys: crate::keys::Bindings,
    pub remember_selection: bool,
    pub border: Border,
    pub border_width: f32,
    pub border_color: egui::Color32,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            hidden: Vec::new(),
            hidden_buttons: Vec::new(),
            color: None,
            width: None,
            recent: Vec::new(),
            keys: crate::keys::Bindings::default(),
            remember_selection: true,
            border: Border::Dashed,
            border_width: DEFAULT_BORDER_WIDTH,
            border_color: egui::Color32::WHITE,
        }
    }
}

pub fn push_recent(
    recent: &mut Vec<egui::Color32>,
    color: egui::Color32,
    palette: &[egui::Color32],
) {
    if palette.contains(&color) {
        return;
    }
    recent.retain(|c| *c != color);
    recent.insert(0, color);
    recent.truncate(RECENT_MAX);
}

pub const WIDTH_RANGE: (f32, f32) = (1.0, 20.0);

pub fn parse(text: &str) -> Prefs {
    let mut prefs = Prefs::default();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "hidden" => {
                prefs.hidden = Vec::new();
                prefs.hidden_buttons = Vec::new();
                for name in value.split(',').map(str::trim) {
                    if let Some(tool) = Tool::from_name(name) {
                        if !prefs.hidden.contains(&tool) {
                            prefs.hidden.push(tool);
                        }
                    } else if let Some(button) = Button::from_name(name)
                        && !prefs.hidden_buttons.contains(&button)
                    {
                        prefs.hidden_buttons.push(button);
                    }
                }
            }
            "recent" => {
                prefs.recent = value
                    .split(',')
                    .filter_map(|c| parse_color(c.trim()))
                    .take(RECENT_MAX)
                    .collect();
            }
            "color" => prefs.color = parse_color(value),
            "keys" => prefs.keys = crate::keys::Bindings::from_pref(value),
            "width" => {
                prefs.width = value
                    .parse::<f32>()
                    .ok()
                    .filter(|w| w.is_finite())
                    .map(|w| w.clamp(WIDTH_RANGE.0, WIDTH_RANGE.1));
            }
            "remember-selection" => {
                prefs.remember_selection = !matches!(value, "0" | "false" | "off" | "no");
            }
            "border" => {
                if let Some(border) = Border::from_name(value) {
                    prefs.border = border;
                }
            }
            "border-width" => {
                if let Some(width) = value
                    .parse::<f32>()
                    .ok()
                    .filter(|w| w.is_finite())
                    .map(|w| w.clamp(BORDER_WIDTH_RANGE.0, BORDER_WIDTH_RANGE.1))
                {
                    prefs.border_width = width;
                }
            }
            "border-color" => {
                if let Some(color) = parse_color(value) {
                    prefs.border_color = color;
                }
            }
            _ => {}
        }
    }
    prefs
}

pub fn hex(c: egui::Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn parse_color(value: &str) -> Option<egui::Color32> {
    let hex = value.strip_prefix('#').filter(|h| h.len() == 6)?;
    let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some(egui::Color32::from_rgb(byte(0)?, byte(2)?, byte(4)?))
}

pub fn render(prefs: &Prefs) -> String {
    let hidden: Vec<&str> = prefs
        .hidden
        .iter()
        .map(|t| t.name())
        .chain(prefs.hidden_buttons.iter().map(|b| b.name()))
        .collect();
    let mut out = format!("hidden = {}\n", hidden.join(", "));
    if !prefs.recent.is_empty() {
        let recent: Vec<String> = prefs.recent.iter().map(|c| hex(*c)).collect();
        out += &format!("recent = {}\n", recent.join(", "));
    }
    if let Some(c) = prefs.color {
        out += &format!("color = {}\n", hex(c));
    }
    if let Some(w) = prefs.width {
        out += &format!("width = {w}\n");
    }
    let keys = prefs.keys.to_pref();
    if !keys.is_empty() {
        out += &format!("keys = {keys}\n");
    }
    if !prefs.remember_selection {
        out += "remember-selection = false\n";
    }
    if prefs.border != Border::Dashed {
        out += &format!("border = {}\n", prefs.border.name());
    }
    if (prefs.border_width - DEFAULT_BORDER_WIDTH).abs() > f32::EPSILON {
        out += &format!("border-width = {}\n", prefs.border_width);
    }
    if prefs.border_color != egui::Color32::WHITE {
        out += &format!("border-color = {}\n", hex(prefs.border_color));
    }
    out
}

fn path_from(xdg_config: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let base = match xdg_config.filter(|p| p.is_absolute()) {
        Some(dir) => dir.to_path_buf(),
        None => home.filter(|h| h.is_absolute())?.join(".config"),
    };
    Some(base.join("rayshot").join("editor.conf"))
}

fn path() -> Option<PathBuf> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    path_from(env("XDG_CONFIG_HOME").as_deref(), env("HOME").as_deref())
}

pub fn load() -> Prefs {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|text| parse(&text))
        .unwrap_or_default()
}

pub fn save(prefs: &Prefs) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("conf.tmp");
    if std::fs::write(&tmp, render(prefs)).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    #[test]
    fn a_saved_file_reads_back_the_same() {
        let prefs = Prefs {
            hidden: vec![Tool::Blur, Tool::Counter],
            hidden_buttons: vec![Button::SaveAs],
            color: Some(Color32::from_rgb(18, 52, 86)),
            width: Some(7.0),
            recent: vec![Color32::from_rgb(1, 2, 3), Color32::from_rgb(250, 100, 0)],
            keys: crate::keys::Bindings::from_pref("pen:Q save:Ctrl+K"),
            remember_selection: false,
            border: Border::Solid,
            border_width: 3.0,
            border_color: Color32::from_rgb(255, 60, 60),
        };
        assert_eq!(parse(&render(&prefs)), prefs);
    }

    #[test]
    fn rebound_keys_are_kept_and_defaults_are_not_written() {
        let keys = crate::keys::Bindings::from_pref("pen:Q");
        let text = render(&Prefs {
            keys: keys.clone(),
            ..Default::default()
        });
        assert!(text.contains("keys = pen:Q\n"), "{text}");
        assert_eq!(parse(&text).keys, keys);
        assert!(!render(&Prefs::default()).contains("keys"));
        assert_eq!(parse("hidden = \n").keys, crate::keys::Bindings::defaults());
    }

    #[test]
    fn buttons_and_tools_share_the_hidden_list() {
        let prefs = parse("hidden = copy, pen, save-as\n");
        assert_eq!(prefs.hidden, vec![Tool::Pen]);
        assert_eq!(prefs.hidden_buttons, vec![Button::Copy, Button::SaveAs]);
    }

    #[test]
    fn recent_colours_keep_at_most_five_valid_ones() {
        let prefs = parse("recent = #010203, bad, #0A0B0C, #111111, #222222, #333333, #444444\n");
        assert_eq!(prefs.recent.len(), RECENT_MAX);
        assert_eq!(prefs.recent[0], Color32::from_rgb(1, 2, 3));
        assert_eq!(prefs.recent[1], Color32::from_rgb(10, 11, 12));
    }

    #[test]
    fn a_new_colour_goes_first_and_a_reused_one_moves_up() {
        let palette = [Color32::RED];
        let (a, b, c) = (
            Color32::from_rgb(1, 1, 1),
            Color32::from_rgb(2, 2, 2),
            Color32::from_rgb(3, 3, 3),
        );
        let mut recent = vec![a, b];
        push_recent(&mut recent, c, &palette);
        assert_eq!(recent, vec![c, a, b]);
        push_recent(&mut recent, b, &palette);
        assert_eq!(recent, vec![b, c, a], "no duplicates");
        push_recent(&mut recent, Color32::RED, &palette);
        assert_eq!(
            recent,
            vec![b, c, a],
            "palette colours already have their own spot"
        );
        for i in 10..20 {
            push_recent(&mut recent, Color32::from_rgb(i, i, i), &palette);
        }
        assert_eq!(recent.len(), RECENT_MAX);
        assert_eq!(recent[0], Color32::from_rgb(19, 19, 19));
    }

    #[test]
    fn the_file_is_plain_and_readable() {
        let prefs = Prefs {
            hidden: vec![Tool::Pixelate],
            color: Some(Color32::from_rgb(255, 0, 171)),
            width: Some(4.0),
            ..Prefs::default()
        };
        let text = render(&prefs);
        assert!(text.contains("hidden = pixelate"), "{text}");
        assert!(text.contains("color = #FF00AB"), "{text}");
        assert!(text.contains("width = 4"), "{text}");
    }

    #[test]
    fn an_empty_or_missing_file_gives_defaults() {
        assert_eq!(parse(""), Prefs::default());
        assert!(Prefs::default().remember_selection);
        assert_eq!(Prefs::default().border, Border::Dashed);
    }

    #[test]
    fn selection_prefs_round_trip_and_ignore_garbage() {
        let prefs = parse(
            "remember-selection = false\nborder = solid\nborder-width = 3\nborder-color = #FF3C3C\n",
        );
        assert!(!prefs.remember_selection);
        assert_eq!(prefs.border, Border::Solid);
        assert_eq!(prefs.border_width, 3.0);
        assert_eq!(prefs.border_color, Color32::from_rgb(255, 60, 60));
        assert_eq!(parse(&render(&prefs)), prefs);

        let garbage = parse(
            "remember-selection = maybe\nborder = dotted\nborder-width = wide\nborder-color = red\n",
        );
        assert!(garbage.remember_selection);
        assert_eq!(garbage.border, Border::Dashed);
        assert_eq!(garbage.border_width, DEFAULT_BORDER_WIDTH);
        assert_eq!(garbage.border_color, Color32::WHITE);

        assert_eq!(
            parse("border-width = 99\n").border_width,
            BORDER_WIDTH_RANGE.1
        );
        assert_eq!(
            parse("border-width = 0\n").border_width,
            BORDER_WIDTH_RANGE.0
        );
        assert!(!render(&Prefs::default()).contains("remember-selection"));
        assert!(!render(&Prefs::default()).contains("border"));
    }

    #[test]
    fn hand_edits_and_garbage_are_tolerated() {
        let text = "# my settings\n  hidden=  blur ,  nonsense,pen \ncolor = red\nwidth = 99\nfoo = bar\nbroken line\n";
        let prefs = parse(text);
        assert_eq!(prefs.hidden, vec![Tool::Blur, Tool::Pen]);
        assert_eq!(prefs.color, None, "only #RRGGBB is understood");
        assert_eq!(prefs.width, Some(20.0), "clamped to the allowed range");
    }

    #[test]
    fn widths_below_the_range_are_raised_and_nonsense_ignored() {
        assert_eq!(parse("width = 0\n").width, Some(1.0));
        assert_eq!(parse("width = wide\n").width, None);
        assert_eq!(parse("width = NaN\n").width, None);
    }

    #[test]
    fn the_file_lives_in_the_config_dir() {
        assert_eq!(
            path_from(Some(Path::new("/cfg")), Some(Path::new("/home/u"))),
            Some(PathBuf::from("/cfg/rayshot/editor.conf"))
        );
        assert_eq!(
            path_from(None, Some(Path::new("/home/u"))),
            Some(PathBuf::from("/home/u/.config/rayshot/editor.conf"))
        );
        assert_eq!(
            path_from(Some(Path::new("relative")), Some(Path::new("/home/u"))),
            Some(PathBuf::from("/home/u/.config/rayshot/editor.conf")),
            "a relative XDG_CONFIG_HOME is ignored"
        );
        assert_eq!(path_from(None, None), None);
        assert_eq!(path_from(None, Some(Path::new(""))), None);
    }
}
