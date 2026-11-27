/* Rust | modern.rs | eframe | Windows */
use super::{LocalMacro, Panel, Settings};
use crate::device;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, LayerId, Margin, Order, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind,
    Vec2,
};
use std::{sync::mpsc, time::Instant};

// Neutral graphite + Liquid Glass ramp
const BG_CANVAS: Color32 = Color32::from_rgb(14, 15, 18);
const BG_TITLE: Color32 = Color32::from_rgb(16, 17, 21);
const BG_SIDEBAR: Color32 = Color32::from_rgba_premultiplied(16, 17, 22, 232);
const BG_CARD: Color32 = Color32::from_rgba_premultiplied(9, 10, 14, 148);
const BG_CONTROL: Color32 = Color32::from_rgba_premultiplied(17, 18, 23, 176);
const BG_CONTROL_HOVER: Color32 = Color32::from_rgba_premultiplied(33, 36, 46, 210);
const BORDER_SUBTLE: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);
const BORDER_CONTROL: Color32 = Color32::from_rgba_premultiplied(38, 38, 38, 38);
const TRACK_BG: Color32 = Color32::from_rgba_premultiplied(44, 48, 59, 210);

// Text roles (primary, secondary, muted)
const TEXT_PRIMARY: Color32 = Color32::from_rgb(242, 243, 245);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(186, 190, 200);
const TEXT_MUTED: Color32 = Color32::from_rgb(144, 148, 160);

// Single crimson accent ramp
const RED: Color32 = Color32::from_rgb(224, 34, 54);
const RED_LINE: Color32 = Color32::from_rgb(176, 28, 44);
const RED_FILL: Color32 = Color32::from_rgb(138, 22, 36);
const RED_FILL_HOVER: Color32 = Color32::from_rgb(168, 28, 44);
const RED_BORDER: Color32 = Color32::from_rgb(212, 46, 65);
const RED_BTN: Color32 = Color32::from_rgb(192, 25, 42);
const RED_BTN_HOVER: Color32 = Color32::from_rgb(224, 38, 57);
const RED_BTN_ACTIVE: Color32 = Color32::from_rgb(152, 18, 33);

fn font_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn font_cyber(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("cyber".into()))
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

fn hash11(mut x: f32) -> f32 {
    x = (x * 0.1031).fract();
    x *= x + 33.33;
    x *= x + x;
    x.fract()
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Lang {
    PtBr,
    En,
    Zh,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct AppPrefs {
    lang: Lang,
    welcomed: bool,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            lang: Lang::PtBr,
            welcomed: false,
        }
    }
}

fn prefs_path() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("M355Studio")
            .join("prefs.json"),
    )
}

fn load_prefs() -> AppPrefs {
    prefs_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<AppPrefs>(&b).ok())
        .unwrap_or_default()
}

