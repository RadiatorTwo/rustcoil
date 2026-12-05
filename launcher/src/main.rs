//! rustcoil's launcher (egui): the CD image to install from, the port's settings (the pages of
//! the in-game settings menu, `Game::options`, saved in the game's `registry.txt` as there),
//! backups of the saved games, and the start of the game (`rustcoil`, beside the launcher).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod saves;
mod theme;

use eframe::egui::{self, ComboBox, RichText, vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use theme::{button, section, small_button, switch};
use win32::Game;
use win32::platform::{cdaudio, display, options};

const GAME: &str = if cfg!(windows) { "rustcoil.exe" } else { "rustcoil" };

fn main() -> eframe::Result {
    win32::game::set(&rustcoil::GAME);
    win32::platform::set_game_dir(game_dir());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(concat!("Recoil - Launcher v", env!("CARGO_PKG_VERSION")))
            .with_inner_size([940.0, 640.0])
            .with_min_inner_size([860.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "rustcoil-launcher",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            Ok(Box::new(App::new(&cc.egui_ctx)))
        }),
    )
}

/// The launcher's folder: the game program and the backups beside it.
fn launcher_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_else(|| PathBuf::from("."))
}

/// The game folder in `game_files` (`win32::setup::root`, as the game finds it).
fn game_dir() -> PathBuf {
    win32::setup::root().join(win32::game::id().folder)
}

/// The installed game's EXE, when it is there and a version we know.
fn installed() -> Option<PathBuf> {
    let exe = std::fs::read_dir(game_dir())
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(win32::game::id().exe))?
        .path();
    win32::setup::check(&exe).ok().map(|_| exe)
}

/// What a background task reports.
enum Msg {
    Done(String),
    Launched,
}

/// A page of the launcher.
enum Tab {
    Game,
    /// one of the settings menu's pages (by index)
    Settings(usize),
    Saves,
}

struct App {
    tabs: Vec<(String, Tab)>,
    tab: usize,
    /// the settings menu's pages
    pages: Vec<options::Page>,
    /// the CD image chosen (empty: none)
    image: String,
    installed: Option<PathBuf>,
    backups: Vec<String>,
    backup: usize,
    status: String,
    busy: bool,
    /// a restore waiting for the player's yes
    ask: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
}

impl App {
    fn new(ctx: &egui::Context) -> App {
        let (tx, rx) = channel();
        // the settings menu's pages; those only of bindings are the game's to change (they need
        // the running game: its key table, the pad)
        let pages: Vec<options::Page> = rustcoil::GAME
            .options()
            .into_iter()
            .filter(|p| p.rows.iter().any(|r| !matches!(r.kind, options::Kind::Bind(..))))
            .collect();
        let mut tabs = vec![("Game".to_string(), Tab::Game)];
        tabs.extend(pages.iter().enumerate().map(|(k, p)| (p.title.to_string(), Tab::Settings(k))));
        tabs.push(("Saves".into(), Tab::Saves));
        let installed = installed();
        let image = if game_dir().is_dir() { cdaudio::cd_image().map(|p| p.display().to_string()).unwrap_or_default() } else { String::new() };
        let mut app = App {
            tabs,
            tab: 0,
            pages,
            image,
            status: if installed.is_some() { "Ready.".into() } else { "Not installed yet: Play installs the game from your CD image.".into() },
            installed,
            backups: Vec::new(),
            backup: 0,
            busy: false,
            ask: false,
            tx,
            rx,
            ctx: ctx.clone(),
        };
        app.refresh_backups();
        app
    }

    fn refresh_backups(&mut self) {
        self.backups = saves::list(&launcher_dir().join(saves::BACKUP_DIR));
        self.backup = self.backup.min(self.backups.len().saturating_sub(1));
    }

    /// Settings are saved into the game folder, made when the game is not installed yet.
    fn writable(&mut self) -> bool {
        match std::fs::create_dir_all(game_dir()) {
            Ok(()) => true,
            Err(e) => {
                self.status = format!("Cannot make the game folder {}: {e}", game_dir().display());
                false
            }
        }
    }

    /// Start the game (it installs itself from the image first when needed) and close.
    fn play(&mut self) {
        let binary = launcher_dir().join(GAME);
        if !binary.is_file() {
            self.status = format!("The game program is not there: {}", binary.display());
            return;
        }
        let image = self.image.trim().to_string();
        let install = self.installed.is_none() && !image.is_empty();
        if install && !Path::new(&image).is_file() {
            self.status = format!("The CD image is not there: {image}");
            return;
        }
        self.busy = true;
        self.status = "Starting the game...".into();
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let mut cmd = Command::new(&binary);
            if install {
                cmd.arg(&image);
            }
            let msg = match cmd.spawn() {
                Ok(_) => Msg::Launched,
                Err(e) => Msg::Done(format!("Cannot start the game: {e}")),
            };
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
    }

