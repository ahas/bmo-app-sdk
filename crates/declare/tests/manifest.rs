//! What a manifest that does not hold together is refused for.

use bmo_app_declare::Manifest;

use crate::support::{CONSOLE_MANIFEST, WEB_MANIFEST, console_with};

// The web manifest with one prompt piece of the named key, part and file.
fn prompted(key: &str, part: &str, file: &str) -> String {
    format!(
        "{WEB_MANIFEST}\n[[prompt]]\nkey = {key:?}\nline = \"chat\"\npart = {part:?}\nfile = {file:?}\n"
    )
}

#[test]
fn a_manifest_that_does_not_hold_together_is_refused_naming_why() {
    let web = |from: &str, to: &str| WEB_MANIFEST.replace(from, to);
    let console = |from: &str, to: &str| CONSOLE_MANIFEST.replace(from, to);
    for (broken, wanted) in [
        (
            web("name = \"qa-widget\"", "name = \"QA Widget\""),
            "small alphabet",
        ),
        (
            web("env_prefix = \"WIDGET\"", "env_prefix = \"widget\""),
            "capitals",
        ),
        (web("app = 1", "app = 7"), "schema"),
        (
            web(
                "deploy_root = \"~/.local/share/qa-widget\"",
                "deploy_root = \"elsewhere\"",
            ),
            "home",
        ),
        (web("pages_port = 7551", "pages_port = 7550"), "its own"),
        (
            web(
                "[tool]\nname = \"widget\"",
                "[console]\nproject = \"c\"\ninstall = \"i\"",
            ),
            "one half",
        ),
        (
            console("release_out = \"QA_CONSOLE_OUT\"\n", ""),
            "release_out",
        ),
        (
            console("port_name = \"console.server\"", "port_name = \"console\""),
            ".server",
        ),
        (
            console("name = \"console-helper\"", "name = \"Console Helper\""),
            "small alphabet",
        ),
        (console_with("settle = \" \"\n"), "settle"),
        (
            console_with("extension = \"extension.toml\"\n"),
            "bmo-extension.toml",
        ),
        (
            web(
                "holder = \"widget\"",
                "holder = \"widget\"\nnamespace = \"Widgets\"",
            ),
            "namespace",
        ),
        (web("holder = \"widget\"\n", ""), "no holder is named"),
        (
            web("key = \"widget.when\"", "key = \"gadget.when\""),
            "the holder's own",
        ),
        (
            format!(
                "{WEB_MANIFEST}\n[[memory]]\nkey = \"widget.more\"\ntype = \"tip\"\nsituations = [\"x\"]\ntext = \"y\"\n"
            ),
            "holds one line",
        ),
        (
            web(
                "situations = [\"a widget to make or read\"]",
                "situations = [\" \"]",
            ),
            "one of them is empty",
        ),
        (
            prompted("gadget.tags", "tags", "tags.md"),
            "the holder's own",
        ),
        (
            prompted("widget.tags", "Two Words", "tags.md"),
            "small alphabet",
        ),
        (prompted("widget.tags", "tags", "../tags.md"), "inside"),
        (prompted("widget.tags", "tags", "/tags.md"), "inside"),
        (
            format!(
                "{}\n[[prompt]]\nkey = \"qa-console.tags\"\nline = \"chat\"\npart = \"tags\"\nfile = \"tags.md\"\n",
                console_with("")
            ),
            "no holder is named",
        ),
        (
            web("dir = \"skills/widget-usage\"", "dir = \"docs/widget\""),
            "the tool brief reads",
        ),
        (format!("running_work = \"later\"\n{WEB_MANIFEST}"), "later"),
    ] {
        let reason = Manifest::parse(&broken)
            .err()
            .unwrap_or_else(|| panic!("{wanted} should have been refused"))
            .to_lowercase();
        assert!(
            reason.contains(&wanted.to_lowercase()),
            "the refusal names {wanted}, said: {reason}"
        );
    }
}
