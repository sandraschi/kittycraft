use crate::chat_dock::ChatDockState;
use crate::i18n::{self, t};
use crate::settings_view::{ui_settings, SettingsState};
use crate::theme::{palette_from_skin, pill_badge};
use crate::views::{
    ui_behavior, ui_breeders_and_rescue, ui_cat_problems, ui_cats_in_media, ui_diary_and_calendar,
    ui_encyclopedia, ui_legal_and_vaccines, ui_matcher, ui_medical_and_insurance, ui_seniors,
    ui_tools_and_photos, ui_toxins, ViewsState,
};
use craft_biz_ui::i18n::{locale_selector, LocaleState};
use craft_biz_ui::skins::{self, SkinState};
use egui::{Key, Margin, Modifiers, RichText, ScrollArea};
use kittycraft_core::skills::skills_list;
use kittycraft_core::store::KittyStore;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Matcher,
    Encyclopedia,
    BreedersAndRescue,
    Behavior,
    CatProblems,
    CatsInMedia,
    Seniors,
    MedicalAndInsurance,
    LegalAndVaccines,
    Toxins,
    DiaryAndCalendar,
    ToolsAndPhotos,
    Settings,
}

impl ActiveView {
    pub const ALL: [Self; 13] = [
        Self::Matcher,
        Self::Encyclopedia,
        Self::BreedersAndRescue,
        Self::Behavior,
        Self::CatProblems,
        Self::CatsInMedia,
        Self::Seniors,
        Self::MedicalAndInsurance,
        Self::LegalAndVaccines,
        Self::Toxins,
        Self::DiaryAndCalendar,
        Self::ToolsAndPhotos,
        Self::Settings,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Matcher => "Berater & Match",
            Self::Encyclopedia => "Enzyklopädie (20 Rassen)",
            Self::BreedersAndRescue => "Züchter & Tierschutz",
            Self::Behavior => "Verhalten & 2-Katzen-Regel",
            Self::CatProblems => "Probleme (Unsauberkeit & Co.)",
            Self::CatsInMedia => "Katzen in Medien & Film",
            Self::Seniors => "Alte Katzen (Senioren)",
            Self::MedicalAndInsurance => "Medizin, Spitäler & Vers.",
            Self::LegalAndVaccines => "Recht & Impfungen",
            Self::Toxins => "Gift-Lexikon (Lilien!)",
            Self::DiaryAndCalendar => "Katzi-Tagebuch & Sitter",
            Self::ToolsAndPhotos => "Rechner & Phototool",
            Self::Settings => "LLM & Settings",
        }
    }

    pub fn label(self) -> String {
        t(self.label_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    QuickStart,
    Readme,
    Skills,
    Shortcuts,
}

const ZOOM_MIN: f32 = 0.65;
const ZOOM_MAX: f32 = 2.2;

pub struct KittyCraftApp {
    pub store: Arc<KittyStore>,
    pub active_view: ActiveView,
    pub skin: SkinState,
    pub locale: LocaleState,
    pub dark_mode: bool,
    pub zoom: f32,
    pub views: ViewsState,
    pub chat: ChatDockState,
    pub settings: SettingsState,
    pub show_docs_modal: bool,
    pub help_tab: HelpTab,
    pub show_about_modal: bool,
    pub show_shortcuts_modal: bool,
    pub show_palette_modal: bool,
    pub palette_query: String,
    pub selected_skill_idx: usize,
}

impl KittyCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
        let store = match KittyStore::open_default() {
            Ok(s) => Arc::new(s),
            Err(_) => match KittyStore::open_in_memory() {
                Ok(mem) => Arc::new(mem),
                Err(e) => {
                    eprintln!("Fatal: unable to open SQLite store: {e}");
                    std::process::exit(1);
                }
            },
        };
        let chat = ChatDockState::from_store(&store);
        let skin = SkinState::load("kittycraft");
        let dark_mode = !skin.palette().is_light;
        let locale = LocaleState::load("kittycraft");
        i18n::set_active(locale.locale.code());
        Self {
            store,
            active_view: ActiveView::Matcher,
            skin,
            locale,
            dark_mode,
            zoom: 1.0,
            views: ViewsState::default(),
            chat,
            settings: SettingsState::default(),
            show_docs_modal: false,
            help_tab: HelpTab::QuickStart,
            show_about_modal: false,
            show_shortcuts_modal: false,
            show_palette_modal: false,
            palette_query: String::new(),
            selected_skill_idx: 0,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.options_mut(|o| o.zoom_with_keyboard = true);
        if (ctx.zoom_factor() - self.zoom).abs() > 1e-3 {
            ctx.set_zoom_factor(self.zoom.clamp(ZOOM_MIN, ZOOM_MAX));
        }
        let wheel = ctx.input(|i| i.zoom_delta());
        if (wheel - 1.0).abs() > f32::EPSILON {
            self.zoom = (ctx.zoom_factor() * wheel).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::CTRL, Key::Equals) || i.consume_key(Modifiers::CTRL, Key::Plus)
        }) {
            self.zoom = (self.zoom * 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Minus)) {
            self.zoom = (self.zoom / 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Num0)) {
            self.zoom = 1.0;
            ctx.set_zoom_factor(1.0);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.show_docs_modal = !self.show_docs_modal;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::J)) {
            self.chat.open = !self.chat.open;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
            self.show_palette_modal = !self.show_palette_modal;
        }
    }

    fn render_menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t("File"), |ui| {
                if ui.button(t("Neu: Tagebuch / Sitter")).clicked() {
                    self.active_view = ActiveView::DiaryAndCalendar;
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Quit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });

            ui.menu_button(t("Edit"), |ui| {
                if ui.button(t("LLM & Chat-Einstellungen...")).clicked() {
                    self.active_view = ActiveView::Settings;
                    ui.close();
                }
            });

            ui.menu_button(t("View"), |ui| {
                if ui
                    .button(if self.dark_mode {
                        t("Theme: Light Mode")
                    } else {
                        t("Theme: Dark Mode")
                    })
                    .clicked()
                {
                    self.skin.toggle_daylight();
                    self.skin.save();
                    self.dark_mode = !self.skin.palette().is_light;
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Zoom In (Ctrl+= / Ctrl+Wheel)")).clicked() {
                    self.zoom = (self.zoom * 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
                    ui.close();
                }
                if ui.button(t("Zoom Out (Ctrl+- / Ctrl+Wheel)")).clicked() {
                    self.zoom = (self.zoom / 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
                    ui.close();
                }
                if ui.button(t("Reset Zoom 100% (Ctrl+0)")).clicked() {
                    self.zoom = 1.0;
                    ui.close();
                }
            });

            ui.menu_button(t("Katze"), |ui| {
                for v in ActiveView::ALL {
                    if ui.button(v.label()).clicked() {
                        self.active_view = v;
                        ui.close();
                    }
                }
            });

            ui.menu_button(t("Window"), |ui| {
                if ui.button(t("Chat (Ctrl+J)")).clicked() {
                    self.chat.open = !self.chat.open;
                    ui.close();
                }
                if ui.button(t("Reset Layout")).clicked() {
                    self.chat.open = true;
                    self.chat.maximized = false;
                    ui.close();
                }
            });

            ui.menu_button(t("Help"), |ui| {
                if ui.button(t("Handbuch & Kurzanleitung (F1)...")).clicked() {
                    self.help_tab = HelpTab::QuickStart;
                    self.show_docs_modal = true;
                    ui.close();
                }
                if ui.button(t("Project Files & Docs (Skills)...")).clicked() {
                    self.help_tab = HelpTab::Skills;
                    self.show_docs_modal = true;
                    ui.close();
                }
                if ui.button(t("Command Palette... (Ctrl+K)")).clicked() {
                    self.show_palette_modal = true;
                    ui.close();
                }
                if ui.button(t("Keyboard Shortcuts...")).clicked() {
                    self.show_shortcuts_modal = true;
                    ui.close();
                }
                ui.separator();
                if ui.button(t("About KittyCraft")).clicked() {
                    self.show_about_modal = true;
                    ui.close();
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if locale_selector(ui, "kitty_top_locale", &mut self.locale.locale) {
                    self.locale.save();
                    i18n::set_active(self.locale.locale.code());
                }
                skins::skin_toolbar_controls(ui, &mut self.skin);
                if ui
                    .small_button(format!("{:.0}%", self.zoom * 100.0))
                    .on_hover_text(t("Ctrl+Wheel / Ctrl+= / Ctrl+- / Klick = Reset 100%"))
                    .clicked()
                {
                    self.zoom = 1.0;
                }
                if ui
                    .small_button(if self.chat.open {
                        t("Chat: AN")
                    } else {
                        t("Chat: AUS")
                    })
                    .clicked()
                {
                    self.chat.open = !self.chat.open;
                }
            });
        });
    }
}

