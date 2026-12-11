use iced::widget::{container, text};
use iced::{Element, Length, window};

mod decode;
mod theme;

#[derive(Default)]
struct Viewer;

#[derive(Debug, Clone)]
enum Message {}

impl Viewer {
    fn update(&mut self, message: Message) {
        match message {}
    }

    fn view(&self) -> Element<'_, Message> {
        container(text("michi-viewer")).center(Length::Fill).into()
    }
}

fn main() -> iced::Result {
    iced::application(Viewer::default, Viewer::update, Viewer::view)
        .title("Image Viewer")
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
