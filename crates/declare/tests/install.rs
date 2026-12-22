//! The install declaration a manifest stands for.

use crate::support::{CONSOLE_MANIFEST, generated, generated_for};

#[test]
fn the_install_reading_carries_ports_inputs_and_the_declared_families() {
    let install = generated("install.toml");
    let parsed: toml::Value = toml::from_str(&install).expect("the reading is valid TOML");
    assert_eq!(parsed["install"].as_integer(), Some(1));
    assert_eq!(
        parsed["restart"].as_str(),
        Some("systemctl --user restart qa-widget.service qa-widget-pages.service")
    );
    let ports = parsed["port"].as_array().expect("ports");
    assert_eq!(ports[0]["name"].as_str(), Some("qa-widget.server"));
    assert_eq!(ports[0]["number"].as_integer(), Some(7550));
    assert_eq!(ports[1]["name"].as_str(), Some("qa-widget.pages"));
    assert_eq!(parsed["input"][0]["name"].as_str(), Some("widget-key"));
    assert_eq!(parsed["input"][0]["secret"].as_bool(), Some(true));
    assert_eq!(parsed["skill"][0]["name"].as_str(), Some("widget-usage"));
    assert_eq!(
        parsed["skill"][0]["dir"].as_str(),
        Some("skills/widget-usage")
    );
    assert!(
        parsed.get("memory").is_none(),
        "the holder line goes to the holder set, not the install declaration"
    );
}

#[test]
fn the_console_install_reading_carries_tokens_settings_and_lines() {
    let install = generated_for(CONSOLE_MANIFEST, "install.toml");
    let parsed: toml::Value = toml::from_str(&install).expect("the reading is valid TOML");
    let needs = parsed["needs"].as_array().expect("needs");
    let programs = needs
        .iter()
        .map(|n| n["program"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        programs,
        vec!["cargo", "bun"],
        "the console family needs no C line"
    );
    assert!(
        needs[0]["what"].as_str().unwrap().contains("and its tool"),
        "the tool's own binary builds too"
    );
    assert_eq!(parsed["port"][0]["name"].as_str(), Some("console.server"));
    assert_eq!(parsed["port"].as_array().map(Vec::len), Some(1));
    assert_eq!(parsed["token"][0]["name"].as_str(), Some("console.service"));
    assert_eq!(parsed["token"][1]["bytes"].as_integer(), Some(32));
    assert_eq!(parsed["token"][1]["encoding"].as_str(), Some("base64"));
    assert_eq!(
        parsed["settings"][0]["file"].as_str(),
        Some("env/console.toml")
    );
    assert!(
        parsed["settings"][0]["text"]
            .as_str()
            .unwrap()
            .contains("listen = \"127.0.0.1:{{port.console.server}}\""),
        "the settings text travels whole, placeholders and all"
    );
    assert_eq!(parsed["line"][0]["key"].as_str(), Some("CONSOLE_ADDRESS"));
}