fn save_prefs(prefs: &AppPrefs) {
    let Some(path) = prefs_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    if let Ok(json) = serde_json::to_vec_pretty(prefs)
        && std::fs::write(&tmp, json).is_ok()
    {
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

fn tr(lang: Lang, pt: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    match lang {
        Lang::PtBr => pt,
        Lang::En => en,
        Lang::Zh => zh,
    }
}

fn action_label(lang: Lang, code: u8) -> String {
    match code {
        33 => tr(lang, "Clique esquerdo", "Left click", "左键").into(),
        34 => tr(lang, "Clique central", "Middle click", "中键").into(),
        35 => tr(lang, "Clique direito", "Right click", "右键").into(),
        36 => tr(lang, "Voltar", "Backward", "后退").into(),
        37 => tr(lang, "Avançar", "Forward", "前进").into(),
        44 => "DPI +".into(),
        39 => "DPI −".into(),
        43 => tr(lang, "Mostrar área de trabalho", "Show desktop", "显示桌面").into(),
        41 => tr(lang, "Disparo", "Fire", "火力键").into(),
        _ => format!("0x{code:02X}"),
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let regular = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").ok();
    let semibold = std::fs::read(r"C:\Windows\Fonts\seguisb.ttf").ok();
    let bold = std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf").ok();
    let cjk_reg = std::fs::read(r"C:\Windows\Fonts\msyh.ttc").ok();
    let cjk_bold = std::fs::read(r"C:\Windows\Fonts\msyhbd.ttc").ok();

    if let Some(bytes) = regular {
        fonts
            .font_data
            .insert("segoe_regular".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_regular".into());
    }

    if let Some(bytes) = cjk_reg {
        fonts
            .font_data
            .insert("yahei_regular".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("yahei_regular".into());
    }

    let mut sb_family = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = semibold {
        fonts
            .font_data
            .insert("segoe_semibold".into(), FontData::from_owned(bytes).into());
        sb_family.insert(0, "segoe_semibold".into());
    }
    if let Some(bytes) = cjk_bold {
        fonts
            .font_data
            .insert("yahei_bold".into(), FontData::from_owned(bytes).into());
        sb_family.push("yahei_bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), sb_family);

    let mut bold_family = fonts
        .families
        .get(&FontFamily::Name("semibold".into()))
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = bold {
        fonts
            .font_data
            .insert("segoe_bold".into(), FontData::from_owned(bytes).into());
        bold_family.insert(0, "segoe_bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_family);

    let mut cyber_family = fonts
        .families
        .get(&FontFamily::Name("bold".into()))
        .cloned()
        .unwrap_or_default();
    fonts.font_data.insert(
        "chakra_petch_bold".into(),
        FontData::from_static(include_bytes!("../assets/ChakraPetch-Bold.ttf")).into(),
    );
    cyber_family.insert(0, "chakra_petch_bold".into());
    fonts
        .families
        .insert(FontFamily::Name("cyber".into()), cyber_family);

    ctx.set_fonts(fonts);
}

struct ArcBurst {
    origin: Pos2,
    born: f64,
    seed: f32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct SavedProfile {
    name: String,
    settings: Settings,
    #[serde(default)]
    button_overrides: [Option<String>; 9],
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum ProfileImport {
    Single(SavedProfile),
    List(Vec<SavedProfile>),
}

fn profiles_path() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("M355Studio")
            .join("perfis-studio.json"),
    )
}

fn default_profiles(initial: Settings) -> Vec<SavedProfile> {
    vec![
        SavedProfile {
            name: "Game I".into(),
            settings: initial,
            button_overrides: Default::default(),
        },
        SavedProfile {
            name: "Game II".into(),
            settings: Settings::default(),
            button_overrides: Default::default(),
        },
        SavedProfile {
            name: "Game III".into(),
            settings: Settings::default(),
            button_overrides: Default::default(),
        },
    ]
}

fn load_profiles(initial: Settings) -> Vec<SavedProfile> {
    profiles_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice::<Vec<SavedProfile>>(&bytes).ok())
        .filter(|list| !list.is_empty())
        .unwrap_or_else(|| default_profiles(initial))
}

fn save_profiles(profiles: &[SavedProfile]) -> Result<(), String> {
    let path = profiles_path().ok_or("LOCALAPPDATA indisponível.")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let json = serde_json::to_vec_pretty(profiles).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    if let Err(err) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    Ok(())
}

pub struct Modern {
    panel: Panel,
    page: usize,
    page_changed_at: f64,
    dpi_edit: usize,
    logo: Option<egui::TextureHandle>,
    side: Option<egui::TextureHandle>,
    top: Option<egui::TextureHandle>,
    name: String,
    selected_macro: Option<usize>,
    profiles: Vec<SavedProfile>,
    active_profile: usize,
    new_profile_name: String,
    profile_notice: String,
    applying: bool,
    // Interactive FX state (Silk Waves + Arc Cursor + Sidebar/UI Animations)
    last_frame: f64,
    smooth_mouse: Pos2,
    arc_trail: Vec<Pos2>,
    arc_bursts: Vec<ArcBurst>,
    has_pointer: bool,
    nav_expand: f32,
    nav_indicator_y: f32,
    rate_pill_idx: f32,
    open_button_menu: Option<(usize, Rect)>,
    open_button_submenu: Option<usize>,
    button_overrides: [Option<String>; 9],
    active_folder: String,
    new_folder_name: String,
    collapsed_folders: std::collections::HashSet<String>,
    extra_folders: Vec<String>,
    prefs: AppPrefs,
    show_welcome: bool,
    dwm_rounded: bool,
    screenshot_out: Option<String>,
    screenshot_frames: u32,
}

impl Modern {
    pub fn new(ctx: &egui::Context) -> Self {
        install_fonts(ctx);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_CANVAS;
        visuals.window_fill = Color32::from_rgb(22, 23, 28);
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER_CONTROL);
        visuals.window_corner_radius = CornerRadius::same(8);
        visuals.extreme_bg_color = BG_CONTROL;
        visuals.faint_bg_color = BG_CARD;
        visuals.override_text_color = Some(TEXT_PRIMARY);
        visuals.slider_trailing_fill = true;

        visuals.selection.bg_fill = RED_FILL;
        visuals.selection.stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

        visuals.widgets.noninteractive.bg_fill = BG_CARD;
        visuals.widgets.noninteractive.weak_bg_fill = BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

        visuals.widgets.inactive.bg_fill = BG_CONTROL;
        visuals.widgets.inactive.weak_bg_fill = BG_CONTROL;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_CONTROL);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

        visuals.widgets.hovered.bg_fill = BG_CONTROL_HOVER;
        visuals.widgets.hovered.weak_bg_fill = BG_CONTROL_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, RED_BORDER);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.expansion = 0.0;

        visuals.widgets.active.bg_fill = RED_FILL;
        visuals.widgets.active.weak_bg_fill = RED_FILL;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, RED);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);
        visuals.widgets.active.expansion = 0.0;

        visuals.widgets.open.bg_fill = BG_CONTROL_HOVER;
        visuals.widgets.open.weak_bg_fill = BG_CONTROL_HOVER;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, RED_BORDER);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.open.corner_radius = CornerRadius::same(8);

        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(12.0, 12.0);
            style.spacing.button_padding = egui::vec2(12.0, 7.0);
            style.spacing.combo_height = 240.0;
            style.interaction.selectable_labels = false;
        });

        let load = |name, bytes: &[u8]| {
            let image = image::load_from_memory(bytes).ok()?.into_rgba8();
            Some(ctx.load_texture(
                name,
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            ))
        };

        let mut panel = Panel::new(ctx);
        // Migrate legacy "PUBG — X" names to folder format "PUBG / X"
        let mut migrated = false;
        for m in &mut panel.macros {
            if let Some(rest) = m.name.strip_prefix("PUBG — ") {
                m.name = format!("PUBG / {rest}");
                migrated = true;
            }
        }
        if !panel.macros.iter().any(|m| m.name.starts_with("PUBG /")) {
            panel.macros.extend(default_pubg_macros());
            migrated = true;
        }
        if migrated {
            panel.store_macros();
        }
        let profiles = load_profiles(panel.draft);
        let button_overrides = profiles
            .first()
            .map(|p| p.button_overrides.clone())
            .unwrap_or_default();
        if let Some(first) = profiles.first() {
            panel.draft = first.settings;
        }
        let initial_active = (panel.draft.dpi.active as usize).min(3);
        let selected_macro = if panel.macros.is_empty() { None } else { Some(0) };

        let logo = image::load_from_memory_with_format(
            include_bytes!("../m355.ico"),
            image::ImageFormat::Ico,
        )
        .ok()
        .map(|img| {
            let rgba = img.into_rgba8();
            ctx.load_texture(
                "Marvo logo",
                egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        });

        let side = image::load_from_memory(include_bytes!("../assets/m355-side.png"))
            .ok()
            .map(|img| {
                let mut rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                let fade_w = (w as f32 * 0.20).max(1.0);
                for y in 0..h {
                    for x in 0..w {
                        if (x as f32) < fade_w {
                            let t = ((x as f32) / fade_w).clamp(0.0, 1.0);
                            // Smoothstep cubic alpha fade on the left tip
                            let alpha_mul = t * t * (3.0 - 2.0 * t);
                            let px = rgba.get_pixel_mut(x, y);
                            px[3] = (px[3] as f32 * alpha_mul).round() as u8;
                        }
                    }
                }
                ctx.load_texture(
                    "M355 lateral",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [w as usize, h as usize],
                        rgba.as_raw(),
                    ),
                    egui::TextureOptions::LINEAR,
                )
            });

        let prefs = load_prefs();
        let mut args = std::env::args();
        let mut screenshot_out = None;
        while let Some(arg) = args.next() {
            if arg == "--screenshot" {
                screenshot_out = args.next();
            }
        }
        let show_welcome = screenshot_out.is_none() && !prefs.welcomed;

        Self {
            panel,
            page: 1,
            page_changed_at: 0.0,
            dpi_edit: initial_active,
            logo,
            side,
            top: load("M355 superior", include_bytes!("../assets/m355-top.png")),
            name: String::new(),
            selected_macro,
            profiles,
            active_profile: 0,
            new_profile_name: String::new(),
            profile_notice: String::new(),
            applying: false,
            last_frame: 0.0,
            smooth_mouse: Pos2::new(560.0, 325.0),
            arc_trail: vec![Pos2::new(560.0, 325.0); 14],
            arc_bursts: Vec::new(),
            has_pointer: false,
            nav_expand: 0.0,
            nav_indicator_y: 1.0,
            rate_pill_idx: 3.0,
            open_button_menu: None,
            open_button_submenu: None,
            button_overrides,
            active_folder: "PUBG".into(),
            new_folder_name: String::new(),
            collapsed_folders: std::collections::HashSet::new(),
            extra_folders: Vec::new(),
            prefs,
            show_welcome,
            dwm_rounded: false,
            screenshot_out,
            screenshot_frames: 0,
        }
    }

    fn card(ui: &mut egui::Ui, pad_y: i8, content: impl FnOnce(&mut egui::Ui)) {
        // Liquid Glass card: translucent frosted surface + top specular sheen + cursor-reactive rim light
        let prepared = Frame::new()
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(20, pad_y))
            .begin(ui);

        let mut prepared = prepared;
        prepared.content_ui.set_min_width(prepared.content_ui.available_width());
        content(&mut prepared.content_ui);
        let response = prepared.end(ui);
        let rect = response.rect;

        // Subtle glass refraction top sheen + inner bevel rim
        let p = ui.painter();
        let sheen_h = (rect.height() * 0.38).clamp(16.0, 44.0);
        let mut glass_mesh = egui::Mesh::default();
        let top_col = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
        let mid_col = Color32::from_rgba_unmultiplied(255, 255, 255, 0);
        let inner = rect.shrink(1.5);
        for (pos, col) in [
            (inner.left_top(), top_col),
            (inner.right_top(), top_col),
            (Pos2::new(inner.right(), inner.top() + sheen_h), mid_col),
            (Pos2::new(inner.left(), inner.top() + sheen_h), mid_col),
        ] {
            glass_mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv: Pos2::ZERO,
                color: col,
            });
        }
        glass_mesh.add_triangle(0, 1, 2);
        glass_mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(glass_mesh));

        // Crisp inner glass rim + smooth cursor-following gradient glow around the entire card perimeter
        p.rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(11),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 210, 218, 12)),
            StrokeKind::Inside,
        );

        if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
            let expanded = rect.expand(110.0);
            if expanded.contains(pointer) {
                paint_card_border_gradient(p, rect, 12.0, pointer);
            }
        }
    }

    fn page_header(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        let now = ui.input(|i| i.time);
        let elapsed = (now - self.page_changed_at).max(0.0) as f32;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (bar, _) = ui.allocate_exact_size(Vec2::new(4.0, 28.0), Sense::hover());
                ui.painter().rect_filled(bar, CornerRadius::same(2), RED);
                paint_vapor_type(
                    ui,
                    title,
                    font_cyber(29.0),
                    TEXT_PRIMARY,
                    elapsed,
                    now as f32,
                    true,
                );
            });
            ui.label(
                RichText::new(subtitle)
                    .font(font_regular(13.5))
                    .color(TEXT_MUTED),
            );
        });
    }

    fn welcome_view(&mut self, ui: &mut egui::Ui) {
        let lang = self.prefs.lang;
        let now = ui.input(|i| i.time) as f32;
        let avail = ui.available_size();
        let card_w = 660.0_f32.min(avail.x - 32.0);
        let top_pad = ((avail.y - 470.0) * 0.42).max(12.0);

        ui.add_space(top_pad);
        ui.horizontal(|ui| {
            let side_pad = ((avail.x - card_w) * 0.5).max(0.0);
            ui.add_space(side_pad);
            ui.allocate_ui_with_layout(
                Vec2::new(card_w, 460.0),
                egui::Layout::top_down(Align::Center),
                |ui| {
                    Self::card(ui, 24, |ui| {
                        ui.vertical_centered(|ui| {
                            // Brand mark + RD7 Void badge
                            ui.horizontal(|ui| {
                                let row_w = ui.available_width();
                                let content_w = 270.0;
                                ui.add_space(((row_w - content_w) * 0.5).max(0.0));
                                if let Some(tex) = &self.logo {
                                    ui.add(egui::Image::new((tex.id(), Vec2::splat(34.0))));
                                }
                                ui.add_space(6.0);
                                paint_vapor_type(
                                    ui,
                                    "M355 STUDIO",
                                    font_cyber(26.0),
                                    TEXT_PRIMARY,
                                    now,
                                    now,
                                    false,
                                );
                            });

                            ui.add_space(6.0);
                            Frame::new()
                                .fill(Color32::from_rgba_premultiplied(110, 18, 30, 165))
                                .stroke(Stroke::new(1.0_f32, RED_BORDER))
                                .corner_radius(CornerRadius::same(12))
                                .inner_margin(Margin::symmetric(14, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(tr(
                                            lang,
                                            "VERSÃO CRIADA POR RD7 VOID",
                                            "VERSION CREATED BY RD7 VOID",
                                            "此版本由 RD7 VOID 制作",
                                        ))
                                        .font(font_cyber(12.0))
                                        .color(Color32::WHITE),
                                    );
                                });

                            // Cinematic floating hero mouse with glowing energy ring & orbiting sparks
                            if let Some(image) = &self.side {
                                ui.add_space(10.0);
                                let float_y = (now * 2.0).sin() * 5.5;
                                let (m_area, _) =
                                    ui.allocate_exact_size(Vec2::new(360.0, 128.0), Sense::hover());
                                let m_rect = Rect::from_center_size(
                                    m_area.center() + Vec2::new(0.0, float_y - 4.0),
                                    Vec2::new(330.0, 110.0),
                                );
                                let p = ui.painter();
                                let pulse = 0.76 + 0.24 * (now * 1.8).sin();

                                // Layered crimson volumetric backlight
                                for (r, a) in [(112.0_f32, 16.0_f32), (82.0, 26.0), (54.0, 42.0)] {
                                    p.circle_filled(
                                        m_rect.center() + Vec2::new(14.0, 2.0),
                                        r,
                                        Color32::from_rgba_unmultiplied(
                                            224,
                                            28,
                                            48,
                                            (a * pulse) as u8,
                                        ),
                                    );
                                }

                                // Glowing crimson levitation energy ring beneath the mouse
                                let floor_c = Pos2::new(m_area.center().x + 8.0, m_area.bottom() - 10.0);
                                let rx = 112.0 - float_y * 1.4;
                                let ry = 10.0 - float_y * 0.15;
                                let ring_pts: Vec<Pos2> = (0..=32)
                                    .map(|i| {
                                        let ang = (i as f32 / 32.0) * std::f32::consts::TAU;
                                        Pos2::new(floor_c.x + ang.cos() * rx, floor_c.y + ang.sin() * ry)
                                    })
                                    .collect();
                                p.add(Shape::line(
                                    ring_pts,
                                    Stroke::new(
                                        1.5_f32,
                                        Color32::from_rgba_unmultiplied(
                                            235,
                                            44,
                                            66,
                                            (115.0 * pulse) as u8,
                                        ),
                                    ),
                                ));

                                // Orbiting micro-sparks around the levitating mouse
                                for k in 0..6 {
                                    let ang = now * (0.9 + k as f32 * 0.12) + k as f32 * 1.05;
                                    let ox = ang.cos() * (146.0 + (k as f32 * 7.0));
                                    let oy = ang.sin() * 38.0 + float_y * 0.5;
                                    let spark_a = ((0.5 + 0.5 * ang.sin()) * 175.0) as u8;
                                    p.circle_filled(
                                        m_area.center() + Vec2::new(ox, oy),
                                        1.8 + (k % 2) as f32 * 0.7,
                                        Color32::from_rgba_unmultiplied(255, 92, 110, spark_a),
                                    );
                                }

                                p.image(
                                    image.id(),
                                    m_rect,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            }

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Bem-vindo ao M355 Studio",
                                    "Welcome to M355 Studio",
                                    "欢迎使用 M355 Studio",
                                ))
                                .font(font_cyber(22.0))
                                .color(TEXT_PRIMARY),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Esta versão foi criada por RD7 Void. Escolha seu idioma abaixo para começar.",
                                    "This version was created by RD7 Void. Choose your language below to get started.",
                                    "此版本由 RD7 Void 制作。请在下方选择您的语言以开始使用。",
                                ))
                                .font(font_regular(13.5))
                                .color(TEXT_SECONDARY),
                            );

                            // Interactive 3-language selector cards
                            ui.add_space(16.0);
                            let langs = [
                                (Lang::PtBr, "PT-BR", "Português (Brasil)"),
                                (Lang::En, "EN", "English"),
                                (Lang::Zh, "中文", "简体中文"),
                            ];
                            let gap = 10.0;
                            let btn_w = ((ui.available_width() - gap * 2.0) / 3.0).max(140.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for (code, short_tag, full_name) in langs {
                                    let active = self.prefs.lang == code;
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(btn_w, 54.0),
                                        Sense::click(),
                                    );
                                    let id = Id::new(("welcome_lang", short_tag));
                                    let act_t = ui
                                        .ctx()
                                        .animate_bool_responsive(id.with("act"), active);
                                    let hov_t = ui
                                        .ctx()
                                        .animate_bool_responsive(id.with("hov"), resp.hovered());
                                    let fill = lerp_color(
                                        lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t),
                                        lerp_color(RED_FILL, RED_FILL_HOVER, hov_t * 0.6),
                                        act_t,
                                    );
                                    let border = lerp_color(
                                        lerp_color(BORDER_CONTROL, RED_BORDER, hov_t * 0.6),
                                        RED_BORDER,
                                        act_t,
                                    );
                                    ui.painter().rect_filled(
                                        rect,
                                        CornerRadius::same(10),
                                        fill,
                                    );
                                    ui.painter().rect_stroke(
                                        rect,
                                        CornerRadius::same(10),
                                        Stroke::new(1.0_f32, border),
                                        StrokeKind::Inside,
                                    );
                                    if hov_t > 0.05 {
                                        paint_button_sheen(
                                            ui,
                                            rect,
                                            CornerRadius::same(10),
                                            hov_t * 0.55,
                                        );
                                    }
                                    ui.painter().text(
                                        Pos2::new(rect.center().x, rect.center().y - 8.0),
                                        Align2::CENTER_CENTER,
                                        short_tag,
                                        font_cyber(13.5),
                                        if active { Color32::WHITE } else { RED },
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.center().x, rect.center().y + 10.0),
                                        Align2::CENTER_CENTER,
                                        full_name,
                                        font_regular(12.0),
                                        if active { Color32::WHITE } else { TEXT_SECONDARY },
                                    );
                                    if resp.clicked() {
                                        self.prefs.lang = code;
                                        save_prefs(&self.prefs);
                                    }
                                }
                            });

                            ui.add_space(18.0);
                            if primary_apply_button(
                                ui,
                                tr(lang, "Começar", "Get Started", "开始使用"),
                                true,
                            ) {
                                self.prefs.welcomed = true;
                                save_prefs(&self.prefs);
                                self.show_welcome = false;
                                self.page = 1;
                                self.page_changed_at = ui.input(|i| i.time);
                            }
                        });
                    });
                },
            );
        });
    }

    fn performance(&mut self, ui: &mut egui::Ui) {
        let lang = self.prefs.lang;
        let header_h = 92.0;
        let (header_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), header_h), Sense::hover());

        if let Some(image) = &self.side {
            let p = ui.painter();
            let t = ui.input(|i| i.time) as f32;
            let float_y = (t * 2.1).sin() * 2.8;
            let mouse_w = 276.0_f32.min(header_rect.width() * 0.42);
            let mouse_h = mouse_w / 3.0;
            let mouse_rect = Rect::from_min_size(
                Pos2::new(
                    header_rect.right() - mouse_w - 8.0,
                    header_rect.bottom() - mouse_h - 4.0 + float_y,
                ),
                Vec2::new(mouse_w, mouse_h),
            );

            // Soft breathing crimson backlight behind mouse
            let pulse = 0.78 + 0.22 * (t * 1.9).sin();
            p.circle_filled(
                mouse_rect.center() + Vec2::new(0.0, 4.0),
                mouse_h * 0.72,
                Color32::from_rgba_unmultiplied(210, 24, 44, (28.0 * pulse) as u8),
            );

            // Grounding shadow scales inversely with float height
            let shadow_scale = 0.84 - float_y * 0.012;
            p.rect_filled(
                Rect::from_center_size(
                    Pos2::new(mouse_rect.center().x, header_rect.bottom() - 4.0),
                    Vec2::new(mouse_w * shadow_scale, 7.0),
                ),
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(0, 0, 0, (120.0 - float_y * 6.0) as u8),
            );

            p.image(
                image.id(),
                mouse_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        let title_rect = Rect::from_min_size(
            header_rect.min + Vec2::new(0.0, 12.0),
            Vec2::new((header_rect.width() - 296.0).max(240.0), header_h - 12.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(title_rect), |ui| {
            self.page_header(
                ui,
                tr(lang, "Desempenho", "Performance", "性能设置"),
                tr(
                    lang,
                    "Ajuste a sensibilidade, a taxa de polling e o comportamento do ponteiro.",
                    "Adjust sensitivity, USB polling rate, and pointer behavior.",
                    "调整灵敏度、USB 回报率与指针行为。",
                ),
            );
        });

        ui.add_space(4.0);

        // Card 1: Taxa de polling (USB)
        Self::card(ui, 16, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Taxa de polling (USB)",
                            "Polling rate (USB)",
                            "USB 回报率",
                        ))
                        .font(font_semibold(15.0))
                        .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Define a frequência de comunicação do mouse com o PC.",
                            "Sets how often the mouse reports its position to the PC.",
                            "设置鼠标向电脑报告数据的频率。",
                        ))
                        .font(font_regular(12.5))
                        .color(TEXT_MUTED),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let rates = [125_u16, 250, 500, 1000];
                    let seg_w = 104.0;
                    let seg_h = 38.0;
                    let total_w = seg_w * rates.len() as f32;
                    let (group_rect, _) =
                        ui.allocate_exact_size(Vec2::new(total_w, seg_h), Sense::hover());

                    ui.painter()
                        .rect_filled(group_rect, CornerRadius::same(8), BG_CONTROL);
                    ui.painter().rect_stroke(
                        group_rect,
                        CornerRadius::same(8),
                        Stroke::new(1.0_f32, BORDER_CONTROL),
                        StrokeKind::Inside,
                    );

                    // Smoothly sliding crimson pill across the 4 polling segments
                    let target_idx = rates
                        .iter()
                        .position(|&r| r == self.panel.draft.rate)
                        .unwrap_or(3) as f32;
                    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
                    let slide = 1.0 - (-18.0 * dt).exp();
                    self.rate_pill_idx += (target_idx - self.rate_pill_idx) * slide;

                    let pill_rect = Rect::from_min_size(
                        Pos2::new(
                            group_rect.left() + self.rate_pill_idx * seg_w + 1.0,
                            group_rect.top() + 1.0,
                        ),
                        Vec2::new(seg_w - 2.0, seg_h - 2.0),
                    );
                    ui.painter()
                        .rect_filled(pill_rect, CornerRadius::same(7), RED_FILL);
                    ui.painter().rect_stroke(
                        pill_rect,
                        CornerRadius::same(7),
                        Stroke::new(1.0_f32, RED_BORDER),
                        StrokeKind::Inside,
                    );

                    for (idx, &hz) in rates.iter().enumerate() {
                        let seg_rect = Rect::from_min_size(
                            Pos2::new(group_rect.left() + idx as f32 * seg_w, group_rect.top()),
                            Vec2::new(seg_w, seg_h),
                        );
                        let seg_id = Id::new(("polling_rate", hz));
                        let resp = ui.interact(seg_rect, seg_id, Sense::click());
                        let selected = self.panel.draft.rate == hz;

                        let sel_t = ui.ctx().animate_bool_responsive(seg_id.with("sel"), selected);
                        let hov_t = ui
                            .ctx()
                            .animate_bool_responsive(seg_id.with("hov"), resp.hovered());

                        if !selected && hov_t > 0.01 {
                            ui.painter().rect_filled(
                                seg_rect.shrink(2.0),
                                CornerRadius::same(6),
                                lerp_color(Color32::TRANSPARENT, BG_CONTROL_HOVER, hov_t),
                            );
                        }
                        if hov_t > 0.05 {
                            paint_button_sheen(ui, seg_rect.shrink(1.0), CornerRadius::same(7), hov_t * 0.55);
                        }

                        if idx > 0 && !selected && self.panel.draft.rate != rates[idx - 1] {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(seg_rect.left(), seg_rect.top() + 6.0),
                                    Pos2::new(seg_rect.left(), seg_rect.bottom() - 6.0),
                                ],
                                Stroke::new(1.0_f32, BORDER_CONTROL),
                            );
                        }

                        ui.painter().text(
                            seg_rect.center(),
                            Align2::CENTER_CENTER,
                            format!("{hz} Hz"),
                            if selected {
                                font_semibold(14.0)
                            } else {
                                font_regular(14.0)
                            },
                            lerp_color(TEXT_SECONDARY, Color32::WHITE, sel_t.max(hov_t * 0.6)),
                        );

                        if resp.clicked() {
                            self.panel.draft.rate = hz;
                        }
                    }
                });
            });
        });

        // Card 2: Estágios de DPI + Ajuste de DPI
        Self::card(ui, 16, |ui| {
            let dpi = &mut self.panel.draft.dpi;
            self.dpi_edit = self.dpi_edit.min(3);

            // Top row: Estágios de DPI
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let left_w = 224.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 48.0),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(
                            RichText::new(tr(lang, "Estágios de DPI", "DPI Stages", "DPI 档位"))
                                .font(font_semibold(15.0))
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Selecione um dos estágios de DPI para usar no momento.",
                                "Select one of the DPI stages to use right now.",
                                "选择当前要使用的 DPI 档位。",
                            ))
                            .font(font_regular(12.5))
                            .color(TEXT_MUTED),
                        );
                    },
                );

                ui.add_space(4.0);

                let gap = 12.0;
                let avail = ui.available_width();
                let stage_w = ((avail - gap * 3.0) / 4.0).max(96.0);
                let stage_h = 46.0;

                for index in 0..4 {
                    let flag = 1u8 << index;
                    let enabled = (dpi.enabled & flag) != 0;
                    let active = dpi.active as usize == index;
                    let value = device::DPI_STEPS
                        .iter()
                        .find(|&&(code, _)| code == dpi.codes[index])
                        .map_or_else(
                            || format!("0x{:02X}", dpi.codes[index]),
                            |&(_, v)| v.to_string(),
                        );

                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(stage_w, stage_h), Sense::click());
                    let resp = resp.on_hover_text(if enabled {
                        "Clique para ativar e editar. Botão direito desativa o estágio."
                    } else {
                        "Estágio desativado. Clique com o botão direito para reativar."
                    });

                    let st_id = Id::new(("dpi_stage", index));
                    let act_t = ui.ctx().animate_bool_responsive(st_id.with("act"), active);
                    let hov_t = ui
                        .ctx()
                        .animate_bool_responsive(st_id.with("hov"), resp.hovered());
                    let prs_t = ui.ctx().animate_bool_responsive(
                        st_id.with("prs"),
                        resp.is_pointer_button_down_on(),
                    );

                    let draw_rect = rect.shrink(prs_t * 1.4);
                    let idle_bg = lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t);
                    let act_bg = lerp_color(RED_FILL, RED_FILL_HOVER, hov_t * 0.7);
                    let fill = lerp_color(idle_bg, act_bg, act_t);

                    let idle_border = lerp_color(BORDER_CONTROL, RED_BORDER, hov_t * 0.55);
                    let border = lerp_color(idle_border, lerp_color(RED_BORDER, RED, hov_t), act_t);

                    ui.painter()
                        .rect_filled(draw_rect, CornerRadius::same(8), fill);
                    ui.painter().rect_stroke(
                        draw_rect,
                        CornerRadius::same(8),
                        Stroke::new(1.0_f32, border),
                        StrokeKind::Inside,
                    );
                    if hov_t > 0.05 {
                        paint_button_sheen(ui, draw_rect, CornerRadius::same(8), hov_t * 0.55);
                    }

                    // Radio indicator
                    let radio_center = Pos2::new(draw_rect.left() + 24.0, draw_rect.center().y);
                    let radio_r = 7.5;
                    let ring_color = lerp_color(
                        if enabled {
                            TEXT_SECONDARY
                        } else {
                            Color32::from_rgb(75, 78, 88)
                        },
                        Color32::WHITE,
                        act_t,
                    );
                    ui.painter().circle_stroke(
                        radio_center,
                        radio_r,
                        Stroke::new(1.5_f32, ring_color),
                    );
                    if act_t > 0.05 {
                        ui.painter()
                            .circle_filled(radio_center, 3.6 * act_t, Color32::WHITE);
                    }

                    // DPI number
                    let text_color = lerp_color(
                        if enabled { TEXT_PRIMARY } else { TEXT_MUTED },
                        Color32::WHITE,
                        act_t,
                    );
                    ui.painter().text(
                        Pos2::new(draw_rect.left() + 44.0, draw_rect.center().y),
                        Align2::LEFT_CENTER,
                        value,
                        font_semibold(17.5),
                        text_color,
                    );

                    if resp.clicked() {
                        if !enabled {
                            dpi.enabled |= flag;
                        }
                        dpi.active = index as u8;
                        self.dpi_edit = index;
                    }
                    if resp.secondary_clicked() {
                        let next = dpi.enabled ^ flag;
                        if next != 0 {
                            dpi.enabled = next;
                            if dpi.active >= 4 || (next & (1 << dpi.active)) == 0 {
                                dpi.active = next.trailing_zeros() as u8;
                                self.dpi_edit = dpi.active as usize;
                            }
                        }
                    }
                }
            });

            // Hairline divider
            ui.add_space(4.0);
            let (div_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
            ui.painter()
                .rect_filled(div_rect, CornerRadius::ZERO, BORDER_SUBTLE);
            ui.add_space(4.0);

            // Bottom row: Ajuste de DPI
            let active_idx = (dpi.active as usize).min(3);
            self.dpi_edit = active_idx;
            let code = &mut dpi.codes[active_idx];
            let mut step = device::DPI_STEPS
                .iter()
                .position(|&(k, _)| k == *code)
                .unwrap_or(0);
            let current_dpi = device::DPI_STEPS[step].1;

            ui.horizontal(|ui| {
                let left_w = 224.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 44.0),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(
                            RichText::new(tr(lang, "Ajuste de DPI", "DPI Tuning", "DPI 微调"))
                                .font(font_semibold(15.0))
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Ajuste fino da sensibilidade (200 – 7200 DPI).",
                                "Fine-tune sensitivity (200 – 7200 DPI).",
                                "微调灵敏度（200 – 7200 DPI）。",
                            ))
                            .font(font_regular(12.5))
                            .color(TEXT_MUTED),
                        );
                    },
                );

                ui.add_space(4.0);

                let stepper_w = 98.0;
                let slider_w = (ui.available_width() - stepper_w - 20.0).max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(slider_w, 44.0),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.add_space(4.0);
                        let mut val = step as f32;
                        let max_step = (device::DPI_STEPS.len() - 1) as f32;
                        if custom_slider(ui, &mut val, 0.0..=max_step, slider_w) {
                            step = (val.round() as usize).min(device::DPI_STEPS.len() - 1);
                            *code = device::DPI_STEPS[step].0;
                        }
                        ui.add_space(2.0);
                        let (lbl_rect, _) =
                            ui.allocate_exact_size(Vec2::new(slider_w, 16.0), Sense::hover());
                        ui.painter().text(
                            Pos2::new(lbl_rect.left(), lbl_rect.center().y),
                            Align2::LEFT_CENTER,
                            "200",
                            font_regular(12.0),
                            TEXT_MUTED,
                        );
                        ui.painter().text(
                            Pos2::new(lbl_rect.right(), lbl_rect.center().y),
                            Align2::RIGHT_CENTER,
                            "7200",
                            font_regular(12.0),
                            TEXT_MUTED,
                        );
                    },
                );

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let delta = numeric_stepper(
                        ui,
                        Id::new("dpi_stepper"),
                        &current_dpi.to_string(),
                        stepper_w,
                        38.0,
                        true,
                    );
                    if delta != 0 {
                        let next = (step as isize + delta as isize)
                            .clamp(0, (device::DPI_STEPS.len() - 1) as isize)
                            as usize;
                        *code = device::DPI_STEPS[next].0;
                    }
                });
            });
        });

        // Card 3: Ponteiro
        Self::card(ui, 12, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 34.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui_icon(ui, 4, TEXT_SECONDARY);
                    ui.add_sized(
                        Vec2::new(104.0, 22.0),
                        egui::Label::new(
                            RichText::new(tr(lang, "Ponteiro", "Pointer", "指针"))
                                .font(font_semibold(15.0))
                                .color(TEXT_PRIMARY),
                        ),
                    );
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Velocidade do ponteiro",
                            "Pointer speed",
                            "指针速度",
                        ))
                        .font(font_regular(13.5))
                        .color(TEXT_SECONDARY),
                    );
                    ui.add_space(8.0);

                    let combo_w = 186.0;
                    let slider_w = (ui.available_width() - combo_w - 28.0).clamp(120.0, 260.0);
                    let mut ptr = self.panel.draft.pointer as f32;
                    if custom_slider(ui, &mut ptr, 1.0..=20.0, slider_w) {
                        self.panel.draft.pointer = (ptr.round() as i32).clamp(1, 20);
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let current = if self.panel.draft.acceleration {
                            tr(lang, "Aprimorar precisão", "Enhance precision", "提高指针精确度")
                        } else {
                            tr(lang, "Precisão padrão", "Standard precision", "标准精度")
                        };
                        egui::ComboBox::from_id_salt("pointer_precision_combo")
                            .width(combo_w)
                            .height(34.0)
                            .selected_text(
                                RichText::new(current)
                                    .font(font_regular(13.5))
                                    .color(TEXT_PRIMARY),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.panel.draft.acceleration,
                                    false,
                                    tr(lang, "Precisão padrão", "Standard precision", "标准精度"),
                                );
                                ui.selectable_value(
                                    &mut self.panel.draft.acceleration,
                                    true,
                                    tr(
                                        lang,
                                        "Aprimorar precisão",
                                        "Enhance precision",
                                        "提高指针精确度",
                                    ),
                                );
                            });
                    });
                },
            );
        });

        // Card 4: Roda (scroll)
        Self::card(ui, 12, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 34.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui_icon(ui, 0, TEXT_SECONDARY);
                    ui.add_sized(
                        Vec2::new(104.0, 22.0),
                        egui::Label::new(
                            RichText::new(tr(lang, "Roda (scroll)", "Scroll wheel", "滚轮"))
                                .font(font_semibold(15.0))
                                .color(TEXT_PRIMARY),
                        ),
                    );
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Linhas por rolagem",
                            "Lines per scroll",
                            "每次滚动行数",
                        ))
                        .font(font_regular(13.5))
                        .color(TEXT_SECONDARY),
                    );

                    let page = self.panel.draft.wheel == u32::MAX;
                    let lines = if page { 3 } else { self.panel.draft.wheel };
                    let delta = numeric_stepper(
                        ui,
                        Id::new("scroll_stepper"),
                        &lines.to_string(),
                        78.0,
                        34.0,
                        !page,
                    );
                    if !page && delta != 0 {
                        let next = (lines as i64 + delta as i64).clamp(1, 100) as u32;
                        self.panel.draft.wheel = next;
                    }

                    ui.add_space(12.0);
                    let (vdiv, _) = ui.allocate_exact_size(Vec2::new(1.0, 22.0), Sense::hover());
                    ui.painter()
                        .rect_filled(vdiv, CornerRadius::ZERO, BORDER_CONTROL);
                    ui.add_space(12.0);

                    let mut by_page = page;
                    if toggle_switch(ui, Id::new("scroll_page_toggle"), &mut by_page) {
                        self.panel.draft.wheel = if by_page { u32::MAX } else { lines };
                    }
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Rolagem por página",
                            "Scroll one page",
                            "一次滚动一屏",
                        ))
                        .font(font_regular(13.5))
                        .color(TEXT_SECONDARY),
                    )
                    .on_hover_text(tr(
                        lang,
                        "Rola uma tela inteira a cada passo da roda no Windows",
                        "Scrolls one full screen per wheel notch in Windows",
                        "在 Windows 中每次滚动滚轮翻动一整屏",
                    ));
                },
            );
        });
    }

    fn buttons(&mut self, ui: &mut egui::Ui) {
        let lang = self.prefs.lang;
        self.page_header(
            ui,
            tr(lang, "Botões", "Buttons", "按键设置"),
            tr(
                lang,
                "Remapeie cada botão físico do M355 e ajuste o intervalo de disparo.",
                "Remap each physical button on the M355 and adjust the fire interval.",
                "重新映射 M355 的每个物理按键并调整火力键间隔。",
            ),
        );
        ui.add_space(6.0);

        Self::card(ui, 16, |ui| {
            let avail = ui.available_width();
            let center_size = (avail * 0.28).clamp(210.0, 248.0);
            let gap = 18.0;
            let side_w = ((avail - center_size - gap * 2.0) * 0.5).max(220.0);
            let combo_w = (side_w - 44.0).clamp(150.0, 240.0);

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;

                // Left column: Botões 1–4
                ui.allocate_ui_with_layout(
                    Vec2::new(side_w, center_size),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.add_space(16.0);
                        ui.spacing_mut().item_spacing.y = 14.0;
                        for index in 0..4 {
                            let active = self.open_button_menu.is_some_and(|(i, _)| i == index);
                            if let Some(rect) = button_row(
                                ui,
                                lang,
                                index,
                                self.panel.draft.buttons[index],
                                self.button_overrides[index].as_deref(),
                                combo_w,
                                active,
                            ) {
                                self.open_button_menu =
                                    if active { None } else { Some((index, rect)) };
                            }
                        }
                    },
                );

                // Center column: M355 top-view photo with numbered red markers
                ui.allocate_ui_with_layout(
                    Vec2::new(center_size, center_size),
                    egui::Layout::top_down(Align::Center),
                    |ui| {
                        if let Some(image) = &self.top {
                            let response = ui.add(
                                egui::Image::new((image.id(), Vec2::splat(center_size)))
                                    .alt_text("Marvo M355"),
                            );
                            let rect = response.rect;
                            let positions = [
                                (0.373, 0.205),
                                (0.645, 0.207),
                                (0.519, 0.192),
                                (0.282, 0.385),
                                (0.293, 0.532),
                                (0.514, 0.363),
                                (0.514, 0.438),
                                (0.718, 0.397),
                                (0.227, 0.469),
                            ];
                            let radius = (center_size * 0.036).clamp(7.5, 9.5);
                            for (index, (x, y)) in positions.into_iter().enumerate() {
                                let center =
                                    rect.min + egui::vec2(rect.width() * x, rect.height() * y);
                                let is_open =
                                    self.open_button_menu.is_some_and(|(i, _)| i == index);
                                ui.painter().circle_filled(
                                    center,
                                    radius,
                                    if is_open { RED } else { BG_CANVAS },
                                );
                                ui.painter()
                                    .circle_stroke(center, radius, Stroke::new(1.5_f32, RED));
                                ui.painter().text(
                                    center,
                                    Align2::CENTER_CENTER,
                                    index + 1,
                                    font_semibold(radius * 1.15),
                                    Color32::WHITE,
                                );
                            }
                        }
                    },
                );

                // Right column: Botões 5–9
                ui.allocate_ui_with_layout(
                    Vec2::new(side_w, center_size),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.add_space(4.0);
                        ui.spacing_mut().item_spacing.y = 11.0;
                        for index in 4..9 {
                            let active = self.open_button_menu.is_some_and(|(i, _)| i == index);
                            if let Some(rect) = button_row(
                                ui,
                                lang,
                                index,
                                self.panel.draft.buttons[index],
                                self.button_overrides[index].as_deref(),
                                combo_w,
                                active,
                            ) {
                                self.open_button_menu =
                                    if active { None } else { Some((index, rect)) };
                            }
                        }
                    },
                );
            });
        });

        // Side-opening full action flyout + nested side submenus (matches legacy Marvo structure)
        if let Some((btn_idx, anchor)) = self.open_button_menu {
            let ctx = ui.ctx().clone();
            let screen = ctx.content_rect();
            let flyout_w = 218.0_f32;
            let row_h = 28.0_f32;
            let total_rows = 13.0_f32;
            let flyout_h = 34.0 + total_rows * (row_h + 2.0) + 12.0;

            let open_right = btn_idx < 4;
            let x = if open_right {
                (anchor.right() + 8.0).min(screen.right() - flyout_w - 14.0)
            } else {
                (anchor.left() - flyout_w - 8.0).max(screen.left() + 14.0)
            };
            let y = (anchor.center().y - flyout_h * 0.5)
                .clamp(screen.top() + 54.0, (screen.bottom() - flyout_h - 14.0).max(54.0));

            let mut close_menu = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            let mut sub_anchor_y = y + 36.0;
            let categories: [&str; 7] = [
                tr(lang, "Estendido", "Extend", "扩展功能"),
                tr(lang, "Mídia", "Media", "多媒体"),
                tr(lang, "Macro", "Macro", "宏命令"),
                tr(lang, "Atalhos", "Shortcut", "快捷键"),
                tr(lang, "Modo", "Mode", "模式"),
                "PUBG",
                tr(
                    lang,
                    "Converter K1 em macro",
                    "Convert K1 to macro",
                    "K1 转为宏",
                ),
            ];

            let area_resp = egui::Area::new(Id::new("btn_action_flyout"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(x, y))
                .show(&ctx, |ui| {
                    Frame::new()
                        .fill(Color32::from_rgba_premultiplied(15, 16, 22, 246))
                        .stroke(Stroke::new(1.0_f32, RED_BORDER))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(8, 8))
                        .show(ui, |ui| {
                            ui.set_width(flyout_w - 16.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        tr(lang, "BOTÃO", "BUTTON", "按键"),
                                        btn_idx + 1
                                    ))
                                    .font(font_cyber(13.0))
                                    .color(RED),
                                );
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(tr(lang, "Funções", "Actions", "功能"))
                                            .font(font_regular(11.5))
                                            .color(TEXT_MUTED),
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            let (div, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 1.0),
                                Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(div, CornerRadius::ZERO, BORDER_SUBTLE);
                            ui.add_space(4.0);

                            ui.spacing_mut().item_spacing.y = 2.0;
                            let current_code = self.panel.draft.buttons[btn_idx];

                            // Direct mouse actions (indices 0..5)
                            for &(value, _) in &device::BUTTON_ACTIONS[..5] {
                                let title = action_label(lang, value);
                                let selected = current_code == value;
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), row_h),
                                    Sense::click(),
                                );
                                if resp.hovered() {
                                    self.open_button_submenu = None;
                                }
                                let bg = if selected {
                                    RED_FILL
                                } else if resp.hovered() {
                                    BG_CONTROL_HOVER
                                } else {
                                    Color32::TRANSPARENT
                                };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter().rect_filled(r, CornerRadius::same(6), bg);
                                }
                                if selected {
                                    ui.painter().rect_stroke(
                                        r,
                                        CornerRadius::same(6),
                                        Stroke::new(1.0_f32, RED_BORDER),
                                        StrokeKind::Inside,
                                    );
                                }
                                ui.painter().text(
                                    Pos2::new(r.left() + 10.0, r.center().y),
                                    Align2::LEFT_CENTER,
                                    &title,
                                    if selected {
                                        font_semibold(12.5)
                                    } else {
                                        font_regular(12.5)
                                    },
                                    if selected || resp.hovered() {
                                        Color32::WHITE
                                    } else {
                                        TEXT_PRIMARY
                                    },
                                );
                                if resp.clicked() {
                                    self.panel.draft.buttons[btn_idx] = value;
                                    self.button_overrides[btn_idx] = None;
                                    if self.active_profile < self.profiles.len() {
                                        self.profiles[self.active_profile].button_overrides[btn_idx] = None;
                                        let _ = save_profiles(&self.profiles);
                                    }
                                    close_menu = true;
                                }
                            }

                            // DPI Loop (selectable & stored in profile)
                            let dpi_loop_lbl = tr(lang, "DPI Loop", "DPI Loop", "DPI 循环");
                            let dpi_loop_sel = self.button_overrides[btn_idx].as_deref() == Some("DPI Loop");
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), row_h),
                                Sense::click(),
                            );
                            if resp.hovered() {
                                self.open_button_submenu = None;
                            }
                            let bg = if dpi_loop_sel {
                                RED_FILL
                            } else if resp.hovered() {
                                BG_CONTROL_HOVER
                            } else {
                                Color32::TRANSPARENT
                            };
                            if bg != Color32::TRANSPARENT {
                                ui.painter().rect_filled(r, CornerRadius::same(6), bg);
                            }
                            ui.painter().text(
                                Pos2::new(r.left() + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                dpi_loop_lbl,
                                if dpi_loop_sel {
                                    font_semibold(12.5)
                                } else {
                                    font_regular(12.5)
                                },
                                if dpi_loop_sel || resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    TEXT_PRIMARY
                                },
                            );
                            if resp.clicked() {
                                self.button_overrides[btn_idx] = Some("DPI Loop".into());
                                if self.active_profile < self.profiles.len() {
                                    self.profiles[self.active_profile].button_overrides[btn_idx] =
                                        Some("DPI Loop".into());
                                    let _ = save_profiles(&self.profiles);
                                }
                                close_menu = true;
                            }

                            // Submenu categories
                            for (cat_idx, cat_name) in categories.iter().enumerate() {
                                let is_sub_open = self.open_button_submenu == Some(cat_idx);
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), row_h),
                                    Sense::click(),
                                );
                                if resp.hovered() || resp.clicked() {
                                    self.open_button_submenu = Some(cat_idx);
                                }
                                if is_sub_open {
                                    sub_anchor_y = r.top();
                                }
                                let bg = if is_sub_open {
                                    RED_FILL
                                } else if resp.hovered() {
                                    BG_CONTROL_HOVER
                                } else {
                                    Color32::TRANSPARENT
                                };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter().rect_filled(r, CornerRadius::same(6), bg);
                                }
                                ui.painter().text(
                                    Pos2::new(r.left() + 10.0, r.center().y),
                                    Align2::LEFT_CENTER,
                                    *cat_name,
                                    if is_sub_open {
                                        font_semibold(12.5)
                                    } else {
                                        font_regular(12.5)
                                    },
                                    if is_sub_open {
                                        Color32::WHITE
                                    } else {
                                        TEXT_SECONDARY
                                    },
                                );
                                ui.painter().text(
                                    Pos2::new(r.right() - 10.0, r.center().y),
                                    Align2::RIGHT_CENTER,
                                    "»",
                                    font_semibold(14.0),
                                    if is_sub_open { Color32::WHITE } else { RED },
                                );
                            }
                        });
                });

            // Secondary side submenu flyout
            let mut sub_rect_opt: Option<Rect> = None;
            if let Some(cat_idx) = self.open_button_submenu {
                let sub_w = 204.0_f32;
                let sub_x = if open_right {
                    let rx = x + flyout_w + 6.0;
                    if rx + sub_w <= screen.right() - 8.0 {
                        rx
                    } else {
                        (x - sub_w - 6.0).max(screen.left() + 8.0)
                    }
                } else {
                    let lx = x - sub_w - 6.0;
                    if lx >= screen.left() + 8.0 {
                        lx
                    } else {
                        (x + flyout_w + 6.0).min(screen.right() - sub_w - 8.0)
                    }
                };

                let mut entries: Vec<(Option<u8>, String)> = Vec::new();
                match cat_idx {
                    0 => {
                        // Extend (exact 6 items from legacy M355 menu)
                        entries.push((Some(43), action_label(lang, 43)));
                        entries.push((None, tr(lang, "Duplo clique", "Double click", "双击").into()));
                        entries.push((Some(41), action_label(lang, 41)));
                        entries.push((Some(44), action_label(lang, 44)));
                        entries.push((Some(39), action_label(lang, 39)));
                        entries.push((None, tr(lang, "Função FN", "FN function", "FN 功能").into()));
                    }
                    1 => {
                        for (pt, en, zh) in [
                            ("Navegador", "Browser", "浏览器"),
                            ("Player", "Player", "播放器"),
                            ("E-mail", "Mail", "邮件"),
                            ("Volume +", "Vol+", "音量 +"),
                            ("Volume −", "Vol-", "音量 −"),
                            ("Anterior", "Previous", "上一曲"),
                            ("Próxima", "Next", "下一曲"),
                            ("Mudo", "Mute", "静音"),
                            ("Reproduzir / Pausar", "Play/Pause", "播放 / 暂停"),
                            ("Calculadora", "Calculator", "计算器"),
                        ] {
                            entries.push((None, tr(lang, pt, en, zh).into()));
                        }
                    }
                    2 | 6 => {
                        // Macro & Convert K1 to a macro -> list all macros (including PUBG presets)
                        if self.panel.macros.is_empty() {
                            entries.push((
                                None,
                                tr(lang, "Nenhuma macro criada", "No macros yet", "暂无宏").into(),
                            ));
                        } else {
                            for m in &self.panel.macros {
                                entries.push((None, m.name.clone()));
                            }
                        }
                    }
                    3 => {
                        for (pt, en, zh) in [
                            ("Copiar", "Copy", "复制"),
                            ("Colar", "Paste", "粘贴"),
                            ("Meu Computador", "My Computer", "此电脑"),
                            ("Desfazer", "Undo", "撤销"),
                            ("Bloquear PC", "Lock PC", "锁定电脑"),
                            ("Fechar janela", "Close Window", "关闭窗口"),
                            ("Selecionar tudo", "Select ALL", "全选"),
                            ("Localizar", "Find", "查找"),
                        ] {
                            entries.push((None, tr(lang, pt, en, zh).into()));
                        }
                    }
                    4 => {
                        // Mode (exact 3 items from legacy M355 menu)
                        for (pt, en, zh) in [
                            ("Game I", "Game I", "游戏 I"),
                            ("Game II", "Game II", "游戏 II"),
                            ("Game III", "Game III", "游戏 III"),
                        ] {
                            entries.push((None, tr(lang, pt, en, zh).into()));
                        }
                    }
                    _ => {
                        // PUBG (exact 11 weapons / scope presets from legacy M355 menu)
                        for (pt, en, zh) in [
                            ("AKM", "AKM", "AKM"),
                            ("M16", "M16", "M16"),
                            ("M4", "M4", "M4"),
                            ("UMP9", "UMP9", "UMP9"),
                            ("SCAR-L", "SCAR-L", "SCAR-L"),
                            ("TOMPSON", "TOMPSON", "TOMPSON"),
                            ("UZI", "UZI", "UZI"),
                            ("556 bullets", "556 bullets", "556 子弹"),
                            ("556 4x scope", "556 4 times scope", "556 四倍镜"),
                            ("762 bullets", "762 bullets", "762 子弹"),
                            ("762 4x scope", "762 4 times scope", "762 四倍镜"),
                        ] {
                            entries.push((None, tr(lang, pt, en, zh).into()));
                        }
                    }
                }

                let sub_h = 16.0 + entries.len() as f32 * (row_h + 2.0);
                let sub_y = sub_anchor_y
                    .clamp(screen.top() + 54.0, (screen.bottom() - sub_h - 14.0).max(54.0));

                let sub_resp = egui::Area::new(Id::new("btn_action_subflyout"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(sub_x, sub_y))
                    .show(&ctx, |ui| {
                        Frame::new()
                            .fill(Color32::from_rgba_premultiplied(15, 16, 22, 248))
                            .stroke(Stroke::new(1.0_f32, RED_BORDER))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(8, 8))
                            .show(ui, |ui| {
                                ui.set_width(sub_w - 16.0);
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let current_code = self.panel.draft.buttons[btn_idx];
                                let current_override = self.button_overrides[btn_idx].clone();
                                for (opt_code, title) in entries {
                                    let selected = if let Some(code) = opt_code {
                                        current_override.is_none() && current_code == code
                                    } else {
                                        current_override.as_deref() == Some(title.as_str())
                                    };
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), row_h),
                                        Sense::click(),
                                    );
                                    let bg = if selected {
                                        RED_FILL
                                    } else if resp.hovered() {
                                        BG_CONTROL_HOVER
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    if bg != Color32::TRANSPARENT {
                                        ui.painter().rect_filled(r, CornerRadius::same(6), bg);
                                    }
                                    if selected {
                                        ui.painter().rect_stroke(
                                            r,
                                            CornerRadius::same(6),
                                            Stroke::new(1.0_f32, RED_BORDER),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    let fg = if selected || resp.hovered() {
                                        Color32::WHITE
                                    } else {
                                        TEXT_PRIMARY
                                    };
                                    ui.painter().text(
                                        Pos2::new(r.left() + 10.0, r.center().y),
                                        Align2::LEFT_CENTER,
                                        &title,
                                        if selected {
                                            font_semibold(12.5)
                                        } else {
                                            font_regular(12.5)
                                        },
                                        fg,
                                    );
                                    if resp.clicked() {
                                        if let Some(code) = opt_code {
                                            self.panel.draft.buttons[btn_idx] = code;
                                            self.button_overrides[btn_idx] = None;
                                        } else {
                                            self.button_overrides[btn_idx] = Some(title.clone());
                                        }
                                        if self.active_profile < self.profiles.len() {
                                            self.profiles[self.active_profile].button_overrides =
                                                self.button_overrides.clone();
                                            let _ = save_profiles(&self.profiles);
                                        }
                                        close_menu = true;
                                    }
                                }
                            });
                    });
                sub_rect_opt = Some(sub_resp.response.rect);
            }

            if ctx.input(|i| i.pointer.primary_clicked())
                && let Some(pos) = ctx.input(|i| i.pointer.interact_pos())
                && !area_resp.response.rect.contains(pos)
                && !anchor.contains(pos)
                && !sub_rect_opt.is_some_and(|sr| sr.contains(pos))
            {
                close_menu = true;
            }
            if close_menu {
                self.open_button_menu = None;
                self.open_button_submenu = None;
            }
        }

        Self::card(ui, 12, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 32.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Intervalo de disparo",
                            "Fire interval",
                            "火力键间隔",
                        ))
                        .font(font_semibold(15.0))
                        .color(TEXT_PRIMARY),
                    );
                    ui.add_space(16.0);
                    let step = (self.panel.draft.fire_ms / 8).clamp(1, 37);
                    let mut val = step as f32;
                    let slider_w = (ui.available_width() - 120.0).clamp(160.0, 380.0);
                    if custom_slider(ui, &mut val, 1.0..=37.0, slider_w) {
                        self.panel.draft.fire_ms = (val.round() as u16).clamp(1, 37) * 8;
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} ms", self.panel.draft.fire_ms))
                                .font(font_semibold(14.0))
                                .color(TEXT_PRIMARY),
                        );
                    });
                },
            );
        });
    }

    fn macros(&mut self, ui: &mut egui::Ui) {
        let lang = self.prefs.lang;
        self.page_header(
            ui,
            tr(lang, "Macros", "Macros", "宏管理"),
            tr(
                lang,
                "Crie, grave, edite e remova sequências de teclas salvas neste computador.",
                "Create, record, edit, and remove key sequences saved on this PC.",
                "创建、录制、编辑并删除保存在此电脑上的按键宏序列。",
            ),
        );
        ui.add_space(6.0);

        let total_w = ui.available_width();
        let gap = 12.0;
        let left_w = 296.0_f32.min(total_w * 0.36);
        let right_w = (total_w - left_w - gap).max(320.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            // Left pane: Biblioteca de macros (fixed 296px)
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 408.0),
                egui::Layout::top_down(Align::LEFT),
                |ui| {
                    Self::card(ui, 16, |ui| {
                        ui.horizontal(|ui| {
                            ui_icon(ui, 2, RED);
                            ui.label(
                                RichText::new(tr(lang, "Biblioteca", "Library", "宏库"))
                                    .font(font_semibold(15.5))
                                    .color(TEXT_PRIMARY),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        self.panel.macros.len(),
                                        tr(lang, "salvas", "saved", "个已保存")
                                    ))
                                    .font(font_regular(12.0))
                                    .color(TEXT_MUTED),
                                );
                            });
                        });

                        ui.add_space(6.0);
                        // Folder creation row (+ Pasta)
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let btn_w = 84.0;
                            let input_w = (ui.available_width() - btn_w - 6.0).max(90.0);
                            let f_resp = styled_text_input(
                                ui,
                                &mut self.new_folder_name,
                                tr(lang, "Nova pasta...", "New folder...", "新建文件夹..."),
                                input_w,
                                30.0,
                                28,
                                true,
                            );
                            let f_enter = f_resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if animated_icon_button(
                                ui,
                                "new_folder_btn",
                                ActionIcon::Plus,
                                tr(lang, "Pasta", "Folder", "文件夹"),
                                btn_w,
                                30.0,
                                true,
                                false,
                            ) || f_enter
                            {
                                let fname = self.new_folder_name.trim().to_owned();
                                if !fname.is_empty() {
                                    if !self.extra_folders.contains(&fname) {
                                        self.extra_folders.push(fname.clone());
                                    }
                                    self.active_folder = fname;
                                    self.new_folder_name.clear();
                                }
                            }
                        });

                        ui.add_space(6.0);
                        // Macro creation inside active folder
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let btn_w = 84.0;
                            let input_w = (ui.available_width() - btn_w - 6.0).max(90.0);
                            let input_resp = styled_text_input(
                                ui,
                                &mut self.name,
                                tr(lang, "Nova macro...", "New macro...", "新建宏..."),
                                input_w,
                                34.0,
                                48,
                                true,
                            );
                            let enter = input_resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));

                            if animated_icon_button(
                                ui,
                                "nova_macro",
                                ActionIcon::Plus,
                                tr(lang, "Criar", "Create", "创建"),
                                btn_w,
                                34.0,
                                true,
                                true,
                            ) || enter
                            {
                                let trimmed = self.name.trim().to_owned();
                                let short = if trimmed.is_empty() {
                                    format!("Macro {}", self.panel.macros.len() + 1)
                                } else {
                                    trimmed
                                };
                                let folder = if self.active_folder.is_empty() {
                                    "Geral".to_owned()
                                } else {
                                    self.active_folder.clone()
                                };
                                let full_name = if short.contains(" / ") {
                                    short
                                } else {
                                    format!("{folder} / {short}")
                                };
                                self.name.clear();
                                self.collapsed_folders.remove(&folder);
                                self.panel.macros.push(LocalMacro {
                                    name: full_name,
                                    repeat_count: "1".into(),
                                    ..Default::default()
                                });
                                self.selected_macro = Some(self.panel.macros.len() - 1);
                                self.panel.recording_since = None;
                                self.panel.store_macros();
                            }
                        });

                        ui.add_space(8.0);
                        let mut delete_idx: Option<usize> = None;

                        // Collect unique folders preserving order (PUBG first)
                        let mut folders: Vec<String> = Vec::new();
                        for m in &self.panel.macros {
                            let f = m
                                .name
                                .split_once(" / ")
                                .map(|(f, _)| f.to_owned())
                                .unwrap_or_else(|| "Geral".into());
                            if !folders.contains(&f) {
                                folders.push(f);
                            }
                        }
                        for ef in &self.extra_folders {
                            if !folders.contains(ef) {
                                folders.push(ef.clone());
                            }
                        }

                        egui::ScrollArea::vertical()
                            .id_salt("modern-macro-list")
                            .max_height(254.0)
                            .min_scrolled_height(254.0)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let mut select_idx: Option<usize> = None;

                                for folder in &folders {
                                    let is_collapsed = self.collapsed_folders.contains(folder);
                                    let is_active_folder = self.active_folder == *folder;
                                    let row_w = ui.available_width();
                                    let (frect, fresp) = ui.allocate_exact_size(
                                        Vec2::new(row_w, 30.0),
                                        Sense::click(),
                                    );
                                    let fbg = if is_active_folder {
                                        Color32::from_rgba_premultiplied(72, 18, 28, 175)
                                    } else if fresp.hovered() {
                                        BG_CONTROL_HOVER
                                    } else {
                                        BG_CONTROL
                                    };
                                    ui.painter()
                                        .rect_filled(frect, CornerRadius::same(7), fbg);
                                    ui.painter().rect_stroke(
                                        frect,
                                        CornerRadius::same(7),
                                        Stroke::new(
                                            1.0_f32,
                                            if is_active_folder {
                                                RED_BORDER
                                            } else {
                                                BORDER_SUBTLE
                                            },
                                        ),
                                        StrokeKind::Inside,
                                    );

                                    // Chevron + Folder icon + Folder name
                                    let chev = if is_collapsed { "▸" } else { "▾" };
                                    ui.painter().text(
                                        Pos2::new(frect.left() + 10.0, frect.center().y),
                                        Align2::LEFT_CENTER,
                                        chev,
                                        font_semibold(12.0),
                                        RED,
                                    );
                                    draw_action_icon(
                                        ui.painter(),
                                        Pos2::new(frect.left() + 28.0, frect.center().y),
                                        ActionIcon::Copy,
                                        if is_active_folder { Color32::WHITE } else { RED },
                                    );
                                    ui.painter().text(
                                        Pos2::new(frect.left() + 42.0, frect.center().y),
                                        Align2::LEFT_CENTER,
                                        folder,
                                        font_semibold(13.0),
                                        Color32::WHITE,
                                    );

                                    if fresp.clicked() {
                                        self.active_folder = folder.clone();
                                        if is_collapsed {
                                            self.collapsed_folders.remove(folder);
                                        } else {
                                            self.collapsed_folders.insert(folder.clone());
                                        }
                                    }

                                    if is_collapsed {
                                        continue;
                                    }

                                    // Indented sub-macros belonging to this folder
                                    for (index, item) in self.panel.macros.iter().enumerate() {
                                        let (item_folder, short_name) = item
                                            .name
                                            .split_once(" / ")
                                            .unwrap_or(("Geral", item.name.as_str()));
                                        if item_folder != folder {
                                            continue;
                                        }

                                        let selected = self.selected_macro == Some(index);
                                        let indent = 14.0;
                                        let (full_r, _) = ui.allocate_exact_size(
                                            Vec2::new(row_w, 36.0),
                                            Sense::hover(),
                                        );
                                        let rect = Rect::from_min_max(
                                            Pos2::new(full_r.left() + indent, full_r.top()),
                                            full_r.max,
                                        );
                                        let resp = ui.interact(
                                            rect,
                                            Id::new(("macro_row_click", index)),
                                            Sense::click(),
                                        );
                                        let del_rect = Rect::from_center_size(
                                            Pos2::new(rect.right() - 18.0, rect.center().y),
                                            Vec2::splat(24.0),
                                        );
                                        let del_resp = ui
                                            .interact(
                                                del_rect,
                                                Id::new(("del_macro_row", index)),
                                                Sense::click(),
                                            )
                                            .on_hover_text(tr(
                                                lang,
                                                "Remover macro",
                                                "Remove macro",
                                                "删除宏",
                                            ));

                                        let row_id = Id::new(("macro_row", index));
                                        let act_t = ui
                                            .ctx()
                                            .animate_bool_responsive(row_id.with("act"), selected);
                                        let hov_t = ui.ctx().animate_bool_responsive(
                                            row_id.with("hov"),
                                            resp.hovered() && !del_resp.hovered(),
                                        );

                                        let fill = lerp_color(
                                            lerp_color(Color32::TRANSPARENT, BG_CONTROL_HOVER, hov_t),
                                            lerp_color(RED_FILL, RED_FILL_HOVER, hov_t * 0.5),
                                            act_t,
                                        );
                                        if act_t > 0.01 || hov_t > 0.01 {
                                            ui.painter().rect_filled(
                                                rect,
                                                CornerRadius::same(7),
                                                fill,
                                            );
                                        }
                                        if act_t > 0.05 {
                                            ui.painter().rect_stroke(
                                                rect,
                                                CornerRadius::same(7),
                                                Stroke::new(1.0_f32, RED_BORDER),
                                                StrokeKind::Inside,
                                            );
                                        }

                                        // Tree connector line on left
                                        ui.painter().line_segment(
                                            [
                                                Pos2::new(full_r.left() + 6.0, full_r.top()),
                                                Pos2::new(full_r.left() + 6.0, full_r.bottom()),
                                            ],
                                            Stroke::new(1.0_f32, BORDER_CONTROL),
                                        );
                                        ui.painter().line_segment(
                                            [
                                                Pos2::new(full_r.left() + 6.0, rect.center().y),
                                                Pos2::new(rect.left() - 2.0, rect.center().y),
                                            ],
                                            Stroke::new(1.0_f32, BORDER_CONTROL),
                                        );

                                        draw_action_icon(
                                            ui.painter(),
                                            Pos2::new(rect.left() + 14.0, rect.center().y),
                                            ActionIcon::Bolt,
                                            if selected { Color32::WHITE } else { RED },
                                        );
                                        ui.painter().text(
                                            Pos2::new(rect.left() + 28.0, rect.center().y - 5.0),
                                            Align2::LEFT_CENTER,
                                            short_name,
                                            font_semibold(12.5),
                                            if selected {
                                                Color32::WHITE
                                            } else {
                                                TEXT_PRIMARY
                                            },
                                        );
                                        ui.painter().text(
                                            Pos2::new(rect.left() + 28.0, rect.center().y + 8.0),
                                            Align2::LEFT_CENTER,
                                            format!("{} ev.", item.events.len()),
                                            font_regular(10.5),
                                            if selected {
                                                Color32::from_rgb(245, 205, 210)
                                            } else {
                                                TEXT_MUTED
                                            },
                                        );

                                        if del_resp.hovered() {
                                            ui.painter().rect_filled(
                                                del_rect,
                                                CornerRadius::same(6),
                                                Color32::from_rgba_unmultiplied(220, 34, 54, 180),
                                            );
                                        }
                                        draw_action_icon(
                                            ui.painter(),
                                            del_rect.center(),
                                            ActionIcon::Trash,
                                            if del_resp.hovered() {
                                                Color32::WHITE
                                            } else if selected {
                                                Color32::from_rgb(245, 200, 206)
                                            } else {
                                                TEXT_MUTED
                                            },
                                        );

                                        if del_resp.clicked() {
                                            delete_idx = Some(index);
                                        } else if resp.clicked() {
                                            self.active_folder = folder.clone();
                                            select_idx = Some(index);
                                        }
                                    }
                                }
                                if let Some(idx) = select_idx {
                                    self.selected_macro = Some(idx);
                                    if self.panel.recording_since.take().is_some() {
                                        self.panel.store_macros();
                                    }
                                }
                            });

                        if let Some(idx) = delete_idx {
                            self.panel.recording_since = None;
                            self.panel.macros.remove(idx);
                            self.selected_macro = if self.panel.macros.is_empty() {
                                None
                            } else {
                                Some(idx.min(self.panel.macros.len() - 1))
                            };
                            self.panel.store_macros();
                        }
                    });
                },
            );

            // Right pane: Editor de macro (remaining width)
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 408.0),
                egui::Layout::top_down(Align::LEFT),
                |ui| {
                    Self::card(ui, 16, |ui| {
                        let Some(sel_idx) = self.selected_macro else {
                            ui.add_space(120.0);
                            ui.vertical_centered(|ui| {
                                ui_icon(ui, 2, TEXT_MUTED);
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("Nenhuma macro selecionada")
                                        .font(font_semibold(15.0))
                                        .color(TEXT_SECONDARY),
                                );
                                ui.label(
                                    RichText::new("Crie uma nova macro na biblioteca à esquerda para gravar e editar eventos.")
                                        .font(font_regular(12.5))
                                        .color(TEXT_MUTED),
                                );
                            });
                            ui.add_space(120.0);
                            return;
                        };
                        let Some(item) = self.panel.macros.get_mut(sel_idx) else {
                            return;
                        };

                        let mut modified = false;
                        let mut remove_current = false;
                        let recording = self.panel.recording_since.is_some();

                        // Row 1: Editable macro name (34px) + Remover button (34px)
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let del_w = 104.0;
                            let name_w = (ui.available_width() - del_w - 8.0).max(160.0);
                            let resp = styled_text_input(
                                ui,
                                &mut item.name,
                                tr(lang, "Nome da macro", "Macro name", "宏名称"),
                                name_w,
                                34.0,
                                48,
                                !recording,
                            );
                            if resp.changed() {
                                modified = true;
                            }
                            if animated_icon_button(
                                ui,
                                "del_macro_editor",
                                ActionIcon::Trash,
                                tr(lang, "Remover", "Remove", "删除"),
                                del_w,
                                34.0,
                                !recording,
                                false,
                            ) {
                                remove_current = true;
                            }
                        });

                        if let Some(mut last) = self.panel.recording_since {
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
                                        let now = Instant::now();
                                        let elapsed = now.duration_since(last).as_millis();
                                        if elapsed > 0 {
                                            item.events.push(format!("Delay  {elapsed} ms"));
                                        }
                                        item.events.push(format!(
                                            "{key:?}  {}",
                                            if *pressed { "Down" } else { "Up" }
                                        ));
                                        last = now;
                                    }
                                }
                            });
                            if ui.input(|input| input.focused) {
                                self.panel.recording_since = Some(last);
                            } else {
                                self.panel.recording_since = None;
                                modified = true;
                            }
                        }

                        // Row 2: Action toolbar (single clean line, all 34px tall)
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if animated_icon_button(
                                ui,
                                "rec_macro",
                                if recording {
                                    ActionIcon::Stop
                                } else {
                                    ActionIcon::Record
                                },
                                if recording {
                                    tr(lang, "Parar", "Stop", "停止")
                                } else {
                                    tr(lang, "Gravar", "Record", "录制")
                                },
                                96.0,
                                34.0,
                                true,
                                recording,
                            ) {
                                if self.panel.recording_since.take().is_none() {
                                    self.panel.recording_since = Some(Instant::now());
                                } else {
                                    modified = true;
                                }
                            }
                            if animated_icon_button(
                                ui,
                                "pause_macro",
                                ActionIcon::Clock,
                                tr(lang, "Pausa 50ms", "Delay 50ms", "延迟 50ms"),
                                114.0,
                                34.0,
                                !recording,
                                false,
                            ) {
                                item.events.push("Delay  50 ms".into());
                                modified = true;
                            }
                            if animated_icon_button(
                                ui,
                                "pop_macro",
                                ActionIcon::Undo,
                                tr(lang, "Desfazer", "Undo", "撤销"),
                                102.0,
                                34.0,
                                !recording && !item.events.is_empty(),
                                false,
                            ) {
                                modified |= item.events.pop().is_some();
                            }
                            if animated_icon_button(
                                ui,
                                "clear_macro",
                                ActionIcon::Reset,
                                tr(lang, "Limpar", "Clear", "清空"),
                                92.0,
                                34.0,
                                !recording && !item.events.is_empty(),
                                false,
                            ) {
                                item.events.clear();
                                modified = true;
                            }
                        });

                        if recording {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("● Gravando teclas... pressione teclas no teclado e clique em Parar.")
                                    .font(font_semibold(12.5))
                                    .color(RED),
                            );
                        }

                        // Row 3: Event timeline inset box
                        ui.add_space(6.0);
                        Frame::new()
                            .fill(BG_CONTROL)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .id_salt("modern-macro-events")
                                    .max_height(198.0)
                                    .min_scrolled_height(198.0)
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing.y = 4.0;
                                        if item.events.is_empty() {
                                            ui.label(
                                                RichText::new("Sem eventos gravados. Clique em Gravar ou adicione uma pausa.")
                                                    .font(font_regular(12.5))
                                                    .color(TEXT_MUTED),
                                            );
                                        } else {
                                            for (i, event) in item.events.iter().enumerate() {
                                                let is_delay = event.starts_with("Delay");
                                                let is_down = event.ends_with("Down");
                                                let (tag, tag_col) = if is_delay {
                                                    ("DELAY", TEXT_MUTED)
                                                } else if is_down {
                                                    ("DOWN", RED)
                                                } else {
                                                    ("UP", Color32::from_rgb(120, 178, 240))
                                                };
                                                ui.horizontal(|ui| {
                                                    ui.add_sized(
                                                        Vec2::new(26.0, 20.0),
                                                        egui::Label::new(
                                                            RichText::new(format!("{:02}", i + 1))
                                                                .font(font_regular(11.5))
                                                                .color(TEXT_MUTED),
                                                        ),
                                                    );
                                                    ui.add_sized(
                                                        Vec2::new(48.0, 20.0),
                                                        egui::Label::new(
                                                            RichText::new(tag)
                                                                .font(font_semibold(11.0))
                                                                .color(tag_col),
                                                        ),
                                                    );
                                                    ui.label(
                                                        RichText::new(event)
                                                            .font(font_regular(13.0))
                                                            .color(TEXT_PRIMARY),
                                                    );
                                                });
                                            }
                                        }
                                    });
                            });

                        // Row 4: Footer (Repetição + Repeat Count 34px + Salvar 34px)
                        ui.add_space(8.0);
                        let modes = [
                            tr(lang, "Enquanto pressionado", "While held", "按住时循环"),
                            tr(lang, "Até o próximo clique", "Until next click", "直到下次点击"),
                            tr(lang, "Número de vezes", "Repeat count", "指定次数"),
                        ];
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), 34.0),
                            egui::Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.label(
                                    RichText::new(tr(lang, "Repetição", "Repeat", "循环方式"))
                                        .font(font_semibold(13.0))
                                        .color(TEXT_SECONDARY),
                                );
                                let prev_repeat = item.repeat;
                                egui::ComboBox::from_id_salt("modern-repeat")
                                    .width(184.0)
                                    .height(34.0)
                                    .selected_text(modes[item.repeat.min(2)])
                                    .show_ui(ui, |ui| {
                                        for (i, label) in modes.into_iter().enumerate() {
                                            ui.selectable_value(&mut item.repeat, i, label);
                                        }
                                    });
                                if item.repeat != prev_repeat {
                                    modified = true;
                                }
                                if item.repeat == 2 {
                                    if styled_text_input(
                                        ui,
                                        &mut item.repeat_count,
                                        "1",
                                        58.0,
                                        34.0,
                                        3,
                                        !recording,
                                    )
                                    .changed()
                                    {
                                        modified = true;
                                    }
                                }
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if animated_icon_button(
                                        ui,
                                        "save_macro",
                                        ActionIcon::Save,
                                        tr(lang, "Salvar", "Save", "保存"),
                                        96.0,
                                        34.0,
                                        !recording,
                                        true,
                                    ) {
                                        modified = true;
                                    }
                                });
                            },
                        );

                        if remove_current {
                            self.panel.recording_since = None;
                            self.panel.macros.remove(sel_idx);
                            self.selected_macro = if self.panel.macros.is_empty() {
                                None
                            } else {
                                Some(sel_idx.min(self.panel.macros.len() - 1))
                            };
                            self.panel.store_macros();
                        } else if modified {
                            self.panel.store_macros();
                        }
                    });
                },
            );
        });
    }

    fn profiles(&mut self, ui: &mut egui::Ui) {
        let lang = self.prefs.lang;
        self.page_header(
            ui,
            tr(lang, "Perfis", "Profiles", "配置文件"),
            tr(
                lang,
                "Crie, organize, exporte e importe perfis completos do M355.",
                "Create, organize, export, and import full M355 profiles.",
                "创建、整理、导出并导入完整的 M355 配置文件。",
            ),
        );
        ui.add_space(6.0);

        // Keep active profile synced with current draft
        if self.active_profile < self.profiles.len() {
            self.profiles[self.active_profile].settings = self.panel.draft;
        }

        // Top toolbar card: Create new profile + Import / Export
        Self::card(ui, 13, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 34.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui_icon(ui, 3, RED);
                    let input_w = (ui.available_width() - 376.0).clamp(150.0, 290.0);
                    let input_resp = styled_text_input(
                        ui,
                        &mut self.new_profile_name,
                        tr(lang, "Nome do novo perfil...", "New profile name...", "新配置名称..."),
                        input_w,
                        34.0,
                        48,
                        true,
                    );
                    let enter = input_resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    if animated_icon_button(
                        ui,
                        "new_profile_btn",
                        ActionIcon::Plus,
                        tr(lang, "Novo perfil", "New profile", "新建配置"),
                        116.0,
                        34.0,
                        true,
                        true,
                    ) || enter
                    {
                        let trimmed = self.new_profile_name.trim().to_owned();
                        let name = if trimmed.is_empty() {
                            format!("Perfil {}", self.profiles.len() + 1)
                        } else {
                            trimmed
                        };
                        self.new_profile_name.clear();
                        self.profiles.push(SavedProfile {
                            name: name.clone(),
                            settings: self.panel.draft,
                            button_overrides: self.button_overrides.clone(),
                        });
                        self.active_profile = self.profiles.len() - 1;
                        self.profile_notice = match save_profiles(&self.profiles) {
                            Ok(()) => format!("Perfil \"{name}\" criado e salvo."),
                            Err(e) => e,
                        };
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if animated_icon_button(
                            ui,
                            "export_profile_btn",
                            ActionIcon::Export,
                            tr(lang, "Exportar", "Export", "导出"),
                            106.0,
                            34.0,
                            self.active_profile < self.profiles.len(),
                            false,
                        ) {
                            let current = &self.profiles[self.active_profile];
                            let safe_name: String = current
                                .name
                                .chars()
                                .map(|c| {
                                    if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                                        c
                                    } else {
                                        '_'
                                    }
                                })
                                .collect();
                            let default_file = format!("{}.json", safe_name.trim());
                            if let Some(path) = pick_save_json_path(&default_file) {
                                self.profile_notice = match serde_json::to_vec_pretty(current)
                                    .map_err(|e| e.to_string())
                                    .and_then(|bytes| {
                                        std::fs::write(&path, bytes).map_err(|e| e.to_string())
                                    }) {
                                    Ok(()) => format!("Perfil exportado para {}", path.display()),
                                    Err(e) => format!("Falha ao exportar: {e}"),
                                };
                            }
                        }

                        if animated_icon_button(
                            ui,
                            "import_profile_btn",
                            ActionIcon::Import,
                            tr(lang, "Importar", "Import", "导入"),
                            106.0,
                            34.0,
                            true,
                            false,
                        ) && let Some(path) = pick_open_json_path()
                        {
                            self.profile_notice = match std::fs::read(&path)
                                .map_err(|e| e.to_string())
                                .and_then(|bytes| {
                                    serde_json::from_slice::<ProfileImport>(&bytes)
                                        .map_err(|e| format!("JSON inválido: {e}"))
                                }) {
                                Ok(ProfileImport::Single(mut imported)) => {
                                    if imported.name.trim().is_empty() {
                                        imported.name =
                                            format!("Importado {}", self.profiles.len() + 1);
                                    }
                                    let imported_name = imported.name.clone();
                                    self.panel.draft = imported.settings;
                                    self.dpi_edit =
                                        (imported.settings.dpi.active as usize).min(3);
                                    self.profiles.push(imported);
                                    self.active_profile = self.profiles.len() - 1;
                                    let _ = save_profiles(&self.profiles);
                                    format!("Perfil \"{imported_name}\" importado e ativado.")
                                }
                                Ok(ProfileImport::List(list)) if !list.is_empty() => {
                                    let count = list.len();
                                    for item in list {
                                        self.profiles.push(item);
                                    }
                                    self.active_profile = self.profiles.len() - 1;
                                    self.panel.draft =
                                        self.profiles[self.active_profile].settings;
                                    self.dpi_edit =
                                        (self.panel.draft.dpi.active as usize).min(3);
                                    let _ = save_profiles(&self.profiles);
                                    format!("{count} perfis importados com sucesso.")
                                }
                                Ok(ProfileImport::List(_)) => "Arquivo sem perfis válidos.".into(),
                                Err(e) => format!("Falha ao importar: {e}"),
                            };
                        }
                    });
                },
            );
        });

        // Grid of profile cards
        Self::card(ui, 16, |ui| {
            let cols = 3usize;
            let gap = 12.0;
            let card_w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).max(150.0);
            let mut switch_to: Option<usize> = None;

            for chunk_start in (0..self.profiles.len()).step_by(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for index in chunk_start..(chunk_start + cols).min(self.profiles.len()) {
                        let prof = &self.profiles[index];
                        let active = self.active_profile == index;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(card_w, 72.0), Sense::click());

                        let id = Id::new(("profile_card", index));
                        let act_t = ui.ctx().animate_bool_responsive(id.with("act"), active);
                        let hov_t = ui
                            .ctx()
                            .animate_bool_responsive(id.with("hov"), resp.hovered());
                        let prs_t = ui.ctx().animate_bool_responsive(
                            id.with("prs"),
                            resp.is_pointer_button_down_on(),
                        );

                        let draw_rect = rect.shrink(prs_t * 1.4);
                        let fill = lerp_color(
                            lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t),
                            lerp_color(RED_FILL, RED_FILL_HOVER, hov_t * 0.65),
                            act_t,
                        );
                        let border = lerp_color(
                            lerp_color(BORDER_CONTROL, RED_BORDER, hov_t * 0.55),
                            lerp_color(RED_BORDER, RED, hov_t),
                            act_t,
                        );

                        ui.painter()
                            .rect_filled(draw_rect, CornerRadius::same(8), fill);
                        ui.painter().rect_stroke(
                            draw_rect,
                            CornerRadius::same(8),
                            Stroke::new(1.0_f32, border),
                            StrokeKind::Inside,
                        );
                        if hov_t > 0.05 {
                            paint_button_sheen(ui, draw_rect, CornerRadius::same(8), hov_t * 0.55);
                        }

                        // Profile icon + Name
                        draw_icon(
                            ui.painter(),
                            Pos2::new(draw_rect.left() + 22.0, draw_rect.top() + 24.0),
                            3,
                            if active { Color32::WHITE } else { RED },
                        );
                        ui.painter().text(
                            Pos2::new(draw_rect.left() + 42.0, draw_rect.top() + 24.0),
                            Align2::LEFT_CENTER,
                            &prof.name,
                            font_semibold(15.0),
                            if active { Color32::WHITE } else { TEXT_PRIMARY },
                        );

                        // Active badge dot on top right
                        if active {
                            ui.painter().circle_filled(
                                Pos2::new(draw_rect.right() - 16.0, draw_rect.top() + 22.0),
                                4.0,
                                Color32::WHITE,
                            );
                        }

                        // Summary telemetry line (Polling Hz • Active DPI • Pointer speed)
                        let active_dpi_idx = (prof.settings.dpi.active as usize).min(3);
                        let active_dpi = device::DPI_STEPS
                            .iter()
                            .find(|&&(c, _)| c == prof.settings.dpi.codes[active_dpi_idx])
                            .map(|&(_, v)| v)
                            .unwrap_or(1200);
                        let summary = format!(
                            "{} Hz  •  {} DPI  •  Vel. {}",
                            prof.settings.rate, active_dpi, prof.settings.pointer
                        );
                        ui.painter().text(
                            Pos2::new(draw_rect.left() + 16.0, draw_rect.bottom() - 18.0),
                            Align2::LEFT_CENTER,
                            summary,
                            font_regular(12.0),
                            if active {
                                Color32::from_rgb(245, 206, 212)
                            } else {
                                TEXT_MUTED
                            },
                        );

                        if resp.clicked() && !active {
                            switch_to = Some(index);
                        }
                    }
                });
                if chunk_start + cols < self.profiles.len() {
                    ui.add_space(4.0);
                }
            }

            if let Some(next_idx) = switch_to {
                self.active_profile = next_idx;
                self.panel.draft = self.profiles[next_idx].settings;
                self.button_overrides = self.profiles[next_idx].button_overrides.clone();
                self.dpi_edit = (self.panel.draft.dpi.active as usize).min(3);
                self.profile_notice = format!("Perfil \"{}\" carregado no rascunho.", self.profiles[next_idx].name);
            }
        });

        // Selected profile actions card (Rename, Duplicate, Reset, Delete)
        if self.active_profile < self.profiles.len() {
            Self::card(ui, 13, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 34.0),
                    egui::Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Perfil selecionado",
                                "Selected profile",
                                "当前配置",
                            ))
                            .font(font_semibold(13.5))
                            .color(TEXT_SECONDARY),
                        );
                        let name_resp = styled_text_input(
                            ui,
                            &mut self.profiles[self.active_profile].name,
                            tr(lang, "Nome do perfil", "Profile name", "配置名称"),
                            210.0,
                            34.0,
                            48,
                            true,
                        );
                        if name_resp.changed() {
                            let _ = save_profiles(&self.profiles);
                        }

                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let can_delete = self.profiles.len() > 1;
                            if animated_icon_button(
                                ui,
                                "delete_profile_btn",
                                ActionIcon::Trash,
                                tr(lang, "Remover", "Remove", "删除"),
                                102.0,
                                34.0,
                                can_delete,
                                false,
                            ) {
                                let removed = self.profiles.remove(self.active_profile).name;
                                self.active_profile =
                                    self.active_profile.min(self.profiles.len() - 1);
                                self.panel.draft = self.profiles[self.active_profile].settings;
                                self.dpi_edit = (self.panel.draft.dpi.active as usize).min(3);
                                let _ = save_profiles(&self.profiles);
                                self.profile_notice = format!("Perfil \"{removed}\" removido.");
                            }

                            if animated_icon_button(
                                ui,
                                "reset_profile_btn",
                                ActionIcon::Reset,
                                tr(lang, "Padrão", "Defaults", "重置"),
                                96.0,
                                34.0,
                                true,
                                false,
                            ) {
                                self.panel.draft = Settings::default();
                                self.profiles[self.active_profile].settings = self.panel.draft;
                                self.dpi_edit = (self.panel.draft.dpi.active as usize).min(3);
                                let _ = save_profiles(&self.profiles);
                                self.profile_notice =
                                    "Valores padrão restaurados no perfil atual.".into();
                            }

                            if animated_icon_button(
                                ui,
                                "dup_profile_btn",
                                ActionIcon::Copy,
                                tr(lang, "Duplicar", "Duplicate", "复制"),
                                102.0,
                                34.0,
                                true,
                                false,
                            ) {
                                let mut clone = self.profiles[self.active_profile].clone();
                                clone.name.push_str(" (cópia)");
                                let clone_name = clone.name.clone();
                                self.profiles.push(clone);
                                self.active_profile = self.profiles.len() - 1;
                                let _ = save_profiles(&self.profiles);
                                self.profile_notice = format!("Perfil \"{clone_name}\" criado.");
                            }
                        });
                    },
                );

                if !self.profile_notice.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.profile_notice)
                            .font(font_regular(12.5))
                            .color(TEXT_MUTED),
                    );
                }
            });
        }
    }

    fn poll(&mut self) {
        let Some(receiver) = &self.panel.pending else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(settings)) => {
                self.panel.draft = settings;
                self.panel.loaded = Some(settings);
                self.dpi_edit = (settings.dpi.active as usize).min(3);
                if self.active_profile < self.profiles.len() {
                    self.profiles[self.active_profile].settings = settings;
                    let _ = save_profiles(&self.profiles);
                }
                self.panel.status = if std::mem::take(&mut self.applying) {
                    "Configuração aplicada e confirmada.".into()
                } else {
                    String::new()
                };
                self.panel.pending = None;
            }
            Ok(Err(error)) => {
                self.applying = false;
                self.panel.status = error;
                self.panel.loaded = None;
                self.panel.pending = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.panel.status = "Operação USB interrompida.".into();
                self.panel.pending = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    fn update_cursor_fx(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let dt = ((now - self.last_frame) as f32).clamp(0.001, 0.05);
        self.last_frame = now;

        let screen = ctx.content_rect();
        let (pointer_pos, primary_pressed) =
            ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));

        let target = if let Some(pos) = pointer_pos {
            self.has_pointer = true;
            pos
        } else {
            // Subtle idle autoplay orbit when cursor is outside the window
            let t = now as f32 * 0.7;
            Pos2::new(
                screen.center().x + t.cos() * screen.width() * 0.24,
                screen.center().y + (t * 1.4).sin() * screen.height() * 0.20,
            )
        };

        if primary_pressed && let Some(pos) = pointer_pos {
            self.arc_bursts.push(ArcBurst {
                origin: pos,
                born: now,
                seed: (now * 137.3) as f32,
            });
        }
        self.arc_bursts.retain(|b| now - b.born < 0.30);

        let follow = 1.0 - (-22.0 * dt).exp();
        self.smooth_mouse = Pos2::new(
            self.smooth_mouse.x + (target.x - self.smooth_mouse.x) * follow,
            self.smooth_mouse.y + (target.y - self.smooth_mouse.y) * follow,
        );

        if let Some(first) = self.arc_trail.first_mut() {
            *first = self.smooth_mouse;
        }
        let lag = 1.0 - (-28.0 * dt).exp();
        for i in 1..self.arc_trail.len() {
            let prev = self.arc_trail[i - 1];
            let curr = self.arc_trail[i];
            self.arc_trail[i] = Pos2::new(
                curr.x + (prev.x - curr.x) * lag,
                curr.y + (prev.y - curr.y) * lag,
            );
        }
    }

    fn paint_arc_cursor(&self, ctx: &egui::Context) {
        if !self.has_pointer && self.arc_bursts.is_empty() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let t = now as f32;
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("arc_cursor")));

        let tip = self.arc_trail[0];
        let flicker = 0.78 + 0.22 * (t * 43.0).sin().abs();

        // 3 braided electric crimson filaments along the trailing arc
        let strand_specs: [(f32, f32, f32, Color32); 3] = [
            (
                1.0,
                3.2,
                2.0,
                Color32::from_rgba_unmultiplied(255, 68, 88, (235.0 * flicker) as u8),
            ),
            (
                -1.0,
                5.4,
                1.3,
                Color32::from_rgba_unmultiplied(220, 26, 48, (185.0 * flicker) as u8),
            ),
            (
                0.45,
                2.2,
                1.1,
                Color32::from_rgba_unmultiplied(255, 196, 204, (210.0 * flicker) as u8),
            ),
        ];

        for (strand_idx, &(phase_sign, amp, width, base_col)) in strand_specs.iter().enumerate() {
            let n = self.arc_trail.len();
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let p = self.arc_trail[i];
                let frac = i as f32 / (n - 1) as f32;
                let dir = if i + 1 < n {
                    (p - self.arc_trail[i + 1]).normalized()
                } else if i > 0 {
                    (self.arc_trail[i - 1] - p).normalized()
                } else {
                    Vec2::X
                };
                let perp = Vec2::new(-dir.y, dir.x);
                let braid = (frac * 9.0 - t * 24.0 + strand_idx as f32 * 2.1).sin() * phase_sign;
                let jitter = (hash11(i as f32 * 13.7 + (t * 28.0).floor() + strand_idx as f32 * 7.0)
                    - 0.5)
                    * 2.0;
                let offset = (braid * 0.65 + jitter * 0.55) * amp * (1.0 - frac * 0.75) * frac.sqrt();
                pts.push(p + perp * offset);
            }

            // Draw segmented tapering electric trail
            for i in 0..pts.len().saturating_sub(1) {
                let frac = i as f32 / (pts.len() - 1) as f32;
                let fade = (1.0 - frac).powf(1.35);
                let col = Color32::from_rgba_unmultiplied(
                    base_col.r(),
                    base_col.g(),
                    base_col.b(),
                    (base_col.a() as f32 * fade) as u8,
                );
                let w = (width * fade).max(0.45);
                painter.line_segment([pts[i], pts[i + 1]], Stroke::new(w, col));

                // Occasional short branching fork off the main filament
                if strand_idx == 0 && i > 1 && i < 8 {
                    let branch_seed = hash11(i as f32 * 31.3 + (t * 18.0).floor());
                    if branch_seed > 0.76 {
                        let angle = (branch_seed - 0.76) * 28.0 + t * 5.0;
                        let len = (7.0 + branch_seed * 12.0) * fade;
                        let fork_end =
                            pts[i] + Vec2::new(angle.cos() * len, angle.sin() * len);
                        painter.line_segment(
                            [pts[i], fork_end],
                            Stroke::new(
                                0.9_f32,
                                Color32::from_rgba_unmultiplied(255, 80, 96, (150.0 * fade) as u8),
                            ),
                        );
                    }
                }
            }
        }

        // Crackling crimson charge & soft glow at the cursor tip
        painter.circle_filled(
            tip,
            10.0,
            Color32::from_rgba_unmultiplied(220, 24, 46, (34.0 * flicker) as u8),
        );
        painter.circle_filled(
            tip,
            3.2,
            Color32::from_rgba_unmultiplied(255, 92, 108, (210.0 * flicker) as u8),
        );
        for k in 0..3 {
            let a = t * 9.5 + k as f32 * 2.094 + hash11((t * 16.0).floor() + k as f32) * 1.4;
            let r1 = 4.0 + hash11(a) * 3.0;
            let r2 = r1 + 4.5 + hash11(a + 3.1) * 5.0;
            let p1 = tip + Vec2::new(a.cos() * r1, a.sin() * r1);
            let p2 = tip + Vec2::new((a + 0.25).cos() * r2, (a + 0.25).sin() * r2);
            painter.line_segment(
                [p1, p2],
                Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(255, 76, 94, (155.0 * flicker) as u8),
                ),
            );
        }

        // Click discharge forked crimson bolts
        for burst in &self.arc_bursts {
            let age = ((now - burst.born) / 0.30).clamp(0.0, 1.0) as f32;
            let fade = 1.0 - age;
            let bolts = 6;
            for b in 0..bolts {
                let base_angle = (b as f32 / bolts as f32) * std::f32::consts::TAU
                    + hash11(burst.seed + b as f32) * 0.55;
                let mut cur = burst.origin;
                let max_len = 26.0 + 38.0 * age;
                for seg in 0..4 {
                    let seg_len = max_len / 4.0;
                    let jitter = (hash11(burst.seed + b as f32 * 11.0 + seg as f32 * 3.7) - 0.5)
                        * 0.85;
                    let ang = base_angle + jitter;
                    let next = cur + Vec2::new(ang.cos() * seg_len, ang.sin() * seg_len);
                    painter.line_segment(
                        [cur, next],
                        Stroke::new(
                            (1.8 * fade).max(0.5),
                            Color32::from_rgba_unmultiplied(255, 64, 82, (230.0 * fade) as u8),
                        ),
                    );
                    cur = next;
                }
            }
        }
    }
}

