#[path = "modern.rs"]
pub mod modern;

/* Rust | original.rs | eframe | Windows */
use crate::device;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, TextureHandle, Vec2};
use std::sync::mpsc;

type BoxOnSkin = [f32; 4];
const SIZE: Vec2 = Vec2::new(1024.0, 733.0);
const BUTTONS: [BoxOnSkin; 9] = [
    [185., 234., 183., 40.],
    [185., 309., 183., 40.],
    [185., 383., 183., 40.],
    [185., 458., 183., 40.],
    [656., 234., 183., 40.],
    [656., 309., 183., 40.],
    [656., 383., 183., 40.],
    [656., 458., 183., 40.],
    [656., 530., 183., 40.],
];
const MARKERS: [BoxOnSkin; 9] = [
    [453., 252., 25., 28.],
    [541., 251., 28., 28.],
    [504., 269., 28., 28.],
    [436., 326., 27., 27.],
    [439., 371., 29., 29.],
    [507., 309., 25., 24.],
    [509., 341., 27., 27.],
    [566., 326., 27., 27.],
    [406., 367., 25., 29.],
];
const TABS: [BoxOnSkin; 3] = [
    [33., 66., 140., 48.],
    [203., 66., 140., 48.],
    [688., 66., 140., 48.],
];
const LABELS: [(u8, &str); 9] = [
    (33, "Left Button"),
    (34, "Mid Button"),
    (35, "Right Button"),
    (36, "Backward"),
    (37, "Forward"),
    (44, "DPI+"),
    (39, "DPI-"),
    (43, "Show Desktop"),
    (41, "Fire"),
];

const SKINS: [[&[u8]; 3]; 3] = [
    [
        include_bytes!("../assets/main_normal.jpg"),
        include_bytes!("../assets/main_over.jpg"),
        include_bytes!("../assets/main_down.jpg"),
    ],
    [
        include_bytes!("../assets/mac_normal.jpg"),
        include_bytes!("../assets/mac_over.jpg"),
        include_bytes!("../assets/mac_down.jpg"),
    ],
    [
        include_bytes!("../assets/advanced_normal.jpg"),
        include_bytes!("../assets/advanced_over.jpg"),
        include_bytes!("../assets/advanced_down.jpg"),
    ],
];

pub struct Panel {
    skins: [[TextureHandle; 3]; 3],
    page: usize,
    loaded: Option<Settings>,
    draft: Settings,
    profile: usize,
    drafts: [Option<Settings>; 3],
    repeat: usize,
    repeat_count: String,
    macros: Vec<LocalMacro>,
    macro_selected: usize,
    recording_since: Option<std::time::Instant>,
    macro_name: String,
    pending: Option<mpsc::Receiver<Result<Settings, String>>>,
    status: String,
}
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Settings {
    buttons: [u8; 9],
    rate: u16,
    pointer: i32,
    acceleration: bool,
    wheel: u32,
    fire_ms: u16,
    dpi: device::Dpi,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            buttons: [33, 35, 34, 37, 36, 44, 39, 43, 41],
            rate: 500,
            pointer: 10,
            acceleration: true,
            wheel: 3,
            fire_ms: 48,
            dpi: device::Dpi::default(),
        }
    }
}

const ORIGINAL_MACROS: [&str; 7] = [
    "Mirror",
    "Run",
    "Map",
    "Snipe hotkey",
    "Rescue",
    "Knife",
    "Grenade",
];

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct LocalMacro {
    name: String,
    events: Vec<String>,
    repeat: usize,
    repeat_count: String,
}

fn macro_path() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("M355Studio")
            .join("macros.json"),
    )
}

