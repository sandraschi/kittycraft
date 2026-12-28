use crate::i18n::{t, t_fmt};
use crate::theme::{build_cat_portrait, hero_header, palette_from_skin, pill_badge};
use craft_biz_ui::skins::{self, SkinPalette};
use egui::{ColorImage, RichText, ScrollArea, TextureHandle, TextureOptions, Ui};
use kittycraft_core::catalog::{
    cat_human_age, cat_problems, food_ration_grams, match_breeds, media_cats, CatMatchQuery,
    CAT_BREEDS, CAT_INSURANCES, TOXIC_ITEMS, VET_HOSPITALS,
};
use kittycraft_core::store::KittyStore;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

include!(concat!(env!("OUT_DIR"), "/embedded_cats.rs"));

fn load_breed_photo(breed_id: &str, suffix: &str) -> Option<ColorImage> {
    let fname = format!("{breed_id}_{suffix}.jpg");
    if let Some(bytes) = embedded_cat_bytes(&fname) {
        if let Ok(img) = image::load_from_memory(bytes) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            return Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()));
        }
    }
    let mut candidates = vec![
        PathBuf::from("assets/breeds").join(&fname),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/breeds")
            .join(&fname),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets/breeds").join(&fname));
        }
    }
    for path in candidates {
        if let Ok(img) = image::open(&path) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            return Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()));
        }
    }
    None
}

fn fit_aspect_size(tex: &TextureHandle, max_w: f32, max_h: f32) -> egui::Vec2 {
    let nat = tex.size_vec2();
    if nat.x <= 1.0 || nat.y <= 1.0 {
        return egui::vec2(max_w, max_h);
    }
    let scale = (max_w / nat.x).min(max_h / nat.y);
    egui::vec2((nat.x * scale).round(), (nat.y * scale).round())
}

fn ensure_cat_textures(
    ctx: &egui::Context,
    cache: &mut HashMap<String, (TextureHandle, TextureHandle)>,
    breed_id: &str,
) -> (TextureHandle, TextureHandle) {
    cache
        .entry(breed_id.to_string())
        .or_insert_with(|| {
            let breed = CAT_BREEDS
                .iter()
                .find(|b| b.id == breed_id)
                .unwrap_or(&CAT_BREEDS[0]);
            let kit = load_breed_photo(breed_id, "kitten")
                .unwrap_or_else(|| build_cat_portrait(breed, true));
            let adu = load_breed_photo(breed_id, "adult")
                .unwrap_or_else(|| build_cat_portrait(breed, false));
            let tk = ctx.load_texture(format!("kitty_{breed_id}_k"), kit, TextureOptions::LINEAR);
            let ta = ctx.load_texture(format!("kitty_{breed_id}_a"), adu, TextureOptions::LINEAR);
            (tk, ta)
        })
        .clone()
}

#[allow(clippy::too_many_arguments)]
fn render_cat_photo_card(
    ui: &mut Ui,
    skin_pal: &SkinPalette,
    cache: &mut HashMap<String, (TextureHandle, TextureHandle)>,
    breed_id: &str,
    is_kitten: bool,
    max_w: f32,
    max_h: f32,
    caption: Option<&str>,
) {
    let pal = palette_from_skin(skin_pal);
    let (tk, ta) = ensure_cat_textures(ui.ctx(), cache, breed_id);
    let tex = if is_kitten { tk } else { ta };
    let sz = fit_aspect_size(&tex, max_w, max_h);
    skins::skin_card(ui, skin_pal, |ui| {
        ui.vertical(|ui| {
            ui.add(egui::Image::new((tex.id(), tex.size_vec2())).fit_to_exact_size(sz));
            if let Some(cap) = caption {
                ui.label(RichText::new(t(cap)).small().color(pal.text_muted));
            }
        });
    });
}

fn render_cat_photo_banner(
    ui: &mut Ui,
    skin_pal: &SkinPalette,
    cache: &mut HashMap<String, (TextureHandle, TextureHandle)>,
    items: &[(&str, bool, &str)],
    max_w: f32,
    max_h: f32,
) {
    ui.horizontal_wrapped(|ui| {
        for (idx, (breed_id, is_kitten, caption)) in items.iter().enumerate() {
            if idx > 0 {
                ui.add_space(10.0);
            }
            render_cat_photo_card(
                ui,
                skin_pal,
                cache,
                breed_id,
                *is_kitten,
                max_w,
                max_h,
                Some(caption),
            );
        }
    });
    ui.add_space(6.0);
}

