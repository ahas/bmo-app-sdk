#![cfg(unix)]
//! The removal script a manifest stands for, run on a scratch machine.

use crate::support::{CONSOLE_MANIFEST, Machine, WEB_MANIFEST};

#[test]
fn the_removal_script_guards_the_roots_it_bakes() {
    let machine = Machine::new("guard");
    let outside = machine.file("outside/kept");
    let outside = outside.parent().expect("a folder").to_str().expect("UTF-8");

    for root in ["deploy_root", "data_root"] {
        let was = if root == "deploy_root" {
            "~/.local/share/qa-widget"
        } else {
            "~/.local/share/qa-widget-data"
        };
        let manifest = WEB_MANIFEST.replace(
            &format!("{root} = \"{was}\""),
            &format!("{root} = \"{outside}\""),
        );
        let refused = machine.remove(&manifest, &["--yes", "--purge-data"]);
        assert_eq!(refused.status.code(), Some(3), "{root}: {refused:?}");
    }

    assert!(std::path::Path::new(outside).join("kept").is_file());
    assert_eq!(machine.calls(), "", "refused before any step");
}

#[test]
fn a_removal_plans_by_default_and_changes_nothing() {
    let machine = Machine::new("plan");
    let kept = [
        machine.file(".config/systemd/user/qa-widget.service"),
        machine.file(".local/share/qa-widget/deploy/bin/qa-widget"),
        machine.file(".local/share/qa-widget-data/widget.db"),
    ];

    for args in [&[][..], &["--purge-data"]] {
        let planned = machine.remove(WEB_MANIFEST, args);
        assert!(planned.status.success(), "{planned:?}");
    }

    assert!(kept.iter().all(|file| file.is_file()));
    assert_eq!(machine.calls(), "");
}

#[test]
fn a_removal_keeps_the_data_until_the_purge_is_said() {
    let machine = Machine::new("web");
    let gone = [
        machine.file(".config/systemd/user/qa-widget.service"),
        machine.file(".config/systemd/user/qa-widget-pages.service"),
        machine.file(".local/share/qa-widget/deploy/bin/qa-widget"),
    ];
    let data = machine.file(".local/share/qa-widget-data/widget.db");
    let other = machine.file(".local/share/another/kept");

    assert!(machine.remove(WEB_MANIFEST, &["--yes"]).status.success());
    assert!(gone.iter().all(|file| !file.exists()));
    assert!(data.is_file(), "the data stays");

    let purged = machine.remove(WEB_MANIFEST, &["--yes", "--purge-data"]);
    assert!(purged.status.success(), "{purged:?}");
    assert!(!data.exists());
    assert!(other.is_file());
}

#[test]
fn a_console_removal_takes_its_own_folder_of_the_shared_root_alone() {
    let machine = Machine::new("console");
    let own = machine.file(".local/share/bmo/data/qa-console/console.db");
    let others = [
        machine.file(".local/share/bmo/data/another/another.db"),
        machine.file(".local/share/bmo/data/env/console.toml"),
    ];

    let removed = machine.remove(CONSOLE_MANIFEST, &["--yes", "--purge-data"]);

    assert!(removed.status.success(), "{removed:?}");
    assert!(!own.exists());
    assert!(others.iter().all(|file| file.is_file()));
    let calls = machine.calls();
    for call in [
        "systemctl --user disable --now qa-console.service",
        "bmo repository remove qa-console",
        "bmo pocket take console-helper",
    ] {
        assert!(calls.lines().any(|line| line == call), "{call}: {calls}");
    }
}

#[test]
fn a_removal_withdraws_the_attachment_before_the_data_goes() {
    let machine = Machine::new("attach");
    let accounts = machine.file(".local/share/bmo/data/env/web.env");
    std::fs::write(
        &accounts,
        "WEB_ADDRESS=http://127.0.0.1:9\nWEB_TOKEN=server-token\n",
    )
    .expect("the accounts file");
    let manifest =
        format!("{CONSOLE_MANIFEST}\n[attach]\nname = {{ en = \"QA\" }}\nicon = \"i-qa\"\n");

    let removed = machine.remove(&manifest, &["--yes", "--purge-data"]);

    assert!(removed.status.success(), "{removed:?}");
    let calls = machine.calls();
    let at = |word: &str| calls.lines().position(|line| line.contains(word));
    let (down, withdrawn) = (
        at("disable --now qa-console.service"),
        at("-X DELETE http://127.0.0.1:9/attachments/qa-console"),
    );
    assert!(down.is_some() && withdrawn > down, "{calls}");
    assert!(!calls.contains("server-token"), "{calls}");
    assert!(!String::from_utf8_lossy(&removed.stdout).contains("server-token"));
    assert_eq!(
        machine.input(),
        "header = \"Authorization: Bearer server-token\"\n"
    );
}
