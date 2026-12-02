//! The store manifest a service holds for itself: where its manifest names one, the deployment
//! declares it once the service is up and the removal withdraws it; where none is named, neither
//! step stands, and a named file that does not stand beside the manifest is refused.

use std::path::PathBuf;

use bmo_app_declare::{Check, Manifest, render};

const SERVICE: &str = r#"
app = 1
name = "qa-service"
description = "A service kept for a test"
env_prefix = "QA_SERVICE"
deploy_root = "~/.local/share/qa-service"
data_root = "~/.local/share/bmo/data"
data_folder = "qa-service"
service_port = 7570
checkout = "~/repos/ahas/bmo/services/qa-service"
"#;

fn named(what: &str) -> String {
    SERVICE.replacen(
        "data_folder = \"qa-service\"\n",
        &format!("data_folder = \"qa-service\"\nextension = \"{what}\"\n"),
        1,
    )
}

fn reading(manifest: &str, path: &str) -> String {
    let manifest = Manifest::parse(manifest).expect("the manifest reads");

    render(&manifest)
        .into_iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("no reading stands at {path}"))
        .content
}

#[test]
fn a_named_store_manifest_is_declared_after_health_and_withdrawn_on_removal() {
    let naming = named("bmo-extension.toml");
    let testbed: toml::Value =
        toml::from_str(&reading(&naming, "testbed.toml")).expect("the reading is valid TOML");
    let steps = testbed["deploy"]["step"].as_array().expect("deploy steps");
    let declare = steps
        .iter()
        .find(|step| step["id"].as_str() == Some("extension-declare"))
        .expect("an extension-declare step");
    let command = declare["command"].as_str().expect("a step command");

    assert_eq!(
        declare["phase"].as_str(),
        Some("after-health"),
        "the store is told of a service only once it answers"
    );
    assert!(
        command.contains("extension declare bmo-extension.toml --service qa-service"),
        "the repository's own manifest is declared as the declaring service: {command}"
    );
    assert!(
        command.contains("[ -x \"$pocket\" ] || exit 0"),
        "a machine with no tool host still deploys: {command}"
    );
    assert!(
        command.contains("\"$pocket\" extension --help")
            && command.contains("carries no 'extension' noun")
            && command.contains("exit 0"),
        "a tool host older than the `extension` noun is skipped with a line, never failed: {command}"
    );
    assert!(
        reading(&naming, "scripts/remove.sh").contains("EXTENSION=\"bmo-extension.toml\""),
        "the removal takes the extension back with the service"
    );

    // A manifest naming none declares nothing and withdraws nothing.
    let plain = reading(SERVICE, "testbed.toml");
    assert!(!plain.contains("extension-declare"));
    assert!(reading(SERVICE, "scripts/remove.sh").contains("EXTENSION=\"\""));
}

#[test]
fn a_store_manifest_of_another_name_is_refused_naming_the_one_name() {
    let reason = Manifest::parse(&named("extension.toml")).expect_err("the name is fixed");

    assert!(
        reason.contains("bmo-extension.toml"),
        "the refusal gives the one name, said: {reason}"
    );
}

#[test]
fn a_named_store_manifest_that_stands_nowhere_is_refused_when_the_readings_are_checked() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("bmo-app-declare-extension-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("a scratch root");
    let manifest = root.join("bmo-app.toml");
    std::fs::write(&manifest, named("bmo-extension.toml")).expect("the manifest written");

    let off = match bmo_app_declare::check_readings(&manifest) {
        Check::OutOfStep(off) => off,
        other => panic!("the readings are to be written, said {other:?}"),
    };

    assert!(
        off.iter()
            .any(|line| line.starts_with("extension bmo-extension.toml:")),
        "the missing store manifest is named: {off:?}"
    );

    std::fs::write(root.join("bmo-extension.toml"), "name = \"qa-service\"\n").expect("it stands");
    let off = match bmo_app_declare::check_readings(&manifest) {
        Check::OutOfStep(off) => off,
        other => panic!("the readings are to be written, said {other:?}"),
    };

    assert!(
        !off.iter().any(|line| line.starts_with("extension ")),
        "a manifest that stands is no refusal: {off:?}"
    );

    std::fs::remove_dir_all(&root).expect("the scratch root removed");
}