pub struct ViewsState {
    pub match_q: CatMatchQuery,
    pub enc_search: String,
    pub enc_selected_idx: usize,
    pub portrait_cache: HashMap<String, (TextureHandle, TextureHandle)>,
    pub tox_query: String,
    pub food_weight_kg: f64,
    pub food_is_kitten: bool,
    pub food_activity: String,
    pub age_years: f64,
    pub num_cats_for_litter: u32,
    pub diary_date: String,
    pub diary_cat: String,
    pub diary_title: String,
    pub diary_notes: String,
    pub diary_weight: String,
    pub diary_mood: String,
    pub cal_start: String,
    pub cal_end: String,
    pub cal_sitter: String,
    pub cal_rel: String,
    pub cal_notes: String,
    pub vet_date: String,
    pub vet_clinic: String,
    pub vet_reason: String,
    pub vet_diag: String,
    pub vet_cost: String,
    pub photo_cat: String,
    pub photo_path: String,
    pub photo_preset: String,
    pub photo_caption: String,
    pub status_msg: String,
}

impl Default for ViewsState {
    fn default() -> Self {
        Self {
            match_q: CatMatchQuery {
                housing: "wohnung".into(),
                household: "single".into(),
                allergies: false,
                max_grooming: 3,
            },
            enc_search: String::new(),
            enc_selected_idx: 0,
            portrait_cache: HashMap::new(),
            tox_query: String::new(),
            food_weight_kg: 4.5,
            food_is_kitten: false,
            food_activity: "normal".into(),
            age_years: 6.0,
            num_cats_for_litter: 2,
            diary_date: "2026-11-15".into(),
            diary_cat: "Alltag".into(),
            diary_title: String::new(),
            diary_notes: String::new(),
            diary_weight: "4.5".into(),
            diary_mood: "Verspielt".into(),
            cal_start: "2026-12-20".into(),
            cal_end: "2026-12-23".into(),
            cal_sitter: String::new(),
            cal_rel: "Nachbar/Familie".into(),
            cal_notes: "2x täglich Nassfutter, Klo reinigen, Spielen".into(),
            vet_date: "2026-11-15".into(),
            vet_clinic: "Vetmeduni Wien".into(),
            vet_reason: "Jahrescheck & Impfung".into(),
            vet_diag: "Alles unauffällig".into(),
            vet_cost: "85".into(),
            photo_cat: "Mimi".into(),
            photo_path: String::new(),
            photo_preset: "Sonnenfenster Warm".into(),
            photo_caption: String::new(),
            status_msg: String::new(),
        }
    }
}

pub fn ui_matcher(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Katzen-Berater & Match"),
        &t("Wohnung, Haushalt, Allergiehinweis & Pflegeaufwand -> passende Rassen."),
    );

    skins::skin_card(ui, skin_pal, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(t("Haltung:"));
            ui.selectable_value(&mut st.match_q.housing, "wohnung".into(), t("Wohnung"));
            ui.selectable_value(
                &mut st.match_q.housing,
                "freigang".into(),
                t("Freigang / Garten"),
            );
            ui.separator();
            ui.label(t("Haushalt:"));
            ui.selectable_value(
                &mut st.match_q.household,
                "single".into(),
                t("Single / Paar"),
            );
            ui.selectable_value(&mut st.match_q.household, "senioren".into(), t("Senioren"));
            ui.selectable_value(
                &mut st.match_q.household,
                "familie_kinder".into(),
                t("Familie mit Kindern"),
            );
            ui.selectable_value(&mut st.match_q.household, "hund".into(), t("Mit Hund"));
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut st.match_q.allergies, t("Leichte Katzenhaar-Allergie"));
            ui.separator();
            ui.label(t("Max. Fellpflege (1-5):"));
            ui.add(egui::Slider::new(&mut st.match_q.max_grooming, 1..=5));
        });
    });

    ui.add_space(6.0);
    let results = match_breeds(&st.match_q);
    ScrollArea::vertical().show(ui, |ui| {
        for r in results.into_iter().take(8) {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    render_cat_photo_card(
                        ui,
                        skin_pal,
                        &mut st.portrait_cache,
                        r.breed_id,
                        false,
                        180.0,
                        135.0,
                        None,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(t(r.breed_name)).size(16.0).strong());
                            let score_s = r.score.to_string();
                            pill_badge(
                                ui,
                                &t_fmt("Score {score}", &[("score", score_s.as_str())]),
                                pal.accent,
                            );
                        });
                        for ok in &r.reasons {
                            ui.label(RichText::new(format!("+ {}", t(ok))).color(pal.good));
                        }
                        for w in &r.warnings {
                            ui.label(RichText::new(format!("! {}", t(w))).color(pal.warn));
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    });
}