impl eframe::App for Modern {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.dwm_rounded {
            self.dwm_rounded = apply_dwm_rounded_corners();
        }
        self.poll();
        self.update_cursor_fx(ctx);
        // Keep 60fps smooth animation for Silk Waves, Vapor Type, and Arc Cursor
        ctx.request_repaint();

        let now = ctx.input(|i| i.time) as f32;

        // Top Titlebar with bottom-only crimson hairline
        egui::TopBottomPanel::top("title")
            .exact_height(48.0)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(BG_TITLE)
                    .inner_margin(Margin::symmetric(20, 0)),
            )
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(panel_rect.left() - 20.0, panel_rect.bottom() - 0.5),
                        Pos2::new(panel_rect.right() + 20.0, panel_rect.bottom() - 0.5),
                    ],
                    Stroke::new(1.0_f32, RED_LINE),
                );

                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;

                    if let Some(tex) = &self.logo {
                        let logo_resp = ui
                            .add(
                                egui::Image::new((tex.id(), Vec2::splat(28.0)))
                                    .sense(Sense::click())
                                    .alt_text("Marvo Scorpion"),
                            )
                            .on_hover_text(tr(
                                self.prefs.lang,
                                "Tela de boas-vindas / RD7 Void",
                                "Welcome screen / RD7 Void",
                                "欢迎界面 / RD7 Void",
                            ));
                        if logo_resp.clicked() {
                            self.show_welcome = !self.show_welcome;
                        }
                    }

                    let (div, _) = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover());
                    ui.painter()
                        .rect_filled(div, CornerRadius::ZERO, BORDER_CONTROL);

                    // Vapor Type animation on panel name "M355 Studio" with cyberpunk display font
                    paint_vapor_type(
                        ui,
                        "M355 STUDIO",
                        font_cyber(20.0),
                        TEXT_PRIMARY,
                        now,
                        now,
                        false,
                    );

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        if window_control_button(ui, 2, true) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if window_control_button(ui, 0, false) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }

                        ui.add_space(10.0);
                        // Compact titlebar language switcher (PT | EN | 中文)
                        let lang_items = [
                            (Lang::Zh, "中文"),
                            (Lang::En, "EN"),
                            (Lang::PtBr, "PT"),
                        ];
                        for (code, tag) in lang_items {
                            let active = self.prefs.lang == code;
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(34.0, 24.0),
                                Sense::click(),
                            );
                            if active {
                                ui.painter()
                                    .rect_filled(r, CornerRadius::same(6), RED_FILL);
                                ui.painter().rect_stroke(
                                    r,
                                    CornerRadius::same(6),
                                    Stroke::new(1.0_f32, RED_BORDER),
                                    StrokeKind::Inside,
                                );
                            } else if resp.hovered() {
                                ui.painter()
                                    .rect_filled(r, CornerRadius::same(6), BG_CONTROL_HOVER);
                            }
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                tag,
                                if active {
                                    font_semibold(11.5)
                                } else {
                                    font_regular(11.5)
                                },
                                if active || resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    TEXT_MUTED
                                },
                            );
                            if resp.clicked() && !active {
                                self.prefs.lang = code;
                                save_prefs(&self.prefs);
                            }
                        }

                        let drag_w = ui.available_width().max(16.0);
                        let (drag_rect, _) =
                            ui.allocate_exact_size(Vec2::new(drag_w, 46.0), Sense::hover());
                        if ui
                            .interact(drag_rect, Id::new("title_drag"), Sense::drag())
                            .drag_started()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                    });
                });
            });

        let lang = self.prefs.lang;

        // Collapsible Left Sidebar (hidden while on the Welcome screen)
        if !self.show_welcome {
            let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
            let collapsed_w = 68.0_f32;
            let expanded_w = 192.0_f32;
            let cur_nav_w = collapsed_w + (expanded_w - collapsed_w) * self.nav_expand;
            let nav_hovered = ctx.input(|i| {
                i.pointer
                    .hover_pos()
                    .is_some_and(|p| p.x <= cur_nav_w + 4.0 && p.y >= 48.0)
            });
            let target_expand = if nav_hovered { 1.0 } else { 0.0 };
            self.nav_expand += (target_expand - self.nav_expand) * (1.0 - (-14.0 * dt).exp());
            self.nav_indicator_y +=
                (self.page as f32 - self.nav_indicator_y) * (1.0 - (-16.0 * dt).exp());

            let nav_w = collapsed_w + (expanded_w - collapsed_w) * self.nav_expand;
            let label_alpha = ((self.nav_expand - 0.16) / 0.68).clamp(0.0, 1.0);

            egui::SidePanel::left("m355-nav")
                .exact_width(nav_w)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(BG_SIDEBAR)
                        .inner_margin(Margin::symmetric(12, 20)),
                )
                .show(ctx, |ui| {
                    let panel_rect = ui.max_rect();
                    ui.painter().line_segment(
                        [
                            Pos2::new(panel_rect.right() + 11.5, panel_rect.top() - 20.0),
                            Pos2::new(panel_rect.right() + 11.5, panel_rect.bottom() + 20.0),
                        ],
                        Stroke::new(1.0_f32, BORDER_SUBTLE),
                    );

                    // Sliding crimson active background indicator across nav items
                    let item_h = 44.0_f32;
                    let item_gap = 8.0_f32;
                    let step_y = item_h + item_gap;
                    let active_y = panel_rect.top() + self.nav_indicator_y * step_y;
                    let slide_rect = Rect::from_min_size(
                        Pos2::new(panel_rect.left(), active_y),
                        Vec2::new(ui.available_width(), item_h),
                    );
                    ui.painter()
                        .rect_filled(slide_rect, CornerRadius::same(10), RED_FILL);
                    ui.painter().rect_stroke(
                        slide_rect,
                        CornerRadius::same(10),
                        Stroke::new(1.0_f32, RED_BORDER),
                        StrokeKind::Inside,
                    );
                    let pill = Rect::from_center_size(
                        Pos2::new(panel_rect.left() - 9.0, slide_rect.center().y),
                        Vec2::new(3.5, 22.0),
                    );
                    ui.painter().rect_filled(pill, CornerRadius::same(2), RED);

                    ui.spacing_mut().item_spacing.y = item_gap;
                    let nav_labels = [
                        tr(lang, "Botões", "Buttons", "按键"),
                        tr(lang, "Desempenho", "Performance", "性能"),
                        tr(lang, "Macros", "Macros", "宏"),
                        tr(lang, "Perfis", "Profiles", "配置"),
                    ];
                    for (index, label) in nav_labels.into_iter().enumerate() {
                        let (rect, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), item_h),
                            Sense::click(),
                        );
                        let active = self.page == index;
                        let nav_id = Id::new(("nav_item", index));
                        let act_t = ui.ctx().animate_bool_responsive(nav_id.with("act"), active);
                        let hov_t = ui
                            .ctx()
                            .animate_bool_responsive(nav_id.with("hov"), response.hovered());
                        let prs_t = ui.ctx().animate_bool_responsive(
                            nav_id.with("prs"),
                            response.is_pointer_button_down_on(),
                        );

                        let draw_rect = rect.shrink(prs_t * 1.2);
                        if !active && hov_t > 0.01 {
                            ui.painter().rect_filled(
                                draw_rect,
                                CornerRadius::same(10),
                                lerp_color(Color32::TRANSPARENT, BG_CONTROL, hov_t),
                            );
                        }
                        if hov_t > 0.05 {
                            paint_button_sheen(ui, draw_rect, CornerRadius::same(10), hov_t * 0.55);
                        }

                        let fg = lerp_color(TEXT_SECONDARY, Color32::WHITE, act_t.max(hov_t * 0.75));
                        draw_icon(
                            ui.painter(),
                            draw_rect.left_center() + Vec2::new(22.0, 0.0),
                            index,
                            fg,
                        );

                        if label_alpha > 0.02 {
                            let slide_x = (1.0 - label_alpha) * -10.0;
                            let base_txt = lerp_color(TEXT_PRIMARY, Color32::WHITE, act_t);
                            let txt_col = Color32::from_rgba_unmultiplied(
                                base_txt.r(),
                                base_txt.g(),
                                base_txt.b(),
                                (255.0 * label_alpha) as u8,
                            );
                            ui.painter().with_clip_rect(draw_rect).text(
                                draw_rect.left_center() + Vec2::new(48.0 + slide_x, 0.0),
                                Align2::LEFT_CENTER,
                                label,
                                if active {
                                    font_semibold(14.5)
                                } else {
                                    font_regular(14.5)
                                },
                                txt_col,
                            );
                        }

                        if response.clicked() && self.page != index {
                            if self.panel.recording_since.take().is_some() {
                                self.panel.store_macros();
                            }
                            self.open_button_menu = None;
                            self.open_button_submenu = None;
                            self.page = index;
                            self.page_changed_at = ctx.input(|i| i.time);
                        }
                    }
                });
        }

        // Main Central Panel with Crimson Silk Waves interactive background
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin {
                left: 24,
                right: 24,
                top: 16,
                bottom: 16,
            }))
            .show(ctx, |ui| {
                // Paint Silk Waves in red across the entire central canvas background
                let bg_rect = ui.max_rect().expand2(Vec2::new(24.0, 16.0));
                paint_silk_waves_red(ui.painter(), bg_rect, now, self.smooth_mouse);

                if self.show_welcome {
                    self.welcome_view(ui);
                    return;
                }

                egui::TopBottomPanel::bottom("m355-actions-inner")
                    .show_separator_line(false)
                    .frame(Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin {
                        left: 0,
                        right: 0,
                        top: 12,
                        bottom: 0,
                    }))
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            if self.panel.pending.is_some() {
                                ui.spinner();
                            }
                            if !self.panel.status.is_empty() {
                                ui.label(
                                    RichText::new(&self.panel.status)
                                        .font(font_regular(12.5))
                                        .color(TEXT_MUTED),
                                );
                            }
                            if self.page != 2
                                && animated_secondary_button(
                                    ui,
                                    "read_mouse_btn",
                                    tr(lang, "Ler do mouse", "Read mouse", "读取鼠标"),
                                    112.0,
                                    34.0,
                                    self.panel.pending.is_none(),
                                )
                            {
                                self.applying = false;
                                self.panel.read_or_apply(ctx, false);
                            }

                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if self.page != 2 {
                                    let enabled = self.panel.loaded.is_some()
                                        && self.panel.pending.is_none();
                                    if primary_apply_button(
                                        ui,
                                        tr(lang, "Aplicar", "Apply", "应用"),
                                        enabled,
                                    ) {
                                        self.applying = true;
                                        self.panel.read_or_apply(ctx, true);
                                    }
                                }
                            });
                        });
                    });

                // Smooth page entrance glide + scroll ONLY on Macros page (other tabs fit 100% without scroll)
                let enter_elapsed = (ctx.input(|i| i.time) - self.page_changed_at).clamp(0.0, 0.32) as f32;
                let enter_t = 1.0 - (1.0 - (enter_elapsed / 0.32)).powi(3);
                let slide_y = (1.0 - enter_t) * 10.0;
                if slide_y > 0.2 {
                    ui.add_space(slide_y);
                }

                ui.spacing_mut().item_spacing.y = 10.0;
                ui.add_enabled_ui(self.page == 2 || self.panel.pending.is_none(), |ui| {
                    match self.page {
                        0 => self.buttons(ui),
                        1 => self.performance(ui),
                        2 => {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 10.0;
                                    self.macros(ui);
                                });
                        }
                        _ => self.profiles(ui),
                    }
                });
            });

        // Paint crimson Arc Cursor overlay on top of everything
        self.paint_arc_cursor(ctx);

        // Optional automated real-framebuffer screenshot capture (`--screenshot <path>`)
        if let Some(out_path) = self.screenshot_out.clone() {
            let mut captured = None;
            ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        captured = Some(image.clone());
                    }
                }
            });
            if let Some(img) = captured {
                let [w, h] = img.size;
                let mut raw = Vec::with_capacity(w * h * 4);
                for px in &img.pixels {
                    raw.extend_from_slice(&px.to_array());
                }
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, raw) {
                    let _ = buf.save(&out_path);
                }
                self.screenshot_out = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.screenshot_frames += 1;
                if self.screenshot_frames == 28 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
            }
        }
    }
}

