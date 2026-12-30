//! The testbed's declaration a manifest stands for, its deployment's scripts run where what they do matters.

#[cfg(unix)]
use crate::support::Machine;
use crate::support::{CONSOLE_MANIFEST, WEB_MANIFEST, console_with, generated, generated_for};

#[test]
fn a_web_manifest_reads_the_platforms_own_declaration() {
    let testbed = generated("testbed.toml");
    let parsed: toml::Value = toml::from_str(&testbed).expect("the reading is valid TOML");
    assert_eq!(parsed["name"].as_str(), Some("qa-widget"));
    assert_eq!(
        parsed["upstreams"].as_array().map(Vec::len),
        Some(1),
        "the base stands as the application's one upstream"
    );
    let languages = parsed["test"]["languages"].as_array().expect("languages");
    for wanted in ["cargo", "bun", "browser"] {
        assert!(
            languages.iter().any(|l| l.as_str() == Some(wanted)),
            "{wanted} is tested"
        );
    }
    assert_eq!(parsed["projects"]["paths"][0].as_str(), Some("web"));
    assert_eq!(
        parsed["check"]["base_libraries"][0].as_str(),
        Some("bmo-app-service")
    );
    let quick = parsed["check"]["quick"].as_array().expect("quick sweeps");
    assert!(quick.iter().any(|v| v.as_str() == Some("cargo-profile")));
    assert_eq!(parsed["build"]["binaries"][0].as_str(), Some("qa-widget"));
    assert_eq!(parsed["deploy"]["link"].as_str(), Some("deploy"));
    assert_eq!(
        parsed["deploy"]["health"].as_str(),
        Some("~/.local/share/qa-widget/deploy/bin/qa-widget health")
    );
    let steps = parsed["build"]["step"].as_array().expect("build steps");
    assert_eq!(steps.len(), 2, "the site build and its placement stand");
    let deploy_steps: Vec<_> = parsed["deploy"]["step"]
        .as_array()
        .expect("the holder's step")
        .iter()
        .filter_map(|step| step["id"].as_str())
        .collect();
    assert_eq!(
        deploy_steps,
        ["identity", "holder-declare"],
        "the web family carries no deploy steps of its own beside the key's and the holder's"
    );
}

#[test]
fn the_holder_line_is_rendered_into_the_set_the_brain_declares() {
    let holder: toml::Table = generated("deploy/brain-holder.toml")
        .parse()
        .expect("the holder set is TOML");
    assert_eq!(holder["held_by"].as_str(), Some("widget"));
    let row = &holder["memory"][0];
    assert_eq!(row["key"].as_str(), Some("widget.when"));
    assert_eq!(row["type"].as_str(), Some("check"));
    assert_eq!(
        row["situations"][0].as_str(),
        Some("a widget to make or read")
    );
    assert_eq!(row["importance"].as_integer(), Some(7));
}

#[test]
fn prompt_pieces_are_copied_into_the_holder_set_as_the_manifest_states_them() {
    let manifest = format!(
        "{WEB_MANIFEST}\n[[prompt]]\nkey = \"widget.tags\"\nline = \"chat\"\npart = \"tags\"\norder = 10\nwhen = [\"talk-apart\", \"talk-beside\"]\nroles = [\"coder\"]\nfile = \"guidance/tags.md\"\n\
         \n[[prompt]]\nkey = \"widget.close\"\nline = \"worker\"\npart = \"ending\"\nfile = \"guidance/close.md\"\n"
    );
    let holder: toml::Table = generated_for(&manifest, "deploy/brain-holder.toml")
        .parse()
        .expect("the holder set is TOML");

    let stated: toml::Table = manifest.parse().expect("the manifest is TOML");
    assert_eq!(holder["prompt"], stated["prompt"]);
}

