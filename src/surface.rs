//! The area that draws the picture and handles zoom and pan.
//!
//! The picture starts at its real size, or fitted to the area if it is larger. The wheel and `+` and `-` zoom,
//! dragging pans, `0` fits it to the area, even if that enlarges it, and `1` goes back to real size.
//! `r` turns it a quarter clockwise and `Shift+r` a quarter back; it only changes how it looks.
//! A new `key` resets all of it.
//!
//! `on_zoom` gets the zoom, in percent of the real size, each time the wheel or `+` and `-` change it.

use iced::advanced::image::{self as raster, Image};
use iced::advanced::svg::{self as vector, Svg};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::keyboard::{self, Key};
use iced::widget::{image, svg};
use iced::{Element, Event, Length, Point, Radians, Rectangle, Size, Vector, border};

/// A step of the wheel or of a key, as a factor.
const STEP: f32 = 1.25;
const MIN_SCALE: f32 = 0.1;
const MAX_SCALE: f32 = 10.0;

pub enum Source<'a> {
    Raster(&'a image::Handle),
    Svg(&'a svg::Handle),
}

pub struct Surface<'a, Message> {
    source: Source<'a>,
    key: usize,
    on_zoom: fn(u32) -> Message,
    on_double_click: Option<Message>,
    /// Physical pixels per logical pixel of the window, so that real size means one picture pixel per screen pixel.
    scale_factor: f32,
}

impl<'a, Message> Surface<'a, Message> {
    pub fn new(source: Source<'a>, key: usize, on_zoom: fn(u32) -> Message) -> Self {
        Surface {
            source,
            key,
            on_zoom,
            on_double_click: None,
            scale_factor: 1.0,
        }
    }

    pub fn scale_factor(mut self, scale_factor: f32) -> Self {
        self.scale_factor = scale_factor;
        self
    }

    pub fn on_double_click(mut self, message: Message) -> Self {
        self.on_double_click = Some(message);
        self
    }

    fn natural<Renderer>(&self, renderer: &Renderer) -> Size
    where
        Renderer: raster::Renderer<Handle = image::Handle> + vector::Renderer,
    {
        let size = match self.source {
            Source::Raster(handle) => renderer.measure_image(handle).unwrap_or_default(),
            Source::Svg(handle) => renderer.measure_svg(handle),
        };
        logical(
            Size::new(size.width.max(1) as f32, size.height.max(1) as f32),
            self.scale_factor,
        )
    }
}

/// A size in screen pixels as the logical size that covers it, on a window drawn `scale_factor` times larger.
fn logical(size: Size, scale_factor: f32) -> Size {
    let factor = scale_factor.max(0.1);
    Size::new(size.width / factor, size.height / factor)
}

#[derive(Default)]
struct State {
    key: Option<usize>,
    /// `None` is fitted to the area.
    scale: Option<f32>,
    /// When fitted, never above real size: how a picture opens.
    shrink_only: bool,
    /// Where the picture's centre is, from the area's centre.
    offset: Vector,
    /// Where the cursor and the offset were when the drag began.
    grab: Option<(Point, Vector)>,
    last_click: Option<mouse::Click>,
    /// Clockwise quarter turns, 0 to 3.
    quarter: u8,
}

impl State {
    fn new(key: usize) -> Self {
        State {
            key: Some(key),
            shrink_only: true,
            ..State::default()
        }
    }

    /// The picture's size as it looks, with the turn applied.
    fn turned(&self, natural: Size) -> Size {
        if self.quarter % 2 == 1 {
            Size::new(natural.height, natural.width)
        } else {
            natural
        }
    }

    /// Turns by `quarters` (3 is one back) and centres the picture.
    fn turn(&mut self, quarters: u8) {
        self.quarter = (self.quarter + quarters) % 4;
        self.offset = Vector::ZERO;
    }

    fn percent(&self, natural: Size, view: Size) -> u32 {
        (self.scale(natural, view) * 100.0).round() as u32
    }