pub fn ui_encyclopedia(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Katzen-Enzyklopädie (20 Rassen)"),
        &t("Kitten- & Erwachsenen-Porträt, Charakter, Fellpflege & Erbkrankheiten."),
    );

    ui.horizontal(|ui| {
        ui.label(t("Suche:"));
        ui.text_edit_singleline(&mut st.enc_search);
    });
    ui.add_space(4.0);

    let q = st.enc_search.trim().to_lowercase();
    let filtered: Vec<(usize, &_)> = CAT_BREEDS
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            q.is_empty()
                || b.name.to_lowercase().contains(&q)
                || b.temperament.to_lowercase().contains(&q)
                || b.coat.to_lowercase().contains(&q)
                || t(b.name).to_lowercase().contains(&q)
                || t(b.temperament).to_lowercase().contains(&q)
                || t(b.coat).to_lowercase().contains(&q)
        })
        .collect();

    egui::Panel::left("cat_enc_list")
        .resizable(true)
        .default_size(240.0)
        .min_size(160.0)
        .max_size(440.0)
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("cat_enc_list_scroll")
                .show(ui, |ui| {
                    for (idx, b) in &filtered {
                        let selected = st.enc_selected_idx == *idx;
                        if ui.selectable_label(selected, t(b.name)).clicked() {
                            st.enc_selected_idx = *idx;
                        }
                    }
                });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("cat_enc_detail")
                .show(ui, |ui| {
                    if let Some(b) = CAT_BREEDS.get(st.enc_selected_idx) {
                        skins::skin_card(ui, skin_pal, |ui| {
                            ui.heading(t(b.name));
                            let origin_tr = t(b.origin);
                            ui.label(
                                RichText::new(t_fmt(
                                    "Herkunft: {origin} | Gewicht: {weight} | Lebenserwartung: {lifespan} J.",
                                    &[
                                        ("origin", origin_tr.as_str()),
                                        ("weight", b.weight_kg),
                                        ("lifespan", b.lifespan_years),
                                    ],
                                ))
                                .color(pal.text_muted),
                            );
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                render_cat_photo_card(
                                    ui,
                                    skin_pal,
                                    &mut st.portrait_cache,
                                    b.id,
                                    true,
                                    280.0,
                                    210.0,
                                    Some("Kitten"),
                                );
                                ui.add_space(12.0);
                                render_cat_photo_card(
                                    ui,
                                    skin_pal,
                                    &mut st.portrait_cache,
                                    b.id,
                                    false,
                                    280.0,
                                    210.0,
                                    Some("Erwachsen"),
                                );
                            });
                            ui.add_space(6.0);
                            let coat_tr = t(b.coat);
                            let groom_s = b.grooming_level.to_string();
                            ui.label(t_fmt(
                                "Fell: {coat} (Pflege {grooming}/5)",
                                &[("coat", coat_tr.as_str()), ("grooming", groom_s.as_str())],
                            ));
                            let energy_s = b.energy_level.to_string();
                            let vocal_s = b.vocal_level.to_string();
                            ui.label(t_fmt(
                                "Energie: {energy}/5 | Stimmfreude: {vocal}/5",
                                &[("energy", energy_s.as_str()), ("vocal", vocal_s.as_str())],
                            ));
                            let temp_tr = t(b.temperament);
                            ui.label(t_fmt(
                                "Wesen: {temperament}",
                                &[("temperament", temp_tr.as_str())],
                            ));
                            let health_tr = t(b.health_notes);
                            ui.label(
                                RichText::new(t_fmt(
                                    "Gesundheit: {health}",
                                    &[("health", health_tr.as_str())],
                                ))
                                .color(pal.warn),
                            );
                        });
                    }
                });
        });
}

