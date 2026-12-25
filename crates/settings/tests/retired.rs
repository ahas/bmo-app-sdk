use bmo_app_settings::{drop_settings, retire_console_lines_in};

use crate::scratch::Scratch;

#[test]
fn a_retired_console_line_goes_and_the_others_stay() {
    let root = Scratch::new("console");
    root.write(
        "env/web-console.env",
        "OTHER_TOKEN=a\nSAMPLE_ADDRESS=b\nSAMPLE_TOKEN=c\nSAMPLE_FOLDER=d\n",
    );

    assert_eq!(retire_console_lines_in(root.path(), "SAMPLE"), Ok(true));
    assert_eq!(
        root.read("env/web-console.env"),
        "OTHER_TOKEN=a\nSAMPLE_FOLDER=d\n"
    );
    assert_eq!(retire_console_lines_in(root.path(), "SAMPLE"), Ok(false));
}

#[test]
fn a_retired_setting_goes_with_the_file_as_it_was_kept() {
    let folder = Scratch::new("drop");
    let before = "[old]\na = 1\n# kept\n[server]\ntoken = \"t\"\nold = 2\n";
    let file = folder.write("settings.local.toml", before);
    let keys = [
        "old".to_owned(),
        "server.old".to_owned(),
        "absent".to_owned(),
    ];

    assert_eq!(drop_settings(&file, &keys), Ok(vec!["old", "server.old"]));
    assert_eq!(
        folder.read("settings.local.toml"),
        "# kept\n[server]\ntoken = \"t\"\n"
    );
    assert_eq!(folder.read("settings.local.toml.before-drop"), before);
}