    fn scale(&self, natural: Size, view: Size) -> f32 {
        self.scale.unwrap_or_else(|| {
            let fitted = fit(natural, view);
            if self.shrink_only { fitted.min(1.0) } else { fitted }
        })
    }

    /// Zooms by `factor`, keeping the point `anchor` (from the area's centre) where it is.
    fn zoom_by(&mut self, factor: f32, anchor: Vector, natural: Size, view: Size) {
        let to = (self.scale(natural, view) * factor).clamp(MIN_SCALE, MAX_SCALE);
        self.zoom_to(to, anchor, natural, view);
    }

    fn zoom_to(&mut self, to: f32, anchor: Vector, natural: Size, view: Size) {
        let from = self.scale(natural, view);
        self.scale = Some(to);
        self.offset = clamp(anchored(self.offset, anchor, from, to), scaled(natural, to), view);
    }
}

fn fit(natural: Size, view: Size) -> f32 {
    (view.width / natural.width).min(view.height / natural.height)
}

fn scaled(natural: Size, scale: f32) -> Size {
    Size::new(natural.width * scale, natural.height * scale)
}

/// The offset after zooming from `from` to `to`, with the point `anchor` staying under the cursor.
fn anchored(offset: Vector, anchor: Vector, from: f32, to: f32) -> Vector {
    anchor - (anchor - offset) * (to / from)
}

/// The picture cannot be pushed past the area's edges, and stays centred when it is smaller than the area.
fn clamp(offset: Vector, picture: Size, view: Size) -> Vector {
    let room = |picture: f32, view: f32| ((picture - view) / 2.0).max(0.0);
    let (x, y) = (room(picture.width, view.width), room(picture.height, view.height));
    Vector::new(offset.x.clamp(-x, x), offset.y.clamp(-y, y))
}

impl<Message: Clone, Theme, Renderer> Widget<Message, Theme, Renderer> for Surface<'_, Message>
where
    Renderer: raster::Renderer<Handle = image::Handle> + vector::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        if state.key != Some(self.key) {
            *state = State::new(self.key);
        }
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let view = bounds.size();
        let state = tree.state.downcast_mut::<State>();
        let natural = state.turned(self.natural(renderer));

        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let Some(point) = cursor.position_over(bounds) else {
                    return;
                };
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) = *delta;
                if y != 0.0 {
                    let factor = if y > 0.0 { STEP } else { 1.0 / STEP };
                    state.zoom_by(factor, point - bounds.center(), natural, view);
                    shell.publish((self.on_zoom)(state.percent(natural, view)));
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(point) = cursor.position_over(bounds) {
                    state.grab = Some((point, state.offset));
                    let click = mouse::Click::new(point, mouse::Button::Left, state.last_click);
                    state.last_click = Some(click);
                    if click.kind() == mouse::click::Kind::Double
                        && let Some(message) = &self.on_double_click
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.grab = None,
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((origin, start)) = state.grab {
                    let picture = scaled(natural, state.scale(natural, view));
                    state.offset = clamp(start + (*position - origin), picture, view);
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                modified_key: Key::Character(key),
                modifiers,
                ..
            }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
                match key.as_str() {
                    "+" => state.zoom_by(STEP, Vector::ZERO, natural, view),
                    "-" => state.zoom_by(1.0 / STEP, Vector::ZERO, natural, view),
                    "0" => (state.scale, state.offset, state.shrink_only) = (None, Vector::ZERO, false),
                    "1" => state.zoom_to(1.0, Vector::ZERO, natural, view),
                    "r" => state.turn(1),
                    "R" => state.turn(3),
                    _ => return,
                }
                if matches!(key.as_str(), "+" | "-") {
                    shell.publish((self.on_zoom)(state.percent(natural, view)));
                }
                shell.request_redraw();
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().grab.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let real = self.natural(renderer);
        let natural = state.turned(real);
        let scale = state.scale(natural, bounds.size());
        let size = scaled(natural, scale);
        // the area may have been resized since the offset was set
        let offset = clamp(state.offset, size, bounds.size());
        let centre = bounds.center();
        // the picture is drawn upright and then turned about its centre, so its box is the unturned size
        let upright = scaled(real, scale);
        let target = Rectangle::new(
            Point::new(
                centre.x + offset.x - upright.width / 2.0,
                centre.y + offset.y - upright.height / 2.0,
            ),
            upright,
        );
        let rotation = Radians(f32::from(state.quarter) * std::f32::consts::FRAC_PI_2);

        renderer.with_layer(bounds, |renderer| match self.source {
            Source::Raster(handle) => renderer.draw_image(
                Image {
                    handle: handle.clone(),
                    border_radius: border::Radius::default(),
                    filter_method: Default::default(),
                    rotation,
                    opacity: 1.0,
                    snap: true,
                },
                target,
                bounds,
            ),
            Source::Svg(handle) => renderer.draw_svg(
                Svg {
                    handle: handle.clone(),
                    color: None,
                    rotation,
                    opacity: 1.0,
                },
                target,
                bounds,
            ),
        });
    }
}

