use cosmic::app::Core;
use cosmic::iced::platform_specific::shell::wayland::commands::blur::blur;
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{
    destroy_popup, get_popup,
};
use cosmic::iced::window::{self, Id};
use cosmic::iced::{Alignment, Length, Limits, Point, Rectangle, Size, Subscription};
use cosmic::widget::{button, divider, icon, scrollable, text, Column, Row};
use cosmic::{theme, Action, Element, Task};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const APP_ID: &str = "com.example.CosmicAppletPlaces";

pub struct PlacesApplet {
    core: Core,
    popup: Option<Id>,
    last_popup_size: Option<Size>,
    home_dir: Option<PathBuf>,
    folders: Vec<FolderEntry>,
    error_message: Option<String>,
}

#[derive(Debug, Clone)]
struct FolderEntry {
    name: String,
    path: PathBuf,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupOpened(Id),
    PopupClosed(Id),
    PopupResized(Id, Size),
    OpenPath(PathBuf),
}

impl cosmic::Application for PlacesApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Action<Self::Message>>) {
        let mut applet = Self {
            core,
            popup: None,
            last_popup_size: None,
            home_dir: None,
            folders: Vec::new(),
            error_message: None,
        };
        applet.refresh_folders();
        (applet, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch([
            window::open_events().map(Message::PopupOpened),
            window::resize_events().map(|(id, size)| Message::PopupResized(id, size)),
        ])
    }

    fn update(&mut self, message: Self::Message) -> Task<Action<Self::Message>> {
        match message {
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    self.refresh_folders();
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .min_width(220.0)
                        .max_width(480.0)
                        .min_height(60.0)
                        .max_height(800.0);
                    let popup_task = get_popup(popup_settings);
                    // Queue blur immediately with get_popup so libcosmic stores it in
                    // pending_blur and applies it synchronously before the first commit.
                    let initial_size = self.last_popup_size.unwrap_or(Size::new(340.0, 480.0));
                    let radius = self.popup_corner_radius();
                    let blur_task = blur(
                        new_id,
                        Some(rounded_rect_regions(
                            initial_size.width,
                            initial_size.height,
                            radius,
                        )),
                    )
                    .discard();
                    Task::batch([popup_task, blur_task])
                };
            }
            Message::PopupOpened(id) => {
                if self.popup == Some(id) {
                    return window::size(id)
                        .map(move |size| Action::App(Message::PopupResized(id, size)));
                }
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::PopupResized(id, size) => {
                if self.popup == Some(id) && size.width > 0.0 && size.height > 0.0 {
                    self.last_popup_size = Some(size);
                    let radius = self.popup_corner_radius();
                    let rects = rounded_rect_regions(size.width, size.height, radius);
                    return blur(id, Some(rects)).discard();
                }
            }
            Message::OpenPath(path) => {
                open_in_file_manager(&path);
                if let Some(p) = self.popup.take() {
                    return destroy_popup(p);
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let btn = self
            .core
            .applet
            .text_button(self.core.applet.text("Places"), Message::TogglePopup);

        self.core.applet.autosize_window(btn).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let mut content = Column::new().spacing(4).padding([8, 8]);

        if let Some(home) = &self.home_dir {
            content = content.push(folder_row("user-home-symbolic", "Home", home.clone()));
            content = content.push(divider::horizontal::light());
        }

        if let Some(err) = &self.error_message {
            content = content.push(text(err.as_str()).size(13));
        } else if self.folders.is_empty() {
            content = content.push(text("No folders found in home directory.").size(13));
        } else {
            let mut list = Column::new().spacing(2);
            for folder in &self.folders {
                list = list.push(folder_row(
                    "folder-symbolic",
                    &folder.name,
                    folder.path.clone(),
                ));
            }
            content = content.push(scrollable(list).height(Length::Shrink));
        }

        self.core.applet.popup_container(content).into()
    }
}

impl PlacesApplet {
    fn popup_corner_radius(&self) -> f32 {
        // Follow the active COSMIC theme's corner radius (Square / Slightly Round / Round).
        theme::active().cosmic().corner_radii.radius_m[0]
    }

    fn refresh_folders(&mut self) {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            self.home_dir = None;
            self.folders.clear();
            self.error_message = Some("Could not determine HOME directory.".to_string());
            return;
        };

        self.home_dir = Some(home.clone());

        match read_visible_subdirectories(&home) {
            Ok(folders) => {
                self.folders = folders;
                self.error_message = None;
            }
            Err(err) => {
                self.folders.clear();
                self.error_message = Some(format!("Unable to read home folder: {err}"));
            }
        }
    }
}

/// Approximates a rounded rectangle as horizontal 1px strips for Wayland's `wl_region`,
/// which only accepts axis-aligned rectangles.
fn rounded_rect_regions(width: f32, height: f32, radius: f32) -> Vec<Rectangle> {
    let w = width.floor();
    let h = height.floor();
    if w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }

    let r = radius.clamp(0.0, (w / 2.0).min(h / 2.0)).floor();
    if r < 1.0 {
        return vec![Rectangle::new(Point::ORIGIN, Size::new(w, h))];
    }

    let ri = r as i32;
    let mut rects = Vec::with_capacity((ri * 2 + 1) as usize);

    for row in 0..ri {
        let dy = r - (row as f32 + 0.5);
        let dx = (r * r - dy * dy).max(0.0).sqrt();
        let inset = (r - dx).ceil();
        let strip_w = (w - 2.0 * inset).max(0.0);
        if strip_w > 0.0 {
            rects.push(Rectangle::new(
                Point::new(inset, row as f32),
                Size::new(strip_w, 1.0),
            ));
            rects.push(Rectangle::new(
                Point::new(inset, h - 1.0 - row as f32),
                Size::new(strip_w, 1.0),
            ));
        }
    }

    let mid_h = h - 2.0 * r;
    if mid_h > 0.0 {
        rects.push(Rectangle::new(Point::new(0.0, r), Size::new(w, mid_h)));
    }

    rects
}

fn folder_row<'a>(icon_name: &'static str, label: &'a str, path: PathBuf) -> Element<'a, Message> {
    let row_content = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .push(icon::from_name(icon_name).size(16).symbolic(true))
        .push(text(label).size(14));

    button::custom(row_content)
        .width(Length::Fill)
        .padding([6, 10])
        .class(theme::Button::MenuItem)
        .on_press(Message::OpenPath(path))
        .into()
}

fn read_visible_subdirectories(dir: &Path) -> std::io::Result<Vec<FolderEntry>> {
    let mut folders = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }

        // Follow symlinks so symlinked folders in $HOME appear as folders too.
        let path = entry.path();
        let is_dir = fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
        if is_dir {
            folders.push(FolderEntry { name, path });
        }
    }

    folders.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(folders)
}

fn open_in_file_manager(path: &Path) {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(path);

    if let Ok(mut child) = cmd.spawn() {
        // Reap the child process on a background thread to avoid zombie processes.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}
