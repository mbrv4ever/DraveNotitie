// DraveNotitie - Copyright (C) 2026 Dravenlock (Roger & Claudio). Vrije software onder de GNU GPL v3.0.
// Een plakbriefje rechtsboven op je bureaublad: regels met een vinkje, opslaan en wissen.
#![windows_subsystem = "windows"]

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

const VERSIE: &str = "1.1.1";
const PAPIER: Color32 = Color32::from_rgb(250, 240, 170);
const KOP: Color32 = Color32::from_rgb(236, 214, 110);
const RAND: Color32 = Color32::from_rgb(200, 180, 90);
const LIJN: Color32 = Color32::from_rgb(225, 210, 140);
const INKT: Color32 = Color32::from_rgb(40, 35, 20);
const GRIJS: Color32 = Color32::from_rgb(130, 120, 85);
const GROEN: Color32 = Color32::from_rgb(60, 140, 70);
const PAARS: Color32 = Color32::from_rgb(127, 119, 221);
const ROOD: Color32 = Color32::from_rgb(200, 110, 110);
const BREED: f32 = 460.0;
const HOOG: f32 = 580.0;

fn t(nl: &'static str, en: &'static str) -> &'static str {
    let taal = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    if taal.starts_with("nl") { nl } else { en }
}

fn app_map() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}
fn data_pad() -> PathBuf {
    let m = app_map().join("cache");
    let _ = std::fs::create_dir_all(&m);
    m.join("notities.json")
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct Punt { tekst: String, klaar: bool }

#[derive(Serialize, Deserialize, Default)]
struct Opslag { punten: Vec<Punt>, x: Option<f32>, y: Option<f32>, titel: Option<String> }

fn laad() -> Opslag {
    std::fs::read_to_string(data_pad()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

// ---- Start met Windows (alleen voor deze gebruiker, via de Run-sleutel) ----
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
fn reg(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg").args(args).creation_flags(0x08000000)
        .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .status().map(|s| s.success()).unwrap_or(false)
}
fn autostart_aan() -> bool { reg(&["query", RUN, "/v", "DraveNotitie"]) }
fn zet_autostart(aan: bool) {
    if aan {
        if let Ok(exe) = std::env::current_exe() {
            let waarde = format!("\"{}\"", exe.display());
            reg(&["add", RUN, "/v", "DraveNotitie", "/t", "REG_SZ", "/d", &waarde, "/f"]);
        }
    } else {
        reg(&["delete", RUN, "/v", "DraveNotitie", "/f"]);
    }
}

// ---- systeemvak (bij de klok): verbergen en weer tonen ----
mod win {
    #[link(name = "user32")] extern "system" {
        pub fn ShowWindow(h: isize, n: i32) -> i32;
        pub fn SetForegroundWindow(h: isize) -> i32;
        pub fn IsWindowVisible(h: isize) -> i32;
    }
}
static HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();
fn toon_venster() {
    let h = HWND.load(std::sync::atomic::Ordering::Relaxed);
    if h != 0 { unsafe { win::ShowWindow(h, 5); win::ShowWindow(h, 9); win::SetForegroundWindow(h); } }
    if let Some(c) = CTX.get() { c.request_repaint(); }
}
fn verberg_venster() {
    let h = HWND.load(std::sync::atomic::Ordering::Relaxed);
    if h != 0 { unsafe { win::ShowWindow(h, 0); } }
}
fn wissel_venster() {
    let h = HWND.load(std::sync::atomic::Ordering::Relaxed);
    if h != 0 && unsafe { win::IsWindowVisible(h) } != 0 { verberg_venster(); } else { toon_venster(); }
}
thread_local! { static TRAY: std::cell::RefCell<Option<tray_icon::TrayIcon>> = const { std::cell::RefCell::new(None) }; }
fn maak_tray() {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    let Ok(img) = image::load_from_memory(include_bytes!("../icon.png")) else { return };
    let img = image::imageops::resize(&img.to_rgba8(), 32, 32, image::imageops::FilterType::Triangle);
    let Ok(icoon) = tray_icon::Icon::from_rgba(img.into_raw(), 32, 32) else { return };
    let menu = Menu::new();
    let open = MenuItem::new(t("Briefje tonen", "Show note"), true, None);
    let uit = MenuItem::new(t("Afsluiten", "Quit"), true, None);
    let _ = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &uit]);
    let (io, iu) = (open.id().clone(), uit.id().clone());
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if e.id == io { toon_venster(); } else if e.id == iu { std::process::exit(0); }
    })));
    tray_icon::TrayIconEvent::set_event_handler(Some(|e: tray_icon::TrayIconEvent| {
        if let tray_icon::TrayIconEvent::Click { button: tray_icon::MouseButton::Left, button_state: tray_icon::MouseButtonState::Up, .. } = e { wissel_venster(); }
    }));
    let tray = tray_icon::TrayIconBuilder::new().with_menu(Box::new(menu)).with_menu_on_left_click(false)
        .with_tooltip(t("DraveNotitie - klik om te tonen of te verbergen", "DraveNotitie - click to show or hide")).with_icon(icoon).build().ok();
    TRAY.with(|tr| *tr.borrow_mut() = tray);
}

