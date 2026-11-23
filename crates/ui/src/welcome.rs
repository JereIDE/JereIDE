use std::sync::{Arc, OnceLock};

use eframe::egui;
use jereide_data::data_dir;
use jereide_settings::{
    compose_view_font_size, editor_font_size, text_muted, text_primary, text_secondary,
};

const ICON_SIZE: f32 = 48.0;
const ICON_GAP: f32 = 16.0;
const SUBTITLE_GAP: f32 = 6.0;
const ACTION_HEIGHT: f32 = 28.0;
const ACTION_EXTRA_WIDTH: f32 = 100.0;

fn action_width(ui: &egui::Ui) -> f32 {
    let margin = ui.style().spacing.window_margin;
    200.0 + ACTION_EXTRA_WIDTH - margin.left as f32 - margin.right as f32
}

fn app_icon() -> egui::Image<'static> {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    let bytes = BYTES.get_or_init(|| {
        data_dir()
            .map(|dir| std::fs::read(dir.join("AppIcon.png")).unwrap_or_default())
            .unwrap_or_default()
    });
    egui::Image::from_bytes("AppIcon.png", bytes.clone()).max_height(ICON_SIZE)
}

struct WelcomeLayout {
    main: Arc<egui::Galley>,
    sub: Arc<egui::Galley>,
    icon_pos: egui::Pos2,
    main_pos: egui::Pos2,
    sub_pos: egui::Pos2,
    size: egui::Vec2,
}

impl WelcomeLayout {
    fn new(ui: &egui::Ui) -> Self {
        let main_font = egui::FontId::proportional(compose_view_font_size());
        let title = "Welcome to JereIDE ";
        let version = format!("v{}", env!("CARGO_PKG_VERSION"));
        let main_end = title.len();

        let mut job = egui::text::LayoutJob::default();
        job.text = format!("{title}{version}");
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(main_end),
            format: egui::TextFormat::simple(main_font.clone(), text_primary()),
        });
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: egui::text::ByteIndex(main_end)..egui::text::ByteIndex(job.text.len()),
            format: egui::TextFormat::simple(main_font, text_secondary()),
        });
        let main = ui.fonts_mut(|f| f.layout_job(job));
        let sub = ui.fonts_mut(|f| {
            f.layout_job(egui::text::LayoutJob::simple(
                "The ready-to-use editor nobody uses".to_owned(),
                egui::FontId::proportional(editor_font_size()),
                text_muted(),
                f32::INFINITY,
            ))
        });

        let text_w = main.size().x.max(sub.size().x);
        let text_h = main.size().y + SUBTITLE_GAP + sub.size().y;
        let size = egui::vec2(ICON_SIZE + ICON_GAP + text_w, ICON_SIZE.max(text_h));

        let text_x = ICON_SIZE + ICON_GAP;
        let text_y = (size.y - text_h) / 2.0;

        Self {
            icon_pos: egui::pos2(0.0, (size.y - ICON_SIZE) / 2.0),
            main_pos: egui::pos2(text_x, text_y),
            sub_pos: egui::pos2(text_x, text_y + main.size().y + SUBTITLE_GAP),
            main,
            sub,
            size,
        }
    }
}

pub fn welcome_ui(ui: &mut egui::Ui) {
    let layout = WelcomeLayout::new(ui);
    draw_welcome(ui, &layout);
}

fn draw_welcome(ui: &mut egui::Ui, layout: &WelcomeLayout) {
    let (rect, _) = ui.allocate_exact_size(layout.size, egui::Sense::hover());
    let origin = rect.min;

    let _ = ui.put(
        egui::Rect::from_min_size(
            origin + layout.icon_pos.to_vec2(),
            egui::Vec2::splat(ICON_SIZE),
        ),
        app_icon(),
    );

    let painter = ui.painter();
    painter.galley(
        origin + layout.main_pos.to_vec2(),
        layout.main.clone(),
        text_primary(),
    );
    painter.galley(
        origin + layout.sub_pos.to_vec2(),
        layout.sub.clone(),
        text_muted(),
    );
}

pub fn render_welcome_view(ui: &mut egui::Ui) {
    let area = ui.available_rect_before_wrap();
    let layout = WelcomeLayout::new(ui);
    let top = ((area.height() - layout.size.y) * 0.5).max(0.0);

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.add_space(top);
        draw_welcome(ui, &layout);
        ui.add_space(15.0);
        if ui
            .add_sized(
                egui::vec2(action_width(ui).min(ui.available_width()), ACTION_HEIGHT),
                egui::Button::new("Click Me"),
            )
            .clicked()
        {
            println!("hi");
        }
    });
}