pub fn ui_breeders_and_rescue(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    hero_header(
        ui,
        skin_pal,
        &t("Züchter & Katzenschutz / Tierheim"),
        &t("Seriöse Vereine (FIFe, TICA, KKÖ), Tierheime & Red-Flags gegen Vermehrer."),
    );
    render_cat_photo_banner(
        ui,
        skin_pal,
        &mut st.portrait_cache,
        &[
            ("ragdoll", true, "Seriöse Kitten-Aufzucht"),
            ("ekh", false, "Tierheim- & Schutzkatzen"),
            ("maine_coon", true, "Gesundheitsgeprüfte Linien"),
        ],
        235.0,
        170.0,
    );
    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Checkliste seriöse Zucht"));
            ui.label(t("- Vereinszugehörigkeit (KKÖ / ÖVEK / FIFe / DEKZV / TICA) mit Stammbaum."));
            ui.label(t("- Abgabe NICHT vor der 12.-14. Lebenswoche (voll geimpft, entwurmt, sozialisiert)."));
            ui.label(t("- Eltern nachweislich auf HCM (Herzultraschall) & PKD (Nieren) getestet."));
            ui.label(t("- Keine Abgabe von Wohnungs-Kitten in Einzelhaltung."));
        });
        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Tierschutz & Tierheime (Auswahl Österreich/DACH)"));
            ui.label(t("- TierQuarTier Wien (1220): Moderne Katzenabteilung, klare Vermittlungschecks."));
            ui.label(t("- Wiener Tierschutzverein (Tierschutzhaus Vösendorf): Kitten, Paar-Katzen & Senioren."));
            ui.label(t("- Pfotenhilfe Lochen / Arche Noah Graz / Katzenhilfe lokal."));
        });
    });
}

pub fn ui_behavior(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    hero_header(
        ui,
        skin_pal,
        &t("Verhalten, Erziehung & 2-Katzen-Regel"),
        &t("Stubenreinheit, Kratzmöbel, Gittertür-Vergesellschaftung & Clickertraining."),
    );
    render_cat_photo_banner(
        ui,
        skin_pal,
        &mut st.portrait_cache,
        &[
            ("siam", false, "2-Katzen-Regel & Sozialverhalten"),
            ("norwegische_waldkatze", false, "Kratzbaum & Catwalks"),
        ],
        235.0,
        170.0,
    );
    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Die goldenen Regeln"));
            ui.label(t("- 2-Katzen-Regel: Kätzchen und junge Wohnungskatzen brauchen kätzische Gesellschaft (Ausnahme: ausdrückliche erwachsene Einzelkatzen aus dem Tierschutz)."));
            ui.label(t("- Katzenklo-Formel (n + 1): Anzahl Katzen + 1 Klos, offen, feines Klumpstreu, räumlich getrennt von Futter & Wasser."));
            ui.label(t("- Kratzen umlenken: Stabile hohe Kratzstämme an Laufwegen (nicht im Eck versteckt)."));
            ui.label(t("- Langsame Vergesellschaftung: Neue Katze zuerst in Ankunftszimmer, Geruchstausch, dann Gittertür mit Leckerlis."));
        });
    });
}

pub fn ui_seniors(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    hero_header(
        ui,
        skin_pal,
        &t("Alte Katzen (Senioren 11+)"),
        &t("Nierendiät (CNI), Arthrose-Hilfen, Hyperthyreose & Demenz-Nachtlicht."),
    );
    render_cat_photo_banner(
        ui,
        skin_pal,
        &mut st.portrait_cache,
        &[
            ("heilige_birma", false, "Würdevolles Altern"),
            ("bkh", false, "Nieren-, Herz- & Gelenk-Vorsorge"),
        ],
        235.0,
        170.0,
    );
    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Senioren-Vorsorge ab 10 Jahren"));
            ui.label(t("- Jährliches Geriatrie-Blutbild inkl. SDMA (Niere), T4 (Schilddrüse) & Blutdruck."));
            ui.label(t("- Arthrose erkennen: Katze springt nicht mehr auf die Fensterbank -> Aufstiegshilfen / Rampen, flacher Klo-Einstieg, Wärmekissen."));
            ui.label(t("- CNI-Management: Hochwertiges Nierenfutter / Phosphatbinder, mehrere Trinkbrunnen."));
            ui.label(t("- Nächtliches Miauen (kognitive Dysfunktion): Kleines Nachtlicht, feste Rituale."));
        });
    });
}