    fn game_tab(&mut self, ui: &mut egui::Ui) {
        section(ui, "CD image");
        ui.label(RichText::new("Your Recoil CD as an image (.cue with its .bin files, .iso, .img, .mdf). The first Play installs the game from it; the music plays from it. Not needed when the image is in game_files.").color(theme::DIM));
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let shown = if self.image.is_empty() { "No image chosen".to_string() } else { self.image.clone() };
            let w = ui.available_width() - 250.0;
            ui.allocate_ui_with_layout(vec2(w, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(w);
                ui.add(egui::Label::new(RichText::new(shown).color(theme::BRIGHT)).truncate());
            });
            if small_button(ui, "Browse").clicked()
                && let Some(p) = rfd::FileDialog::new().add_filter("CD image", &["cue", "iso", "bin", "img", "mdf"]).pick_file()
                && self.writable()
            {
                cdaudio::set_cd_image(Some(&p));
                self.image = p.display().to_string();
                self.status = "CD image chosen.".into();
            }
            if !self.image.is_empty() && small_button(ui, "Clear").clicked() {
                cdaudio::set_cd_image(None);
                self.image.clear();
            }
        });
        ui.add_space(8.0);
        section(ui, "Installed game");
        match &self.installed {
            Some(exe) => {
                let dir = exe.parent().unwrap_or(Path::new("."));
                ui.label(RichText::new(format!("Installed in {}", dir.display())).color(theme::BRIGHT));
            }
            None => {
                ui.label(RichText::new("Not installed yet. Play installs it into game_files beside the launcher.").color(theme::BRIGHT));
            }
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            if small_button(ui, "Open game folder").clicked() {
                let dir = if game_dir().is_dir() { game_dir() } else { win32::setup::root() };
                if let Err(e) = open_folder(&dir) {
                    self.status = format!("Cannot open the folder: {e}");
                }
            }
        });
        ui.add_space(8.0);
        section(ui, "Controls");
        ui.label(RichText::new(format!(
            "Keys and gamepad buttons are changed in the game: {} opens its settings menu (pages Keys and Gamepad).",
            rustcoil::GAME.options_key()
        ))
        .color(theme::DIM));
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui, k: usize, monitor: (u32, u32)) {
        // a change is saved at once, into the game folder
        if !game_dir().is_dir() && !self.writable() {
            return;
        }
        let mut changed = false;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (i, r) in self.pages[k].rows.iter().enumerate() {
                if matches!(r.kind, options::Kind::Bind(..)) {
                    continue;
                }
                if i > 0 {
                    ui.add_space(2.0);
                }
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(240.0, 28.0), egui::Sense::hover());
                    ui.painter().text(rect.left_center() + vec2(4.0, 0.0), egui::Align2::LEFT_CENTER, r.name.to_uppercase(), theme::display(11.5), theme::TEXT);
                    changed |= row_control(ui, r, monitor);
                });
                if !r.note.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(r.note).small().color(theme::DIM));
                    });
                }
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(line, 0.0, egui::Color32::from_rgba_unmultiplied(255, 90, 40, 22));
            }
        });
        if changed {
            self.status = "Saved.".into();
        }
    }

    fn saves_tab(&mut self, ui: &mut egui::Ui) {
        let game = game_dir();
        section(ui, "Saved games");
        let names = saves::saved_games(&game);
        if names.is_empty() {
            ui.label(RichText::new("No saved games yet.").color(theme::DIM));
        } else {
            ui.label(RichText::new(names.join("   ")).color(theme::BRIGHT));
        }
        ui.add_space(8.0);
        section(ui, "Backups");
        ui.label(RichText::new("The saved games, settings and key bindings, kept in rustcoil-backups beside the launcher.").color(theme::DIM));
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            if small_button(ui, "Back up now").clicked() {
                self.status = match saves::backup(&game, &launcher_dir().join(saves::BACKUP_DIR)) {
                    Ok(p) => format!("Backup made: {}", saves::when(&p.file_name().unwrap_or_default().to_string_lossy())),
                    Err(e) => format!("Backup failed: {e}"),
                };
                self.refresh_backups();
                self.backup = 0;
            }
        });
        ui.horizontal(|ui| {
            let shown = self.backups.get(self.backup).map_or("No backups yet".to_string(), |n| saves::when(n));
            ComboBox::from_id_salt("backups").selected_text(shown).width(300.0).show_ui(ui, |ui| {
                for (i, name) in self.backups.iter().enumerate() {
                    ui.selectable_value(&mut self.backup, i, saves::when(name));
                }
            });
            ui.add_enabled_ui(!self.backups.is_empty(), |ui| {
                if small_button(ui, "Restore").clicked() {
                    self.ask = true;
                }
            });
        });
    }

    fn restore(&mut self) {
        let root = launcher_dir().join(saves::BACKUP_DIR);
        self.status = match self.backups.get(self.backup) {
            Some(name) => match saves::restore(&root, name, &game_dir()) {
                Ok(n) => format!("Restored {n} things; what was there before is in a backup of its own."),
                Err(e) => format!("Restore failed: {e}"),
            },
            None => "Choose a backup first.".into(),
        };
        self.refresh_backups();
    }

    fn confirm(&mut self, ctx: &egui::Context) {
        if !self.ask {
            return;
        }
        let mut answer = None;
        let frame = egui::Frame::new()
            .fill(theme::SCREEN)
            .stroke(egui::Stroke::new(2.0, theme::METAL_LIGHT))
            .corner_radius(10)
            .inner_margin(22);
        let modal = egui::Modal::new(egui::Id::unique("ask")).frame(frame).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(RichText::new("PLEASE CONFIRM").font(theme::display(14.0)).color(theme::ORANGE));
            ui.add_space(8.0);
            ui.label("Close the game first. Restore this backup? What is there now is backed up before.");
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(ui, "Yes", vec2(130.0, 40.0), true).clicked() {
                    answer = Some(true);
                }
                if button(ui, "No", vec2(130.0, 40.0), false).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = Some(false);
        }
        if let Some(yes) = answer {
            self.ask = false;
            if yes {
                self.restore();
            }
        }
    }
}

