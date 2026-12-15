use eframe::egui;
use jereide_settings::{accent, dialog_width, hover_bg, surface_bg, text_default};

pub struct PaletteItem {
    pub code: &'static str,
}

pub struct Palette {
    items: Vec<PaletteItem>,
    filter: String,
    selected_index: usize,
    search_focused: bool,
    last_mouse_pos: Option<egui::Pos2>,
    previous_focus: Option<egui::Id>,
    was_open: bool,
    cached_filter: Option<String>,
    cached_indices: Vec<usize>,
}

impl Palette {
    pub fn new(items: Vec<PaletteItem>) -> Self {
        Self {
            items,
            filter: String::new(),
            selected_index: 0,
            search_focused: false,
            last_mouse_pos: None,
            previous_focus: None,
            was_open: false,
            cached_filter: None,
            cached_indices: Vec::new(),
        }
    }

    fn filtered_indices(&mut self) -> &[usize] {
        let filter_changed = self
            .cached_filter
            .as_ref()
            .map_or(true, |c| c != &self.filter);
        if !filter_changed {
            return &self.cached_indices;
        }
        self.cached_filter = Some(self.filter.clone());
        if self.filter.is_empty() {
            self.cached_indices.clear();
            self.cached_indices.extend(0..self.items.len());
        } else {
            let lower = self.filter.to_lowercase();
            self.cached_indices.clear();
            self.cached_indices.extend(
                self.items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.code.to_lowercase().contains(&lower))
                    .map(|(i, _)| i),
            );
        }
        &self.cached_indices
    }

    pub fn render(
        &mut self,
        ctx: &egui::Context,
        title: &str,
        open: &mut bool,
    ) -> Option<&'static str> {
        if !*open {
            if self.was_open {
                self.was_open = false;
                if let Some(id) = self.previous_focus {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
            }
            return None;
        }

        self.was_open = true;
        if !self.search_focused {
            self.previous_focus = ctx.memory(|m| m.focused());
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            *open = false;
            if let Some(id) = self.previous_focus {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            return None;
        }

        let mut chosen: Option<&'static str> = None;

        let dim_rect = ctx.viewport_rect();
        let clicked_outside = egui::Area::new(egui::Id::unique("palette_dismiss"))
            .order(egui::Order::Foreground)
            .fixed_pos(dim_rect.min)
            .show(ctx, |ui| ui.allocate_rect(dim_rect, egui::Sense::click()))
            .inner
            .clicked();

        if clicked_outside {
            *open = false;
            if let Some(id) = self.previous_focus {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            return None;
        }

        let window_width = dialog_width() + 120.0;

        egui::Window::new(title)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size([window_width, 300.0])
            .order(egui::Order::Tooltip)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let resp = ui.add_sized(
                    egui::vec2(ui.available_width(), 0.0),
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Execute a command…")
                        .desired_width(f32::INFINITY)
                        .return_key(None),
                );
                if !self.search_focused {
                    resp.request_focus();
                    self.search_focused = true;
                }

                ui.add_space(6.0);

                let indices = self.filtered_indices().to_vec();
                if self.selected_index >= indices.len() && !indices.is_empty() {
                    self.selected_index = indices.len() - 1;
                }

                let nav_up = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp));
                let nav_down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
                let confirm = ctx.input(|i| i.key_pressed(egui::Key::Enter));

                if nav_up {
                    self.selected_index = self.selected_index.saturating_sub(1);
                }
                if nav_down {
                    self.selected_index =
                        (self.selected_index + 1).min(indices.len().saturating_sub(1));
                }

                let mouse_pos = ctx.input(|i| i.pointer.hover_pos());
                let mouse_moved = mouse_pos != self.last_mouse_pos;
                if mouse_moved {
                    self.last_mouse_pos = mouse_pos;
                }

                let style = ui.style_mut();
                style.spacing.scroll = {
                    let mut s = egui::style::ScrollStyle::floating();
                    s.kinetic.rubber_band = false;
                    s
                };

                let nav_key = nav_up || nav_down;
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        let mut selected_rect: Option<egui::Rect> = None;
                        for (i, &item_idx) in indices.iter().enumerate() {
                            let item = &self.items[item_idx];
                            let selected = i == self.selected_index;
                            let text_color = if selected {
                                surface_bg()
                            } else {
                                text_default()
                            };

                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 28.0),
                                egui::Sense::click(),
                            );

                            if selected {
                                ui.painter().rect_filled(rect, 4.0, accent());
                            } else if resp.hovered() {
                                ui.painter().rect_filled(rect, 4.0, hover_bg());
                            }

                            if selected {
                                selected_rect = Some(rect);
                            }

                            if resp.hovered() && mouse_moved && !nav_key {
                                self.selected_index = i;
                            }

                            ui.painter().text(
                                egui::pos2(rect.min.x + 8.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                item.code,
                                egui::FontId::proportional(14.0),
                                text_color,
                            );

                            if resp.clicked() {
                                chosen = Some(item.code);
                            }
                        }
                        if nav_key {
                            if let Some(rect) = selected_rect {
                                ui.scroll_to_rect(rect, None);
                            }
                        }
                    });

                if confirm && !indices.is_empty() {
                    chosen = Some(self.items[indices[self.selected_index]].code);
                }
            });

        if chosen.is_some() {
            *open = false;
            if let Some(id) = self.previous_focus {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }

        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_indices_all_when_empty_filter() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem { code: "file: save" },
            PaletteItem {
                code: "editor: copy",
            },
        ]);
        assert_eq!(palette.filtered_indices(), vec![0, 1, 2]);
    }

    #[test]
    fn filtered_indices_matches_substring() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem { code: "file: open" },
            PaletteItem {
                code: "editor: copy",
            },
            PaletteItem {
                code: "editor: paste",
            },
        ]);
        palette.filter = "editor".to_string();
        assert_eq!(palette.filtered_indices(), vec![2, 3]);
    }

    #[test]
    fn filtered_indices_case_insensitive() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "File: New" },
            PaletteItem { code: "file: open" },
        ]);
        palette.filter = "file".to_string();
        assert_eq!(palette.filtered_indices().len(), 2);
    }

    #[test]
    fn filtered_indices_no_match_returns_empty() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem { code: "file: save" },
        ]);
        palette.filter = "zzzzz".to_string();
        assert!(palette.filtered_indices().is_empty());
    }

    #[test]
    fn palette_new_initial_state() {
        let palette = Palette::new(vec![PaletteItem { code: "a" }, PaletteItem { code: "b" }]);
        assert_eq!(palette.filter, "");
        assert_eq!(palette.selected_index, 0);
        assert!(!palette.search_focused);
        assert!(palette.previous_focus.is_none());
        assert!(!palette.was_open);
    }

    #[test]
    fn palette_empty_items() {
        let mut palette = Palette::new(vec![]);
        assert!(palette.filtered_indices().is_empty());
    }

    #[test]
    fn filtered_indices_partial_code_match() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem { code: "file: save" },
            PaletteItem {
                code: "file: save as",
            },
            PaletteItem {
                code: "editor: paste",
            },
        ]);
        palette.filter = "save".to_string();
        assert_eq!(palette.filtered_indices(), vec![1, 2]);
    }

    #[test]
    fn filtered_indices_colon_query() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem {
                code: "editor: copy",
            },
        ]);
        palette.filter = "edit".to_string();
        assert_eq!(palette.filtered_indices(), vec![1]);
    }

    #[test]
    fn filtered_indices_duplicate_codes() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: save" },
            PaletteItem { code: "file: save" },
        ]);
        palette.filter = "save".to_string();
        assert_eq!(palette.filtered_indices(), vec![0, 1]);
    }

    #[test]
    fn selected_index_clamped_when_out_of_bounds() {
        let mut palette = Palette::new(vec![PaletteItem { code: "a" }, PaletteItem { code: "b" }]);
        palette.filter = "zzzzz".to_string();
        palette.selected_index = 5;
        let indices = palette.filtered_indices();
        assert!(indices.is_empty());
    }

    #[test]
    fn filtered_indices_exact_match() {
        let mut palette = Palette::new(vec![
            PaletteItem { code: "file: new" },
            PaletteItem { code: "file: save" },
        ]);
        palette.filter = "file: new".to_string();
        assert_eq!(palette.filtered_indices(), vec![0]);
    }

    #[test]
    fn palette_multiple_instances_independent_state() {
        let mut a = Palette::new(vec![PaletteItem { code: "x" }]);
        let mut b = Palette::new(vec![PaletteItem { code: "y" }]);
        a.filter = "x".to_string();
        assert_eq!(a.filtered_indices(), vec![0]);
        b.filter = "z".to_string();
        assert!(b.filtered_indices().is_empty());
    }
}
