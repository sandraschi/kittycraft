use crate::chat_dock::ChatDockState;
use crate::i18n::{t, t_fmt};
use crate::theme::{palette_from_skin, pill_badge};
use craft_biz_ui::i18n::{locale_selector, LocaleState};
use craft_biz_ui::skins::{self, SkinState};
use egui::{RichText, ScrollArea, Ui};
use kittycraft_core::llm::{
    discover_llms, resolve_api_key, save_llm_config, test_llm_connection, DiscoveryReport,
    LlmProvider,
};
use kittycraft_core::store::KittyStore;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

pub enum SettingsWorkerMsg {
    ScanDone(DiscoveryReport),
    TestDone(Result<String, String>),
}

#[derive(Default)]
pub struct SettingsState {
    pub report: Option<DiscoveryReport>,
    pub scanning: bool,
    pub testing: bool,
    pub test_result: Option<Result<String, String>>,
    pub save_msg: String,
    pub rx: Option<Receiver<SettingsWorkerMsg>>,
    pub auto_scanned: bool,
}

impl SettingsState {
    pub fn start_scan(&mut self, ollama_url: &str, lm_url: &str) {
        if self.scanning || self.testing {
            return;
        }
        let o_url = ollama_url.to_string();
        let l_url = lm_url.to_string();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.scanning = true;
        std::thread::spawn(move || {
            let rep = discover_llms(&o_url, &l_url);
            let _ = tx.send(SettingsWorkerMsg::ScanDone(rep));
        });
    }

    pub fn start_test(&mut self, chat: &ChatDockState) {
        if self.scanning || self.testing {
            return;
        }
        let cfg = chat.cfg.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.testing = true;
        self.test_result = None;
        std::thread::spawn(move || {
            let res = test_llm_connection(&cfg);
            let _ = tx.send(SettingsWorkerMsg::TestDone(res));
        });
    }

    pub fn poll(&mut self, chat: &mut ChatDockState, store: &Arc<KittyStore>) {
        if !self.auto_scanned {
            self.auto_scanned = true;
            let o_url = if chat.cfg.provider == LlmProvider::Ollama {
                chat.cfg.base_url.as_str()
            } else {
                "http://127.0.0.1:11434"
            };
            let l_url = if chat.cfg.provider == LlmProvider::LmStudio {
                chat.cfg.base_url.as_str()
            } else {
                "http://127.0.0.1:1234"
            };
            self.start_scan(o_url, l_url);
        }

        let Some(rx) = self.rx.as_ref() else {
            return;
        };
        if let Ok(msg) = rx.try_recv() {
            self.rx = None;
            match msg {
                SettingsWorkerMsg::ScanDone(rep) => {
                    self.scanning = false;
                    // If no model was configured yet, auto-adopt the best discovered model (never blindly "llama3")
                    if chat.cfg.model.trim().is_empty() {
                        if let Some(prov) = rep.recommended_provider {
                            chat.cfg.provider = prov;
                            chat.cfg.base_url = prov.default_base_url().to_string();
                        }
                        if let Some(m) = &rep.recommended_model {
                            chat.cfg.model = m.clone();
                            let _ = save_llm_config(store, &chat.cfg);
                        }
                    }
                    self.report = Some(rep);
                }
                SettingsWorkerMsg::TestDone(res) => {
                    self.testing = false;
                    self.test_result = Some(res);
                }
            }
        }
    }
}

