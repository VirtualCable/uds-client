// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Andres Schumann, aschumann at virtualcable dot es

//! Top bar of a URP session in full screen. The borderless window has no title
//! bar, so this bar carries the controls to leave full screen, minimize and
//! close the session. It shows at the top centre, like the RDP Embedded pinbar,
//! and hides when the pointer moves below it.

use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Stroke, Transform};
use wgpu_text::glyph_brush::OwnedText;
use winit::event::{DeviceId, MouseButton};

use crate::wgpu_render::{OverlayParams, OwnedSection};

const BAR_WIDTH: f64 = 262.0;
const BAR_HEIGHT: f64 = 32.0;
const SHOW_BELOW_Y: f64 = 5.0;
const SHOW_X_MIN: f64 = 0.4;
const SHOW_X_MAX: f64 = 0.6;
const BUTTON_WIDTH: f64 = 19.0;
const MINIMIZE_X: f64 = 197.0;
const RESTORE_X: f64 = 220.0;
const CLOSE_X: f64 = 243.0;
const TITLE: &str = "UDS Connection";
const TITLE_X: f64 = 8.0;
const TITLE_Y: f64 = 8.0;
const TITLE_SIZE: f64 = 16.0;
const ICON_HALF: f64 = 5.0;
const ICON_STROKE: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarAction {
    Restore,
    Minimize,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonOutcome {
    Session,
    Consumed,
    Action(BarAction),
}

#[derive(Debug, Default)]
pub struct TopBar {
    visible: bool,
    /// Where the bar was last drawn on screen, if it was. Clicks count on the bar only
    /// inside this geometry, so they match what the user sees while a new frame is
    /// pending or the window has changed size.
    shown: Option<Layout>,
    /// Set when the window changed size or scale after `shown` was drawn. The bar is still
    /// on screen, so presses on it are swallowed, but they trigger no action until a frame
    /// reaches the screen again.
    stale: bool,
    swallowed: Vec<(DeviceId, MouseButton)>,
}

impl TopBar {
    /// Shows the bar while the pointer is at the top centre. It stays shown until
    /// the pointer moves below the bar.
    pub fn pointer_moved(
        &mut self,
        pos: (f64, f64),
        window_width: u32,
        scale: f64,
        full_screen: bool,
    ) {
        let (x, y) = pos;
        let width = f64::from(window_width);
        if !full_screen {
            self.visible = false;
        } else if y < SHOW_BELOW_Y * scale && x > width * SHOW_X_MIN && x < width * SHOW_X_MAX {
            self.visible = true;
        } else if y > BAR_HEIGHT * scale {
            self.visible = false;
        }
    }

    pub fn hide(&mut self) -> bool {
        std::mem::replace(&mut self.visible, false)
    }

    /// Records what the frame that reached the screen showed: the bar's geometry, or
    /// None when that frame had no bar.
    pub fn frame_presented(&mut self, bar: Option<&BarImage>) {
        self.shown = bar.map(|image| image.layout);
        self.stale = false;
    }

    /// The window changed size or scale since `shown` was drawn.
    pub fn invalidate(&mut self) {
        self.stale = true;
    }

    pub fn covers(&self, pos: (f64, f64)) -> bool {
        self.shown
            .is_some_and(|layout| layout.contains(pos.0, pos.1))
    }

    /// A press on the bar is swallowed together with the release of the same
    /// button of the same device, so the remote session never receives a click
    /// meant for the bar.
    pub fn on_button(
        &mut self,
        pos: (f64, f64),
        device: DeviceId,
        button: MouseButton,
        pressed: bool,
    ) -> ButtonOutcome {
        let press = (device, button);
        if !pressed {
            return match self.swallowed.iter().position(|&held| held == press) {
                Some(index) => {
                    self.swallowed.swap_remove(index);
                    ButtonOutcome::Consumed
                }
                None => ButtonOutcome::Session,
            };
        }
        self.swallowed.retain(|&held| held != press);
        let Some(layout) = self.shown else {
            return ButtonOutcome::Session;
        };
        if !layout.contains(pos.0, pos.1) {
            return ButtonOutcome::Session;
        }
        self.swallowed.push(press);
        if self.stale {
            return ButtonOutcome::Consumed;
        }
        match layout.control_at(pos.0, pos.1) {
            Some(action) if button == MouseButton::Left => ButtonOutcome::Action(action),
            _ => ButtonOutcome::Consumed,
        }
    }

    /// Appends the title to `texts`. Returns None while the bar is hidden.
    pub fn render(
        &self,
        window_width: u32,
        scale: f64,
        texts: &mut Vec<OwnedSection>,
    ) -> Option<BarImage> {
        if !self.visible {
            return None;
        }
        let layout = Layout::new(window_width, scale);
        let mut pixmap = Pixmap::new(layout.width, layout.height)?;
        pixmap.fill(Color::from_rgba8(32, 32, 36, 255));
        let mut paint = Paint::default();
        paint.set_color_rgba8(230, 230, 235, 255);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: to_f32(ICON_STROKE),
            ..Stroke::default()
        };
        let transform = Transform::from_scale(to_f32(scale), to_f32(scale));
        for action in [BarAction::Minimize, BarAction::Restore, BarAction::Close] {
            draw_icon(&mut pixmap, action, &paint, &stroke, transform);
        }
        texts.push(title(&layout));
        Some(BarImage {
            rgba: pixmap.data().to_vec(),
            width: layout.width,
            height: layout.height,
            x: layout.left,
            layout,
        })
    }
}