/// Silk Waves background rendered in deep satin crimson using a smooth GPU vertex mesh
fn paint_silk_waves_red(painter: &egui::Painter, rect: Rect, time: f32, mouse: Pos2) {
    let cols: usize = 44;
    let rows: usize = 26;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve((cols + 1) * (rows + 1));
    mesh.indices.reserve(cols * rows * 6);

    let mx = ((mouse.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
    let my = ((mouse.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);

    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        let y = rect.top() + v * rect.height();
        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = rect.left() + u * rect.width();

            // Cursor ripple influence
            let dx = u - mx;
            let dy = (v - my) * (rect.height() / rect.width().max(1.0));
            let dist = (dx * dx + dy * dy).sqrt();
            let mouse_wave = (-dist * 5.2).exp() * (dist * 14.0 - time * 3.0).sin() * 0.35;

            // Multi-octave flowing silk fabric folds
            let w1 = (u * 3.4 + v * 1.9 - time * 0.55 + mouse_wave).sin();
            let w2 = (u * 5.2 - v * 2.8 + time * 0.42 + w1 * 1.15).sin();
            let w3 = (u * 2.3 + v * 4.4 - time * 0.34 + w2 * 0.9).cos();

            let fold = (0.45 * w1 + 0.35 * w2 + 0.20 * w3) * 0.5 + 0.5;
            let sheen = fold.powf(2.35);
            let ridge = (1.0 - (fold - 0.72).abs() * 4.2).clamp(0.0, 1.0).powf(2.0);

            // Subtle diagonal vignette so upper-right and silk ridges feel luminous
            let vignette = 0.65 + 0.35 * (u * 0.6 + (1.0 - v) * 0.4);
            let intensity = (sheen * 0.85 + ridge * 0.45) * vignette;

            let r_col = (14.0 + intensity * 142.0).clamp(14.0, 185.0) as u8;
            let g_col = (15.0 + intensity * 16.0 + ridge * 10.0).clamp(14.0, 48.0) as u8;
            let b_col = (18.0 + intensity * 24.0 + ridge * 14.0).clamp(16.0, 62.0) as u8;

            mesh.vertices.push(egui::epaint::Vertex {
                pos: Pos2::new(x, y),
                uv: Pos2::ZERO,
                color: Color32::from_rgb(r_col, g_col, b_col),
            });
        }
    }

    let stride = (cols + 1) as u32;
    for r in 0..rows as u32 {
        for c in 0..cols as u32 {
            let i0 = r * stride + c;
            let i1 = i0 + 1;
            let i2 = i0 + stride;
            let i3 = i2 + 1;
            mesh.add_triangle(i0, i1, i2);
            mesh.add_triangle(i1, i3, i2);
        }
    }

    painter.add(Shape::mesh(mesh));
}

/// Vapor Type text animation: characters condense out of drifting crimson/white vapor mist
fn paint_vapor_type(
    ui: &mut egui::Ui,
    text: &str,
    font: FontId,
    color: Color32,
    elapsed: f32,
    global_time: f32,
    one_shot_entrance: bool,
) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color);
    let total_size = galley.size();
    let (rect, _) = ui.allocate_exact_size(total_size, Sense::hover());

    let p = ui.painter();
    let mut cursor_x = rect.left();
    let base_y = rect.top();
    let chars: Vec<char> = text.chars().collect();
    let count = chars.len().max(1) as f32;

    for (idx, ch) in chars.into_iter().enumerate() {
        let s = ch.to_string();
        let ch_galley = p.layout_no_wrap(s.clone(), font.clone(), color);
        let ch_w = ch_galley.size().x;

        if ch.is_whitespace() {
            cursor_x += ch_w;
            continue;
        }

        // Compute vapor amount (0.0 = crisp solid glyph, 1.0 = fully dispersed vapor)
        let vapor = if one_shot_entrance {
            // Staggered condense-in from vapor on page enter/switch
            let delay = idx as f32 * 0.045;
            let prog = ((elapsed - delay) / 0.72).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - prog).powi(3);
            1.0 - eased
        } else {
            // Looping periodic vapor wave across "M355 Studio" (condenses cleanly, drifts gently every 5.5s)
            let cycle = global_time % 5.8;
            let wave_center = (cycle / 1.45) * (count + 3.0) - 1.5;
            let dist = (idx as f32 - wave_center).abs();
            if cycle < 1.65 {
                (1.0 - dist / 2.6).clamp(0.0, 1.0).powf(1.6) * 0.85
            } else {
                0.0
            }
        };

        let drift_y = -vapor * (11.0 + (idx as f32 * 1.7 + global_time * 2.5).sin() * 3.0);
        let drift_x = vapor * ((idx as f32 * 2.3).cos() * 4.5);
        let base_pos = Pos2::new(cursor_x + drift_x, base_y + drift_y);

        // Soft layered vapor mist puffs when condensing/drifting
        if vapor > 0.03 {
            let mist_alpha = (vapor * 105.0).clamp(0.0, 120.0) as u8;
            let spread = 2.0 + vapor * 6.5;
            let mist_tint = lerp_color(
                Color32::from_rgba_unmultiplied(235, 238, 245, mist_alpha),
                Color32::from_rgba_unmultiplied(235, 48, 68, mist_alpha),
                0.38,
            );
            for (ox, oy) in [
                (-spread, -spread * 0.5),
                (spread, -spread * 0.3),
                (0.0, -spread),
                (-spread * 0.4, spread * 0.4),
            ] {
                p.text(
                    base_pos + Vec2::new(ox, oy),
                    Align2::LEFT_TOP,
                    &s,
                    font.clone(),
                    mist_tint,
                );
            }
            // Rising vapor particle wisps
            for wisp in 0..2 {
                let wx = cursor_x + ch_w * 0.5 + (idx as f32 * 3.1 + wisp as f32 * 2.0 + global_time * 3.0).sin() * 6.0;
                let wy = base_y + total_size.y * 0.4 - vapor * (10.0 + wisp as f32 * 9.0);
                p.circle_filled(
                    Pos2::new(wx, wy),
                    1.2 + vapor * 1.6,
                    Color32::from_rgba_unmultiplied(245, 72, 90, (vapor * 90.0) as u8),
                );
            }
        }

        // Solid condensed glyph
        let solid_alpha = ((1.0 - vapor * 0.72) * 255.0).clamp(0.0, 255.0) as u8;
        let glyph_color =
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), solid_alpha);
        p.text(base_pos, Align2::LEFT_TOP, &s, font.clone(), glyph_color);

        cursor_x += ch_w;
    }
}

