use eframe::egui;
use jereide_core::constants::{
    TAB_BORDER_WIDTH, TITLE_BAR_FULLSCREEN_SPACE, TITLE_BAR_HEIGHT, TITLE_BAR_POPUP_GAP,
    TITLE_BAR_TRAFFIC_SPACE,
};
use jereide_core::{AppState, CurrentView};
use jereide_settings::{border, elevated_bg, title_bar_font_size};
use jereide_widgets::icon;

pub fn render_title_bar(state: &mut AppState, ui: &mut egui::Ui, is_fullscreen: bool) {
    let available = ui.available_size();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(available.x, TITLE_BAR_HEIGHT),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(rect, 0.0, elevated_bg());
    ui.painter().rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.bottom() - TAB_BORDER_WIDTH),
            egui::vec2(rect.width(), TAB_BORDER_WIDTH),
        ),
        0.0,
        border(),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.style_mut().text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(title_bar_font_size()),
        );

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            #[cfg(target_os = "macos")]
            {
                if is_fullscreen {
                    ui.add_space(TITLE_BAR_FULLSCREEN_SPACE);
                } else {
                    ui.add_space(TITLE_BAR_TRAFFIC_SPACE);
                }
            }

            // There's no traffic lights, why do that anyways?
            #[cfg(target_os = "windows")]
            ui.add_space(TITLE_BAR_FULLSCREEN_SPACE);

            let choose_project_resp = ui.button("Open…").on_hover_text("Open File/Project");

            egui::Popup::menu(&choose_project_resp)
                .gap(TITLE_BAR_POPUP_GAP)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                .show(|ui| {
                    ui.vertical(|ui| {
                        if ui.button("Open File").clicked() {
                            state.pending_open = true
                        }
                        if ui.button("Open Project").clicked() {
                            state.pending_open_project = true
                        }
                    });
                });

            if ui
                .selectable_label(state.current_view == CurrentView::Code, "Code")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                state.switch_to_view(CurrentView::Code);
            }
            if ui
                .add(egui::Button::selectable(
                    state.current_view == CurrentView::Compose,
                    egui::RichText::new(format!("Compose {}", icon::text("sparkle"))),
                ))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                state.switch_to_view(CurrentView::Compose);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(TITLE_BAR_FULLSCREEN_SPACE);

                // TODO: I probably need the actual user icon thingy, perhaps from GitHub or Gravatar?
                let d = 20.0;
                let usericon_clicked = ui
                    .add_sized(
                        egui::vec2(d, d),
                        egui::Button::new(egui::RichText::new(icon::text("person")).size(14.0))
                            .corner_radius(d / 2.0),
                    )
                    .on_hover_text("Show User Menu");
                usericon_clicked.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Show User Menu")
                });
                egui::Popup::menu(&usericon_clicked)
                    .gap(TITLE_BAR_POPUP_GAP)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                    .show(|ui| {
                        ui.vertical(|ui| {
                            let _ = ui.button("Username");
                            if ui.button("Settings...").clicked() {
                                state.pending_open_settings = true;
                            }
                            if ui.button("Star us on GitHub").clicked() {
                                ui.ctx().open_url(egui::OpenUrl {
                                    url: String::from("https://github.com/jeremy-qian/jereide"),
                                    new_tab: true,
                                });
                            }
                        });
                    });
            });
        });
    });
}
