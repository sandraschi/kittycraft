pub mod catalog;
pub mod command;
pub mod error;
pub mod llm;
pub mod skills;
pub mod store;

#[cfg(test)]
mod tests {
    use super::catalog::{check_toxin, food_ration_grams, match_breeds, CatMatchQuery, CAT_BREEDS};
    use super::command::dispatch_tool;
    use super::skills::{skill_by_name, skills_list};
    use super::store::KittyStore;
    use serde_json::json;

    #[test]
    fn match_indoor_senior_prefers_calm_breeds() {
        let q = CatMatchQuery {
            housing: "wohnung".into(),
            household: "senioren".into(),
            allergies: false,
            max_grooming: 3,
        };
        let res = match_breeds(&q);
        assert_eq!(res.len(), CAT_BREEDS.len());
        assert!(res[0].score >= res[res.len() - 1].score);
    }

    #[test]
    fn lily_toxicity_is_critical() {
        let hits = check_toxin("Lilie");
        assert!(!hits.is_empty());
        assert!(hits[0].severity.contains("LEBENSGEFAHR"));
    }

    #[test]
    fn food_calc_and_store_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        let (kcal, wet, dry) = food_ration_grams(4.5, false, "normal");
        assert!(kcal > 150.0 && wet > dry);
        let store = KittyStore::open_in_memory()?;
        let id = store.add_diary(
            "2026-11-15",
            "Gewicht",
            "Wiegen",
            "Alles gut",
            Some(4.5),
            "Entspannt",
        )?;
        assert!(id > 0);
        let list = store.list_diary(10)?;
        assert_eq!(list.len(), 1);
        let st = dispatch_tool(&store, "kitty_status", &json!({}))?;
        assert_eq!(st["breeds"], 20);
        Ok(())
    }

    #[test]
    fn bundled_skills_meet_standard() -> Result<(), Box<dyn std::error::Error>> {
        let skills = skills_list();
        assert_eq!(skills.len(), 2);
        for s in skills {
            assert!(s.skill_md.len() <= 12 * 1024);
            assert!(!s.skill_md.contains('\u{2014}'));
            assert!(skill_by_name(s.name).is_ok());
        }
        Ok(())
    }

    #[test]
    fn pick_best_ollama_model_skips_embeddings() {
        use super::llm::{pick_best_ollama_model, DiscoveredModel};
        let models = vec![
            DiscoveredModel {
                name: "nomic-embed-text:latest".into(),
                parameter_size: "137M".into(),
                quantization: "F16".into(),
                supports_tools: false,
                is_embedding: true,
                is_loaded: true,
                size_gb: 0.3,
            },
            DiscoveredModel {
                name: "rsi-qwen9b:latest".into(),
                parameter_size: "9.0B".into(),
                quantization: "Q4_K_M".into(),
                supports_tools: true,
                is_embedding: false,
                is_loaded: false,
                size_gb: 6.1,
            },
        ];
        assert_eq!(
            pick_best_ollama_model(&models).as_deref(),
            Some("rsi-qwen9b:latest")
        );
    }

    #[test]
    fn media_cats_and_cat_problems_are_populated() {
        let media = super::catalog::media_cats();
        assert!(media.len() >= 10);
        assert!(media.iter().any(|c| c.name.contains("Garfield")));
        assert!(media.iter().any(|c| c.name.contains("Findus")));
        let probs = super::catalog::cat_problems();
        assert!(probs.len() >= 6);
        assert!(probs.iter().any(|p| p.title.contains("Unsauberkeit")));
        assert!(probs.iter().any(|p| p.title.contains("Zoomies")));
    }

    #[test]
    fn cat_human_age_scales_correctly() {
        assert_eq!(super::catalog::cat_human_age(1.0), 15.0);
        assert_eq!(super::catalog::cat_human_age(2.0), 24.0);
        assert_eq!(super::catalog::cat_human_age(10.0), 56.0);
    }

    #[test]
    fn catalog_has_twenty_breeds_and_hospitals_and_insurances() {
        assert_eq!(CAT_BREEDS.len(), 20);
        assert!(!super::catalog::VET_HOSPITALS.is_empty());
        assert!(!super::catalog::CAT_INSURANCES.is_empty());
    }

    #[test]
    fn llm_default_config_starts_with_empty_model() {
        let cfg = super::llm::LlmConfig::default();
        assert!(cfg.model.is_empty());
    }

    #[test]
    fn dispatch_breeds_list_and_match_breeds_work() -> Result<(), Box<dyn std::error::Error>> {
        let store = KittyStore::open_in_memory()?;
        let all = dispatch_tool(&store, "kitty_breeds_list", &json!({}))?;
        assert!(all.to_string().contains("Maine Coon"));
        let matched = dispatch_tool(
            &store,
            "kitty_match_breeds",
            &json!({"housing": "wohnung", "household": "senioren"}),
        )?;
        assert!(matched.to_string().contains("score"));
        Ok(())
    }

    #[test]
    fn dispatch_toxic_food_and_hospitals_tools_work() -> Result<(), Box<dyn std::error::Error>> {
        let store = KittyStore::open_in_memory()?;
        let tox = dispatch_tool(&store, "kitty_toxic_check", &json!({"query": "Lilie"}))?;
        assert!(tox.to_string().contains("LEBENSGEFAHR"));
        let food = dispatch_tool(
            &store,
            "kitty_food_calc",
            &json!({"weight_kg": 4.0, "is_kitten": false}),
        )?;
        assert!(food.to_string().contains("wet_food_g_per_day"));
        let hosp = dispatch_tool(&store, "kitty_hospitals_and_insurance", &json!({}))?;
        assert!(hosp.to_string().contains("Vetmeduni"));
        Ok(())
    }

    #[test]
    fn dispatch_diary_calendar_vet_and_skill_read_work() -> Result<(), Box<dyn std::error::Error>> {
        let store = KittyStore::open_in_memory()?;
        let _ = dispatch_tool(
            &store,
            "kitty_diary_add",
            &json!({"date": "2026-12-28", "cat_name": "Mizi", "title": "Spielstunde", "notes": "Brav"}),
        )?;
        let diary = dispatch_tool(&store, "kitty_diary_list", &json!({"limit": 5}))?;
        assert!(diary.to_string().contains("Spielstunde"));

        let _ = dispatch_tool(
            &store,
            "kitty_calendar_add",
            &json!({"start_date": "2026-12-30", "end_date": "2026-12-31", "sitter_name": "Anna", "relation": "Nachbarin"}),
        )?;
        let cal = dispatch_tool(&store, "kitty_calendar_list", &json!({}))?;
        assert!(cal.to_string().contains("Anna"));

        let _ = dispatch_tool(
            &store,
            "kitty_vet_visit_add",
            &json!({"date": "2026-12-28", "clinic": "Tierklinik", "reason": "Impfung", "cost_eur": 75.0}),
        )?;
        let first_skill = skills_list()[0].name;
        let skills = dispatch_tool(&store, "kitty_skill_read", &json!({"name": first_skill}))?;
        assert!(skills.to_string().contains(first_skill));
        Ok(())
    }

    #[test]
    fn food_ration_clamps_extreme_weights() {
        let (k_low, _, _) = food_ration_grams(0.01, true, "aktiv");
        let (k_high, _, _) = food_ration_grams(99.0, false, "ruhig");
        assert!(k_low > 20.0);
        assert!(k_high > k_low);
    }

    #[test]
    fn match_allergy_filter_works() {
        let q = CatMatchQuery {
            housing: "wohnung".into(),
            household: "single".into(),
            allergies: true,
            max_grooming: 3,
        };
        let res = match_breeds(&q);
        assert_eq!(res.len(), CAT_BREEDS.len());
        assert!(res[0].score >= 50);
    }

    #[test]
    fn toxic_check_handles_unknown_query_gracefully() {
        let hits = check_toxin("unbekannte_harmlose_pflanze_xyz");
        assert!(hits.is_empty());
    }

    #[test]
    fn skill_by_name_returns_error_for_unknown_skill() {
        assert!(skill_by_name("nonexistent-skill").is_err());
    }

    #[test]
    fn all_media_cats_reference_valid_breed_photos() {
        let valid_ids: Vec<&str> = CAT_BREEDS.iter().map(|b| b.id).collect();
        for cat in super::catalog::media_cats() {
            assert!(
                valid_ids.contains(&cat.photo_breed_id.as_str()),
                "unknown photo_breed_id: {}",
                cat.photo_breed_id
            );
        }
    }

    #[test]
    fn tools_list_exposes_twelve_tools() {
        assert_eq!(super::command::tools_list().len(), 12);
    }

    #[test]
    fn dispatch_unknown_tool_returns_error() -> Result<(), Box<dyn std::error::Error>> {
        let store = KittyStore::open_in_memory()?;
        assert!(dispatch_tool(&store, "kitty_unknown_tool", &json!({})).is_err());
        Ok(())
    }
}
