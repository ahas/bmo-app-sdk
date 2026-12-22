//! The systemd units a manifest stands for.

use bmo_app_declare::{Manifest, render};

use crate::support::{CONSOLE_MANIFEST, WEB_MANIFEST, generated, generated_for};

#[test]
fn the_unit_stops_by_the_branch_running_work_takes() {
    assert!(generated("deploy/qa-widget.service").contains("TimeoutStopSec=infinity"));
    for (word, line) in [
        ("graceful-resume", "TimeoutStopSec=30"),
        ("stop", "TimeoutStopSec=5"),
    ] {
        let text = format!("running_work = \"{word}\"\n{WEB_MANIFEST}");
        let manifest = Manifest::parse(&text).expect("the branch is read");
        let unit = render(&manifest)
            .into_iter()
            .find(|file| file.path == "deploy/qa-widget.service")
            .expect("the service unit");
        assert!(unit.content.contains(line), "{word}: {line}");
    }
}

#[test]
fn the_units_stand_as_the_platform_watches_them() {
    let service = generated("deploy/qa-widget.service");
    assert!(service.contains("X-BMO-Deploy=bot"));
    assert!(service.contains("Environment=WIDGET_LISTEN=127.0.0.1:7550"));
    assert!(service.contains("Environment=WIDGET_DATA_DIR=%h/.local/share/qa-widget-data"));
    assert!(
        service.contains("Environment=WIDGET_KEY_FILE=%h/.local/share/bmo/data/env/widget-key")
    );
    assert!(service.contains("ExecStart=%h/.local/share/qa-widget/deploy/bin/qa-widget serve"));
    assert!(service.contains("After=network-online.target qa-widget-pages.service"));
    let pages = generated("deploy/qa-widget-pages.service");
    assert!(pages.contains("X-BMO-Deploy=restart"));
    assert!(pages.contains("Environment=PORT=7551"));
    assert!(pages.contains("Environment=NUXT_API_BASE=http://127.0.0.1:7550"));
    assert!(pages.contains("Environment=NUXT_PUBLIC_GOOGLE_SITE_VERIFICATION="));
}

#[test]
fn a_console_unit_waits_on_its_settings() {
    let unit = generated_for(CONSOLE_MANIFEST, "deploy/qa-console.service");
    assert!(
        unit.contains("ConditionPathExists=%h/.local/share/bmo/data/env/console.toml"),
        "the unit does not start without its deployed settings"
    );
    assert!(
        !unit.contains("Environment=QA_CONSOLE_LISTEN"),
        "a console application reads settings files, so the unit sets no listen environment"
    );
    assert!(unit.contains("ExecStart=%h/.local/share/qa-console/deploy/bin/qa-console serve"));
}

#[test]
fn a_unit_that_attaches_names_its_manifest_and_an_artifact_keeps_it() {
    let text = format!(
        "{}\n[attach]\nname = {{ en = \"QA\" }}\nicon = \"i-qa\"\n[artifact]\nkeep = [\"deploy\"]\n",
        CONSOLE_MANIFEST
    );
    assert!(generated_for(&text, "deploy/qa-console.service").contains(
        "Environment=BMO_ATTACH_MANIFEST=%h/.local/share/qa-console/deploy/bmo-app.toml"
    ));
    assert!(generated_for(&text, "testbed.toml").contains("keep = [\"deploy\", \"bmo-app.toml\"]"));
}