impl eframe::App for KittyCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        i18n::set_active(self.locale.locale.code());
        self.skin.apply_to_ctx(&ctx);
        let skin_pal = self.skin.palette();
        self.dark_mode = !skin_pal.is_light;
        let pal = palette_from_skin(&skin_pal);
        let time_sec = ctx.input(|i| i.time) as f32;

        self.handle_shortcuts(&ctx);
        let active_label = self.active_view.label();
        self.chat.poll(&self.store, &active_label);
        self.settings.poll(&mut self.chat, &self.store);
        if self.chat.open_settings_requested {
            self.chat.open_settings_requested = false;
            self.chat.maximized = false;
            self.active_view = ActiveView::Settings;
        }
        if self.skin.backdrop.animated()
            || self.chat.busy
            || self.settings.scanning
            || self.settings.testing
        {
            ctx.request_repaint();
        }

        egui::Panel::top("kitty_top_menu").show(ui, |ui| {
            self.render_menu_bar(ui);
        });

        if self.chat.open && self.chat.maximized {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    skins::paint_backdrop(
                        ui,
                        &skin_pal,
                        self.skin.backdrop,
                        time_sec,
                        0.35,
                        self.skin.backdrop_intensity,
                    );
                    egui::Frame::NONE
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            self.chat.ui(ui, &self.store, &active_label, &skin_pal);
                        });
                });
            return;
        }

        egui::Panel::left("kitty_nav_rail")
            .default_size(225.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    skins::status_led(ui, pal.good);
                    ui.label(
                        RichText::new("KittyCraft")
                            .size(19.0)
                            .strong()
                            .color(pal.accent),
                    );
                    pill_badge(ui, &t("20 Rassen"), pal.accent);
                });
                ui.label(
                    RichText::new(t("Katzen- & Kitten-Berater"))
                        .small()
                        .color(pal.text_muted),
                );
                ui.separator();

                for v in ActiveView::ALL {
                    let active = self.active_view == v;
                    let resp = ui.add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::selectable(active, RichText::new(v.label()).size(13.5)),
                    );
                    if resp.clicked() {
                        self.active_view = v;
                    }
                }
                if !self.views.status_msg.is_empty() {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        skins::status_led(ui, pal.good);
                        ui.label(
                            RichText::new(&self.views.status_msg)
                                .small()
                                .color(pal.good),
                        );
                    });
                }
            });

        if self.chat.open {
            egui::Panel::right("kitty_chat_dock")
                .default_size(360.0)
                .min_size(280.0)
                .max_size(480.0)
                .resizable(true)
                .show(ui, |ui| {
                    self.chat.ui(ui, &self.store, &active_label, &skin_pal);
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                skins::paint_backdrop(
                    ui,
                    &skin_pal,
                    self.skin.backdrop,
                    time_sec,
                    0.35,
                    self.skin.backdrop_intensity,
                );
                egui::Frame::NONE
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| match self.active_view {
                        ActiveView::Matcher => ui_matcher(ui, &mut self.views, &skin_pal),
                        ActiveView::Encyclopedia => ui_encyclopedia(ui, &mut self.views, &skin_pal),
                        ActiveView::BreedersAndRescue => {
                            ui_breeders_and_rescue(ui, &mut self.views, &skin_pal);
                        }
                        ActiveView::Behavior => ui_behavior(ui, &mut self.views, &skin_pal),
                        ActiveView::CatProblems => ui_cat_problems(ui, &mut self.views, &skin_pal),
                        ActiveView::CatsInMedia => ui_cats_in_media(ui, &mut self.views, &skin_pal),
                        ActiveView::Seniors => ui_seniors(ui, &mut self.views, &skin_pal),
                        ActiveView::MedicalAndInsurance => {
                            ui_medical_and_insurance(ui, &mut self.views, &self.store, &skin_pal);
                        }
                        ActiveView::LegalAndVaccines => {
                            ui_legal_and_vaccines(ui, &mut self.views, &skin_pal);
                        }
                        ActiveView::Toxins => ui_toxins(ui, &mut self.views, &skin_pal),
                        ActiveView::DiaryAndCalendar => {
                            ui_diary_and_calendar(ui, &mut self.views, &self.store, &skin_pal);
                        }
                        ActiveView::ToolsAndPhotos => {
                            ui_tools_and_photos(ui, &mut self.views, &self.store, &skin_pal);
                        }
                        ActiveView::Settings => ui_settings(
                            ui,
                            &mut self.settings,
                            &mut self.chat,
                            &self.store,
                            &mut self.skin,
                            &mut self.locale,
                        ),
                    });
            });

        if self.show_docs_modal {
            egui::Window::new(t("KittyCraft Handbuch, Docs & Bundled Skills"))
                .open(&mut self.show_docs_modal)
                .default_width(680.0)
                .show(&ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::QuickStart,
                            t("Kurzanleitung"),
                        );
                        ui.selectable_value(&mut self.help_tab, HelpTab::Readme, "README");
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::Skills,
                            t("Bundled Skills"),
                        );
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::Shortcuts,
                            t("Tastenkürzel"),
                        );
                    });
                    ui.separator();
                    ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
                        match self.help_tab {
                            HelpTab::QuickStart => {
                                ui.heading(t("Willkommen bei KittyCraft"));
                                ui.label(t("1. Berater & Match: Wohnung vs. Freigang, Haushalt, Allergiehinweis & Pflege -> Top-Katzenrassen."));
                                ui.label(t("2. Enzyklopädie: 20 Katzenrassen mit Kitten- und Erwachsenen-Porträt."));
                                ui.label(t("3. Züchter & Tierschutz: KKÖ/FIFe/TICA-Checks & Tierheime."));
                                ui.label(t("4. Verhalten & 2-Katzen-Regel: Klo-Formel (n+1), Kratzmöbel & Gittertür."));
                                ui.label(t("5. Medizin, Gift-Lexikon & Senioren: Lilien-Notfall, FORL, CNI, 24h-Kliniken & Versicherungen."));
                                ui.label(t("6. Katzi-Tagebuch, Sitter-Kalender, Rechner & Phototool."));
                                ui.label(t("7. AI Katzi-Berater Chat (Ctrl+J): Fragen direkt mit gebündelten Skills klären."));
                            }
                            HelpTab::Readme => {
                                ui.monospace(include_str!("../../../README.md"));
                            }
                            HelpTab::Skills => {
                                let skills = skills_list();
                                ui.horizontal(|ui| {
                                    for (idx, s) in skills.iter().enumerate() {
                                        if ui
                                            .selectable_label(self.selected_skill_idx == idx, s.name)
                                            .clicked()
                                        {
                                            self.selected_skill_idx = idx;
                                        }
                                    }
                                });
                                ui.separator();
                                if let Some(s) = skills.get(self.selected_skill_idx) {
                                    ui.monospace(s.skill_md);
                                }
                            }
                            HelpTab::Shortcuts => {
                                ui.label(t("F1 - Handbuch & Kurzanleitung öffnen/schließen"));
                                ui.label(t("Ctrl+J - Katzi-Berater Chat Dock ein-/ausblenden"));
                                ui.label(t("Ctrl+K - Command Palette"));
                                ui.label(t("Ctrl+Mausrad / Ctrl+= / Ctrl+- - UI Zoom rein/raus"));
                                ui.label(t("Ctrl+0 - Zoom auf 100% zurücksetzen"));
                            }
                        }
                    });
                });
        }

        if self.show_shortcuts_modal {
            egui::Window::new(t("Keyboard Shortcuts"))
                .open(&mut self.show_shortcuts_modal)
                .show(&ctx, |ui| {
                    ui.label(t("F1 - Handbuch & Kurzanleitung"));
                    ui.label(t("Ctrl+J - Katzi-Berater Chat Dock"));
                    ui.label(t("Ctrl+K - Command Palette"));
                    ui.label(t("Ctrl+Wheel / Ctrl+= / Ctrl+- - Zoom In / Out"));
                    ui.label(t("Ctrl+0 - Reset Zoom (100%)"));
                });
        }

        if self.show_about_modal {
            egui::Window::new(t("About KittyCraft"))
                .open(&mut self.show_about_modal)
                .show(&ctx, |ui| {
                    ui.heading(format!("KittyCraft v{}", env!("CARGO_PKG_VERSION")));
                    ui.label(t("Pure-Rust ArtCraft Workstation für Katzen- & Kitten-Beratung, Enzyklopädie (Kitten + Erwachsen), Gift-Lexikon, Recht/Impfungen, Senioren, Katzi-Tagebuch, Sitter-Kalender & Phototool."));
                    ui.label(t("License: MIT OR Apache-2.0"));
                });
        }

        if self.show_palette_modal {
            let mut open = true;
            let mut close_palette = false;
            egui::Window::new(t("Command Palette"))
                .open(&mut open)
                .show(&ctx, |ui| {
                    ui.text_edit_singleline(&mut self.palette_query);
                    let q = self.palette_query.to_lowercase();
                    for v in ActiveView::ALL {
                        let lbl = v.label();
                        if (q.is_empty()
                            || lbl.to_lowercase().contains(&q)
                            || v.label_key().to_lowercase().contains(&q))
                            && ui.button(lbl).clicked()
                        {
                            self.active_view = v;
                            close_palette = true;
                        }
                    }
                });
            if close_palette || !open {
                self.show_palette_modal = false;
            }
        }
    }
}