/// Animated diagonal crimson/white light sheen that sweeps across hovered buttons
fn paint_button_sheen(ui: &egui::Ui, rect: Rect, radius: CornerRadius, strength: f32) {
    let t = ui.input(|i| i.time) as f32;
    let sweep = ((t * 1.15).fract() * 1.6) - 0.3;
    let cx = rect.left() + sweep * rect.width();
    let band_w = rect.width() * 0.28;
    let x0 = (cx - band_w).clamp(rect.left() + 2.0, rect.right() - 2.0);
    let x1 = (cx + band_w).clamp(rect.left() + 2.0, rect.right() - 2.0);
    if x1 <= x0 + 2.0 {
        return;
    }

    let alpha = (34.0 * strength.clamp(0.0, 1.0)) as u8;
    let sheen_rect = Rect::from_min_max(
        Pos2::new(x0, rect.top() + 1.0),
        Pos2::new(x1, rect.bottom() - 1.0),
    );
    ui.painter().rect_filled(
        sheen_rect,
        radius,
        Color32::from_rgba_unmultiplied(255, 220, 225, alpha),
    );
}

fn animated_secondary_button(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    width: f32,
    height: f32,
    enabled: bool,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let id = Id::new(id_key);
    let hov_t = ui
        .ctx()
        .animate_bool_responsive(id.with("hov"), enabled && resp.hovered());
    let prs_t = ui.ctx().animate_bool_responsive(
        id.with("prs"),
        enabled && resp.is_pointer_button_down_on(),
    );

    let draw_rect = rect.shrink(prs_t * 1.2);
    let fill = if !enabled {
        Color32::from_rgba_unmultiplied(24, 25, 30, 160)
    } else {
        lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t)
    };
    let border = if !enabled {
        BORDER_SUBTLE
    } else {
        lerp_color(BORDER_CONTROL, RED_BORDER, hov_t)
    };
    let fg = if !enabled {
        TEXT_MUTED
    } else {
        lerp_color(TEXT_SECONDARY, Color32::WHITE, hov_t)
    };

    ui.painter()
        .rect_filled(draw_rect, CornerRadius::same(8), fill);
    ui.painter().rect_stroke(
        draw_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    if hov_t > 0.05 {
        paint_button_sheen(ui, draw_rect, CornerRadius::same(8), hov_t * 0.45);
    }
    ui.painter().text(
        draw_rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_regular(13.0),
        fg,
    );

    enabled && resp.clicked()
}