pub fn ui_medical_and_insurance(
    ui: &mut Ui,
    st: &mut ViewsState,
    store: &Arc<KittyStore>,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Medizin, Tierspitäler & Versicherung"),
        &t("Typische Katzenkrankheiten, 24h Notfallkliniken, Versicherungen & Tierarzt-Log."),
    );
    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Typische Katzenkrankheiten"));
            ui.label(t("- FORL (Zahnresorption): Sehr schmerzhaft, äußerlich oft unsichtbar -> Dentalröntgen nötig!"));
            ui.label(t("- CNI (Chronische Niereninsuffizienz): Viel trinken/urinieren, Gewichtsverlust."));
            ui.label(t("- FLUTD / Harnröhrenverschluss (Kater-Notfall!): Häufiges erfolgloses Pressen am Klo -> SOFORT Notdienst!"));
            ui.label(t("- HCM (Hypertrophe Kardiomyopathie): Herzwandverdickung, besonders bei BKH, Maine Coon, Ragdoll."));
        });
        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Notfall-Kliniken & Überweisungsspitäler"));
            for h in VET_HOSPITALS {
                ui.horizontal(|ui| {
                    skins::status_led(
                        ui,
                        if h.emergency_24h {
                            pal.danger
                        } else {
                            pal.good
                        },
                    );
                    ui.label(RichText::new(t(h.name)).strong());
                    ui.label(format!("({})", t(h.city)));
                    if h.emergency_24h {
                        pill_badge(ui, &t("24h NOTFALL"), pal.danger);
                    }
                });
                ui.label(
                    RichText::new(format!("  {} - {}", t(h.kind), t(h.specialty)))
                        .color(pal.text_muted),
                );
            }
        });
        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Katzen-Versicherungen (OP & Voll)"));
            for ins in CAT_INSURANCES {
                ui.label(
                    RichText::new(format!(
                        "{} | {} | {}",
                        t(ins.provider),
                        t(ins.plan_type),
                        ins.approx_monthly_eur
                    ))
                    .strong(),
                );
                ui.label(RichText::new(format!("  {}", t(ins.highlights))).color(pal.text_muted));
            }
        });
        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Tierarzt-Besuch dokumentieren"));
            ui.horizontal(|ui| {
                ui.label(t("Datum:"));
                ui.text_edit_singleline(&mut st.vet_date);
                ui.label(t("Klinik:"));
                ui.text_edit_singleline(&mut st.vet_clinic);
            });
            ui.horizontal(|ui| {
                ui.label(t("Grund:"));
                ui.text_edit_singleline(&mut st.vet_reason);
                ui.label(t("Befund:"));
                ui.text_edit_singleline(&mut st.vet_diag);
                ui.label(t("EUR:"));
                ui.text_edit_singleline(&mut st.vet_cost);
            });
            if ui.button(t("Tierarzt-Besuch speichern")).clicked() {
                let cost = st.vet_cost.trim().replace(',', ".").parse::<f64>().ok();
                if store
                    .add_vet_visit(
                        &st.vet_date,
                        &st.vet_clinic,
                        &st.vet_reason,
                        &st.vet_diag,
                        cost,
                    )
                    .is_ok()
                {
                    st.status_msg = t("Tierarzt-Besuch gespeichert.");
                }
            }
            if let Ok(list) = store.list_vet_visits() {
                for v in list.into_iter().take(5) {
                    ui.label(format!(
                        "{} | {} | {} - {} ({:.2} EUR)",
                        v.date,
                        v.clinic,
                        v.reason,
                        v.diagnosis,
                        v.cost_eur.unwrap_or(0.0)
                    ));
                }
            }
        });
    });
}

pub fn ui_legal_and_vaccines(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    hero_header(
        ui,
        skin_pal,
        &t("Recht, Kastration & Impfplan"),
        &t("Österreichisches Tierschutzgesetz (TSchG), Balkonsicherung & Impfungen."),
    );
    render_cat_photo_banner(
        ui,
        skin_pal,
        &mut st.portrait_cache,
        &[
            ("russisch_blau", false, "Impfpass & Chip-Registrierung"),
            (
                "sibirische_katze",
                false,
                "Balkonschutz & Kastrationspflicht",
            ),
        ],
        235.0,
        170.0,
    );
    ScrollArea::vertical().show(ui, |ui| {
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Rechtliches (Österreich / DACH)"));
            ui.label(t("- Kastrationspflicht (AT): Alle Katzen mit regelmäßigem Zugang ins Freie müssen kastriert werden (Ausnahme bäuerliche Zucht nur unter strengen Auflagen)."));
            ui.label(t("- Balkon- & Fenstersicherung: Kippfensterschutz & stabiles Katzennetz verhindern tödliche Stürze und Einklemmen."));
            ui.label(t("- Mikrochip & Heimtierausweis: Für EU-Reisen zwingend + Tollwutimpfung (mind. 21 Tage vor Abreise)."));
        });
        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.heading(t("Impfplan (Katze)"));
            ui.label(t("- 8. Woche: Katzenschnupfen & Katzenseuche (RCP)"));
            ui.label(t("- 12. Woche: Auffrischung RCP (+ bei Freigang FeLV / Leukose)"));
            ui.label(t("- 16. Woche / 15 Monate: Grundimmunisierung abschließen; Tollwut bei Freigang/Reise."));
        });
    });
}

