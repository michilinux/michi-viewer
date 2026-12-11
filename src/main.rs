mod decode;
mod dir;
mod surface;
mod theme;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use decode::Picture;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{container, stack, text};
use iced::{Element, Length, Subscription, Task, border, time, window};
use surface::{Source, Surface};

/// How long the zoom label stays after the last zoom.
const LABEL_TIME: Duration = Duration::from_secs(2);

struct Viewer {
    /// The images in the opened file's directory, in natural order, and which one is shown.
    files: Vec<PathBuf>,
    index: usize,
    picture: Option<Result<Picture, String>>,
    frame: usize,
    /// Changes with every picture, so the zoom starts over.
    generation: usize,
    /// The zoom the user last set, in percent of the real size, and when its label goes away.
    percent: u32,
    label_until: Option<Instant>,
}

#[derive(Debug, Clone)]
enum Message {
    NextFrame,
    /// The user zoomed to this percentage.
    Zoomed(u32),
    /// Time passing, to take the zoom label away.
    Tick(Instant),
    ToggleFullscreen,
    ExitFullscreen,
    /// +1 for the next image, -1 for the previous one.
    Step(isize),
}

impl Viewer {
    fn new() -> Self {
        let mut viewer = Viewer {
            files: Vec::new(),
            index: 0,
            picture: None,
            frame: 0,
            generation: 0,
            percent: 100,
            label_until: None,
        };
        if let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) {
            viewer.files = dir::images_beside(&path);
            viewer.index = viewer
                .files
                .iter()
                .position(|f| f.file_name() == path.file_name())
                .unwrap_or(0);
            viewer.load();
        }
        viewer
    }

    fn load(&mut self) {
        self.frame = 0;
        self.label_until = None;
        self.generation += 1;
        self.picture = self.files.get(self.index).map(|p| decode::open(p));
    }

    fn name(&self) -> String {
        self.files
            .get(self.index)
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    fn title(&self) -> String {
        match self.files.len() {
            0 => "Image Viewer".into(),
            n => format!("{} ({}/{n}) - Image Viewer", self.name(), self.index + 1),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NextFrame => self.frame += 1,
            Message::Zoomed(percent) => {
                self.percent = percent;
                self.label_until = Some(Instant::now() + LABEL_TIME);
            }
            Message::Tick(now) => {
                if self.label_until.is_some_and(|until| now >= until) {
                    self.label_until = None;
                }
            }
            Message::ToggleFullscreen => {
                return window::oldest()
                    .and_then(|id| window::mode(id).map(move |mode| (id, mode)))
                    .then(|(id, mode)| {
                        window::set_mode(
                            id,
                            if mode == window::Mode::Fullscreen {
                                window::Mode::Windowed
                            } else {
                                window::Mode::Fullscreen
                            },
                        )
                    });
            }
            Message::ExitFullscreen => {
                return window::oldest().and_then(|id| window::set_mode(id, window::Mode::Windowed));
            }
            Message::Step(by) => {
                let len = self.files.len() as isize;
                if len == 0 {
                    return Task::none();
                }
                let index = (self.index as isize + by).rem_euclid(len) as usize;
                if index != self.index {
                    self.index = index;
                    self.load();
                }
            }
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowRight | Named::ArrowDown),
                ..
            } => Some(Message::Step(1)),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowLeft | Named::ArrowUp),
                ..
            } => Some(Message::Step(-1)),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::F11),
                ..
            } => Some(Message::ToggleFullscreen),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modifiers,
                ..
            } if modifiers.control() => Some(Message::ToggleFullscreen),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            } => Some(Message::ExitFullscreen),
            _ => None,
        });
        let animation = match &self.picture {
            Some(Ok(Picture::Raster(frames))) if frames.len() > 1 => {
                time::every(frames[self.frame % frames.len()].delay).map(|_| Message::NextFrame)
            }
            _ => Subscription::none(),
        };
        let label = match self.label_until {
            Some(_) => time::every(Duration::from_millis(250)).map(Message::Tick),
            None => Subscription::none(),
        };
        Subscription::batch([keys, animation, label])
    }

    fn view(&self) -> Element<'_, Message> {
        let source = match &self.picture {
            Some(Ok(Picture::Raster(frames))) => Source::Raster(&frames[self.frame % frames.len()].handle),
            Some(Ok(Picture::Svg(handle))) => Source::Svg(handle),
            Some(Err(e)) => {
                return container(text(format!("{}: {e}", self.name())).color(theme::ERROR))
                    .center(Length::Fill)
                    .into();
            }
            None => return container(text("michi-viewer <image>")).center(Length::Fill).into(),
        };
        let surface = Surface::new(source, self.generation, Message::Zoomed).on_double_click(Message::ToggleFullscreen);
        let mut layers = vec![Element::from(surface)];
        if self.label_until.is_some() {
            let label = container(text(format!("{}%", self.percent)).size(13))
                .padding([2, 8])
                .style(|_| container::Style {
                    text_color: Some(theme::TEXT_SECONDARY),
                    background: Some(theme::SURFACE.into()),
                    border: border::rounded(4),
                    ..Default::default()
                });
            layers.push(
                container(label)
                    .align_right(Length::Fill)
                    .align_bottom(Length::Fill)
                    .padding(8)
                    .into(),
            );
        }
        stack(layers).into()
    }
}

fn main() -> iced::Result {
    iced::application(Viewer::new, Viewer::update, Viewer::view)
        .title(Viewer::title)
        .subscription(Viewer::subscription)
        .theme(|_: &Viewer| theme::theme())
        .default_font(theme::UI_FONT)
        .window(window::Settings {
            size: (900.0, 600.0).into(),
            platform_specific: window::settings::PlatformSpecific {
                application_id: "io.github.michilinux.MichiViewer".into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