fn primary_apply_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let size = Vec2::new(148.0, 40.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let id = Id::new("primary_apply_btn");
    let hov_t = ui
        .ctx()
        .animate_bool_responsive(id.with("hov"), enabled && resp.hovered());
    let prs_t = ui.ctx().animate_bool_responsive(
        id.with("prs"),
        enabled && resp.is_pointer_button_down_on(),
    );

    let draw_rect = rect.shrink(prs_t * 1.6);

    let (fill, border, fg) = if !enabled {
        (
            Color32::from_rgb(70, 20, 27),
            Color32::from_rgb(94, 30, 38),
            Color32::from_rgb(164, 152, 156),
        )
    } else {
        let base = lerp_color(RED_BTN, RED_BTN_HOVER, hov_t);
        let fill = lerp_color(base, RED_BTN_ACTIVE, prs_t);
        let border = lerp_color(RED_BORDER, Color32::from_rgb(255, 84, 102), hov_t);
        (fill, border, Color32::WHITE)
    };

    // Subtle animated outer crimson aura on hover
    if enabled && hov_t > 0.05 {
        ui.painter().rect_filled(
            draw_rect.expand(3.0 * hov_t),
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(224, 34, 54, (45.0 * hov_t) as u8),
        );
    }

    ui.painter()
        .rect_filled(draw_rect, CornerRadius::same(8), fill);
    ui.painter().rect_stroke(
        draw_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    if enabled && hov_t > 0.05 {
        paint_button_sheen(ui, draw_rect, CornerRadius::same(8), hov_t * 0.85);
    }
    ui.painter().text(
        draw_rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_semibold(15.5),
        fg,
    );

    enabled && resp.clicked()
}

fn custom_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
) -> bool {
    let height = 22.0;
    let (rect, mut resp) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);

    let pad_x = 8.0;
    let track_left = rect.left() + pad_x;
    let track_right = rect.right() - pad_x;
    let track_w = (track_right - track_left).max(1.0);
    let cy = rect.center().y;

    let mut changed = false;
    if (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let t = ((pos.x - track_left) / track_w).clamp(0.0, 1.0);
        let next = min + t * span;
        if (next - *value).abs() > f32::EPSILON {
            *value = next;
            changed = true;
            resp.mark_changed();
        }
    }

    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let thumb_x = track_left + t * track_w;

    let p = ui.painter();
    let track_h = 6.0;
    let full_track = Rect::from_min_max(
        Pos2::new(track_left, cy - track_h * 0.5),
        Pos2::new(track_right, cy + track_h * 0.5),
    );
    p.rect_filled(full_track, CornerRadius::same(3), TRACK_BG);

    let filled_track = Rect::from_min_max(
        Pos2::new(track_left, cy - track_h * 0.5),
        Pos2::new(thumb_x.max(track_left + 3.0), cy + track_h * 0.5),
    );
    p.rect_filled(filled_track, CornerRadius::same(3), RED);

    let thumb_center = Pos2::new(thumb_x, cy);
    let active = resp.hovered() || resp.dragged();
    let thumb_r = if active { 8.5 } else { 7.5 };
    if active {
        p.circle_filled(
            thumb_center,
            13.0,
            Color32::from_rgba_unmultiplied(224, 34, 54, 52),
        );
    }
    p.circle_filled(thumb_center, thumb_r, Color32::WHITE);
    p.circle_filled(thumb_center, thumb_r - 2.6, RED);

    changed
}