/// A settings row's control; true when it changed (and was saved).
fn row_control(ui: &mut egui::Ui, r: &options::Row, monitor: (u32, u32)) -> bool {
    match &r.kind {
        options::Kind::Choice(get, set) => {
            let (choices, cur) = get();
            if choices.len() == 2 && choices[0] == "Off" && choices[1] == "On" {
                let mut on = cur == 1;
                let changed = switch(ui, &mut on).changed();
                if changed {
                    set(on as usize);
                }
                return changed;
            }
            let mut k = cur;
            combo(ui, r.name, &choices, &mut k);
            if k != cur {
                set(k);
                return true;
            }
            false
        }
        options::Kind::Fullscreen => {
            let mut on = display::fullscreen();
            let changed = switch(ui, &mut on).changed();
            if changed {
                display::remember_fullscreen(on);
            }
            changed
        }
        options::Kind::WindowSize => {
            let sizes = options::window_sizes(monitor);
            let names: Vec<String> = sizes.iter().map(|z| z.map_or("Auto".into(), |(w, h)| format!("{w}x{h}"))).collect();
            let cur = sizes.iter().position(|&z| z == display::chosen()).unwrap_or(0);
            let mut k = cur;
            combo(ui, r.name, &names, &mut k);
            if k != cur {
                display::remember_chosen(sizes[k]);
                return true;
            }
            false
        }
        options::Kind::Bind(..) => false,
    }
}

fn combo(ui: &mut egui::Ui, id: &str, choices: &[String], k: &mut usize) {
    let shown = choices.get(*k).cloned().unwrap_or_default();
    ComboBox::from_id_salt(id).selected_text(RichText::new(shown).color(theme::BRIGHT)).height(320.0).show_ui(ui, |ui| {
        for (i, c) in choices.iter().enumerate() {
            ui.selectable_value(k, i, c);
        }
    });
}

