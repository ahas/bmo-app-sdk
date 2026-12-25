use std::os::unix::fs::PermissionsExt;

use bmo_app_settings::{Written, env_file_value, write_env};

use crate::scratch::Scratch;

const FILE: &str = "env/sample.env";

#[test]
fn the_tool_env_file_is_its_owners_alone_and_rewritten_only_on_change() {
    let root = Scratch::new("env");
    let path = root.write(FILE, "old");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("a loose mode");
    let write = |token| {
        write_env(
            root.path(),
            FILE,
            ("SAMPLE_ADDRESS", "http://127.0.0.1:80"),
            ("SAMPLE_TOKEN", token),
        )
    };

    assert_eq!(write("secret"), Ok(Written::Written(path.clone())));
    assert_eq!(
        root.read(FILE),
        "SAMPLE_ADDRESS=http://127.0.0.1:80\nSAMPLE_TOKEN=secret\n"
    );
    let mode = std::fs::metadata(&path)
        .expect("its mode")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(write("secret"), Ok(Written::Unchanged(path.clone())));

    assert!(write("two words").is_err());
    assert!(write("").is_err());
    assert!(root.read(FILE).ends_with("SAMPLE_TOKEN=secret\n"));
}

#[test]
fn an_env_value_keeps_its_spaces_and_the_last_line_counts() {
    let text = "PASSWORD=one\n PASSWORD = two words=x \nEMPTY=\nnot a line\n";

    assert_eq!(
        env_file_value(text, "PASSWORD").as_deref(),
        Some("two words=x")
    );
    assert_eq!(env_file_value(text, "EMPTY"), None);
    assert_eq!(env_file_value(text, "MISSING"), None);
}