fn button_row(
    ui: &mut egui::Ui,
    lang: Lang,
    index: usize,
    code: u8,
    override_label: Option<&str>,
    combo_w: f32,
    open: bool,
) -> Option<Rect> {
    let mut clicked_rect = None;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 34.0),
        egui::Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
            ui.painter().rect_filled(
                badge_rect,
                CornerRadius::same(7),
                if open { RED } else { RED_FILL },
            );
            ui.painter().rect_stroke(
                badge_rect,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, RED_BORDER),
                StrokeKind::Inside,
            );
            ui.painter().text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                format!("{}", index + 1),
                font_semibold(12.5),
                Color32::WHITE,
            );

            let label = override_label
                .map(|s| s.to_owned())
                .unwrap_or_else(|| action_label(lang, code));

            let (rect, resp) = ui.allocate_exact_size(Vec2::new(combo_w, 32.0), Sense::click());
            let id = Id::new(("btn_picker", index));
            let hov_t = ui
                .ctx()
                .animate_bool_responsive(id.with("hov"), resp.hovered() || open);

            let fill = lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t);
            let border = if open {
                RED
            } else {
                lerp_color(BORDER_CONTROL, RED_BORDER, hov_t)
            };
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), fill);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, border),
                StrokeKind::Inside,
            );
            if hov_t > 0.05 {
                paint_button_sheen(ui, rect, CornerRadius::same(8), hov_t * 0.45);
            }

            ui.painter().text(
                Pos2::new(rect.left() + 12.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                font_regular(13.0),
                if open || resp.hovered() {
                    Color32::WHITE
                } else {
                    TEXT_PRIMARY
                },
            );

            // Side arrow chevron pointing toward where the flyout opens
            let arrow_c = Pos2::new(rect.right() - 14.0, rect.center().y);
            let dir = if index < 4 { 1.0 } else { -1.0 };
            ui.painter().add(Shape::line(
                vec![
                    arrow_c + Vec2::new(-2.2 * dir, -3.8),
                    arrow_c + Vec2::new(2.2 * dir, 0.0),
                    arrow_c + Vec2::new(-2.2 * dir, 3.8),
                ],
                Stroke::new(1.4_f32, if open { RED } else { TEXT_SECONDARY }),
            ));

            if resp.clicked() {
                clicked_rect = Some(rect);
            }
        },
    );
    clicked_rect
}

fn numeric_stepper(
    ui: &mut egui::Ui,
    id: Id,
    text: &str,
    width: f32,
    height: f32,
    enabled: bool,
) -> i32 {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let up_rect = Rect::from_min_max(
        Pos2::new(rect.right() - 26.0, rect.top()),
        Pos2::new(rect.right(), rect.center().y),
    );
    let down_rect = Rect::from_min_max(
        Pos2::new(rect.right() - 26.0, rect.center().y),
        Pos2::new(rect.right(), rect.bottom()),
    );

    let up_resp = ui.interact(
        up_rect,
        id.with("up"),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let down_resp = ui.interact(
        down_rect,
        id.with("down"),
        if enabled { Sense::click() } else { Sense::hover() },
    );

    let hovered = enabled && (up_resp.hovered() || down_resp.hovered());
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(8),
        if enabled { BG_CONTROL } else { BG_CARD },
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(
            1.0_f32,
            if hovered {
                RED_BORDER
            } else {
                BORDER_CONTROL
            },
        ),
        StrokeKind::Inside,
    );

    ui.painter().text(
        Pos2::new(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font_semibold(15.0),
        if enabled { TEXT_PRIMARY } else { TEXT_MUTED },
    );

    let draw_chevron = |center: Pos2, up: bool, active: bool| {
        let color = if !enabled {
            Color32::from_rgb(72, 75, 84)
        } else if active {
            Color32::WHITE
        } else {
            TEXT_SECONDARY
        };
        let dy = if up { -2.2 } else { 2.2 };
        let pts = vec![
            center + Vec2::new(-3.8, -dy),
            center + Vec2::new(0.0, dy),
            center + Vec2::new(3.8, -dy),
        ];
        ui.painter().add(Shape::line(pts, Stroke::new(1.4_f32, color)));
    };
    draw_chevron(
        Pos2::new(rect.right() - 14.0, rect.center().y - 5.0),
        true,
        up_resp.hovered(),
    );
    draw_chevron(
        Pos2::new(rect.right() - 14.0, rect.center().y + 5.0),
        false,
        down_resp.hovered(),
    );

    if enabled && up_resp.clicked() {
        1
    } else if enabled && down_resp.clicked() {
        -1
    } else {
        0
    }
}

fn toggle_switch(ui: &mut egui::Ui, id: Id, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(42.0, 22.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }

    let t = ui.ctx().animate_bool_responsive(id, *on);
    let bg = lerp_color(
        if resp.hovered() {
            Color32::from_rgb(62, 66, 78)
        } else {
            TRACK_BG
        },
        RED_BTN,
        t,
    );

    ui.painter()
        .rect_filled(rect, CornerRadius::same(11), bg);
    let knob_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 8.0, Color32::WHITE);

    changed
}

