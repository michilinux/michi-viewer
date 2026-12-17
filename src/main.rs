mod about;
mod decode;
mod dir;
mod info;
mod surface;
#[cfg(test)]
mod testing;
mod theme;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use decode::Picture;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, container, row, stack, text};
use iced::{Element, Length, Subscription, Task, time, window};
use surface::{Source, Surface};

/// How long the zoom label stays after the last zoom.
const LABEL_TIME: Duration = Duration::from_secs(5);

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
    /// The next file dropped is the first of its drop, so it opens here and the rest open in new windows.
    first_drop: bool,
    /// The data of the shown file, and whether its side panel is open.
    info: Option<info::Info>,
    show_info: bool,
    show_about: bool,
    /// Physical pixels per logical pixel of the window; 2.0 on a screen scaled to 200 %.
    scale_factor: f32,
    /// The system's colour scheme.
    mode: iced::theme::Mode,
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
    /// Files are over the window, or left it.
    ToggleInfo,
    ToggleAbout,
    WindowOpened(window::Id),
    ScaleFactor(f32),
    OpenDialog,
    /// What the open dialog returned; `None` if it was cancelled.
    Opened(Option<PathBuf>),
    DropHover(bool),
    Dropped(PathBuf),
    /// +1 for the next image, -1 for the previous one.
    Step(isize),
    Mode(iced::theme::Mode),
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
            first_drop: true,
            info: None,
            show_info: false,
            show_about: false,
            scale_factor: 1.0,
            mode: iced::theme::Mode::Dark,
        };
        if let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) {
            viewer.open(&path);
        }
        viewer
    }

    /// Shows `path`, with the images beside it to step through.
    fn open(&mut self, path: &Path) {
        self.files = dir::images_beside(path);
        self.index = self
            .files
            .iter()
            .position(|f| f.file_name() == path.file_name())
            .unwrap_or(0);
        self.load();
    }

    fn load(&mut self) {
        self.frame = 0;
        self.label_until = None;
        self.info = self.files.get(self.index).map(|p| info::read(p));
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
            Message::Mode(mode) => self.mode = mode,
            Message::ToggleInfo => self.show_info = !self.show_info,
            Message::ToggleAbout => self.show_about = !self.show_about,
            Message::WindowOpened(id) => {
                return Task::batch([
                    window::scale_factor(id).map(Message::ScaleFactor),
                    iced::system::theme().map(Message::Mode),
                ]);
            }
            Message::ScaleFactor(factor) => self.scale_factor = factor,
            Message::OpenDialog => return Task::perform(pick(), Message::Opened),
            Message::Opened(path) => {
                if let Some(path) = path {
                    self.open(&path);
                }
            }
            Message::DropHover(over) => self.first_drop = over || self.first_drop,
            Message::Dropped(path) => {
                if self.first_drop {
                    self.first_drop = false;
                    self.open(&path);
                } else if let Err(e) = new_window(&path) {
                    eprintln!("michi-viewer: could not open {}: {e}", path.display());
                }
            }
            Message::ExitFullscreen if self.show_about => self.show_about = false,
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
                key: Key::Named(Named::F1),
                ..
            } => Some(Message::ToggleAbout),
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
                modified_key: Key::Character(key),
                modifiers,
                ..
            } if key.eq_ignore_ascii_case("i") && !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
                Some(Message::ToggleInfo)
            }
            keyboard::Event::KeyPressed {
                modified_key: Key::Character(key),
                modifiers,
                ..
            } if key.eq_ignore_ascii_case("o") && modifiers.control() && !modifiers.alt() => Some(Message::OpenDialog),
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
        let drops = window::events().filter_map(|(id, event)| match event {
            window::Event::Opened { .. } => Some(Message::WindowOpened(id)),
            window::Event::Rescaled(factor) => Some(Message::ScaleFactor(factor)),
            window::Event::FileHovered(_) => Some(Message::DropHover(true)),
            window::Event::FilesHoveredLeft => Some(Message::DropHover(false)),
            window::Event::FileDropped(path) => Some(Message::Dropped(path)),
            _ => None,
        });
        Subscription::batch([
            keys,
            animation,
            label,
            drops,
            iced::system::theme_changes().map(Message::Mode),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let content = self.content();
        if self.show_about {
            stack![content, about::view(&theme::Colors::of(self.mode))].into()
        } else {
            content
        }
    }

    fn content(&self) -> Element<'_, Message> {
        let colors = theme::Colors::of(self.mode);
        let source = match &self.picture {
            Some(Ok(Picture::Raster(frames))) => Source::Raster(&frames[self.frame % frames.len()].handle),
            Some(Ok(Picture::Svg(handle))) => Source::Svg(handle),
            Some(Err(e)) => {
                return container(
                    row![
                        theme::icon(include_bytes!("../assets/ui/document-warning.svg"), 20.0, colors.error),
                        text(format!("{}: {e}", self.name())).color(colors.error),
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center),
                )
                .center(Length::Fill)
                .into();
            }
            None => {
                return container(
                    column![
                        theme::icon(include_bytes!("../assets/ui/image.svg"), 40.0, colors.secondary),
                        text("Ctrl+O to open an image").color(colors.secondary),
                    ]
                    .spacing(12)
                    .align_x(iced::Alignment::Center),
                )
                .center(Length::Fill)
                .into();
            }
        };
        let surface = Surface::new(source, self.generation, Message::Zoomed)
            .scale_factor(self.scale_factor)
            .on_double_click(Message::ToggleFullscreen);
        let mut layers = vec![Element::from(surface)];
        if self.label_until.is_some() {
            let label = container(text(format!("{}%", self.percent)).size(12).font(theme::DATA_FONT))
                .padding([2, 8])
                .style(move |_| container::Style {
                    text_color: Some(colors.secondary),
                    background: Some(colors.surface.into()),
                    border: iced::Border {
                        color: colors.border,
                        width: 1.0,
                        radius: 4.0.into(),
                    },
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
        let picture = stack(layers);
        match (&self.info, self.show_info) {
            (Some(info), true) => row![picture, info.panel(&colors)].into(),
            _ => picture.into(),
        }
    }
}

/// The desktop's file chooser, through the portal, showing the supported images.
async fn pick() -> Option<PathBuf> {
    // the portal matches `*.jpg` literally, so `PHOTO.JPG` needs its own pattern
    let extensions: Vec<String> = dir::EXTENSIONS
        .iter()
        .flat_map(|e| [e.to_string(), e.to_uppercase()])
        .collect();
    rfd::AsyncFileDialog::new()
        .add_filter("Images", &extensions)
        .pick_file()
        .await
        .map(|file| file.path().to_path_buf())
}

/// Opens `path` in a new instance of this program.
fn new_window(path: &Path) -> std::io::Result<()> {
    Command::new(std::env::current_exe()?).arg(path).spawn().map(drop)
}

fn main() -> iced::Result {
    iced::application(Viewer::new, Viewer::update, Viewer::view)
        .title(Viewer::title)
        .subscription(Viewer::subscription)
        .theme(|viewer: &Viewer| theme::Colors::of(viewer.mode).theme())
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
