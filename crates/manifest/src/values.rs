//! What the readings and the skeleton take from a manifest.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::*;

impl Manifest {
    pub fn family(&self) -> Family<'_> {
        match (&self.web, &self.console) {
            (Some(web), None) => Family::Web(web),
            (None, Some(console)) => Family::Console(console),
            _ => Family::Plain,
        }
    }

    pub fn service_unit(&self) -> String {
        format!("{}.service", self.name)
    }

    pub fn pages_unit(&self) -> Option<String> {
        self.web
            .as_ref()
            .map(|_| format!("{}-pages.service", self.name))
    }

    /// The address people reach a web app at. Only a web app's readings ask it, and `check`
    /// refuses a web app that names none.
    pub fn web_public_url(&self) -> &str {
        self.public_url
            .as_deref()
            .expect("a web app names public_url: the manifest's check refuses one without")
    }

    /// The address the service binds.
    pub fn listen(&self) -> String {
        format!(
            "{}:{}",
            self.listen_host
                .clone()
                .unwrap_or_else(|| "127.0.0.1".into()),
            self.service_port
        )
    }

    /// The namespace the application's objects stand in at the account service.
    pub fn namespace(&self) -> &str {
        self.namespace.as_deref().unwrap_or(&self.name)
    }

    /// The name the install registers the service port under.
    pub fn port_key(&self) -> String {
        self.port_name
            .clone()
            .unwrap_or_else(|| format!("{}.server", self.name))
    }

    /// The deploy root as a unit writes it, under `%h`.
    pub fn deploy_home(&self) -> String {
        unit_path(&self.deploy_root)
    }

    /// The data root as a unit writes it, under `%h`.
    pub fn data_home(&self) -> String {
        unit_path(&self.data_root)
    }

    pub fn env_lines(&self, extra: &BTreeMap<String, String>) -> String {
        let mut lines = String::new();
        for (key, value) in extra {
            let _ = writeln!(lines, "Environment={key}={}", unit_path(value));
        }
        lines
    }

    /// The unit names a restart takes, spaced.
    pub fn units_line(&self) -> String {
        match self.pages_unit() {
            Some(pages) => format!("{} {}", self.service_unit(), pages),
            None => self.service_unit(),
        }
    }

    /// The data root's file the console unit waits on before it starts.
    pub fn settings_condition(&self) -> Option<String> {
        if !matches!(self.family(), Family::Console(_)) {
            return None;
        }
        let first = self.settings.first()?;
        Some(format!("{}/{}", self.data_home(), first.file))
    }
}

// A path as a systemd unit writes it: the home is `%h`.
fn unit_path(path: &str) -> String {
    path.replace("~/", "%h/")
}
