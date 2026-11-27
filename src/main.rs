/* Rust | main.rs | eframe + Win32 | Windows */
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod original;

use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::mpsc};

const ACCENT: Color32 = Color32::from_rgb(93, 236, 194);
const MUTED: Color32 = Color32::from_rgb(156, 169, 189);
const LEGACY: &str = r"C:\Program Files (x86)\M355 gaming mouse\skins\config\config.ini";

#[derive(Clone, Deserialize, Serialize)]
struct Profile {
    name: String,
    speed: i32,
    acceleration: bool,
    #[serde(default)]
    wheel_lines: Option<u32>,
}

impl Profile {
    fn defaults() -> Self {
        Self {
            name: "Padrão".into(),
            speed: 10,
            acceleration: true,
            wheel_lines: device::wheel().ok(),
        }
    }
}

#[derive(PartialEq)]
enum Page {
    Pointer,
    Device,
    Performance,
    Buttons,
    Legacy,
}

struct Diagnostic {
    interfaces: Vec<String>,
    report: Result<Option<[u8; 8]>, String>,
}

struct Studio {
    page: Page,
    profiles: Vec<Profile>,
    selected: usize,
    storage: PathBuf,
    notice: String,
    diagnostic: Option<Diagnostic>,
    pending: Option<mpsc::Receiver<Diagnostic>>,
    rate_pending: Option<mpsc::Receiver<Result<u16, String>>>,
    button_pending: Option<mpsc::Receiver<Result<[u8; 9], String>>>,
    button_mapping: Option<([u8; 9], [u8; 9])>,
    button_status: String,
    button_image: Option<egui::TextureHandle>,
    rate_selected: u16,
    rate_status: String,
    legacy: Result<Vec<(String, Vec<(String, String)>)>, String>,
}

fn read_legacy() -> Result<Vec<(String, Vec<(String, String)>)>, String> {
    let bytes = std::fs::read(LEGACY).map_err(|error| error.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let mut profiles = Vec::<(String, Vec<(String, String)>)>::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            let Some((section, _)) = line.split_once(']') else {
                continue;
            };
            if section
                .strip_prefix("[Config")
                .is_some_and(|index| index.parse::<u8>().is_ok())
            {
                profiles.push((section[1..].to_owned(), Vec::new()));
            } else {
                profiles.push((String::new(), Vec::new()));
            }
        } else if let Some((key, value)) = line.split_once('=')
            && let Some((name, entries)) = profiles.last_mut()
            && !name.is_empty()
            && (key.starts_with("DPI_")
                || key.starts_with("LED_")
                || key.contains("RATE")
                || key
                    .strip_prefix('K')
                    .is_some_and(|index| index.parse::<u8>().is_ok()))
        {
            entries.push((key.to_owned(), value.trim().to_owned()));
        }
    }
    profiles.retain(|(name, _)| !name.is_empty());
    if profiles.is_empty() {
        return Err("Nenhum perfil encontrado no arquivo legado.".into());
    }
    Ok(profiles)
}