pub fn ui_settings(
    ui: &mut Ui,
    st: &mut SettingsState,
    chat: &mut ChatDockState,
    store: &Arc<KittyStore>,
    skin: &mut SkinState,
    locale: &mut LocaleState,
) {
    let skin_pal = skin.palette();
    let pal = palette_from_skin(&skin_pal);

    ui.heading(t("Einstellungen: Darstellung, Skins, Sprache & LLM"));
    ui.label(
        RichText::new(t(
            "11 offizielle Craft-Skins, 7 Flotten-Sprachen (en/de/fr/es/ja/ko/zh), lokale LLM-Discovery (Ollama/LM Studio), BYOK & Agentic DE Coop.",
        ))
        .color(pal.text_muted),
    );
    ui.add_space(6.0);

    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_settings_card(ui, skin);
        let skin_pal = skin.palette();
        let pal = palette_from_skin(&skin_pal);
        ui.add_space(6.0);
        skins::skin_card(ui, &skin_pal, |ui| {
            ui.horizontal(|ui| {
                ui.strong(t("Sprache / Locale (7 Fleet Locales):"));
                if locale_selector(ui, "kitty_settings_locale", &mut locale.locale) {
                    locale.save();
                }
            });
        });
        ui.add_space(8.0);
        ui.columns(2, |cols| {
            // Left column: Discovery & Model Picker
            skins::skin_card(&mut cols[0], &skin_pal, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(t("1. Lokale LLMs & Env-Keys"));
                    if ui
                        .add_enabled(
                            !st.scanning && !st.testing,
                            egui::Button::new(if st.scanning {
                                t("Scanne...")
                            } else {
                                t("Jetzt scannen")
                            }),
                        )
                        .clicked()
                    {
                        st.start_scan("http://127.0.0.1:11434", "http://127.0.0.1:1234");
                    }
                });
                ui.separator();

                if let Some(rep) = &st.report {
                    ui.horizontal(|ui| {
                        skins::status_led(
                            ui,
                            if rep.ollama_online {
                                pal.good
                            } else {
                                pal.warn
                            },
                        );
                        ui.label(RichText::new("Ollama:").strong());
                        if rep.ollama_online {
                            let cnt = rep.ollama_models.len().to_string();
                            pill_badge(
                                ui,
                                &t_fmt("ONLINE ({count} Modelle)", &[("count", cnt.as_str())]),
                                pal.good,
                            );
                        } else {
                            pill_badge(ui, &t("OFFLINE"), pal.warn);
                        }
                    });
                    if let Some(err) = &rep.ollama_error {
                        ui.label(RichText::new(err).small().color(pal.text_muted));
                    } else {
                        ui.label(
                            RichText::new(t("Klicke ein Modell zum Auswählen:"))
                                .small()
                                .color(pal.text_muted),
                        );
                        ScrollArea::vertical()
                            .id_salt("ollama_model_list")
                            .max_height(190.0)
                            .show(ui, |ui| {
                                for m in &rep.ollama_models {
                                    let selected = chat.cfg.provider == LlmProvider::Ollama
                                        && chat.cfg.model == m.name;
                                    let mut badges = Vec::new();
                                    if m.is_loaded {
                                        badges.push("VRAM".to_string());
                                    }
                                    if !m.parameter_size.is_empty() {
                                        badges.push(m.parameter_size.clone());
                                    }
                                    if m.supports_tools {
                                        badges.push("tools".to_string());
                                    }
                                    if m.is_embedding {
                                        badges.push("embed".to_string());
                                    }
                                    if m.size_gb > 0.0 {
                                        badges.push(format!("{:.1} GB", m.size_gb));
                                    }
                                    let label = if badges.is_empty() {
                                        m.name.clone()
                                    } else {
                                        format!("{} [{}]", m.name, badges.join(" | "))
                                    };
                                    if ui
                                        .add_enabled(
                                            !m.is_embedding,
                                            egui::Button::selectable(selected, label),
                                        )
                                        .clicked()
                                    {
                                        chat.cfg.provider = LlmProvider::Ollama;
                                        chat.cfg.base_url = rep.ollama_url.clone();
                                        chat.cfg.model = m.name.clone();
                                        st.save_msg.clear();
                                    }
                                }
                            });
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        skins::status_led(
                            ui,
                            if rep.lm_studio_online {
                                pal.good
                            } else {
                                pal.text_muted
                            },
                        );
                        ui.label(RichText::new("LM Studio:").strong());
                        if rep.lm_studio_online {
                            let cnt = rep.lm_studio_models.len().to_string();
                            pill_badge(
                                ui,
                                &t_fmt("ONLINE ({count} Modelle)", &[("count", cnt.as_str())]),
                                pal.good,
                            );
                        } else {
                            pill_badge(ui, &t("OFFLINE"), pal.text_muted);
                        }
                    });
                    if rep.lm_studio_online {
                        for m in &rep.lm_studio_models {
                            let selected = chat.cfg.provider == LlmProvider::LmStudio
                                && chat.cfg.model == m.name;
                            if ui.selectable_label(selected, &m.name).clicked() {
                                chat.cfg.provider = LlmProvider::LmStudio;
                                chat.cfg.base_url = rep.lm_studio_url.clone();
                                chat.cfg.model = m.name.clone();
                            }
                        }
                    } else if let Some(err) = &rep.lm_studio_error {
                        ui.label(
                            RichText::new(t_fmt(
                                "Port 1234 nicht aktiv ({err})",
                                &[("err", err.as_str())],
                            ))
                            .small()
                            .color(pal.text_muted),
                        );
                    }

                    ui.add_space(6.0);
                    ui.label(RichText::new(t("Environment API-Keys:")).strong());
                    ui.horizontal_wrapped(|ui| {
                        for (k, ok) in &rep.env_keys {
                            let color = if *ok { pal.good } else { pal.text_muted };
                            let txt = if *ok {
                                format!("{k}: SET")
                            } else {
                                format!("{k}: -")
                            };
                            pill_badge(ui, &txt, color);
                        }
                    });
                } else {
                    ui.spinner();
                    ui.label(t("Suche lokale Modelle und Environment-Keys..."));
                }
            });

            // Right column: Provider, BYOK, Test, Save & Agentic DE Coop
            skins::skin_card(&mut cols[1], &skin_pal, |ui| {
                ui.heading(t("2. Aktiver Provider & BYOK"));
                ui.separator();

                ui.horizontal_wrapped(|ui| {
                    for p in LlmProvider::ALL {
                        if ui
                            .selectable_label(chat.cfg.provider == p, p.label())
                            .clicked()
                        {
                            chat.cfg.provider = p;
                            chat.cfg.base_url = p.default_base_url().to_string();
                            let hint = p.default_model_hint();
                            if !hint.is_empty() {
                                chat.cfg.model = hint.to_string();
                            }
                            st.test_result = None;
                        }
                    }
                });

                if chat.cfg.provider == LlmProvider::OpenAiCompat {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t("Presets:")).small());
                        if ui.small_button("OpenAI").clicked() {
                            chat.cfg.base_url = "https://api.openai.com".into();
                            chat.cfg.model = "gpt-4o-mini".into();
                        }
                        if ui.small_button("OpenRouter").clicked() {
                            chat.cfg.base_url = "https://openrouter.ai/api".into();
                            chat.cfg.model = "google/gemini-2.5-flash".into();
                        }
                        if ui.small_button("Groq").clicked() {
                            chat.cfg.base_url = "https://api.groq.com/openai".into();
                            chat.cfg.model = "llama-3.3-70b-versatile".into();
                        }
                    });
                } else if chat.cfg.provider == LlmProvider::Gemini {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t("Gemini Modelle:")).small());
                        for m in ["gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.0-flash"] {
                            if ui.small_button(m).clicked() {
                                chat.cfg.model = m.into();
                            }
                        }
                    });
                }

                ui.add_space(4.0);
                egui::Grid::new("llm_settings_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(t("Base URL:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut chat.cfg.base_url)
                                .desired_width(260.0),
                        );
                        ui.end_row();

                        ui.label(t("Model:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut chat.cfg.model).desired_width(260.0),
                        );
                        ui.end_row();

                        ui.label(t("API Key (BYOK):"));
                        ui.add(
                            egui::TextEdit::singleline(&mut chat.cfg.api_key)
                                .password(true)
                                .hint_text(t("leer = Env-Key nutzen (falls gesetzt)"))
                                .desired_width(260.0),
                        );
                        ui.end_row();
                    });

                let key_status = if chat.cfg.provider.is_local(&chat.cfg.base_url) {
                    t("Lokal - kein API-Key erforderlich.")
                } else if !chat.cfg.api_key.trim().is_empty() {
                    t("BYOK-Key eingetragen.")
                } else if resolve_api_key(&chat.cfg).is_some() {
                    t("Env-Key automatisch erkannt (leer lassen ok).")
                } else {
                    t("Kein API-Key gefunden - bitte BYOK eingeben oder Env-Key setzen.")
                };
                ui.label(RichText::new(key_status).small().color(pal.text_muted));

                ui.add_space(6.0);
                ui.checkbox(
                    &mut chat.cfg.tools_enabled,
                    t("Tool-Calling im Chat aktivieren"),
                );
                ui.checkbox(
                    &mut chat.cfg.save_transcripts,
                    t("Chat-Transkripte lokal speichern (.jsonl)"),
                );
                ui.label(t("Extra System-Hinweis:"));
                ui.text_edit_multiline(&mut chat.cfg.user_extra_prompt);

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !st.testing && !st.scanning,
                            egui::Button::new(if st.testing {
                                t("Teste...")
                            } else {
                                t("Verbindung testen")
                            }),
                        )
                        .clicked()
                    {
                        st.start_test(chat);
                    }
                    if ui.button(t("Einstellungen speichern")).clicked() {
                        match save_llm_config(store, &chat.cfg) {
                            Ok(()) => st.save_msg = t("Gespeichert."),
                            Err(e) => {
                                let es = e.to_string();
                                st.save_msg = t_fmt("Fehler: {err}", &[("err", es.as_str())]);
                            }
                        }
                    }
                    if !st.save_msg.is_empty() {
                        ui.label(RichText::new(&st.save_msg).color(pal.good));
                    }
                });

                if let Some(res) = &st.test_result {
                    ui.add_space(4.0);
                    match res {
                        Ok(msg) => {
                            ui.label(RichText::new(msg).color(pal.good));
                        }
                        Err(err) => {
                            ui.label(
                                RichText::new(t_fmt(
                                    "Test fehlgeschlagen: {err}",
                                    &[("err", err.as_str())],
                                ))
                                .color(pal.danger),
                            );
                        }
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.heading(t("3. Coop mit Agentic DE (MCP)"));
                ui.label(
                    RichText::new(t(
                        "KittyCraft bringt einen vollständigen stdio MCP-Server mit (Tools + Bundled Skills als MCP Resources). In Antigravity / Claude / Cursor ist kein separater API-Key nötig:",
                    ))
                    .small()
                    .color(pal.text_muted),
                );
                let exe_hint = std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|d| d.join("kittycraft-mcp.exe")))
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "kittycraft-mcp.exe".into());
                ui.monospace(t_fmt("Command: {cmd}", &[("cmd", exe_hint.as_str())]));
                ui.monospace("CLI Smoke: .\\start.ps1 -Smoke | MCP: .\\start.ps1 -Mcp");
            });
        });
    });
}