/// The bar's pixels and where they go on the window.
pub struct BarImage {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    x: f64,
    layout: Layout,
}

impl BarImage {
    pub fn overlay(&self) -> OverlayParams<'_> {
        OverlayParams {
            rgba: &self.rgba,
            width: self.width,
            height: self.height,
            x: to_f32(self.x),
            y: 0.0,
            scale: 1.0,
        }
    }

    /// Whether the bar in this frame is under the point.
    pub fn covers(&self, pos: (f64, f64)) -> bool {
        self.layout.contains(pos.0, pos.1)
    }
}

/// The bar in physical window pixels.
#[derive(Clone, Copy, Debug)]
struct Layout {
    left: f64,
    width: u32,
    height: u32,
    scale: f64,
}

impl Layout {
    fn new(window_width: u32, scale: f64) -> Self {
        let width = scaled(BAR_WIDTH, scale);
        Self {
            left: ((f64::from(window_width) - f64::from(width)) / 2.0).floor(),
            width,
            height: scaled(BAR_HEIGHT, scale),
            scale,
        }
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        (self.left..self.left + f64::from(self.width)).contains(&x)
            && (0.0..f64::from(self.height)).contains(&y)
    }

    fn control_at(&self, x: f64, y: f64) -> Option<BarAction> {
        if !self.contains(x, y) {
            return None;
        }
        let logical_x = (x - self.left) / self.scale;
        let on_control = |start: f64| (start..start + BUTTON_WIDTH).contains(&logical_x);
        if on_control(CLOSE_X) {
            Some(BarAction::Close)
        } else if on_control(RESTORE_X) {
            Some(BarAction::Restore)
        } else if on_control(MINIMIZE_X) {
            Some(BarAction::Minimize)
        } else {
            None
        }
    }
}

fn control_left(action: BarAction) -> f64 {
    match action {
        BarAction::Minimize => MINIMIZE_X,
        BarAction::Restore => RESTORE_X,
        BarAction::Close => CLOSE_X,
    }
}

fn draw_icon(
    pixmap: &mut Pixmap,
    action: BarAction,
    paint: &Paint,
    stroke: &Stroke,
    transform: Transform,
) {
    let centre_x = control_left(action) + BUTTON_WIDTH / 2.0;
    let centre_y = BAR_HEIGHT / 2.0;
    let half = ICON_HALF;
    let mut path = PathBuilder::new();
    match action {
        BarAction::Minimize => line(
            &mut path,
            (centre_x - half, centre_y + half),
            (centre_x + half, centre_y + half),
        ),
        BarAction::Restore => {
            square(
                &mut path,
                centre_x - half + 2.0,
                centre_y - half,
                centre_x + half,
                centre_y + half - 2.0,
            );
            square(
                &mut path,
                centre_x - half,
                centre_y - half + 2.0,
                centre_x + half - 2.0,
                centre_y + half,
            );
        }
        BarAction::Close => {
            line(
                &mut path,
                (centre_x - half, centre_y - half),
                (centre_x + half, centre_y + half),
            );
            line(
                &mut path,
                (centre_x + half, centre_y - half),
                (centre_x - half, centre_y + half),
            );
        }
    }
    if let Some(path) = path.finish() {
        pixmap.stroke_path(&path, paint, stroke, transform, None);
    }
}