impl Studio {
    fn new(ctx: &egui::Context) -> Self {
        let mut theme = egui::Visuals::dark();
        theme.panel_fill = Color32::from_rgb(16, 21, 30);
        theme.window_fill = theme.panel_fill;
        theme.widgets.inactive.bg_fill = Color32::from_rgb(38, 49, 66);
        theme.selection.bg_fill = Color32::from_rgb(26, 82, 77);
        theme.selection.stroke.color = ACCENT;
        ctx.set_visuals(theme);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(12.0, 10.0);
            style.spacing.button_padding = egui::vec2(13.0, 7.0);
        });
        let storage = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
            .join("M355Studio")
            .join("perfis.json");
        let mut notice = String::new();
        let profiles = match std::fs::read(&storage) {
            Ok(bytes) => match serde_json::from_slice::<Vec<Profile>>(&bytes) {
                Ok(profiles)
                    if !profiles.is_empty()
                        && profiles.iter().all(|p| (1..=20).contains(&p.speed)) =>
                {
                    profiles
                }
                _ => {
                    notice = "Arquivo de perfis inválido. Salvar substituirá o arquivo existente."
                        .into();
                    vec![Profile::defaults()]
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut profile = Profile::defaults();
                if let Ok((speed, acceleration)) = device::pointer() {
                    profile.speed = speed;
                    profile.acceleration = acceleration[2] != 0;
                }
                vec![profile]
            }
            Err(error) => {
                notice = error.to_string();
                vec![Profile::defaults()]
            }
        };
        let mut app = Self {
            page: Page::Pointer,
            profiles,
            selected: 0,
            storage,
            notice,
            diagnostic: None,
            pending: None,
            rate_pending: None,
            button_pending: None,
            button_mapping: None,
            button_status: String::new(),
            button_image: None,
            rate_selected: 1000,
            rate_status: String::new(),
            legacy: read_legacy(),
        };
        app.scan(ctx);
        app
    }

    fn scan(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() || self.rate_pending.is_some() || self.button_pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let diagnostic = match device::interfaces() {
                Ok(interfaces) => {
                    let report = interfaces
                        .iter()
                        .find(|path| {
                            path.to_ascii_lowercase()
                                .contains(device::FEATURE_COLLECTION)
                        })
                        .map(|path| device::read_feature(path).map_err(|error| error.to_string()))
                        .transpose();
                    Diagnostic { interfaces, report }
                }
                Err(error) => Diagnostic {
                    interfaces: Vec::new(),
                    report: Err(error.to_string()),
                },
            };
            let _ = tx.send(diagnostic);
            ctx.request_repaint();
        });
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::create_dir_all(self.storage.parent().unwrap())?;
        let temporary = self
            .storage
            .with_extension(format!("{}.tmp", std::process::id()));
        let mut file = std::fs::File::create(&temporary)?;
        serde_json::to_writer_pretty(&mut file, &self.profiles)?;
        file.sync_all()?;
        drop(file);
        if let Err(error) = std::fs::rename(&temporary, &self.storage) {
            let _ = std::fs::remove_file(&temporary);
            return Err(error.into());
        }
        Ok(())
    }

    fn pointer_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Sensibilidade do ponteiro");
        ui.label(
            RichText::new("Ajustes globais do Windows. O DPI físico do sensor é independente.")
                .color(MUTED),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("profiles")
                .width(180.0)
                .selected_text(&self.profiles[self.selected].name)
                .show_ui(ui, |ui| {
                    for (index, profile) in self.profiles.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, index, &profile.name);
                    }
                });
            if ui.button("Duplicar perfil").clicked() {
                let mut profile = self.profiles[self.selected].clone();
                profile.name.push_str(" — cópia");
                self.profiles.push(profile);
                self.selected = self.profiles.len() - 1;
            }
            if ui
                .add_enabled(self.profiles.len() > 1, egui::Button::new("Remover"))
                .clicked()
            {
                self.profiles.remove(self.selected);
                self.selected = self.selected.min(self.profiles.len() - 1);
            }
        });
        ui.separator();
        let profile = &mut self.profiles[self.selected];
        ui.horizontal(|ui| {
            ui.label("Nome");
            ui.add(
                egui::TextEdit::singleline(&mut profile.name)
                    .char_limit(80)
                    .desired_width(220.0),
            );
        });
        ui.add(egui::Slider::new(&mut profile.speed, 1..=20).text("Velocidade"));
        ui.checkbox(&mut profile.acceleration, "Aprimorar precisão do ponteiro");
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("Aplicar no Windows").color(ACCENT))
                .clicked()
            {
                let acceleration = if profile.acceleration {
                    [6, 10, 1]
                } else {
                    [0, 0, 0]
                };
                self.notice = match device::apply_pointer(profile.speed, acceleration) {
                    Ok(()) => "Ajustes aplicados no Windows.".into(),
                    Err(error) => error,
                };
            }
            if ui.button("Ler ajuste atual").clicked() {
                self.notice = match device::pointer() {
                    Ok((speed, acceleration)) => {
                        profile.speed = speed;
                        profile.acceleration = acceleration[2] != 0;
                        "Ajustes atuais carregados no perfil aberto.".into()
                    }
                    Err(error) => error.to_string(),
                };
            }
        });
        ui.separator();
        ui.heading("Rolagem");
        let lines = profile
            .wheel_lines
            .get_or_insert_with(|| device::wheel().unwrap_or(3));
        let mut page = *lines == u32::MAX;
        if ui.checkbox(&mut page, "Uma página por passo").changed() {
            *lines = if page { u32::MAX } else { 3 };
        }
        if !page {
            ui.add(
                egui::DragValue::new(lines)
                    .range(0..=500)
                    .prefix("Linhas por passo: "),
            );
        }
        ui.horizontal(|ui| {
            if ui.button("Aplicar rolagem no Windows").clicked() {
                self.notice = match device::apply_wheel(*lines) {
                    Ok(()) => "Rolagem aplicada no Windows.".into(),
                    Err(error) => error.to_string(),
                };
            }
            if ui.button("Ler rolagem atual").clicked() {
                self.notice = match device::wheel() {
                    Ok(value) => {
                        *lines = value;
                        "Rolagem atual carregada no perfil aberto.".into()
                    }
                    Err(error) => error.to_string(),
                };
            }
        });
        ui.separator();
        if ui
            .add_enabled(
                self.profiles.iter().all(|p| !p.name.trim().is_empty()),
                egui::Button::new("Salvar perfis"),
            )
            .clicked()
        {
            self.notice = self
                .save()
                .map(|()| "Perfis salvos neste computador.".into())
                .unwrap_or_else(|error| error.to_string());
        }
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
    }

    fn device_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Diagnóstico USB");
        ui.label(RichText::new("VID 30FA  /  PID 1340").color(MUTED));
        if ui
            .add_enabled(
                self.pending.is_none(),
                egui::Button::new("Atualizar leitura"),
            )
            .clicked()
        {
            self.scan(ui.ctx());
        }
        if self.pending.is_some() {
            ui.spinner();
        }
        if let Some(diagnostic) = &self.diagnostic {
            ui.label(format!(
                "{} interfaces HID identificadas",
                diagnostic.interfaces.len()
            ));
            match &diagnostic.report {
                Ok(Some(bytes)) => {
                    let hex = bytes
                        .iter()
                        .map(|byte| format!("{byte:02X}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    ui.label("Relatório HID 0x07");
                    ui.monospace(&hex);
                    if ui.button("Copiar relatório").clicked() {
                        ui.ctx().copy_text(hex);
                    }
                }
                Ok(None) => {
                    ui.label("Interface de configuração indisponível.");
                }
                Err(error) => {
                    ui.label(format!("Leitura indisponível. {error}"));
                }
            }
            ui.collapsing("Caminhos das interfaces", |ui| {
                for path in &diagnostic.interfaces {
                    ui.monospace(path);
                }
            });
        }
    }

    fn request_rate(&mut self, ctx: &egui::Context, requested: Option<u16>) {
        if self.rate_pending.is_some() || self.pending.is_some() || self.button_pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rate_pending = Some(rx);
        let ctx = ctx.clone();
        self.rate_status.clear();
        std::thread::spawn(move || {
            let _ = tx.send(device::polling_rate(requested));
            ctx.request_repaint();
        });
    }

    fn performance_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Taxa de relatório USB");
        ui.label(RichText::new("Configuração gravada no M355.").color(MUTED));
        let idle =
            self.rate_pending.is_none() && self.pending.is_none() && self.button_pending.is_none();
        ui.add_enabled_ui(idle, |ui| {
            ui.horizontal(|ui| {
                for &hz in device::RATES.iter().rev() {
                    ui.selectable_value(&mut self.rate_selected, hz, format!("{hz} Hz"));
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Ler do mouse").clicked() {
                    self.request_rate(ui.ctx(), None);
                }
                if ui
                    .button(RichText::new("Aplicar no mouse").color(ACCENT))
                    .clicked()
                {
                    self.request_rate(ui.ctx(), Some(self.rate_selected));
                }
            });
        });
        if self.rate_pending.is_some() {
            ui.spinner();
        }
        if !self.rate_status.is_empty() {
            ui.label(&self.rate_status);
        }
    }

    fn request_buttons(&mut self, ctx: &egui::Context, apply: bool) {
        let requested = if apply { self.button_mapping } else { None };
        let (tx, rx) = mpsc::channel();
        self.button_pending = Some(rx);
        self.button_status.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(device::buttons(requested));
            ctx.request_repaint();
        });
    }

    fn buttons_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Remapeamento de botões");
        if self.button_image.is_none()
            && let Ok(image) = image::load_from_memory_with_format(
                include_bytes!("../assets/m355-reference.jpg"),
                image::ImageFormat::Jpeg,
            )
        {
            let image = image.into_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            self.button_image = Some(ui.ctx().load_texture(
                "ilustração original do M355",
                egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                egui::TextureOptions::LINEAR,
            ));
        }
        let idle =
            self.pending.is_none() && self.rate_pending.is_none() && self.button_pending.is_none();
        ui.add_enabled_ui(idle, |ui| {
            ui.horizontal_top(|ui| {
                if let Some(texture) = &self.button_image {
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(400.0 / 1024.0, 212.0 / 768.0),
                        egui::pos2(606.0 / 1024.0, 528.0 / 768.0),
                    );
                    ui.add(
                        egui::Image::new((texture.id(), egui::vec2(132.0, 202.0)))
                            .uv(uv)
                            .alt_text("Vista superior do M355 com os nove botões numerados"),
                    );
                }
                ui.vertical(|ui| {
                    if let Some((_, draft)) = &mut self.button_mapping {
                        egui::Grid::new("m355-buttons")
                            .striped(true)
                            .spacing([18.0, 8.0])
                            .show(ui, |ui| {
                                for (index, code) in draft.iter_mut().enumerate() {
                                    ui.label(format!("Botão {}", index + 1));
                                    let current = device::BUTTON_ACTIONS
                                        .iter()
                                        .find(|action| action.0 == *code)
                                        .map(|action| action.1.to_owned())
                                        .unwrap_or_else(|| {
                                            format!("Ação existente (0x{code:02X})")
                                        });
                                    egui::ComboBox::from_id_salt(("button", index))
                                        .width((ui.available_width() - 70.0).clamp(134.0, 240.0))
                                        .selected_text(current)
                                        .show_ui(ui, |ui| {
                                            for &(value, name) in &device::BUTTON_ACTIONS {
                                                ui.selectable_value(code, value, name);
                                            }
                                        });
                                    ui.end_row();
                                }
                            });
                    }
                });
            });
            ui.horizontal(|ui| {
                if ui.button("Ler do mouse").clicked() {
                    self.request_buttons(ui.ctx(), false);
                }
                let changed = self
                    .button_mapping
                    .is_some_and(|(before, draft)| before != draft);
                if ui
                    .add_enabled(
                        changed,
                        egui::Button::new(RichText::new("Aplicar no mouse").color(ACCENT)),
                    )
                    .clicked()
                {
                    self.request_buttons(ui.ctx(), true);
                }
            });
        });
        if self.button_pending.is_some() {
            ui.spinner();
        }
        if !self.button_status.is_empty() {
            ui.label(&self.button_status);
        }
    }

    fn legacy_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Perfis do utilitário original");
        ui.label(
            RichText::new(
                "Consulta ao arquivo instalado. Os valores são códigos brutos do utilitário.",
            )
            .color(MUTED),
        );
        if ui.button("Recarregar arquivo").clicked() {
            self.legacy = read_legacy();
        }
        match &self.legacy {
            Ok(profiles) => {
                for (name, entries) in profiles {
                    ui.collapsing(name, |ui| {
                        egui::Grid::new(name).striped(true).show(ui, |ui| {
                            for (key, value) in entries {
                                ui.monospace(key);
                                ui.monospace(value);
                                ui.end_row();
                            }
                        });
                    });
                }
            }
            Err(error) => {
                ui.label(error);
            }
        }
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(diagnostic) => {
                    self.diagnostic = Some(diagnostic);
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.diagnostic = Some(Diagnostic {
                        interfaces: vec![],
                        report: Err("A leitura foi interrompida.".into()),
                    });
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(receiver) = &self.rate_pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.rate_pending = None;
                    self.rate_status = match result {
                        Ok(hz) => {
                            self.rate_selected = hz;
                            format!("Configuração lida do mouse: {hz} Hz.")
                        }
                        Err(error) => error,
                    };
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rate_pending = None;
                    self.rate_status = "A operação USB foi interrompida.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(receiver) = &self.button_pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.button_pending = None;
                    self.button_status = match result {
                        Ok(mapping) => {
                            self.button_mapping = Some((mapping, mapping));
                            "Mapeamento confirmado no mouse.".into()
                        }
                        Err(error) => error,
                    };
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.button_pending = None;
                    self.button_status = "A operação USB foi interrompida.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        egui::SidePanel::left("navigation")
            .exact_width(196.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(23, 31, 43))
                    .inner_margin(20),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("M355 Studio")
                        .size(24.0)
                        .strong()
                        .color(ACCENT),
                );
                let connected = self
                    .diagnostic
                    .as_ref()
                    .is_some_and(|d| !d.interfaces.is_empty());
                ui.label(
                    RichText::new(if connected {
                        "●  M355 detectado"
                    } else if self.pending.is_some() {
                        "●  Procurando M355"
                    } else {
                        "○  M355 indisponível"
                    })
                    .color(MUTED),
                );
                ui.add_space(20.0);
                ui.selectable_value(&mut self.page, Page::Pointer, "Ponteiro e perfis");
                ui.selectable_value(&mut self.page, Page::Buttons, "Botões");
                ui.selectable_value(&mut self.page, Page::Performance, "Desempenho");
                ui.selectable_value(&mut self.page, Page::Device, "Diagnóstico USB");
                ui.selectable_value(&mut self.page, Page::Legacy, "Perfis originais");
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(16, 21, 30))
                    .inner_margin(28),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                    Page::Pointer => self.pointer_page(ui),
                    Page::Device => self.device_page(ui),
                    Page::Performance => self.performance_page(ui),
                    Page::Buttons => self.buttons_page(ui),
                    Page::Legacy => self.legacy_page(ui),
                });
            });
    }
}