struct App {
    hwnd_gezet: bool,
    data: Opslag,
    nieuw: String,
    bewerk: Option<usize>,
    bewerk_tekst: String,
    geplaatst: bool,
    melding: Option<(String, std::time::Instant)>,
    menu: bool,
    autostart: bool,
    focus_nieuw: bool,
    laatste_pos: Option<egui::Pos2>,
}

impl App {
    fn bewaar(&mut self, ctx: &egui::Context) {
        if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
            self.data.x = Some(r.min.x);
            self.data.y = Some(r.min.y);
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.data) {
            let pad = data_pad();
            let tmp = pad.with_extension("nieuw");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &pad);
            }
        }
    }
    fn meld(&mut self, s: &str) { self.melding = Some((s.to_string(), std::time::Instant::now())); }

    fn knop(ui: &mut egui::Ui, tekst: &str, kleur: Color32, breed: f32) -> egui::Response {
        ui.add_sized([breed, 40.0], egui::Button::new(RichText::new(tekst).size(19.0).color(Color32::WHITE).strong())
            .fill(kleur).stroke(Stroke::NONE).corner_radius(CornerRadius::same(8)))
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.hwnd_gezet {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(h) = frame.window_handle() { if let RawWindowHandle::Win32(w) = h.as_raw() { HWND.store(w.hwnd.get(), std::sync::atomic::Ordering::Relaxed); } }
            self.hwnd_gezet = true;
        }
        // eerste keer: rechtsboven neerzetten (of op de bewaarde plek)
        if !self.geplaatst {
            if let (Some(x), Some(y)) = (self.data.x, self.data.y) {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
                self.geplaatst = true;
            } else if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(m.x - BREED - 24.0, 24.0)));
                self.geplaatst = true;
            } else {
                ctx.request_repaint();
            }
        }
        // verschoven? onthouden
        if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
            if self.geplaatst && self.laatste_pos.map(|p| p.distance(r.min) > 2.0).unwrap_or(false) {
                self.laatste_pos = Some(r.min);
                self.bewaar(ctx);
            } else if self.laatste_pos.is_none() { self.laatste_pos = Some(r.min); }
        }
        if ctx.input(|i| i.viewport().close_requested()) { self.bewaar(ctx); }

        let mut veranderd = false;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(PAPIER).stroke(Stroke::new(3.0, RAND)).inner_margin(0.0)).show(ctx, |ui| {
            // ---- kop (ook om te slepen) ----
            let (kop_rect, kop) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::click_and_drag());
            ui.painter().rect_filled(kop_rect, 0.0, KOP);
            let titel = self.data.titel.clone().unwrap_or_else(|| t("Te doen", "To do").to_string());
            ui.painter().text(kop_rect.left_center() + Vec2::new(18.0, 0.0), egui::Align2::LEFT_CENTER, titel,
                egui::FontId::new(28.0, FontFamily::Name("vet".into())), INKT);
            if kop.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
            // knopjes rechts in de kop
            let mut x = kop_rect.right() - 46.0;
            for (tekst, wat) in [("x", 0), ("_", 1), ("...", 2)] {
                let r = egui::Rect::from_min_size(egui::pos2(x, kop_rect.top() + 11.0), Vec2::splat(36.0));
                let resp = ui.interact(r, ui.id().with(("kopknop", wat)), Sense::click());
                let fill = if resp.hovered() { Color32::from_rgb(220, 196, 90) } else { KOP };
                ui.painter().rect_filled(r, 6.0, fill);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, tekst, egui::FontId::proportional(24.0), INKT);
                let resp = resp.on_hover_text(match wat { 0 => t("Sluiten", "Close"), 1 => t("Naar het systeemvak (bij de klok)", "To the system tray (by the clock)"), _ => t("Instellingen en info", "Settings and info") });
                if resp.clicked() {
                    match wat {
                        0 => { self.bewaar(ctx); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                        1 => {
                            self.bewaar(ctx);
                            if TRAY.with(|tr| tr.borrow().is_some()) && HWND.load(std::sync::atomic::Ordering::Relaxed) != 0 { verberg_venster(); }
                            else { ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)); }
                        }
                        _ => { self.menu = !self.menu; }
                    }
                }
                x -= 42.0;
            }

            // ---- menu ----
            if self.menu {
                egui::Frame::new().fill(Color32::from_rgb(255, 250, 215)).inner_margin(12.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let mut a = self.autostart;
                    if ui.checkbox(&mut a, RichText::new(t("Start met Windows", "Start with Windows")).size(19.0).color(INKT)).changed() {
                        zet_autostart(a);
                        self.autostart = autostart_aan();
                        self.meld(if self.autostart { t("Start nu met Windows", "Now starts with Windows") } else { t("Start niet meer met Windows", "No longer starts with Windows") });
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Titel:", "Title:")).size(19.0).color(INKT));
                        let mut tt = self.data.titel.clone().unwrap_or_else(|| t("Te doen", "To do").to_string());
                        if ui.add(egui::TextEdit::singleline(&mut tt).text_color(INKT).font(egui::FontId::proportional(19.0)).desired_width(220.0)).changed() {
                            self.data.titel = Some(tt);
                            veranderd = true;
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("DraveNotitie {}  -  Dravenlock", VERSIE)).size(16.0).color(GRIJS));
                    ui.hyperlink_to(RichText::new(t("Doneer (PayPal)", "Donate (PayPal)")).size(16.0), "https://paypal.me/roger076");
                    ui.hyperlink_to(RichText::new("service@dravenlock.nl").size(16.0), "mailto:service@dravenlock.nl");
                });
            }

            // ---- de lijst ----
            let onder = 128.0;
            let hoogte = (ui.available_height() - onder).max(80.0);
            egui::ScrollArea::vertical().max_height(hoogte).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(8.0);
                let mut weg: Option<usize> = None;
                let n = self.data.punten.len();
                for i in 0..n {
                    let rij_h = 46.0;
                    let (rij, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), rij_h), Sense::hover());
                    let klaar = self.data.punten[i].klaar;
                    // vakje
                    let vak = egui::Rect::from_min_size(egui::pos2(rij.left() + 16.0, rij.center().y - 14.0), Vec2::splat(28.0));
                    let vr = ui.interact(vak, ui.id().with(("vak", i)), Sense::click());
                    ui.painter().rect(vak, 5.0, Color32::from_rgb(255, 250, 220), Stroke::new(3.0, Color32::from_rgb(90, 80, 40)), egui::StrokeKind::Inside);
                    if klaar {
                        let p = |dx: f32, dy: f32| vak.left_top() + Vec2::new(dx, dy);
                        ui.painter().line_segment([p(5.0, 14.0), p(12.0, 22.0)], Stroke::new(4.5, GROEN));
                        ui.painter().line_segment([p(12.0, 22.0), p(30.0, -2.0)], Stroke::new(4.5, GROEN));
                    }
                    if vr.clicked() { self.data.punten[i].klaar = !klaar; veranderd = true; }
                    // tekst of bewerken
                    let tekst_rect = egui::Rect::from_min_max(egui::pos2(vak.right() + 14.0, rij.top()), egui::pos2(rij.right() - 46.0, rij.bottom()));
                    if self.bewerk == Some(i) {
                        let mut kind = ui.new_child(egui::UiBuilder::new().max_rect(tekst_rect.shrink2(Vec2::new(0.0, 6.0))));
                        let te = kind.add(egui::TextEdit::singleline(&mut self.bewerk_tekst).text_color(INKT).font(egui::FontId::proportional(22.0)).desired_width(tekst_rect.width()));
                        te.request_focus();
                        if te.lost_focus() || kind.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let nt = self.bewerk_tekst.trim().to_string();
                            if !nt.is_empty() { self.data.punten[i].tekst = nt; }
                            self.bewerk = None;
                            veranderd = true;
                        }
                    } else {
                        let mut rt = RichText::new(&self.data.punten[i].tekst).size(22.0).color(if klaar { GRIJS } else { INKT });
                        if klaar { rt = rt.strikethrough(); }
                        let mut kind = ui.new_child(egui::UiBuilder::new().max_rect(tekst_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
                        let l = kind.add(egui::Label::new(rt).truncate().sense(Sense::click()));
                        if l.double_clicked() { self.bewerk = Some(i); self.bewerk_tekst = self.data.punten[i].tekst.clone(); }
                        else if l.clicked() { self.data.punten[i].klaar = !klaar; veranderd = true; }
                        l.on_hover_text(t("Klik = afvinken, dubbelklik = aanpassen", "Click = tick, double-click = edit"));
                    }
                    // los weghalen (verschijnt bij muis erboven)
                    if ui.rect_contains_pointer(rij) {
                        let x = egui::Rect::from_center_size(egui::pos2(rij.right() - 26.0, rij.center().y), Vec2::splat(30.0));
                        let xr = ui.interact(x, ui.id().with(("weg", i)), Sense::click());
                        ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "x", egui::FontId::proportional(22.0), if xr.hovered() { ROOD } else { GRIJS });
                        if xr.clicked() { weg = Some(i); }
                    }
                    ui.painter().line_segment([egui::pos2(rij.left() + 12.0, rij.bottom() - 2.0), egui::pos2(rij.right() - 12.0, rij.bottom() - 2.0)], Stroke::new(2.0, LIJN));
                }
                if let Some(i) = weg { self.data.punten.remove(i); self.bewerk = None; veranderd = true; }
                if self.data.punten.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| ui.label(RichText::new(t("Nog niets te doen.\nTyp hieronder iets en druk op Enter.", "Nothing to do yet.\nType below and press Enter.")).size(19.0).color(GRIJS)));
                }
            });

            // ---- onderkant: nieuw punt + knoppen ----
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                let te = ui.add(egui::TextEdit::singleline(&mut self.nieuw).text_color(INKT).font(egui::FontId::proportional(21.0))
                    .hint_text(t("Nieuw punt...", "New item...")).desired_width(ui.available_width() - 14.0));
                if self.focus_nieuw { te.request_focus(); self.focus_nieuw = false; }
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let s = self.nieuw.trim().to_string();
                    if !s.is_empty() { self.data.punten.push(Punt { tekst: s, klaar: false }); self.nieuw.clear(); veranderd = true; }
                    self.focus_nieuw = true;
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                let b = (ui.available_width() - 14.0 - 16.0) / 3.0;
                if Self::knop(ui, t("+ Nieuw", "+ New"), PAARS, b).clicked() {
                    let s = self.nieuw.trim().to_string();
                    if !s.is_empty() { self.data.punten.push(Punt { tekst: s, klaar: false }); self.nieuw.clear(); veranderd = true; }
                    self.focus_nieuw = true;
                }
                if Self::knop(ui, t("Opslaan", "Save"), GROEN, b).clicked() {
                    self.bewaar(ctx);
                    self.meld(t("Opgeslagen!", "Saved!"));
                }
                if Self::knop(ui, t("Wis klaar", "Clear done"), ROOD, b).clicked() {
                    let voor = self.data.punten.len();
                    self.data.punten.retain(|p| !p.klaar);
                    let n = voor - self.data.punten.len();
                    veranderd = true;
                    self.meld(if n == 0 { t("Niets afgevinkt om te wissen", "Nothing ticked to clear") } else { t("Afgevinkte punten gewist", "Ticked items cleared") });
                }
            });
            if let Some((m, tijd)) = &self.melding {
                if tijd.elapsed().as_secs() < 3 {
                    ui.vertical_centered(|ui| ui.label(RichText::new(m).size(17.0).color(GROEN)));
                    ctx.request_repaint_after(std::time::Duration::from_millis(300));
                } else { self.melding = None; }
            }
        });
        if veranderd { self.bewaar(ctx); }
    }
}

