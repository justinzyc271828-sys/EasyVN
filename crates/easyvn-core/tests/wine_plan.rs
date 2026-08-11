use easyvn_core::{WineArch, WineConfig, WinePlan, WineStep};
use std::collections::BTreeMap;

fn kirikiri_like_config() -> WineConfig {
    WineConfig {
        arch: WineArch::Win64,
        windows: "win10".into(),
        locale: Some("ja-JP".into()),
        winetricks: vec!["quartz".into(), "devenum".into(), "cjkfonts".into()],
        dll_overrides: BTreeMap::from([
            ("quartz".to_string(), "native,builtin".to_string()),
            ("devenum".to_string(), "native,builtin".to_string()),
        ]),
        env: BTreeMap::new(),
    }
}

#[test]
fn default_config_is_minimal() {
    let plan = WinePlan::from_config(&WineConfig::default(), "game.exe", &[]);
    assert_eq!(plan.env.get("WINEARCH").map(String::as_str), Some("win64"));
    assert!(!plan.env.contains_key("LANG"));
    assert!(!plan.env.contains_key("WINEDLLOVERRIDES"));
    assert_eq!(plan.steps.len(), 2);
    assert!(matches!(plan.steps[0], WineStep::CreateBottle { .. }));
    assert!(matches!(plan.steps[1], WineStep::Launch { .. }));
}

#[test]
fn locale_becomes_lang_env() {
    let plan = WinePlan::from_config(&kirikiri_like_config(), "game.exe", &[]);
    assert_eq!(
        plan.env.get("LANG").map(String::as_str),
        Some("ja_JP.UTF-8")
    );
    assert_eq!(
        plan.env.get("LC_ALL").map(String::as_str),
        Some("ja_JP.UTF-8")
    );
}

#[test]
fn dll_overrides_join_sorted_and_semicolon_separated() {
    let plan = WinePlan::from_config(&kirikiri_like_config(), "game.exe", &[]);
    // BTreeMap ordering: devenum < quartz
    assert_eq!(
        plan.env.get("WINEDLLOVERRIDES").map(String::as_str),
        Some("devenum=native,builtin;quartz=native,builtin")
    );
}

#[test]
fn steps_are_ordered_prepare_then_launch() {
    let plan = WinePlan::from_config(
        &kirikiri_like_config(),
        "game.exe",
        &["-windowed".to_string()],
    );
    assert_eq!(plan.steps.len(), 4);
    assert!(
        matches!(&plan.steps[0], WineStep::CreateBottle { arch: WineArch::Win64, windows } if windows == "win10")
    );
    assert!(matches!(&plan.steps[1], WineStep::Winetricks { verbs } if verbs.len() == 3));
    assert!(matches!(&plan.steps[2], WineStep::DllOverrides { overrides } if overrides.len() == 2));
    assert!(
        matches!(&plan.steps[3], WineStep::Launch { exe, args } if exe == "game.exe" && args.len() == 1)
    );
}

#[test]
fn recipe_level_env_is_merged() {
    let mut config = WineConfig::default();
    config.env.insert("DXVK_HUD".into(), "fps".into());
    let plan = WinePlan::from_config(&config, "game.exe", &[]);
    assert_eq!(plan.env.get("DXVK_HUD").map(String::as_str), Some("fps"));
}

#[test]
fn plan_serializes_for_ipc() {
    let plan = WinePlan::from_config(&kirikiri_like_config(), "game.exe", &[]);
    let json = serde_json::to_string(&plan).unwrap();
    assert!(json.contains("\"step\":\"create-bottle\""));
    assert!(json.contains("\"step\":\"launch\""));
}