#[test]
fn a_console_manifest_reads_the_familys_own_testbed() {
    let testbed = generated_for(CONSOLE_MANIFEST, "testbed.toml");
    let parsed: toml::Value = toml::from_str(&testbed).expect("the reading is valid TOML");
    let languages = parsed["test"]["languages"].as_array().expect("languages");
    assert_eq!(
        languages
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["cargo", "bun"],
        "the console family tests Rust and Bun, no browser project"
    );
    assert_eq!(
        parsed["test"]["setup"][0].as_str(),
        Some("cd client && bun install --frozen-lockfile")
    );
    assert_eq!(parsed["projects"]["paths"][0].as_str(), Some("client"));
    assert_eq!(parsed["projects"]["check_script"].as_str(), Some("check"));
    assert_eq!(parsed["tools"]["dir"].as_str(), Some("tools"));
    let quick = parsed["check"]["quick"].as_array().expect("quick sweeps");
    assert_eq!(
        quick
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![
            "korean",
            "layout",
            "dependencies",
            "cargo-profile",
            "shared-versions",
            "personal-data"
        ]
    );
    assert_eq!(
        parsed["check"]["korean_ledger"].as_str(),
        Some("korean-ledger.json")
    );
    assert_eq!(
        parsed["check"]["personal_data_allowed"][0].as_str(),
        Some("dev@example")
    );
    let libraries = parsed["check"]["base_libraries"]
        .as_array()
        .expect("libraries");
    assert_eq!(
        libraries
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["bmo-app-service", "bmo-console-face"]
    );
    assert_eq!(
        parsed["check"]["shared_versions"]["repository"].as_str(),
        Some("bmo-chat")
    );
    let steps = parsed["check"]["step"].as_array().expect("static steps");
    assert_eq!(steps[0]["id"].as_str(), Some("client-typecheck"));
    assert_eq!(
        parsed["build"]["binaries"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(
        parsed["deploy"]["env_links"][0]["target"].as_str(),
        Some("env/console.toml")
    );
    assert_eq!(
        parsed["deploy"]["console"]["reach"].as_str(),
        Some("bin/qa-console console-reach")
    );
    let steps = parsed["deploy"]["step"].as_array().expect("deploy steps");
    assert_eq!(
        steps
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![
            "publish-app",
            "tool-env",
            "place-console-helper-tool",
            "register-console-helper-tool",
            "identity"
        ],
        "the bundle builds during the build, so no deploy bundle step stands; publication, env, placement and registration follow, then the key"
    );
    assert_eq!(
        steps[3]["command"].as_str().unwrap(),
        "set -eu\nbmo pocket put tools/console/.placed --placed --service console-helper --allow room.tools\n"
    );
    let build_steps = parsed["build"]["step"].as_array().expect("build steps");
    assert_eq!(build_steps[0]["id"].as_str(), Some("console-install"));
    assert_eq!(build_steps[1]["id"].as_str(), Some("console-bundle"));
    assert_eq!(build_steps[1]["lane"].as_str(), Some("wide"));
    assert!(
        build_steps[1]["command"]
            .as_str()
            .unwrap()
            .starts_with("QA_CONSOLE_OUT=\"$(git rev-parse --show-toplevel)/../deploy-releases/"),
        "the bundle's place in the release travels in the variable the manifest names"
    );
}

#[test]
fn a_console_deploy_build_carries_the_bundle_before_the_flip() {
    let built_at_deploy = CONSOLE_MANIFEST.replace("built = \"build\"", "built = \"deploy\"");
    let testbed = generated_for(&built_at_deploy, "testbed.toml");
    let parsed: toml::Value = toml::from_str(&testbed).expect("valid TOML");
    assert!(
        parsed["build"].get("step").is_none(),
        "no build-time bundle pair stands"
    );
    let steps = parsed["deploy"]["step"].as_array().expect("deploy steps");
    assert_eq!(steps[0]["id"].as_str(), Some("console-bundle"));
    assert_eq!(steps[0]["phase"].as_str(), Some("before-flip"));
    assert!(
        steps[0]["command"]
            .as_str()
            .unwrap()
            .contains("cd client\nbun install --frozen-lockfile\nbun run bundle"),
        "the bundle is laid and built inside the release"
    );
}

#[test]
fn an_artifact_builds_the_release_whole_on_the_building_machine() {
    let shipped = format!("{WEB_MANIFEST}\n[artifact]\nkeep = [\"site\"]\nruntimes = [\"bun\"]\n");
    let testbed: toml::Value = toml::from_str(&generated_for(&shipped, "testbed.toml"))
        .expect("the reading is valid TOML");
    assert_eq!(
        testbed["artifact"]["keep"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(testbed["artifact"]["runtimes"][0].as_str(), Some("bun"));
    let install: toml::Value = toml::from_str(&generated_for(&shipped, "install.toml"))
        .expect("the reading is valid TOML");
    assert!(
        install["needs"]
            .as_array()
            .expect("needs")
            .iter()
            .all(|need| need["build"].as_bool() == Some(true)),
        "every program is needed to build alone"
    );
    assert!(
        generated_for(&shipped, "deploy/qa-widget-pages.service").contains("deploy/runtime/bun")
    );
    assert!(!generated("deploy/qa-widget-pages.service").contains("runtime/bun"));

    let console = format!(
        "{}\n[artifact]\nkeep = [\"client/dist\"]\n",
        CONSOLE_MANIFEST.replace("built = \"build\"", "built = \"deploy\"")
    );
    let testbed: toml::Value = toml::from_str(&generated_for(&console, "testbed.toml"))
        .expect("the reading is valid TOML");
    let bundle = testbed["build"]["step"]
        .as_array()
        .expect("build steps")
        .iter()
        .find(|step| step["id"].as_str() == Some("console-bundle"))
        .expect("the bundle is built on the building machine");
    assert!(
        bundle["command"]
            .as_str()
            .unwrap()
            .contains("deploy-releases")
    );
}

#[test]
fn a_manifest_naming_a_settle_runs_it_first_before_the_flip() {
    let settled = console_with("settle = \"settle-settings\"\n");
    let testbed: toml::Value = toml::from_str(&generated_for(&settled, "testbed.toml"))
        .expect("the reading is valid TOML");
    let steps = testbed["deploy"]["step"].as_array().expect("deploy steps");

    assert_eq!(steps[0]["id"].as_str(), Some("settle-settings"));
    assert_eq!(steps[0]["phase"].as_str(), Some("before-flip"));
    assert_eq!(
        steps[0]["command"].as_str(),
        Some("bin/qa-console settle-settings")
    );

    // A manifest naming none settles nothing.
    assert!(!generated_for(CONSOLE_MANIFEST, "testbed.toml").contains("settle-settings"));
}

#[test]
fn a_manifest_naming_a_holder_declares_it_after_health_and_withdraws_it_on_removal() {
    let held = format!(
        "{}\n[[memory]]\nkey = \"qa-console.when\"\ntype = \"tip\"\nsituations = [\"a console screen\"]\ntext = \"Open it in the console.\"\n",
        console_with("holder = \"qa-console\"\n")
    );
    let declare = deploy_step(&held, "holder-declare").expect("a holder-declare step");

    assert_eq!(declare["phase"].as_str(), Some("after-health"));
    assert!(
        declare["command"]
            .as_str()
            .unwrap()
            .contains("holder declare deploy/brain-holder.toml")
    );

    // A manifest naming none declares nothing and withdraws nothing.
    assert!(deploy_step(CONSOLE_MANIFEST, "holder-declare").is_none());
    #[cfg(unix)]
    for (manifest, withdrawn) in [(held.as_str(), true), (CONSOLE_MANIFEST, false)] {
        let machine = Machine::new(if withdrawn { "held" } else { "unheld" });
        machine.stand_in(
            &machine
                .home()
                .join(".local/share/bmo-brain/deploy/bin/bmo-brain"),
        );
        let removed = machine.remove(manifest, &["--yes"]);
        assert!(removed.status.success(), "{removed:?}");
        assert_eq!(
            machine
                .calls()
                .contains("bmo-brain holder withdraw qa-console\n"),
            withdrawn,
            "{}",
            machine.calls()
        );
    }
}

#[test]
fn a_named_store_manifest_is_declared_after_health_and_withdrawn_on_removal() {
    let naming = console_with("extension = \"bmo-extension.toml\"\n");
    let declare = deploy_step(&naming, "extension-declare").expect("an extension-declare step");

    assert_eq!(
        declare["phase"].as_str(),
        Some("after-health"),
        "the store is told of a service only once it answers"
    );
    // A manifest naming none declares nothing.
    assert!(deploy_step(CONSOLE_MANIFEST, "extension-declare").is_none());

    #[cfg(unix)]
    {
        let command = declare["command"].as_str().expect("a step command");
        let pocket = ".local/share/bmo-pocket/deploy/bin/bmo-pocket";
        let declared = "bmo-pocket extension declare bmo-extension.toml --service qa-console\n";

        let bare = Machine::new("no-host");
        assert!(bare.sh(&["-c", command]).status.success(), "no tool host");

        let old = Machine::new("old-host");
        old.stand_in(&old.home().join(pocket));
        old.file("old-host");
        assert!(old.sh(&["-c", command]).status.success(), "an older host");
        assert!(!old.calls().contains(declared), "{}", old.calls());

        let new = Machine::new("new-host");
        new.stand_in(&new.home().join(pocket));
        assert!(new.sh(&["-c", command]).status.success(), "a current host");
        assert!(new.calls().contains(declared), "{}", new.calls());

        // The removal withdraws it from the checkout the manifest names.
        let checkout = new.home().join("checkout");
        new.file("checkout/bmo-extension.toml");
        let placed = naming.replace(
            "~/repos/ahas/bmo/services/console",
            checkout.to_str().expect("a scratch path in UTF-8"),
        );
        let removed = new.remove(&placed, &["--yes"]);
        assert!(removed.status.success(), "{removed:?}");
        let withdrawn = format!(
            "bmo-pocket extension withdraw {}/bmo-extension.toml\n",
            checkout.display()
        );
        assert!(new.calls().contains(&withdrawn), "{}", new.calls());
    }
}

#[cfg(unix)]
#[test]
fn every_reading_makes_the_services_key_before_the_flip_under_its_namespace() {
    use std::os::unix::fs::PermissionsExt;

    for (name, manifest, namespace) in [
        ("key-web", WEB_MANIFEST.to_owned(), "qa-widget"),
        ("key-console", CONSOLE_MANIFEST.to_owned(), "qa-console"),
        (
            "key-namespace",
            WEB_MANIFEST.replace(
                "holder = \"widget\"",
                "holder = \"widget\"\nnamespace = \"widgets\"",
            ),
            "widgets",
        ),
    ] {
        let step = deploy_step(&manifest, "identity").expect("the identity step stands");
        assert_eq!(step["phase"].as_str(), Some("before-flip"));
        let command = step["command"].as_str().expect("the step's command");

        let machine = Machine::new(name);
        let key = machine
            .data()
            .join(format!("env/identity/{namespace}.token"));
        assert!(machine.sh(&["-c", command]).status.success());
        let made = std::fs::read_to_string(&key).expect("the namespace's key");
        let digits = made
            .strip_prefix("sk-bmo-")
            .expect("the key's prefix")
            .trim_end_matches('\n');
        assert!(
            digits.len() == 64 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "sixty-four hex digits"
        );
        let mode = std::fs::metadata(&key)
            .expect("the key")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "its owner alone reads it");

        assert!(machine.sh(&["-c", command]).status.success());
        assert_eq!(
            std::fs::read_to_string(&key).expect("the key"),
            made,
            "a key that stands is left as it is"
        );
    }
}

// The deploy step `id` of the manifest's testbed declaration, where one stands.
fn deploy_step(manifest: &str, id: &str) -> Option<toml::Value> {
    let testbed: toml::Value = toml::from_str(&generated_for(manifest, "testbed.toml"))
        .expect("the reading is valid TOML");
    testbed["deploy"]["step"]
        .as_array()
        .expect("deploy steps")
        .iter()
        .find(|step| step["id"].as_str() == Some(id))
        .cloned()
}

#[test]
fn the_personal_data_sweep_runs_with_no_address_allowed_where_the_manifest_asks() {
    let testbed = generated_for(
        &WEB_MANIFEST.replacen("app = 1\n", "app = 1\npersonal_data = true\n", 1),
        "testbed.toml",
    );
    let parsed: toml::Value = toml::from_str(&testbed).expect("the reading is valid TOML");
    let quick = parsed["check"]["quick"].as_array().expect("quick sweeps");
    assert!(quick.iter().any(|v| v.as_str() == Some("personal-data")));
    assert!(parsed["check"].get("personal_data_allowed").is_none());
}

#[test]
fn a_manifests_line_rules_reach_the_testbeds_rules_sweep_word_for_word() {
    let rule = r#"
[[check_rule]]
id = "no-marker"
files = ["**/en.json"]
line = '\x{41}|(^|[^\p{Latin}])"x"($|y)'
why = "Say it the other way."
"#;
    let testbed = generated_for(&format!("{WEB_MANIFEST}{rule}"), "testbed.toml");
    let parsed: toml::Value = toml::from_str(&testbed).expect("the reading is valid TOML");
    let quick = parsed["check"]["quick"].as_array().expect("quick sweeps");
    assert!(quick.iter().any(|v| v.as_str() == Some("rules")));
    let written = &parsed["check"]["rule"][0];
    assert_eq!(
        written["line"].as_str(),
        Some(r#"\x{41}|(^|[^\p{Latin}])"x"($|y)"#)
    );
    assert_eq!(written["files"][0].as_str(), Some("**/en.json"));
    assert!(written.get("except").is_none());
    let without = generated("testbed.toml");
    assert!(!without.contains("check.rule") && !without.contains("\"rules\""));
}
