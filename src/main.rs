mod decode;
mod dir;
mod theme;

use std::path::PathBuf;

use decode::Picture;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{container, image, svg, text};
use iced::{ContentFit, Element, Length, Subscription, time, window};

struct Viewer {
    /// The images in the opened file's directory, in natural order, and which one is shown.
    files: Vec<PathBuf>,
    index: usize,
    picture: Option<Result<Picture, String>>,
    frame: usize,
}

#[derive(Debug, Clone)]
enum Message {
    NextFrame,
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

    fn update(&mut self, message: Message) {
        match message {
            Message::NextFrame => self.frame += 1,
            Message::Step(by) => {
                // ponytail: stops at the first and last image; wrapping around is one `rem_euclid` away
                let index = self
                    .index
                    .saturating_add_signed(by)
                    .min(self.files.len().saturating_sub(1));
                if index != self.index {
                    self.index = index;
                    self.load();
                }
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowRight),
                ..
            } => Some(Message::Step(1)),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowLeft),
                ..
            } => Some(Message::Step(-1)),
            _ => None,
        });
        let animation = match &self.picture {
            Some(Ok(Picture::Raster(frames))) if frames.len() > 1 => {
                time::every(frames[self.frame % frames.len()].delay).map(|_| Message::NextFrame)
            }
            _ => Subscription::none(),
        };
        Subscription::batch([keys, animation])
    }

    fn view(&self) -> Element<'_, Message> {
        match &self.picture {
            Some(Ok(Picture::Raster(frames))) => {
                container(image(&frames[self.frame % frames.len()].handle).content_fit(ContentFit::Contain))
                    .center(Length::Fill)
                    .into()
            }
            Some(Ok(Picture::Svg(handle))) => container(svg(handle.clone()).content_fit(ContentFit::Contain))
                .center(Length::Fill)
                .into(),
            Some(Err(e)) => container(text(format!("{}: {e}", self.name())).color(theme::ERROR))
                .center(Length::Fill)
                .into(),
            None => container(text("michi-viewer <image>")).center(Length::Fill).into(),
        }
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
