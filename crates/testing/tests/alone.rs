//! A test run alone, and the deployment's platform-mode step run as the deployment runs it.

use std::path::Path;

use bmo_app_testing::{alone, platform_mode_step};

#[test]
fn a_test_run_alone_runs_in_a_process_of_its_own() {
    let Some(_run) = alone(
        module_path!(),
        "a_test_run_alone_runs_in_a_process_of_its_own",
    ) else {
        return;
    };

    // The harness's process returned above; only the one started for this test reaches here.
    assert!(std::env::var_os("BMO_TEST_ALONE_MARK").is_some());
}

#[test]
fn a_step_that_writes_the_mode_where_none_stands_passes() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let declaration = folder.path().join("testbed.toml");
    std::fs::write(
        &declaration,
        r#"[[deploy.step]]
id = "platform-mode"
phase = "before-flip"
command = '''
mode="$BMO_DATA_DIR/env/platform-mode"
grep -q '[^[:space:]]' "$mode" 2>/dev/null || { mkdir -p "${mode%/*}"; echo console > "$mode"; }
'''
"#,
    )
    .expect("the declaration is written");
    let read = |root: &Path| {
        std::fs::read_to_string(root.join("env/platform-mode")).expect("the mode reads")
    };

    platform_mode_step(
        &declaration,
        read,
        "console\n".into(),
        "standalone\n".to_owned(),
    );
}