pub fn ui_cat_problems(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Katzen-Probleme ohne Beschönigung"),
        &t("Unsauberkeit, Möbelkratzen, 3-Uhr-Zoomies, Revieraggression & Freigänger-Gefahren."),
    );
    render_cat_photo_banner(
        ui,
        skin_pal,
        &mut st.portrait_cache,
        &[
            ("bengal", false, "Energie, Zoomies & Auslastung"),
            ("ekh", false, "Revier, Klos (n+1) & Sicherheit"),
        ],
        235.0,
        170.0,
    );
    ScrollArea::vertical().show(ui, |ui| {
        for prob in cat_problems() {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, &t(&prob.severity), pal.danger);
                    ui.label(
                        RichText::new(t(&prob.title))
                            .strong()
                            .size(16.0)
                            .color(pal.text_primary),
                    );
                });
                ui.add_space(4.0);
                ui.label(RichText::new(t("Anzeichen:")).strong());
                ui.label(t(&prob.symptoms));
                ui.label(RichText::new(t("Warum es passiert:")).strong());
                ui.label(t(&prob.why_it_happens));
                let sol_tr = t(&prob.solution);
                ui.colored_label(
                    pal.good,
                    t_fmt(
                        "Lösung & Management: {solution}",
                        &[("solution", sol_tr.as_str())],
                    ),
                );
            });
            ui.add_space(6.0);
        }
    });
}

pub fn ui_cats_in_media(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Katzen in Medien, Film & Popkultur"),
        &t("Von Garfield über Tom, Findus und Kater Mikesch bis Krummbein -- mit Realitäts-Check."),
    );
    ScrollArea::vertical().show(ui, |ui| {
        for cat in media_cats() {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    render_cat_photo_card(
                        ui,
                        skin_pal,
                        &mut st.portrait_cache,
                        &cat.photo_breed_id,
                        false,
                        250.0,
                        185.0,
                        Some(&cat.breed_label),
                    );
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(t(&cat.name))
                                .strong()
                                .size(17.5)
                                .color(pal.text_primary),
                        );
                        ui.label(RichText::new(t(&cat.era_and_medium)).color(pal.accent));
                        ui.add_space(4.0);
                        ui.label(t(&cat.story));
                        ui.add_space(4.0);
                        let check_tr = t(&cat.reality_check);
                        ui.colored_label(
                            pal.warn,
                            t_fmt("Realitäts-Check: {check}", &[("check", check_tr.as_str())]),
                        );
                    });
                });
            });
            ui.add_space(6.0);
        }
    });
}

pub fn ui_toxins(ui: &mut Ui, st: &mut ViewsState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Gift-Lexikon & Notfall-Check"),
        &t("Lilien, Paracetamol, Teebaumöl, Pflanzen & Lebensmittel sofort prüfen."),
    );
    ui.horizontal(|ui| {
        ui.label(t("Substanz / Pflanze:"));
        ui.text_edit_singleline(&mut st.tox_query);
    });
    ui.add_space(6.0);
    let q = st.tox_query.trim().to_lowercase();
    let hits: Vec<&_> = TOXIC_ITEMS
        .iter()
        .filter(|item| {
            q.is_empty()
                || item.name.to_lowercase().contains(&q)
                || item.symptoms.to_lowercase().contains(&q)
                || item.severity.to_lowercase().contains(&q)
                || t(item.name).to_lowercase().contains(&q)
                || t(item.symptoms).to_lowercase().contains(&q)
                || t(item.severity).to_lowercase().contains(&q)
        })
        .collect();
    ScrollArea::vertical().show(ui, |ui| {
        for item in hits {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    skins::status_led(ui, pal.danger);
                    ui.label(RichText::new(t(item.name)).size(15.0).strong());
                    pill_badge(ui, &t(item.severity), pal.danger);
                });
                let sym_tr = t(item.symptoms);
                ui.label(t_fmt(
                    "Symptome: {symptoms}",
                    &[("symptoms", sym_tr.as_str())],
                ));
                let act_tr = t(item.action);
                ui.label(
                    RichText::new(t_fmt(
                        "Sofortmaßnahme: {action}",
                        &[("action", act_tr.as_str())],
                    ))
                    .color(pal.warn),
                );
            });
            ui.add_space(4.0);
        }
    });
}