fn open_folder(dir: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) { "explorer.exe" } else { "xdg-open" };
    Command::new(program).arg(dir).spawn().map(drop)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Done(s) => {
                    self.status = s;
                    self.busy = false;
                }
                // the game runs on its own (its own window shows the setup and the compiling)
                Msg::Launched => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        // the display's size in pixels, for the resolutions that fit
        let monitor = ctx.input(|i| {
            let ppp = i.viewport().native_pixels_per_point.unwrap_or(1.0);
            i.viewport().monitor_size.map_or((1920, 1080), |s| ((s.x * ppp) as u32, (s.y * ppp) as u32))
        });

        let full = ui.max_rect();
        let p = ui.painter().clone();
        theme::background(&p, full);
        let bar = egui::Rect::from_min_size(full.min, vec2(76.0, full.height()));
        theme::neon_bar(&p, bar, "Recoil");
        let rail = egui::Rect::from_min_max(egui::pos2(bar.right(), full.top()), egui::pos2(bar.right() + 14.0, full.bottom()));
        theme::rail(&p, rail);

        // the pages, as the main menu's buttons on pipes from the rail
        let left = rail.right();
        let menu_w = 230.0;
        let content = egui::Rect::from_min_max(egui::pos2(left + menu_w + 26.0, full.top() + 34.0), egui::pos2(full.right() - 22.0, full.bottom() - 84.0));
        ui.add_enabled_ui(!self.busy, |ui| {
            for (k, (name, _)) in self.tabs.iter().enumerate() {
                let y = content.top() + 22.0 + k as f32 * 58.0;
                let lit = self.tab == k;
                // a stagger as in the menu: buttons sit at different depths
                let stagger = [0.0, 30.0, 12.0, 40.0, 4.0, 24.0][k % 6];
                let size = vec2(menu_w - 50.0 - stagger * 0.5, 44.0);
                let x = left + menu_w + 10.0 - size.x - stagger * 0.5;
                theme::pipe(&p, left, x + 4.0, y + size.y / 2.0, lit);
                let rect = egui::Rect::from_min_size(egui::pos2(x, y), size);
                if ui.put(rect, |ui: &mut egui::Ui| button(ui, name, size, lit)).clicked() {
                    self.tab = k;
                }
            }
        });

        // the page: a display panel with its title plate
        theme::screen(&p, content);
        theme::title_plate(&p, egui::pos2(content.center().x, content.top()), &self.tabs[self.tab].0);
        let inner = content.shrink2(vec2(30.0, 30.0));
        let inner = egui::Rect::from_min_max(inner.min + vec2(0.0, 6.0), inner.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.add_enabled_ui(!self.busy, |ui| match self.tabs[self.tab].1 {
                Tab::Game => self.game_tab(ui),
                Tab::Settings(k) => self.settings_tab(ui, k, monitor),
                Tab::Saves => self.saves_tab(ui),
            });
        });

        // the foot: status, Quit and Play
        let foot = egui::Rect::from_min_max(egui::pos2(left + 24.0, full.bottom() - 66.0), egui::pos2(full.right() - 22.0, full.bottom() - 14.0));
        let play = egui::Rect::from_min_max(egui::pos2(foot.right() - 200.0, foot.top()), foot.max);
        let quit = egui::Rect::from_min_max(egui::pos2(play.left() - 160.0, foot.top()), egui::pos2(play.left() - 12.0, foot.bottom()));
        let status = egui::Rect::from_min_max(foot.min, egui::pos2(quit.left() - 14.0, foot.bottom()));
        let text = if self.busy { format!("{}  ...", self.status) } else { self.status.clone() };
        theme::status_plate(&p, status, &text);
        ui.add_enabled_ui(!self.busy, |ui| {
            if ui.put(quit, |ui: &mut egui::Ui| button(ui, "Quit", quit.size(), false)).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if ui.put(play, |ui: &mut egui::Ui| theme::main_button(ui, "Play", play.size())).clicked() {
                self.play();
            }
        });
        self.confirm(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The launcher changes settings through the game's own registry code: a change and its
    /// undoing leave the file as it was, the game's other keys and values included.
    #[test]
    fn settings_round_trip_in_the_registry_file() {
        let dir = std::env::temp_dir().join(format!("rustcoil-launcher-reg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let before = r"[HKEY_CURRENT_USER\SOFTWARE\Zipper\RECOIL\1.0]
CmdMap = hex(3):0a0b0c
FullScreen = dword:00000001

[HKEY_LOCAL_MACHINE\Software\Westwood\Recoil]
Fullscreen = dword:00000000
Msaa = dword:00000008

";
        std::fs::write(dir.join("registry.txt"), before).unwrap();
        win32::game::set(&rustcoil::GAME);
        win32::platform::set_game_dir(dir.clone());
        assert!(!display::fullscreen());
        display::remember_fullscreen(true);
        assert!(std::fs::read_to_string(dir.join("registry.txt")).unwrap().contains("Fullscreen = dword:00000001"));
        display::remember_fullscreen(false);
        assert_eq!(std::fs::read_to_string(dir.join("registry.txt")).unwrap(), before);
        // a page's choice row: the anti-aliasing as the file has it
        let pages = rustcoil::GAME.options();
        let row = pages.iter().flat_map(|p| &p.rows).find(|r| r.name == "Anti-aliasing").unwrap();
        let options::Kind::Choice(get, _) = &row.kind else { panic!() };
        let (choices, k) = get();
        assert_eq!(choices[k], "8x");
        let _ = std::fs::remove_dir_all(dir);
    }
}