fn window_control_button(ui: &mut egui::Ui, kind: usize, is_close: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
    let hov_t = ui
        .ctx()
        .animate_bool_responsive(Id::new(("win_ctrl", kind)), resp.hovered());
    if hov_t > 0.01 {
        let target_fill = if is_close {
            Color32::from_rgb(196, 36, 52)
        } else {
            BG_CONTROL_HOVER
        };
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(6),
            lerp_color(Color32::TRANSPARENT, target_fill, hov_t),
        );
    }

    let color = lerp_color(
        TEXT_SECONDARY,
        if is_close { Color32::WHITE } else { TEXT_PRIMARY },
        hov_t,
    );
    let s = Stroke::new(1.3_f32, color);
    let c = rect.center();
    let p = ui.painter();
    match kind {
        0 => {
            p.line_segment([c + Vec2::new(-5.5, 0.5), c + Vec2::new(5.5, 0.5)], s);
        }
        1 => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::new(10.0, 10.0)),
                CornerRadius::same(1),
                s,
                StrokeKind::Inside,
            );
        }
        _ => {
            p.line_segment([c + Vec2::new(-5.0, -5.0), c + Vec2::new(5.0, 5.0)], s);
            p.line_segment([c + Vec2::new(5.0, -5.0), c + Vec2::new(-5.0, 5.0)], s);
        }
    }

    resp.clicked()
}

fn styled_text_input(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    height: f32,
    char_limit: usize,
    enabled: bool,
) -> egui::Response {
    let mut inner_resp: Option<egui::Response> = None;
    let frame_resp = Frame::new()
        .fill(if enabled {
            BG_CONTROL
        } else {
            Color32::from_rgba_unmultiplied(24, 25, 30, 150)
        })
        .stroke(Stroke::new(1.0_f32, BORDER_CONTROL))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new((width - 20.0).max(24.0), height),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    let resp = ui.add_enabled(
                        enabled,
                        egui::TextEdit::singleline(text)
                            .frame(false)
                            .font(font_regular(13.5))
                            .hint_text(
                                RichText::new(hint)
                                    .font(font_regular(13.0))
                                    .color(TEXT_MUTED),
                            )
                            .char_limit(char_limit)
                            .desired_width(ui.available_width()),
                    );
                    inner_resp = Some(resp);
                },
            );
        });

    let resp = inner_resp.unwrap();
    if enabled && (resp.has_focus() || frame_resp.response.hovered()) {
        ui.painter().rect_stroke(
            frame_resp.response.rect,
            CornerRadius::same(8),
            Stroke::new(
                1.0_f32,
                if resp.has_focus() { RED } else { RED_BORDER },
            ),
            StrokeKind::Inside,
        );
    }
    resp
}

fn ui_icon(ui: &mut egui::Ui, kind: usize, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    draw_icon(ui.painter(), rect.center(), kind, color);
}

fn draw_icon(p: &egui::Painter, c: Pos2, kind: usize, color: Color32) {
    let s = Stroke::new(1.5_f32, color);
    let at = |x, y| c + Vec2::new(x, y);
    match kind {
        0 => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::new(13.0, 20.0)),
                CornerRadius::same(7),
                s,
                StrokeKind::Inside,
            );
            p.line_segment([at(0.0, -6.0), at(0.0, -1.5)], s);
        }
        1 => {
            p.add(Shape::line(
                (0..=18)
                    .map(|i| {
                        let a = std::f32::consts::PI * (1.05 + 0.9 * (i as f32 / 18.0));
                        at(9.5 * a.cos(), 9.5 * a.sin() + 3.5)
                    })
                    .collect(),
                s,
            ));
            p.line_segment([at(0.0, 3.5), at(4.8, -2.8)], s);
            p.circle_filled(at(0.0, 3.5), 1.8, color);
        }
        2 => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::new(20.0, 14.0)),
                CornerRadius::same(3),
                s,
                StrokeKind::Inside,
            );
            for y in [-3.0, 0.0, 3.0] {
                for x in [-6.0, -2.0, 2.0, 6.0] {
                    p.circle_filled(at(x, y), 0.75, color);
                }
            }
        }
        3 => {
            p.add(Shape::closed_line(
                vec![at(0.0, -7.5), at(8.5, -2.5), at(0.0, 2.5), at(-8.5, -2.5)],
                s,
            ));
            for y in [1.0, 5.0] {
                p.add(Shape::line(
                    vec![at(-8.5, y), at(0.0, y + 4.5), at(8.5, y)],
                    s,
                ));
            }
        }
        _ => {
            p.add(Shape::closed_line(
                vec![
                    at(-5.5, -9.0),
                    at(7.0, 1.5),
                    at(1.5, 1.8),
                    at(3.8, 7.5),
                    at(1.2, 8.6),
                    at(-1.2, 2.8),
                    at(-5.5, 6.2),
                ],
                s,
            ));
        }
    }
}


#[derive(Clone, Copy)]
enum ActionIcon {
    Plus,
    Trash,
    Record,
    Stop,
    Clock,
    Undo,
    Save,
    Copy,
    Export,
    Import,
    Reset,
    Bolt,
}

fn draw_action_icon(p: &egui::Painter, c: Pos2, kind: ActionIcon, color: Color32) {
    let s = Stroke::new(1.5_f32, color);
    let at = |x, y| c + Vec2::new(x, y);
    match kind {
        ActionIcon::Plus => {
            p.line_segment([at(-5.0, 0.0), at(5.0, 0.0)], s);
            p.line_segment([at(0.0, -5.0), at(0.0, 5.0)], s);
        }
        ActionIcon::Trash => {
            p.line_segment([at(-5.5, -4.0), at(5.5, -4.0)], s);
            p.line_segment([at(-2.0, -6.0), at(2.0, -6.0)], s);
            p.rect_stroke(
                Rect::from_min_max(at(-4.2, -4.0), at(4.2, 5.8)),
                CornerRadius::same(1),
                s,
                StrokeKind::Inside,
            );
            p.line_segment([at(-1.5, -1.5), at(-1.5, 3.5)], s);
            p.line_segment([at(1.5, -1.5), at(1.5, 3.5)], s);
        }
        ActionIcon::Record => {
            p.circle_stroke(c, 5.5, s);
            p.circle_filled(c, 2.8, RED);
        }
        ActionIcon::Stop => {
            p.rect_filled(
                Rect::from_center_size(c, Vec2::splat(8.5)),
                CornerRadius::same(2),
                color,
            );
        }
        ActionIcon::Clock => {
            p.circle_stroke(c, 5.5, s);
            p.line_segment([c, at(0.0, -3.2)], s);
            p.line_segment([c, at(2.6, 1.2)], s);
        }
        ActionIcon::Undo => {
            p.add(Shape::line(
                vec![at(-2.0, -4.5), at(-5.5, -1.5), at(-2.0, 1.5)],
                s,
            ));
            p.add(Shape::line(
                vec![at(-5.0, -1.5), at(2.5, -1.5), at(5.0, 1.0), at(4.5, 4.5), at(-1.0, 4.5)],
                s,
            ));
        }
        ActionIcon::Save => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(11.0)),
                CornerRadius::same(2),
                s,
                StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_min_max(at(-3.0, -5.5), at(2.5, -1.5)),
                CornerRadius::ZERO,
                s,
                StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_min_max(at(-3.0, 1.0), at(3.0, 5.5)),
                CornerRadius::ZERO,
                s,
                StrokeKind::Inside,
            );
        }
        ActionIcon::Copy => {
            p.rect_stroke(
                Rect::from_min_max(at(-5.0, -5.0), at(2.0, 2.0)),
                CornerRadius::same(1),
                s,
                StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_min_max(at(-2.0, -2.0), at(5.0, 5.0)),
                CornerRadius::same(1),
                s,
                StrokeKind::Inside,
            );
        }
        ActionIcon::Export => {
            p.line_segment([at(0.0, 2.0), at(0.0, -5.5)], s);
            p.add(Shape::line(
                vec![at(-3.2, -2.3), at(0.0, -5.5), at(3.2, -2.3)],
                s,
            ));
            p.add(Shape::line(
                vec![at(-5.5, 1.5), at(-5.5, 5.2), at(5.5, 5.2), at(5.5, 1.5)],
                s,
            ));
        }
        ActionIcon::Import => {
            p.line_segment([at(0.0, -5.5), at(0.0, 2.0)], s);
            p.add(Shape::line(
                vec![at(-3.2, -1.2), at(0.0, 2.0), at(3.2, -1.2)],
                s,
            ));
            p.add(Shape::line(
                vec![at(-5.5, 1.5), at(-5.5, 5.2), at(5.5, 5.2), at(5.5, 1.5)],
                s,
            ));
        }
        ActionIcon::Reset => {
            p.add(Shape::line(
                (0..=14)
                    .map(|i| {
                        let a = -0.4 + (i as f32 / 14.0) * std::f32::consts::PI * 1.55;
                        at(5.2 * a.cos(), 5.2 * a.sin())
                    })
                    .collect(),
                s,
            ));
            p.add(Shape::line(
                vec![at(2.5, -5.8), at(5.4, -2.6), at(1.8, -1.8)],
                s,
            ));
        }
        ActionIcon::Bolt => {
            p.add(Shape::line(
                vec![
                    at(1.2, -6.2),
                    at(-3.8, 0.5),
                    at(0.4, 0.5),
                    at(-1.2, 6.2),
                    at(3.8, -0.5),
                    at(-0.4, -0.5),
                ],
                s,
            ));
        }
    }
}

fn animated_icon_button(
    ui: &mut egui::Ui,
    id_key: &str,
    icon: ActionIcon,
    label: &str,
    width: f32,
    height: f32,
    enabled: bool,
    accent: bool,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let id = Id::new(id_key);
    let hov_t = ui
        .ctx()
        .animate_bool_responsive(id.with("hov"), enabled && resp.hovered());
    let prs_t = ui.ctx().animate_bool_responsive(
        id.with("prs"),
        enabled && resp.is_pointer_button_down_on(),
    );

    let draw_rect = rect.shrink(prs_t * 1.2);
    let (fill, border, fg) = if !enabled {
        (
            Color32::from_rgba_unmultiplied(24, 25, 30, 150),
            BORDER_SUBTLE,
            TEXT_MUTED,
        )
    } else if accent {
        let base = lerp_color(RED_FILL, RED_BTN_HOVER, hov_t);
        (
            lerp_color(base, RED_BTN_ACTIVE, prs_t),
            lerp_color(RED_BORDER, RED, hov_t),
            Color32::WHITE,
        )
    } else {
        (
            lerp_color(BG_CONTROL, BG_CONTROL_HOVER, hov_t),
            lerp_color(BORDER_CONTROL, RED_BORDER, hov_t),
            lerp_color(TEXT_SECONDARY, Color32::WHITE, hov_t),
        )
    };

    ui.painter()
        .rect_filled(draw_rect, CornerRadius::same(8), fill);
    ui.painter().rect_stroke(
        draw_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    if enabled && hov_t > 0.05 {
        paint_button_sheen(ui, draw_rect, CornerRadius::same(8), hov_t * 0.55);
    }

    let icon_color = if !enabled {
        TEXT_MUTED
    } else if accent {
        Color32::WHITE
    } else {
        lerp_color(RED, Color32::WHITE, hov_t)
    };
    draw_action_icon(
        ui.painter(),
        Pos2::new(draw_rect.left() + 18.0, draw_rect.center().y),
        icon,
        icon_color,
    );
    ui.painter().text(
        Pos2::new(draw_rect.left() + 32.0, draw_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if accent {
            font_semibold(13.0)
        } else {
            font_regular(13.0)
        },
        fg,
    );

    enabled && resp.clicked()
}

fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn pick_save_json_path(default_name: &str) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut buffer = vec![0u16; 1024];
    let init: Vec<u16> = default_name.encode_utf16().collect();
    let copy_len = init.len().min(buffer.len() - 1);
    buffer[..copy_len].copy_from_slice(&init[..copy_len]);

    let filter = wide_z("Perfis M355 (*.json)\0*.json\0Todos os arquivos (*.*)\0*.*\0");
    let def_ext = wide_z("json");
    let title = wide_z("Exportar perfil do M355 Studio");

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buffer.as_mut_ptr();
    ofn.nMaxFile = buffer.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    if unsafe { GetSaveFileNameW(&mut ofn) } != 0 {
        let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Some(std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..len])))
    } else {
        None
    }
}

fn pick_open_json_path() -> Option<std::path::PathBuf> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut buffer = vec![0u16; 1024];
    let filter = wide_z("Perfis M355 (*.json)\0*.json\0Todos os arquivos (*.*)\0*.*\0");
    let title = wide_z("Importar perfil do M355 Studio");

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buffer.as_mut_ptr();
    ofn.nMaxFile = buffer.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Some(std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..len])))
    } else {
        None
    }
}


/// Smooth cursor-following crimson gradient wrapping around the entire rounded perimeter of a card
fn paint_card_border_gradient(p: &egui::Painter, rect: Rect, r: f32, pointer: Pos2) {
    let r = r.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut pts: Vec<Pos2> = Vec::with_capacity(96);

    let push_edge = |pts: &mut Vec<Pos2>, a: Pos2, b: Pos2, steps: usize| {
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            pts.push(Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
        }
    };
    let push_arc = |pts: &mut Vec<Pos2>, center: Pos2, start_ang: f32, end_ang: f32, steps: usize| {
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let a = start_ang + (end_ang - start_ang) * t;
            pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    };

    let l = rect.left() + 0.5;
    let ri = rect.right() - 0.5;
    let t = rect.top() + 0.5;
    let b = rect.bottom() - 0.5;

    let h_steps = ((rect.width() / 22.0).round() as usize).clamp(8, 36);
    let v_steps = ((rect.height() / 22.0).round() as usize).clamp(4, 18);

    // Top edge -> TR corner -> Right edge -> BR corner -> Bottom edge -> BL corner -> Left edge -> TL corner
    push_edge(&mut pts, Pos2::new(l + r, t), Pos2::new(ri - r, t), h_steps);
    push_arc(
        &mut pts,
        Pos2::new(ri - r, t + r),
        -std::f32::consts::FRAC_PI_2,
        0.0,
        5,
    );
    push_edge(&mut pts, Pos2::new(ri, t + r), Pos2::new(ri, b - r), v_steps);
    push_arc(
        &mut pts,
        Pos2::new(ri - r, b - r),
        0.0,
        std::f32::consts::FRAC_PI_2,
        5,
    );
    push_edge(&mut pts, Pos2::new(ri - r, b), Pos2::new(l + r, b), h_steps);
    push_arc(
        &mut pts,
        Pos2::new(l + r, b - r),
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        5,
    );
    push_edge(&mut pts, Pos2::new(l, b - r), Pos2::new(l, t + r), v_steps);
    push_arc(
        &mut pts,
        Pos2::new(l + r, t + r),
        std::f32::consts::PI,
        std::f32::consts::PI * 1.5,
        5,
    );

    let sigma = 115.0_f32;
    let inv_2s2 = 1.0 / (2.0 * sigma * sigma);
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b_pt = pts[(i + 1) % n];
        let mid = Pos2::new((a.x + b_pt.x) * 0.5, (a.y + b_pt.y) * 0.5);
        let d2 = (mid - pointer).length_sq();
        let glow = (-d2 * inv_2s2).exp();
        if glow > 0.03 {
            // Soft outer halo + crisp luminous crimson-rose border gradient
            let base = lerp_color(RED, Color32::from_rgb(255, 165, 178), glow * 0.55);
            let outer_col = Color32::from_rgba_unmultiplied(
                RED.r(),
                RED.g(),
                RED.b(),
                (glow * 75.0) as u8,
            );
            let inner_col = Color32::from_rgba_unmultiplied(
                base.r(),
                base.g(),
                base.b(),
                (glow * 230.0) as u8,
            );
            p.line_segment([a, b_pt], Stroke::new(3.6_f32, outer_col));
            p.line_segment([a, b_pt], Stroke::new(1.4_f32, inner_col));
        }
    }
}


/// Original 7 PUBG preset macros decoded from `skins\INI_EN\macro\PUBG.dat`
fn default_pubg_macros() -> Vec<LocalMacro> {
    let mk = |name: &str, repeat: usize, events: &[&str]| LocalMacro {
        name: name.into(),
        events: events.iter().map(|s| (*s).into()).collect(),
        repeat,
        repeat_count: "1".into(),
    };
    vec![
        mk(
            "PUBG / Mirror",
            0,
            &["RightClick  Down", "Delay  30 ms", "RightClick  Up"],
        ),
        mk(
            "PUBG / Run",
            1,
            &["LShift  Down", "Delay  20 ms", "W  Down", "Delay  20 ms"],
        ),
        mk(
            "PUBG / Map",
            0,
            &["M  Down", "Delay  30 ms", "M  Up", "Delay  20 ms"],
        ),
        mk(
            "PUBG / Snipe hotkey",
            0,
            &[
                "RightClick  Down",
                "Delay  10 ms",
                "RightClick  Up",
                "Delay  10 ms",
                "Delay  1000 ms",
            ],
        ),
        mk(
            "PUBG / Rescue",
            0,
            &["Num8  Down", "Delay  10 ms", "Num8  Up", "Delay  20 ms"],
        ),
        mk(
            "PUBG / Knife",
            0,
            &[
                "Num4  Down",
                "Delay  20 ms",
                "Num4  Up",
                "Delay  20 ms",
                "LeftClick  Down",
                "Delay  1 ms",
                "LeftClick  Up",
            ],
        ),
        mk(
            "PUBG / Grenade",
            0,
            &[
                "Num5  Down",
                "Delay  56 ms",
                "Num5  Up",
                "Delay  20 ms",
                "LeftClick  Up",
                "Delay  1 ms",
                "LeftClick  Down",
            ],
        ),
    ]
}

/// Enable native Windows 11 DWM rounded corners on the borderless window
fn apply_dwm_rounded_corners() -> bool {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            dw_attribute: u32,
            pv_attribute: *const std::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
    }
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;

    let hwnd = unsafe { GetActiveWindow() };
    if hwnd == 0 {
        return false;
    }
    let pref = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&pref as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }
    true
}
