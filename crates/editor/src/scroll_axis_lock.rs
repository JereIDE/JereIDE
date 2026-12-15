use std::cell::RefCell;

use eframe::egui;

const AXIS_LOCK_THRESHOLD: f32 = 3.0;
const GESTURE_TIMEOUT: f64 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScrollAxis {
    Horizontal,
    Vertical,
}

struct ScrollAxisLock {
    axis: Option<ScrollAxis>,
    accum: egui::Vec2,
    last_time: f64,
}

impl ScrollAxisLock {
    fn new() -> Self {
        Self {
            axis: None,
            accum: egui::Vec2::ZERO,
            last_time: 0.0,
        }
    }

    fn update(
        &mut self,
        now: f64,
        scrolling: bool,
        gesture_started: bool,
        delta: egui::Vec2,
    ) -> Option<ScrollAxis> {
        let expired = now - self.last_time > GESTURE_TIMEOUT;
        if !scrolling || gesture_started || expired {
            self.axis = None;
            self.accum = egui::Vec2::ZERO;
            self.last_time = now;
            if !scrolling {
                return None;
            }
        } else if delta != egui::Vec2::ZERO {
            self.last_time = now;
        }

        if self.axis.is_none() {
            self.accum += delta;
            if self.accum.length() < AXIS_LOCK_THRESHOLD {
                return None;
            }
            self.axis = Some(if self.accum.x.abs() > self.accum.y.abs() {
                ScrollAxis::Horizontal
            } else {
                ScrollAxis::Vertical
            });
        }

        self.axis
    }
}

thread_local! {
    static SCROLL_AXIS_LOCK: RefCell<ScrollAxisLock> = RefCell::new(ScrollAxisLock::new());
}

pub fn lock_scroll_axis(ui: &egui::Ui) {
    let over_editor = ui.rect_contains_pointer(ui.max_rect());
    let (now, scrolling, delta, gesture_started) = ui.input(|i| {
        let gesture_started = i.events.iter().any(|e| {
            matches!(
                e,
                egui::Event::MouseWheel {
                    phase: egui::TouchPhase::Start,
                    ..
                }
            )
        });
        (
            i.time,
            i.is_scrolling(),
            i.smooth_scroll_delta,
            gesture_started,
        )
    });
    let axis = SCROLL_AXIS_LOCK.with(|lock| {
        lock.borrow_mut().update(
            now,
            scrolling,
            gesture_started,
            if over_editor { delta } else { egui::Vec2::ZERO },
        )
    });

    if over_editor {
        match axis {
            Some(ScrollAxis::Horizontal) => ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0),
            Some(ScrollAxis::Vertical) => ui.input_mut(|i| i.smooth_scroll_delta.x = 0.0),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_to_dominant_direction() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(
            lock.update(0.0, true, false, egui::vec2(1.0, 5.0)),
            Some(ScrollAxis::Vertical)
        );
        assert_eq!(
            lock.update(0.01, true, false, egui::vec2(4.0, 0.0)),
            Some(ScrollAxis::Vertical)
        );
        assert_eq!(
            lock.update(0.02, true, false, egui::vec2(0.0, 3.0)),
            Some(ScrollAxis::Vertical)
        );
    }

    #[test]
    fn locks_horizontally() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(
            lock.update(0.0, true, false, egui::vec2(-5.0, 1.0)),
            Some(ScrollAxis::Horizontal)
        );
        assert_eq!(
            lock.update(0.01, true, false, egui::vec2(0.0, -6.0)),
            Some(ScrollAxis::Horizontal)
        );
    }

    #[test]
    fn waits_for_threshold() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(lock.update(0.0, true, false, egui::vec2(1.0, 0.0)), None);
        assert_eq!(lock.update(0.01, true, false, egui::vec2(1.0, 0.0)), None);
        assert_eq!(
            lock.update(0.02, true, false, egui::vec2(1.5, 0.0)),
            Some(ScrollAxis::Horizontal)
        );
    }

    #[test]
    fn resets_when_scrolling_stops() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(
            lock.update(0.0, true, false, egui::vec2(0.0, 5.0)),
            Some(ScrollAxis::Vertical)
        );
        assert_eq!(lock.update(0.01, false, false, egui::Vec2::ZERO), None);
        assert_eq!(
            lock.update(0.02, true, false, egui::vec2(5.0, 0.0)),
            Some(ScrollAxis::Horizontal)
        );
    }

    #[test]
    fn resets_on_new_gesture() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(
            lock.update(0.0, true, false, egui::vec2(0.0, 5.0)),
            Some(ScrollAxis::Vertical)
        );
        assert_eq!(
            lock.update(0.01, true, true, egui::vec2(5.0, 0.0)),
            Some(ScrollAxis::Horizontal)
        );
    }

    #[test]
    fn resets_after_timeout() {
        let mut lock = ScrollAxisLock::new();
        assert_eq!(
            lock.update(0.0, true, false, egui::vec2(0.0, 5.0)),
            Some(ScrollAxis::Vertical)
        );
        assert_eq!(
            lock.update(1.0, true, false, egui::vec2(5.0, 0.0)),
            Some(ScrollAxis::Horizontal)
        );
    }
}