fn load_macros() -> Vec<LocalMacro> {
    macro_path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save_macros(macros: &[LocalMacro]) -> Result<(), Box<dyn std::error::Error>> {
    let path = macro_path().ok_or("LOCALAPPDATA unavailable")?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&temporary, serde_json::to_vec_pretty(macros)?)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

struct Layout {
    origin: Pos2,
    scale: f32,
}
impl Layout {
    fn rect(&self, [x, y, w, h]: BoxOnSkin) -> Rect {
        Rect::from_min_size(
            self.origin + Vec2::new(x, y) * self.scale,
            Vec2::new(w, h) * self.scale,
        )
    }
    fn text(
        &self,
        ui: &egui::Ui,
        xy: [f32; 2],
        align: Align2,
        value: impl ToString,
        size: f32,
        color: Color32,
    ) {
        ui.painter().text(
            self.rect([xy[0], xy[1], 0., 0.]).min,
            align,
            value,
            FontId::proportional(size * self.scale),
            color,
        );
    }
    fn control(
        &self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash,
        bounds: BoxOnSkin,
    ) -> egui::Response {
        ui.interact(self.rect(bounds), ui.id().with(id), Sense::click())
    }
    fn patch(&self, ui: &egui::Ui, texture: &TextureHandle, bounds: BoxOnSkin) {
        let [x, y, w, h] = bounds;
        let uv = Rect::from_min_max(
            egui::pos2(x / SIZE.x, y / SIZE.y),
            egui::pos2((x + w) / SIZE.x, (y + h) / SIZE.y),
        );
        ui.painter()
            .image(texture.id(), self.rect(bounds), uv, Color32::WHITE);
    }
}

impl Panel {
    pub fn new(ctx: &egui::Context) -> Self {
        let skins = std::array::from_fn(|page| {
            std::array::from_fn(|state| {
                let image = image::load_from_memory_with_format(
                    SKINS[page][state],
                    image::ImageFormat::Jpeg,
                )
                .expect("bundled M355 skin")
                .into_rgba8();
                ctx.load_texture(
                    format!("m355-{page}-{state}"),
                    egui::ColorImage::from_rgba_unmultiplied(
                        [image.width() as usize, image.height() as usize],
                        image.as_raw(),
                    ),
                    egui::TextureOptions::LINEAR,
                )
            })
        });
        let mut panel = Self {
            skins,
            page: 0,
            loaded: None,
            draft: Settings::default(),
            profile: 0,
            drafts: [None; 3],
            repeat: 0,
            repeat_count: "1".into(),
            macros: load_macros(),
            macro_selected: 0,
            recording_since: None,
            macro_name: String::new(),
            pending: None,
            status: String::new(),
        };
        panel.read_or_apply(ctx, false);
        panel
    }

    fn read_or_apply(&mut self, ctx: &egui::Context, apply: bool) {
        if self.pending.is_some() {
            return;
        }
        let draft = self.draft;
        let previous = self.loaded;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                if apply {
                    let previous = previous.ok_or("Read the mouse before applying settings.")?;
                    if draft.buttons != previous.buttons {
                        device::buttons(Some((previous.buttons, draft.buttons)))?;
                    }
                    if draft.fire_ms != previous.fire_ms || draft.dpi != previous.dpi {
                        device::advanced_values(Some((draft.fire_ms, draft.dpi)))?;
                    }
                    if draft.rate != previous.rate {
                        device::polling_rate(Some(draft.rate))?;
                    }
                    if draft.pointer != previous.pointer
                        || draft.acceleration != previous.acceleration
                    {
                        let (_, mut acceler) = device::pointer().map_err(|e| e.to_string())?;
                        if draft.acceleration != previous.acceleration {
                            acceler = if draft.acceleration {
                                [6, 10, 1]
                            } else {
                                [0, 0, 0]
                            };
                        }
                        device::apply_pointer(draft.pointer, acceler)?;
                    }
                    if draft.wheel != previous.wheel {
                        device::apply_wheel(draft.wheel).map_err(|e| e.to_string())?;
                    }
                }
                let (fire_ms, dpi) = device::advanced_values(None)?;
                let (pointer, acceleration) = device::pointer().map_err(|e| e.to_string())?;
                Ok(Settings {
                    fire_ms,
                    dpi,
                    buttons: device::buttons(None)?,
                    rate: device::polling_rate(None)?,
                    pointer,
                    acceleration: acceleration[2] != 0,
                    wheel: device::wheel().map_err(|e| e.to_string())?,
                })
            })();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui, view: &Layout) {
        for (index, bounds) in BUTTONS.into_iter().enumerate() {
            let marker = view.control(ui, ("marker", index), MARKERS[index]);
            let line = view.control(ui, ("line", index), bounds);
            let hovered = line.hovered() || marker.hovered();
            if hovered {
                view.patch(ui, &self.skins[0][1], bounds);
            }
            let code = self.draft.buttons[index];
            let label = LABELS
                .iter()
                .find(|&&(key, _)| key == code)
                .map(|&(_, name)| name.to_owned())
                .unwrap_or_else(|| format!("0x{code:02X}"));
            let [x, y, _, h] = bounds;
            view.text(
                ui,
                [x + 47., y + h / 2.],
                Align2::LEFT_CENTER,
                label,
                13.,
                if hovered {
                    Color32::CYAN
                } else {
                    Color32::WHITE
                },
            );
            let menu = egui::Popup::from_toggle_button_response(&line)
                .layout(egui::Layout::top_down_justified(egui::Align::Center))
                .width(174. * view.scale)
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_gray(22))
                        .inner_margin(0),
                );
            if marker.clicked() {
                egui::Popup::toggle_id(ui.ctx(), menu.get_id());
            }
            menu.show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                ui.spacing_mut().interact_size.y = 24. * view.scale;
                ui.style_mut().visuals.selection.bg_fill = Color32::from_rgb(122, 39, 40);
                ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::from_gray(22);
                ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
                    Color32::from_rgb(122, 39, 40);
                for &(code, label) in &LABELS[..5] {
                    if ui
                        .selectable_label(self.draft.buttons[index] == code, label)
                        .clicked()
                    {
                        self.draft.buttons[index] = code;
                        ui.close();
                    }
                }
                ui.add_enabled(false, egui::Button::new("DPI Loop"));
                ui.menu_button("Extend", |ui| {
                    for &(code, label) in &LABELS[5..] {
                        if ui.button(label).clicked() {
                            self.draft.buttons[index] = code;
                            ui.close();
                        }
                    }
                    ui.add_enabled(false, egui::Button::new("Double click"));
                    ui.add_enabled(false, egui::Button::new("LED Loop"));
                    ui.add_enabled(false, egui::Button::new("FN function"));
                });
                for (name, items) in [
                    (
                        "Media",
                        &[
                            "Browser",
                            "Player",
                            "Mail",
                            "Vol+",
                            "Vol-",
                            "Previous",
                            "Next",
                            "Mute",
                            "Play/Pause",
                            "Calculator",
                        ][..],
                    ),
                    ("Macro", &["Select macro"][..]),
                    (
                        "ShortCut",
                        &[
                            "Copy",
                            "Paste",
                            "My Computer",
                            "Undo",
                            "Lock PC",
                            "Close Window",
                            "Select ALL",
                            "Find",
                        ][..],
                    ),
                    (
                        "Mode",
                        &["Game I", "Game II", "Game III", "Media", "Mode Loop"][..],
                    ),
                    ("PUBG", &["PUBG configuration"][..]),
                    ("Convert K1 to a macro", &["Select macro"][..]),
                ] {
                    ui.menu_button(name, |ui| {
                        for label in items {
                            ui.add_enabled(false, egui::Button::new(*label));
                        }
                    });
                }
            });
        }
    }

    fn advanced(&mut self, ui: &mut egui::Ui, view: &Layout) {
        let white = Color32::WHITE;
        for (name, y) in [
            ("Pointer precision", 234.),
            ("Wheel speed", 353.),
            ("Fire speed", 468.),
        ] {
            view.text(ui, [113., y], Align2::LEFT_CENTER, name, 13., white);
        }
        view.text(
            ui,
            [598., 223.],
            Align2::LEFT_CENTER,
            "USB report",
            13.,
            white,
        );
        for (index, hz) in [125, 250, 500, 1000].into_iter().enumerate() {
            let x = 598. + 90.4 * index as f32;
            let area = [x, 241., 50., 34.];
            if view.control(ui, ("rate", index), area).clicked() {
                self.draft.rate = hz;
            }
            if self.draft.rate == hz {
                view.patch(ui, &self.skins[2][2], [x - 1., 244., 52., 28.]);
            }
        }
        for (name, y, value) in [
            ("pointer", 251., (self.draft.pointer + 1) / 2),
            ("wheel", 369., self.draft.wheel.min(10) as i32),
        ] {
            view.text(
                ui,
                [430., y - 16.],
                Align2::CENTER_CENTER,
                value,
                14.,
                white,
            );
            for index in 0..10 {
                let bounds = [112. + 30.1 * index as f32, y, 21., 10.];
                if view.control(ui, (name, index), bounds).clicked() {
                    if name == "pointer" {
                        self.draft.pointer = (index + 1) * 2;
                    } else {
                        self.draft.wheel = (index + 1) as u32;
                    }
                }
                if index < value {
                    view.patch(ui, &self.skins[2][2], bounds);
                }
            }
        }
        view.text(
            ui,
            [430., 468.],
            Align2::CENTER_CENTER,
            format!("{}ms", self.draft.fire_ms),
            13.,
            white,
        );
        for index in 0..4 {
            let x = 618. + 94. * index as f32;
            let flag = 1 << index;
            let enabled = self.draft.dpi.enabled & flag != 0;
            let check = [x - 10., 330., 20., 20.];
            if view.control(ui, ("dpi-en", index), check).clicked() {
                let mask = self.draft.dpi.enabled ^ flag;
                if mask != 0 {
                    self.draft.dpi.enabled = mask;
                    if mask & (1 << self.draft.dpi.active.min(3)) == 0 || self.draft.dpi.active >= 4
                    {
                        self.draft.dpi.active = mask.trailing_zeros() as u8;
                    }
                }
            }
            if self.draft.dpi.enabled & flag != 0 {
                view.patch(ui, &self.skins[2][2], check);
            }
            let radio = [x - 12., 374., 24., 24.];
            if view
                .control(ui, ("dpi-stage", index), [x - 24., 371., 48., 63.])
                .clicked()
                && enabled
            {
                self.draft.dpi.active = index as u8;
            }
            let selected = self.draft.dpi.active as usize == index;
            if selected {
                view.patch(ui, &self.skins[2][2], radio);
            }
            let code = self.draft.dpi.codes[index];
            let dpi = device::DPI_STEPS
                .iter()
                .find(|&&(key, _)| key == code)
                .map(|&(_, dpi)| dpi.to_string())
                .unwrap_or_else(|| format!("0x{code:02X}"));
            view.text(
                ui,
                [x, 419.],
                Align2::CENTER_CENTER,
                dpi,
                13.,
                if selected {
                    Color32::LIGHT_BLUE
                } else {
                    Color32::GRAY
                },
            );
        }
        let fire_area = view.rect([113., 478., 290., 21.]);
        let fire_response = ui.interact(
            fire_area,
            ui.id().with("fire-speed"),
            Sense::click_and_drag(),
        );
        if (fire_response.clicked() || fire_response.dragged())
            && let Some(pos) = fire_response.interact_pointer_pos()
        {
            let step = (((pos.x - fire_area.left()) / fire_area.width()).clamp(0., 1.) * 36.)
                .round() as u16
                + 1;
            self.draft.fire_ms = step * 8;
        }
        view.patch(
            ui,
            &self.skins[2][2],
            [
                112.,
                484.,
                291. * (f32::from(self.draft.fire_ms) / 300.).clamp(0., 1.),
                9.,
            ],
        );
        const LEFT: f32 = 614.;
        const RIGHT: f32 = 919.;
        let track = view.rect([603., 447., 323., 32.]);
        let slider = ui.interact(track, ui.id().with("dpi-slider"), Sense::click_and_drag());
        let last = device::DPI_STEPS.len() - 1;
        if let Some(code) = self.draft.dpi.codes.get_mut(self.draft.dpi.active as usize) {
            if (slider.is_pointer_button_down_on() || slider.dragged() || slider.clicked())
                && let Some(pointer) = slider.interact_pointer_pos()
            {
                let left = view.rect([LEFT, 0., 0., 0.]).min.x;
                let span = (RIGHT - LEFT) * view.scale;
                let step =
                    (((pointer.x - left) / span).clamp(0., 1.) * last as f32).round() as usize;
                *code = device::DPI_STEPS[step].0;
            }
            let step = device::DPI_STEPS
                .iter()
                .position(|&(value, _)| value == *code)
                .unwrap_or(0);
            let x = LEFT + (RIGHT - LEFT) * step as f32 / last as f32;
            view.patch(ui, &self.skins[2][2], [603., 459., x - 603., 9.]);
            ui.painter().circle_filled(
                view.rect([x, 464., 0., 0.]).min,
                7. * view.scale,
                Color32::from_gray(24),
            );
            ui.painter().circle_stroke(
                view.rect([x, 464., 0., 0.]).min,
                7. * view.scale,
                egui::Stroke::new(2. * view.scale, Color32::from_rgb(207, 47, 66)),
            );
        }
    }

    fn macros(&mut self, ui: &mut egui::Ui, view: &Layout) {
        for (value, x, y) in [
            ("Macro", 36., 169.),
            ("Key list", 280., 169.),
            (
                if self.recording_since.is_some() {
                    "Stop"
                } else {
                    "Record"
                },
                117.,
                555.,
            ),
            ("Insert", 363., 555.),
            ("PUBG", 845., 337.),
        ] {
            view.text(ui, [x, y], Align2::LEFT_CENTER, value, 13., Color32::WHITE);
        }
        let list = view.rect([39., 189., 200., 331.]);
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            ui.set_clip_rect(list);
            egui::ScrollArea::vertical()
                .id_salt("macro-list")
                .max_height(list.height())
                .show(ui, |ui| {
                    if ui
                        .selectable_label(self.macro_selected == 0, "▱  PUBG")
                        .clicked()
                    {
                        self.recording_since = None;
                        self.macro_selected = 0;
                    }
                    for (i, name) in ORIGINAL_MACROS.iter().enumerate() {
                        if ui
                            .selectable_label(
                                self.macro_selected == i + 1,
                                format!("    ↳  {name}"),
                            )
                            .clicked()
                        {
                            self.recording_since = None;
                            self.macro_selected = i + 1;
                            self.status = "This original preset is not decoded yet.".into();
                        }
                    }
                    for (i, item) in self.macros.iter().enumerate() {
                        let index = ORIGINAL_MACROS.len() + 1 + i;
                        if ui
                            .selectable_label(
                                self.macro_selected == index,
                                format!("    ↳  {}", item.name),
                            )
                            .clicked()
                        {
                            self.recording_since = None;
                            self.macro_selected = index;
                            self.repeat = item.repeat;
                            self.repeat_count = item.repeat_count.clone();
                            self.status.clear();
                        }
                    }
                });
        });
        let selected = self.macro_selected.checked_sub(ORIGINAL_MACROS.len() + 1);
        if let Some(item) = selected.and_then(|index| self.macros.get_mut(index)) {
            if let Some(last) = self.recording_since {
                if !ui.input(|input| input.focused) {
                    self.recording_since = None;
                } else {
                    let mut time = last;
                    ui.input(|input| {
                        for event in &input.events {
                            if let egui::Event::Key {
                                key,
                                pressed,
                                repeat: false,
                                ..
                            } = event
                                && item.events.len() < 4096
                            {
                                let now = std::time::Instant::now();
                                let delay = now.duration_since(time).as_millis();
                                if delay > 0 {
                                    item.events.push(format!("Delay  {delay} ms"));
                                }
                                item.events.push(format!(
                                    "{key:?}  {}",
                                    if *pressed { "Down" } else { "Up" }
                                ));
                                time = now;
                            }
                        }
                    });
                    self.recording_since = Some(time);
                }
            }
            let list = view.rect([281., 189., 199., 331.]);
            ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                ui.set_clip_rect(list);
                egui::ScrollArea::vertical()
                    .id_salt("macro-events")
                    .max_height(list.height())
                    .stick_to_bottom(self.recording_since.is_some())
                    .show(ui, |ui| {
                        for event in &item.events {
                            ui.label(egui::RichText::new(event).color(Color32::WHITE));
                        }
                    });
            });
        }
        for (index, label) in ["Run Until release", "Run Until Click", "Repeat On"]
            .into_iter()
            .enumerate()
        {
            let y = [196., 236., 272.][index];
            if view
                .control(ui, ("repeat", index), [750., y - 10., 150., 21.])
                .clicked()
            {
                self.repeat = index;
            }
            if self.repeat == index && selected.is_some() {
                ui.painter().circle_filled(
                    view.rect([762., y, 0., 0.]).min,
                    5. * view.scale,
                    Color32::WHITE,
                );
            }
            view.text(
                ui,
                [778., y],
                Align2::LEFT_CENTER,
                label,
                13.,
                Color32::WHITE,
            );
        }
        ui.put(
            view.rect([905., 262., 69., 20.]),
            egui::TextEdit::singleline(&mut self.repeat_count)
                .frame(false)
                .char_limit(3),
        );
        if let Some(item) = selected.and_then(|index| self.macros.get_mut(index)) {
            item.repeat = self.repeat;
            item.repeat_count = self.repeat_count.clone();
        }
        if view.control(ui, "record", [35., 539., 205., 34.]).clicked() {
            let index = selected.unwrap_or_else(|| {
                self.macros.push(LocalMacro {
                    name: format!("Macro {}", self.macros.len() + 1),
                    repeat: self.repeat,
                    repeat_count: self.repeat_count.clone(),
                    events: Vec::new(),
                });
                self.macros.len() - 1
            });
            self.macro_selected = ORIGINAL_MACROS.len() + 1 + index;
            if self.recording_since.take().is_none() {
                self.recording_since = Some(std::time::Instant::now());
                self.status = "Recording keyboard in this window…".into();
            } else {
                self.store_macros();
            }
        }
        let insert = view.control(ui, "insert", [278., 539., 205., 34.]);
        egui::Popup::from_toggle_button_response(&insert).show(|ui| {
            ui.text_edit_singleline(&mut self.macro_name);
            if ui.button("New macro").clicked() {
                self.macros.push(LocalMacro {
                    name: if self.macro_name.trim().is_empty() {
                        format!("Macro {}", self.macros.len() + 1)
                    } else {
                        std::mem::take(&mut self.macro_name)
                    },
                    repeat: 0,
                    repeat_count: "1".into(),
                    events: Vec::new(),
                });
                self.macro_selected = ORIGINAL_MACROS.len() + self.macros.len();
                self.repeat = 0;
                self.repeat_count = "1".into();
                self.store_macros();
                ui.close();
            }
            let mut changed = false;
            if let Some(item) = selected.and_then(|index| self.macros.get_mut(index)) {
                if ui.button("Insert 50 ms delay").clicked() {
                    item.events.push("Delay  50 ms".into());
                    changed = true;
                }
                if ui.button("Remove last event").clicked() {
                    changed = item.events.pop().is_some();
                }
            }
            if changed {
                self.store_macros();
                ui.close();
            }
        });
    }

    fn store_macros(&mut self) {
        self.status = match save_macros(&self.macros) {
            Ok(()) => "Macro saved on this PC.".into(),
            Err(error) => error.to_string(),
        };
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(Ok(settings)) => {
                    self.loaded = Some(settings);
                    self.draft = settings;
                    self.pending = None;
                    self.status.clear();
                }
                Ok(Err(error)) => {
                    self.status = error;
                    self.loaded = None;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.status = "USB operation interrupted.".into();
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::BLACK))
            .show(ctx, |ui| {
                let available = ui.available_rect_before_wrap();
                let scale = (available.width() / SIZE.x).min(available.height() / SIZE.y);
                let view = Layout {
                    origin: available.center() - SIZE * scale / 2.,
                    scale,
                };
                view.patch(ui, &self.skins[self.page][0], [0., 0., 1024., 733.]);
                for (index, label) in ["Base Setting", "Macro", "Advanced Setting"]
                    .into_iter()
                    .enumerate()
                {
                    let area = TABS[index];
                    let tab = view.control(ui, ("tab", index), area);
                    if tab.is_pointer_button_down_on() || self.page == index {
                        view.patch(ui, &self.skins[self.page][2], area);
                    } else if tab.hovered() {
                        view.patch(ui, &self.skins[self.page][1], area);
                    }
                    view.text(
                        ui,
                        [area[0] + 70., area[1] + 24.],
                        Align2::CENTER_CENTER,
                        label,
                        14.,
                        Color32::WHITE,
                    );
                    if tab.clicked() {
                        if self.recording_since.take().is_some() {
                            self.store_macros();
                        }
                        self.page = index;
                    }
                }
                if view.control(ui, "min", [941., 9., 30., 24.]).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                if view.control(ui, "close", [979., 5., 33., 31.]).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let header = ui.interact(
                    view.rect([0., 0., 933., 60.]),
                    ui.id().with("drag"),
                    Sense::drag(),
                );
                if header.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                view.patch(ui, &self.skins[self.page][2], [914., 145., 65., 22.]);
                match self.page {
                    0 => self.actions(ui, &view),
                    1 => self.macros(ui, &view),
                    _ => self.advanced(ui, &view),
                }
                for (index, x) in [24., 135., 250.].into_iter().enumerate() {
                    let area = [x, 620., 67., 74.];
                    let button = view.control(ui, ("profile", index), area);
                    if self.profile == index {
                        view.patch(ui, &self.skins[self.page][2], area);
                    } else if button.hovered() {
                        view.patch(ui, &self.skins[self.page][1], area);
                    }
                    if button.clicked() && self.pending.is_none() {
                        self.drafts[self.profile] = Some(self.draft);
                        self.profile = index;
                        if let Some(draft) = self.drafts[index].or(self.loaded) {
                            self.draft = draft;
                        }
                    }
                    view.text(
                        ui,
                        [x + 34., 708.],
                        Align2::CENTER_CENTER,
                        ["Game I", "Game II", "Game III"][index],
                        12.,
                        Color32::WHITE,
                    );
                }
                for (label, area, y) in [
                    ("Import", [444., 647., 40., 47.], 710.),
                    ("Export", [497., 647., 40., 47.], 710.),
                    ("Reset", [546., 647., 40., 47.], 710.),
                    ("Apply", [700., 647., 140., 44.], 670.),
                    ("Cancel", [852., 647., 140., 44.], 670.),
                ] {
                    let button = view.control(ui, label, area);
                    if button.is_pointer_button_down_on() {
                        view.patch(ui, &self.skins[self.page][2], area);
                    } else if button.hovered() {
                        view.patch(ui, &self.skins[self.page][1], area);
                    }
                    view.text(
                        ui,
                        [area[0] + area[2] / 2., y],
                        Align2::CENTER_CENTER,
                        label,
                        13.,
                        Color32::WHITE,
                    );
                    if button.clicked() && self.pending.is_none() {
                        match label {
                            "Apply" if self.page == 1 => {
                                self.recording_since = None;
                                self.store_macros();
                            }
                            "Apply" => self.read_or_apply(ctx, self.loaded.is_some()),
                            "Cancel" => {
                                if let Some(value) = self.loaded {
                                    self.draft = value;
                                }
                                self.status.clear();
                            }
                            "Reset" => self.draft = Settings::default(),
                            _ => {
                                self.status =
                                    "Original profile files are not supported yet.".into();
                            }
                        }
                    }
                }
                if self.pending.is_some() || !self.status.is_empty() {
                    view.text(
                        ui,
                        [511., 725.],
                        Align2::CENTER_CENTER,
                        if self.pending.is_some() {
                            "USB…"
                        } else {
                            &self.status
                        },
                        13.,
                        Color32::LIGHT_GRAY,
                    );
                }
            });
    }
}