fn lettertypes(ctx: &egui::Context) {
    // Candara (gewoon + vet) van Windows zelf, als die er is; anders de standaardletter
    let mut f = FontDefinitions::default();
    let map = std::path::Path::new(r"C:\Windows\Fonts");
    if let Ok(b) = std::fs::read(map.join("candara.ttf")) {
        f.font_data.insert("candara".into(), Arc::new(FontData::from_owned(b)));
        f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "candara".into());
    }
    let vet = std::fs::read(map.join("candarab.ttf")).ok();
    if let Some(b) = vet {
        f.font_data.insert("candara_vet".into(), Arc::new(FontData::from_owned(b)));
        f.families.insert(FontFamily::Name("vet".into()), vec!["candara_vet".into(), "Ubuntu-Light".into()]);
    } else {
        let p = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        f.families.insert(FontFamily::Name("vet".into()), p);
    }
    ctx.set_fonts(f);
}

fn main() -> eframe::Result<()> {
    let data = laad();
    let mut venster = egui::ViewportBuilder::default()
        .with_title("DraveNotitie")
        .with_inner_size([BREED, HOOG])
        .with_min_inner_size([320.0, 360.0])
        .with_decorations(false);
    if let (Some(x), Some(y)) = (data.x, data.y) { venster = venster.with_position([x, y]); }
    if let Ok(img) = image::load_from_memory(include_bytes!("../icon.png")) {
        let img = img.resize(128, 128, image::imageops::FilterType::Lanczos3).to_rgba8();
        let (w, h) = img.dimensions();
        venster = venster.with_icon(egui::IconData { rgba: img.into_raw(), width: w, height: h });
    }
    let opties = eframe::NativeOptions { viewport: venster, ..Default::default() };
    eframe::run_native("DraveNotitie", opties, Box::new(move |cc| {
        lettertypes(&cc.egui_ctx);
        let _ = CTX.set(cc.egui_ctx.clone());
        maak_tray();
        cc.egui_ctx.style_mut(|s| {
            s.visuals = egui::Visuals::light();
            s.visuals.extreme_bg_color = Color32::from_rgb(255, 252, 230);
            // grote, goed zichtbare vinkjes in het menu
            s.spacing.icon_width = 26.0;
            s.spacing.icon_width_inner = 16.0;
            s.visuals.widgets.inactive.bg_fill = Color32::from_rgb(255, 250, 220);
            s.visuals.widgets.inactive.bg_stroke = Stroke::new(2.5, Color32::from_rgb(90, 80, 40));
            s.visuals.widgets.inactive.fg_stroke = Stroke::new(3.0, GROEN);
            s.visuals.widgets.hovered.bg_stroke = Stroke::new(2.5, Color32::from_rgb(90, 80, 40));
            s.visuals.widgets.hovered.fg_stroke = Stroke::new(3.0, GROEN);
            s.visuals.widgets.active.fg_stroke = Stroke::new(3.0, GROEN);
        });
        let geplaatst = data.x.is_some();
        Ok(Box::new(App { hwnd_gezet: false, data, nieuw: String::new(), bewerk: None, bewerk_tekst: String::new(), geplaatst,
            melding: None, menu: false, autostart: autostart_aan(), focus_nieuw: false, laatste_pos: None }))
    }))
}