fn main() -> eframe::Result {
    if std::env::args().any(|arg| arg == "--diagnostico") {
        let lines = match device::interfaces() {
            Ok(paths) => {
                let mut lines = vec![
                    format!("Interfaces M355: {}", paths.len()),
                    format!("Ponteiro: {:?}", device::pointer()),
                    format!("Rolagem: {:?}", device::wheel()),
                    format!("Taxa USB: {:?}", device::polling_rate(None)),
                    format!("Botões: {:?}", device::buttons(None)),
                ];
                for path in paths {
                    if path
                        .to_ascii_lowercase()
                        .contains(device::FEATURE_COLLECTION)
                    {
                        lines.push(format!("HID 07: {:?}", device::read_feature(&path)));
                    }
                    lines.push(path);
                }
                lines
            }
            Err(error) => vec![error.to_string()],
        };
        let _ = std::fs::write("m355-diagnostico.txt", lines.join("\n"));
        return Ok(());
    }
    let studio = std::env::args().any(|arg| arg == "--studio");
    let original = std::env::args().any(|arg| arg == "--original");
    let mut viewport = if studio {
        egui::ViewportBuilder::default()
            .with_inner_size([880., 545.])
            .with_min_inner_size([650., 430.])
    } else if original {
        egui::ViewportBuilder::default()
            .with_inner_size([1024., 733.])
            .with_resizable(false)
            .with_decorations(false)
    } else {
        egui::ViewportBuilder::default()
            .with_inner_size([1120., 650.])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_decorations(false)
    };
    if let Ok(icon) =
        image::load_from_memory_with_format(include_bytes!("../m355.ico"), image::ImageFormat::Ico)
    {
        let icon = icon.into_rgba8();
        let (width, height) = icon.dimensions();
        viewport = viewport.with_icon(egui::IconData {
            width,
            height,
            rgba: icon.into_raw(),
        });
    }
    eframe::run_native(
        if original {
            "M355 gaming mouse — Rust"
        } else {
            "M355 Studio"
        },
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            if studio {
                Ok(Box::new(Studio::new(&cc.egui_ctx)))
            } else if original {
                Ok(Box::new(original::Panel::new(&cc.egui_ctx)))
            } else {
                Ok(Box::new(original::modern::Modern::new(&cc.egui_ctx)))
            }
        }),
    )
}