pub fn ui_diary_and_calendar(
    ui: &mut Ui,
    st: &mut ViewsState,
    store: &Arc<KittyStore>,
    skin_pal: &SkinPalette,
) {
    hero_header(
        ui,
        skin_pal,
        &t("Katzi-Tagebuch & Sitter-Kalender"),
        &t("Gewicht, Stimmung, Pflege & Katzensitter-Betreuung lokal in SQLite speichern."),
    );
    ui.columns(2, |cols| {
        skins::skin_card(&mut cols[0], skin_pal, |ui| {
            ui.heading(t("Tagebuch-Eintrag"));
            ui.horizontal(|ui| {
                ui.label(t("Datum:"));
                ui.text_edit_singleline(&mut st.diary_date);
                ui.label(t("Gewicht (kg):"));
                ui.text_edit_singleline(&mut st.diary_weight);
            });
            ui.horizontal(|ui| {
                ui.label(t("Titel:"));
                ui.text_edit_singleline(&mut st.diary_title);
                ui.label(t("Stimmung:"));
                ui.text_edit_singleline(&mut st.diary_mood);
            });
            ui.label(t("Notizen:"));
            ui.text_edit_multiline(&mut st.diary_notes);
            if ui.button(t("Eintrag speichern")).clicked() && !st.diary_title.trim().is_empty() {
                let w = st.diary_weight.trim().replace(',', ".").parse::<f64>().ok();
                if store
                    .add_diary(
                        &st.diary_date,
                        &st.diary_cat,
                        &st.diary_title,
                        &st.diary_notes,
                        w,
                        &st.diary_mood,
                    )
                    .is_ok()
                {
                    st.diary_title.clear();
                    st.diary_notes.clear();
                    st.status_msg = t("Tagebuch-Eintrag gespeichert.");
                }
            }
            ui.separator();
            if let Ok(entries) = store.list_diary(15) {
                for e in entries {
                    ui.label(format!(
                        "{} | {} ({}) - {} kg",
                        e.date,
                        e.title,
                        e.mood,
                        e.weight_kg.map_or("-".into(), |w| format!("{w:.2}"))
                    ));
                }
            }
        });

        skins::skin_card(&mut cols[1], skin_pal, |ui| {
            ui.heading(t("Katzensitter-Kalender"));
            ui.horizontal(|ui| {
                ui.label(t("Von:"));
                ui.text_edit_singleline(&mut st.cal_start);
                ui.label(t("Bis:"));
                ui.text_edit_singleline(&mut st.cal_end);
            });
            ui.horizontal(|ui| {
                ui.label(t("Sitter:"));
                ui.text_edit_singleline(&mut st.cal_sitter);
                ui.label(t("Beziehung:"));
                ui.text_edit_singleline(&mut st.cal_rel);
            });
            ui.label(t("Fütterung & Hinweise:"));
            ui.text_edit_multiline(&mut st.cal_notes);
            if ui.button(t("Sitter-Termin speichern")).clicked()
                && !st.cal_sitter.trim().is_empty()
                && store
                    .add_sitter_event(
                        &st.cal_start,
                        &st.cal_end,
                        &st.cal_sitter,
                        &st.cal_rel,
                        &st.cal_notes,
                        "Geplant",
                    )
                    .is_ok()
            {
                st.cal_sitter.clear();
                st.status_msg = t("Sitter-Termin gespeichert.");
            }
            ui.separator();
            if let Ok(events) = store.list_sitter_events() {
                for ev in events {
                    ui.label(format!(
                        "{}..{} | {} ({}) - {}",
                        ev.start_date,
                        ev.end_date,
                        ev.sitter_name,
                        ev.sitter_relation,
                        ev.care_notes
                    ));
                }
            }
        });
    });
}

