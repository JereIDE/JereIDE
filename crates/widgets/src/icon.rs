use std::collections::HashMap;
use std::sync::OnceLock;

use eframe::egui::{self, Color32, FontId, Rect};
use jereide_data::data_dir;

const PUA_START: u32 = 0xE000;
const HEIGHT_EM: f32 = 1.1;
const BASELINE_OFFSET_EM: f32 = -0.2;

fn names() -> &'static [String] {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut names = data_dir()
            .and_then(|dir| {
                std::fs::read_dir(dir.join("icons")).ok().map(|entries| {
                    entries
                        .filter_map(|entry| entry.ok())
                        .filter_map(|entry| {
                            entry
                                .file_name()
                                .into_string()
                                .ok()
                                .and_then(|file| file.strip_suffix(".svg").map(str::to_string))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .unwrap_or_default();
        names.sort();
        names
    })
}

fn glyphs() -> &'static HashMap<String, char> {
    static GLYPHS: OnceLock<HashMap<String, char>> = OnceLock::new();
    GLYPHS.get_or_init(|| {
        names()
            .iter()
            .enumerate()
            .filter_map(|(i, name)| {
                char::from_u32(PUA_START + i as u32).map(|ch| (name.clone(), ch))
            })
            .collect()
    })
}

pub fn glyph(name: &str) -> Option<char> {
    glyphs().get(name).copied()
}

pub fn text(name: &str) -> String {
    glyph(name).map(|ch| ch.to_string()).unwrap_or_default()
}

pub fn register(ctx: &egui::Context) {
    static REGISTERED: OnceLock<()> = OnceLock::new();
    REGISTERED.get_or_init(|| {
        let Some(dir) = data_dir() else {
            return;
        };
        for (name, ch) in glyphs() {
            let path = dir.join("icons").join(format!("{name}.svg"));
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            match egui_extras::SvgGlyph::from_bytes(&bytes) {
                Ok(glyph) => ctx.add_glyph_rasterizer(
                    glyph
                        .with_height(HEIGHT_EM)
                        .with_baseline_offset(BASELINE_OFFSET_EM)
                        .with_color(false)
                        .into_rasterizer(ch.to_string()),
                ),
                Err(err) => log::warn!("failed to parse icon {name}.svg: {err}"),
            }
        }
    });
}

pub fn paint_at(ui: &egui::Ui, name: &str, rect: Rect, color: Color32) {
    let Some(ch) = glyph(name) else {
        return;
    };
    let galley = ui.fonts_mut(|f| {
        f.layout_no_wrap(
            ch.to_string(),
            FontId::proportional(rect.height() / HEIGHT_EM),
            color,
        )
    });
    let bounds = if galley.mesh_bounds == Rect::NOTHING {
        galley.rect
    } else {
        galley.mesh_bounds
    };
    let pos = rect.center() - bounds.center().to_vec2();
    ui.painter().galley(pos, galley, color);
}
