mod decode;
mod theme;

use std::path::PathBuf;

use decode::Picture;
use iced::widget::{container, image, svg, text};
use iced::{ContentFit, Element, Length, Subscription, time, window};

struct Viewer {
    name: String,
    picture: Option<Result<Picture, String>>,
    frame: usize,
}

#[derive(Debug, Clone)]
enum Message {
    NextFrame,
}

impl Viewer {
    fn new() -> Self {
        let path = std::env::args_os().nth(1).map(PathBuf::from);
        Viewer {
            name: path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            picture: path.map(|p| decode::open(&p)),
            frame: 0,
        }
    }

    fn title(&self) -> String {
        if self.name.is_empty() {
            "Image Viewer".into()
        } else {
            format!("{} - Image Viewer", self.name)
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::NextFrame => self.frame += 1,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        match &self.picture {
            Some(Ok(Picture::Raster(frames))) if frames.len() > 1 => {
                time::every(frames[self.frame % frames.len()].delay).map(|_| Message::NextFrame)
            }
            _ => Subscription::none(),
        }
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
            Some(Err(e)) => container(text(format!("{}: {e}", self.name)).color(theme::ERROR))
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