fn line(path: &mut PathBuilder, from: (f64, f64), to: (f64, f64)) {
    path.move_to(to_f32(from.0), to_f32(from.1));
    path.line_to(to_f32(to.0), to_f32(to.1));
}

fn square(path: &mut PathBuilder, left: f64, top: f64, right: f64, bottom: f64) {
    path.move_to(to_f32(left), to_f32(top));
    path.line_to(to_f32(right), to_f32(top));
    path.line_to(to_f32(right), to_f32(bottom));
    path.line_to(to_f32(left), to_f32(bottom));
    path.close();
}

fn title(layout: &Layout) -> OwnedSection {
    OwnedSection::default()
        .with_screen_position((
            to_f32(layout.left + TITLE_X * layout.scale),
            to_f32(TITLE_Y * layout.scale),
        ))
        .add_text(
            OwnedText::new(TITLE)
                .with_scale(to_f32(TITLE_SIZE * layout.scale))
                .with_color([0.9, 0.9, 0.92, 1.0]),
        )
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a small logical size times the scale factor"
)]
fn scaled(logical: f64, scale: f64) -> u32 {
    (logical * scale).round() as u32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "pixel coordinates fit in f32"
)]
fn to_f32(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: u32 = 1920;

    /// A bar that is on screen: shown at the top centre and presented.
    fn shown() -> TopBar {
        let mut bar = TopBar::default();
        bar.pointer_moved((960.0, 2.0), WIDTH, 1.0, true);
        let frame = bar.render(WIDTH, 1.0, &mut Vec::new());
        bar.frame_presented(frame.as_ref());
        bar
    }

    fn device() -> DeviceId {
        DeviceId::dummy()
    }

    fn title_point() -> (f64, f64) {
        (Layout::new(WIDTH, 1.0).left + 40.0, 10.0)
    }

    fn centre_of(action: BarAction, scale: f64) -> (f64, f64) {
        let layout = Layout::new(WIDTH, scale);
        let x = layout.left + (control_left(action) + BUTTON_WIDTH / 2.0) * scale;
        (x, 10.0 * scale)
    }

    #[test]
    fn shows_only_at_the_top_centre() {
        let mut bar = TopBar::default();
        bar.pointer_moved((100.0, 2.0), WIDTH, 1.0, true);
        assert!(!bar.visible);
        bar.pointer_moved((1800.0, 2.0), WIDTH, 1.0, true);
        assert!(!bar.visible);
        bar.pointer_moved((960.0, 6.0), WIDTH, 1.0, true);
        assert!(!bar.visible);
        bar.pointer_moved((960.0, 2.0), WIDTH, 1.0, true);
        assert!(bar.visible);
    }

    #[test]
    fn stays_while_the_pointer_is_over_the_bar_and_hides_below_it() {
        let mut bar = shown();
        bar.pointer_moved((100.0, 20.0), WIDTH, 1.0, true);
        assert!(bar.visible);
        bar.pointer_moved((100.0, 40.0), WIDTH, 1.0, true);
        assert!(!bar.visible);
    }

    #[test]
    fn never_shows_outside_full_screen() {
        let mut bar = TopBar::default();
        bar.pointer_moved((960.0, 2.0), WIDTH, 1.0, false);
        assert!(!bar.visible);
        let mut bar = shown();
        bar.pointer_moved((960.0, 2.0), WIDTH, 1.0, false);
        assert!(!bar.visible);
    }

    #[test]
    fn hide_reports_whether_the_bar_was_shown() {
        let mut bar = shown();
        assert!(bar.hide());
        assert!(!bar.hide());
    }

    #[test]
    fn controls_are_found_at_any_scale() {
        for scale in [1.0, 1.5, 2.0] {
            let layout = Layout::new(WIDTH, scale);
            for action in [BarAction::Minimize, BarAction::Restore, BarAction::Close] {
                let (x, y) = centre_of(action, scale);
                assert_eq!(layout.control_at(x, y), Some(action), "scale {scale}");
            }
            assert_eq!(
                layout.control_at(layout.left + 40.0 * scale, 10.0 * scale),
                None
            );
            assert_eq!(layout.control_at(layout.left - 1.0, 10.0 * scale), None);
            assert_eq!(
                layout.control_at(layout.left + 100.0 * scale, BAR_HEIGHT * scale + 1.0),
                None
            );
        }
    }

    #[test]
    fn a_press_on_a_control_acts_and_its_release_is_swallowed() {
        let mut bar = shown();
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Action(BarAction::Close)
        );
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, false),
            ButtonOutcome::Consumed
        );
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, false),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn a_press_on_the_title_is_swallowed_without_action() {
        let mut bar = shown();
        let title = title_point();
        assert_eq!(
            bar.on_button(title, device(), MouseButton::Left, true),
            ButtonOutcome::Consumed
        );
        assert_eq!(
            bar.on_button(title, device(), MouseButton::Left, false),
            ButtonOutcome::Consumed
        );
    }

    #[test]
    fn presses_off_the_bar_go_to_the_session() {
        let mut bar = shown();
        assert_eq!(
            bar.on_button((100.0, 300.0), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
        assert_eq!(
            bar.on_button((100.0, 300.0), device(), MouseButton::Left, false),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn a_press_off_the_bar_clears_a_release_lost_after_a_press_on_it() {
        let mut bar = shown();
        bar.on_button(title_point(), device(), MouseButton::Left, true);
        assert_eq!(
            bar.on_button((100.0, 300.0), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
        assert_eq!(
            bar.on_button((100.0, 300.0), device(), MouseButton::Left, false),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn a_release_is_matched_per_button() {
        let mut bar = shown();
        let title = title_point();
        assert_eq!(
            bar.on_button((100.0, 300.0), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
        assert_eq!(
            bar.on_button(title, device(), MouseButton::Right, true),
            ButtonOutcome::Consumed
        );
        assert_eq!(
            bar.on_button(title, device(), MouseButton::Left, false),
            ButtonOutcome::Session
        );
        assert_eq!(
            bar.on_button(title, device(), MouseButton::Right, false),
            ButtonOutcome::Consumed
        );
    }

    #[test]
    fn a_press_on_a_hidden_bar_goes_to_the_session() {
        let mut bar = TopBar::default();
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn a_press_before_the_bar_is_presented_goes_to_the_session() {
        let mut bar = TopBar::default();
        bar.pointer_moved((960.0, 2.0), WIDTH, 1.0, true);
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
        let frame = bar.render(WIDTH, 1.0, &mut Vec::new());
        bar.frame_presented(frame.as_ref());
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Action(BarAction::Close)
        );
    }

    #[test]
    fn a_bar_still_on_screen_takes_clicks_until_a_frame_without_it_is_presented() {
        let mut bar = shown();
        bar.pointer_moved((100.0, 300.0), WIDTH, 1.0, true);
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert!(bar.covers((x, y)));
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Action(BarAction::Close)
        );
    }

    #[test]
    fn a_press_on_a_stale_bar_is_swallowed_without_action() {
        let mut bar = shown();
        bar.invalidate();
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Consumed
        );
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, false),
            ButtonOutcome::Consumed
        );
        bar.frame_presented(None);
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn a_frame_without_the_bar_is_not_taken_for_the_bar_on_screen() {
        let mut bar = shown();
        assert!(bar.render(WIDTH, 0.0, &mut Vec::new()).is_none());
        bar.frame_presented(None);
        let (x, y) = centre_of(BarAction::Close, 1.0);
        assert!(!bar.covers((x, y)));
        assert_eq!(
            bar.on_button((x, y), device(), MouseButton::Left, true),
            ButtonOutcome::Session
        );
    }

    #[test]
    fn renders_nothing_while_hidden_and_the_bar_at_its_scaled_size_when_shown() {
        let mut texts = Vec::new();
        assert!(TopBar::default().render(WIDTH, 1.0, &mut texts).is_none());
        assert!(texts.is_empty());

        let bar = shown().render(WIDTH, 1.0, &mut texts).expect("visible bar");
        assert_eq!((bar.width, bar.height, bar.x), (262, 32, 829.0));
        assert_eq!(bar.rgba.len(), 262 * 32 * 4);
        assert_eq!(texts.len(), 1);

        let scaled = shown().render(3840, 2.0, &mut texts).expect("visible bar");
        assert_eq!((scaled.width, scaled.height, scaled.x), (524, 64, 1658.0));
    }

    #[test]
    fn the_rendered_bar_is_opaque_and_draws_its_controls() {
        let mut texts = Vec::new();
        let bar = shown().render(WIDTH, 1.0, &mut texts).expect("visible bar");
        assert!(bar.rgba.chunks_exact(4).all(|pixel| pixel[3] == 255));
        assert!(bar.rgba.chunks_exact(4).any(|pixel| pixel[0] > 128));
    }
}
