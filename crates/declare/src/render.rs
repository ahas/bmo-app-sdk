//! The readings a manifest stands for, rendered whole: one file a reading, each opening on the generated head.

use crate::*;

/// One generated file: its path in the repository, its content, and whether it is run as a
/// script.
#[derive(Debug, PartialEq, Eq)]
pub struct Generated {
    pub path: String,
    pub content: String,
    pub executable: bool,
}

pub(crate) const GENERATED_HEAD: &str = concat!(
    "# Generated from bmo-app.toml by bmo-app-sdk's bmo-app-declare.\n",
    "# Change the manifest and run `bmo-app-declare bmo-app.toml` again; do not hand-edit this file.\n",
);

impl Generated {
    fn file(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
            executable: false,
        }
    }

    fn script(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            executable: true,
            ..Self::file(path, content)
        }
    }
}

/// Every file the manifest stands for, in the order they are written.
pub fn render(manifest: &Manifest) -> Vec<Generated> {
    let mut files = vec![
        Generated::file("testbed.toml", render_testbed(manifest)),
        Generated::file("install.toml", render_install(manifest)),
        Generated::file(
            format!("deploy/{}", manifest.service_unit()),
            render_service_unit(manifest),
        ),
        Generated::script("scripts/remove.sh", render_remove(manifest)),
    ];
    if let Some(holder) = render_holder(manifest) {
        files.push(Generated::file(HOLDER_FILE, holder));
    }
    if let Some(web) = &manifest.web {
        let pages = manifest.pages_unit().expect("a web app has a pages unit");
        files.push(Generated::file(
            format!("deploy/{pages}"),
            render_pages_unit(manifest, web),
        ));
        files.push(Generated::script(
            "web/scripts/check.sh",
            include_str!("../../../templates/web-check.sh"),
        ));
        files.push(Generated::file(
            "web/app-defaults.mjs",
            render_app_defaults(manifest, web),
        ));
    }
    files
}
