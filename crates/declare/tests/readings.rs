//! The set of readings a manifest stands for, and what keeps them from standing.

use bmo_app_declare::{Check, Manifest, check_readings, render};

use crate::support::{Scratch, WEB_MANIFEST, console_with, generated};

#[test]
fn the_web_readings_stand_inside_the_application() {
    let defaults = generated("web/app-defaults.mjs");
    assert!(defaults.contains("apiBase: \"http://127.0.0.1:7550\""));
    assert!(defaults.contains("siteUrl: \"https://widget.example\""));
    assert!(defaults.contains("port: 3550"));
    let manifest = Manifest::parse(WEB_MANIFEST).expect("the manifest reads");
    let files = render(&manifest);
    for path in [
        "testbed.toml",
        "install.toml",
        "deploy/qa-widget.service",
        "deploy/qa-widget-pages.service",
        "scripts/remove.sh",
        "web/scripts/check.sh",
        "web/app-defaults.mjs",
    ] {
        assert!(files.iter().any(|f| f.path == path), "{path} is generated");
    }
}

#[test]
fn a_service_only_application_declares_no_web_halves() {
    let manifest = Manifest::parse(
        r#"
app = 1
name = "qa-plain"
description = "No pages, just the service"
env_prefix = "PLAIN"
deploy_root = "/srv/qa-plain"
data_root = "~/.local/share/qa-plain"
service_port = 7600
"#,
    )
    .expect("the manifest reads");
    let files = render(&manifest);
    assert!(
        !files.iter().any(|f| f.path.contains("pages")),
        "no page server stands where no web half was declared"
    );
    let testbed: toml::Value = toml::from_str(
        &files
            .iter()
            .find(|f| f.path == "testbed.toml")
            .expect("the declaration")
            .content,
    )
    .expect("valid TOML");
    assert_eq!(
        testbed["test"]["languages"].as_array().map(Vec::len),
        Some(1)
    );
    assert!(testbed.get("projects").is_none());
    assert!(testbed["build"].get("step").is_none());
    let install: toml::Value = toml::from_str(
        &files
            .iter()
            .find(|f| f.path == "install.toml")
            .expect("the declaration")
            .content,
    )
    .expect("valid TOML");
    assert_eq!(install["port"].as_array().map(Vec::len), Some(1));
    let needs = install["needs"].as_array().expect("needs");
    assert!(
        !needs.iter().any(|n| n["program"].as_str() == Some("bun")),
        "a service without a web half needs no Bun"
    );
    assert!(
        files
            .iter()
            .find(|f| f.path == "scripts/remove.sh")
            .expect("the removal")
            .content
            .contains("DEPLOY_ROOT=\"/srv/qa-plain\""),
        "a /srv root is kept whole where it was declared"
    );
}

#[test]
fn a_skill_whose_file_stands_nowhere_is_named_when_the_readings_are_checked() {
    let scratch = Scratch::new("skill");
    let root = scratch.path();
    let manifest = root.join("bmo-app.toml");
    std::fs::write(&manifest, WEB_MANIFEST).expect("the manifest written");

    let named = match check_readings(&manifest) {
        Check::OutOfStep(off) => off,
        other => panic!("out of step, said {other:?}"),
    };
    assert!(
        named
            .iter()
            .any(|line| line.starts_with("skill widget-usage:"))
    );

    std::fs::create_dir_all(root.join("skills/widget-usage")).unwrap();
    std::fs::write(root.join("skills/widget-usage/SKILL.md"), "# widget\n").unwrap();
    let Check::OutOfStep(off) = check_readings(&manifest) else {
        panic!("the readings are still unwritten");
    };
    assert!(!off.iter().any(|line| line.starts_with("skill ")));
}

#[test]
fn a_prompt_piece_with_no_words_is_named_when_the_readings_are_checked() {
    let scratch = Scratch::new("prompt");
    let root = scratch.path();
    let manifest = root.join("bmo-app.toml");
    let piece = "[[prompt]]\nkey = \"widget.tags\"\nline = \"chat\"\npart = \"tags\"\nfile = \"guidance/tags.md\"\n";
    std::fs::write(&manifest, format!("{WEB_MANIFEST}\n{piece}")).expect("the manifest written");
    let named = || match check_readings(&manifest) {
        Check::OutOfStep(off) => off
            .iter()
            .any(|line| line.starts_with("prompt widget.tags:")),
        other => panic!("the readings are unwritten, said {other:?}"),
    };
    assert!(named(), "a file that stands nowhere");

    std::fs::create_dir_all(root.join("deploy/guidance")).unwrap();
    std::fs::write(root.join("deploy/guidance/tags.md"), "\n").unwrap();
    assert!(named(), "a blank file");

    std::fs::write(root.join("deploy/guidance/tags.md"), "[job]: a job.\n").unwrap();
    assert!(!named());
}

#[test]
fn a_named_store_manifest_that_stands_nowhere_is_refused_when_the_readings_are_checked() {
    let scratch = Scratch::new("extension");
    let root = scratch.path();
    let manifest = root.join("bmo-app.toml");
    std::fs::write(
        &manifest,
        console_with("extension = \"bmo-extension.toml\"\n"),
    )
    .expect("the manifest written");

    let off = match check_readings(&manifest) {
        Check::OutOfStep(off) => off,
        other => panic!("the readings are to be written, said {other:?}"),
    };

    assert!(
        off.iter()
            .any(|line| line.starts_with("extension bmo-extension.toml:")),
        "the missing store manifest is named: {off:?}"
    );

    std::fs::write(root.join("bmo-extension.toml"), "name = \"qa-service\"\n").expect("it stands");
    let off = match check_readings(&manifest) {
        Check::OutOfStep(off) => off,
        other => panic!("the readings are to be written, said {other:?}"),
    };

    assert!(
        !off.iter().any(|line| line.starts_with("extension ")),
        "a manifest that stands is no refusal: {off:?}"
    );
}