pub fn ui_tools_and_photos(
    ui: &mut Ui,
    st: &mut ViewsState,
    store: &Arc<KittyStore>,
    skin_pal: &SkinPalette,
) {
    hero_header(
        ui,
        skin_pal,
        &t("Rechner & Katzi-Phototool"),
        &t("Futterration, Katzenklo-Formel (n+1), Menschenjahre & Foto-Archiv."),
    );
    ui.columns(2, |cols| {
        skins::skin_card(&mut cols[0], skin_pal, |ui| {
            ui.heading(t("Futter-, Klo- & Altersrechner"));
            ui.horizontal(|ui| {
                ui.label(t("Gewicht (kg):"));
                ui.add(egui::Slider::new(&mut st.food_weight_kg, 0.5..=12.0));
                ui.checkbox(&mut st.food_is_kitten, t("Kitten"));
            });
            ui.horizontal(|ui| {
                ui.label(t("Aktivität:"));
                ui.selectable_value(&mut st.food_activity, "ruhig".into(), t("Ruhig"));
                ui.selectable_value(&mut st.food_activity, "normal".into(), t("Normal"));
                ui.selectable_value(&mut st.food_activity, "aktiv".into(), t("Aktiv"));
            });
            let (kcal, wet, dry) =
                food_ration_grams(st.food_weight_kg, st.food_is_kitten, &st.food_activity);
            let kcal_s = format!("{kcal:.0}");
            let wet_s = format!("{wet:.0}");
            let dry_s = format!("{dry:.0}");
            ui.label(
                RichText::new(t_fmt(
                    "Bedarf: ~{kcal} kcal/Tag -> {wet} g Nassfutter ODER {dry} g Trockenfutter",
                    &[
                        ("kcal", kcal_s.as_str()),
                        ("wet", wet_s.as_str()),
                        ("dry", dry_s.as_str()),
                    ],
                ))
                .strong(),
            );
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(t("Katzenjahre:"));
                ui.add(egui::Slider::new(&mut st.age_years, 0.5..=22.0));
            });
            let human_s = format!("{:.0}", cat_human_age(st.age_years));
            ui.label(t_fmt(
                "Entspricht ca. {years} Menschenjahren",
                &[("years", human_s.as_str())],
            ));
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(t("Anzahl Katzen:"));
                ui.add(egui::Slider::new(&mut st.num_cats_for_litter, 1..=8));
            });
            let litter_s = (st.num_cats_for_litter + 1).to_string();
            ui.label(t_fmt(
                "Empfohlene Katzenklos (n + 1): {count} Klos",
                &[("count", litter_s.as_str())],
            ));
        });

        skins::skin_card(&mut cols[1], skin_pal, |ui| {
            ui.heading(t("Katzi-Phototool"));
            ui.horizontal(|ui| {
                ui.label(t("Katzenname:"));
                ui.text_edit_singleline(&mut st.photo_cat);
            });
            ui.horizontal(|ui| {
                ui.label(t("Preset:"));
                ui.selectable_value(
                    &mut st.photo_preset,
                    "Sonnenfenster Warm".into(),
                    t("Sonnenfenster"),
                );
                ui.selectable_value(&mut st.photo_preset, "Augen-Fokus".into(), t("Augen-Fokus"));
                ui.selectable_value(
                    &mut st.photo_preset,
                    "Kitten-Pastell".into(),
                    t("Kitten-Pastell"),
                );
            });
            ui.horizontal(|ui| {
                ui.label(t("Bildpfad:"));
                ui.text_edit_singleline(&mut st.photo_path);
                if ui.button(t("Datei...")).clicked() {
                    let filter_name = t("Bilder");
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter(&filter_name, &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        st.photo_path = p.display().to_string();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(t("Caption:"));
                ui.text_edit_singleline(&mut st.photo_caption);
            });
            if ui.button(t("Foto-Metadaten speichern")).clicked()
                && !st.photo_path.trim().is_empty()
                && store
                    .add_photo(
                        &st.photo_cat,
                        &st.photo_path,
                        &st.photo_preset,
                        &st.photo_caption,
                    )
                    .is_ok()
            {
                st.photo_caption.clear();
                st.status_msg = t("Foto gespeichert.");
            }
            ui.separator();
            if let Ok(photos) = store.list_photos() {
                for p in photos.into_iter().take(6) {
                    ui.label(format!(
                        "{} | {} [{}] - {}",
                        p.created_at, p.cat_name, p.preset, p.caption
                    ));
                }
            }
        });
    });
}