impl<'a, Message: Clone + 'a, Theme, Renderer> From<Surface<'a, Message>> for Element<'a, Message, Theme, Renderer>
where
    Renderer: raster::Renderer<Handle = image::Handle> + vector::Renderer,
{
    fn from(surface: Surface<'a, Message>) -> Self {
        Element::new(surface)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NATURAL: Size = Size::new(100.0, 100.0);
    const VIEW: Size = Size::new(50.0, 50.0);

    #[test]
    fn real_size_is_one_picture_pixel_per_screen_pixel() {
        assert_eq!(logical(Size::new(960.0, 540.0), 2.0), Size::new(480.0, 270.0));
        assert_eq!(logical(Size::new(960.0, 540.0), 1.0), Size::new(960.0, 540.0));
    }

    #[test]
    fn it_opens_at_real_size_unless_larger_and_zero_may_enlarge() {
        let small = Size::new(20.0, 20.0);
        assert_eq!(State::new(0).scale(small, VIEW), 1.0);
        assert_eq!(State::new(0).scale(NATURAL, VIEW), 0.5);
        assert_eq!(State::default().scale(small, VIEW), 2.5);
    }

    #[test]
    fn the_point_under_the_cursor_stays_under_it() {
        let mut state = State::default();
        let anchor = Vector::new(10.0, 0.0);
        // the picture coordinate under the anchor, before and after
        let before = (anchor.x - state.offset.x) / state.scale(NATURAL, VIEW);
        state.zoom_to(1.0, anchor, NATURAL, VIEW);
        let after = (anchor.x - state.offset.x) / state.scale(NATURAL, VIEW);
        assert_eq!(before, after);
    }

    #[test]
    fn zoom_stops_at_its_limits() {
        let mut state = State::default();
        for _ in 0..100 {
            state.zoom_by(STEP, Vector::ZERO, NATURAL, VIEW);
        }
        assert_eq!(state.scale, Some(MAX_SCALE));
        for _ in 0..100 {
            state.zoom_by(1.0 / STEP, Vector::ZERO, NATURAL, VIEW);
        }
        assert_eq!(state.scale, Some(MIN_SCALE));
    }

    #[test]
    fn a_quarter_turn_swaps_the_sides_and_four_come_back() {
        let wide = Size::new(100.0, 40.0);
        let mut state = State::default();
        state.turn(1);
        assert_eq!(state.turned(wide), Size::new(40.0, 100.0));
        state.turn(3);
        assert_eq!(state.turned(wide), wide);
        state.turn(3);
        state.turn(1);
        assert_eq!(state.quarter, 0);
    }

    #[test]
    fn a_picture_smaller_than_the_area_cannot_be_pushed() {
        assert_eq!(
            clamp(Vector::new(30.0, -30.0), Size::new(20.0, 20.0), VIEW),
            Vector::ZERO
        );
    }

    #[test]
    fn a_larger_picture_keeps_covering_the_area() {
        // 100 wide in a 50 wide area: the edge can move 25 either way
        assert_eq!(
            clamp(Vector::new(99.0, 0.0), Size::new(100.0, 40.0), VIEW),
            Vector::new(25.0, 0.0)
        );
    }
}
