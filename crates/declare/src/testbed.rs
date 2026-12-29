//! The repository's testbed declaration a manifest stands for: its checks, its build and its deployment.

use std::fmt::Write as _;

use crate::*;

/// The testbed's declaration: what stands alike in every family, then the family's own lines.
pub(crate) fn render_testbed(m: &Manifest) -> String {
    let mut out = String::from(GENERATED_HEAD);
    let _ = write!(
        out,
        "\ntestbed = 0\nname = {name}\n\n# The shared base whose generator and skeletons this repository stands on.\nupstreams = [\"bmo-app-sdk\"]\n\n[test]\n",
        name = quote(&m.name)
    );
    out.push_str(match m.family() {
        Family::Web(_) => "languages = [\"cargo\", \"bun\", \"browser\"]\n",
        Family::Console(_) => "languages = [\"cargo\", \"bun\"]\n",
        Family::Plain => "languages = [\"cargo\"]\n",
    });
    if !m.test_setup.is_empty() {
        let _ = write!(
            out,
            "# What a fresh tree lacks, laid before any unit runs.\nsetup = [{}]\n",
            quoted_list(m.test_setup.iter().map(String::as_str))
        );
    }
    match m.family() {
        Family::Web(_) => out.push_str(
            "\n[projects]\n# The web app is a project of its own, its locked packages read by its own check script.\ndiscover = false\npaths = [\"web\"]\n",
        ),
        Family::Console(console) => {
            let _ = write!(
                out,
                "\n[projects]\n# The console bundle is a project of its own, its manifest and lockfile outside any package workspace.\npaths = [{}]\n",
                quote(&console.project)
            );
            if let Some(script) = &console.check_script {
                let _ = writeln!(out, "check_script = {}", quote(script));
            }
        }
        Family::Plain => {}
    }
    let console_tool = match m.family() {
        Family::Console(_) => m.tool.as_ref(),
        _ => None,
    };
    if let Some(tool) = console_tool {
        let _ = write!(
            out,
            "\n# The tool the service places on the tool host.\n[tools]\ndir = {}\n",
            quote(tool_root(&tool.dir()))
        );
    }
    out.push_str(&render_check(m));
    let mut binaries = vec![m.name.as_str()];
    if let Some(tool) = console_tool
        && let Some(binary) = &tool.binary
    {
        // The tool's own binary builds beside the service's.
        binaries.push(binary.as_str());
    }
    let _ = write!(out, "\n[build]\nbinaries = [{}]\n", quoted_list(binaries));
    match m.family() {
        Family::Web(_) => {
            out.push_str(
            "\n# The web app, built in the build tree and copied into the release being built as its\n\
             # site folder: the release beside the build tree, named by the first twelve hex digits\n\
             # of the commit.\n\
             [[build.step]]\n\
             id = \"site\"\n\
             dir = \"web\"\n\
             command = \"export PATH=\\\"$HOME/.bun/bin:/usr/local/bin:$PATH\\\" && bun install --frozen-lockfile && bun run build\"\n\n\
             [[build.step]]\n\
             id = \"place\"\n",
            );
            let place = format!(
                "site=\"{}\" && mkdir -p \"$site\" && cp -a web/.output/. \"$site/\"",
                release_folder("site")
            );
            let _ = writeln!(out, "command = {}", quote(&place));
        }
        Family::Console(console) if console.built == Built::Build => {
            let bundle_command = format!(
                "{}=\"{}\" {}",
                console.release_out(),
                release_folder("console"),
                console.bundle
            );
            let _ = write!(
                out,
                "\n# The console bundle, installed and built in the build tree and written into the\n\
                 # release being built, where the service reads its console folder from.\n\
                 {}\n{}",
                build_step(
                    "console-install",
                    &console.project,
                    None,
                    &quote(&console.install)
                ),
                build_step(
                    "console-bundle",
                    &console.project,
                    Some("wide"),
                    &quote(&bundle_command)
                )
            );
        }
        _ => {}
    }
    out.push_str(&render_deploy(m));
    out.push_str(&render_artifact(m));
    out
}

/// The artifact section, where the manifest declares the release a person's machine runs.
pub(crate) fn render_artifact(m: &Manifest) -> String {
    let Some(artifact) = &m.artifact else {
        return String::new();
    };
    let mut keep: Vec<&str> = artifact.keep.iter().map(String::as_str).collect();
    // The service unit names the release's manifest where the service attaches.
    if m.attach.is_some() && !keep.contains(&MANIFEST) {
        keep.push(MANIFEST);
    }
    let mut out = format!(
        "\n# The release a person's machine runs, packed as an artifact (bmo-testbed's docs/artifacts.md): the binaries\n\
         # and what the release keeps beside them.\n[artifact]\nkeep = [{}]\n",
        quoted_list(keep)
    );
    if !artifact.runtimes.is_empty() {
        let _ = writeln!(
            out,
            "runtimes = [{}]",
            quoted_list(artifact.runtimes.iter().map(String::as_str))
        );
    }
    out
}

/// The parent of a tool's folder, the root the testbed's `[tools]` section names.
pub(crate) fn tool_root(dir: &str) -> &str {
    dir.rsplit_once('/').map_or(dir, |(root, _)| root)
}

/// The static-check section: the sweeps, the ledgers, the base libraries and the family's
/// own steps.
pub(crate) fn render_check(m: &Manifest) -> String {
    let mut out = String::from("\n[check]\n");
    let mut quick: Vec<&str> = Vec::new();
    if m.korean_ledger.is_some() {
        quick.push("korean");
    }
    if matches!(m.family(), Family::Console(_)) {
        quick.extend(["layout", "dependencies"]);
    }
    // Every family builds a Cargo workspace.
    quick.push("cargo-profile");
    if m.shared_versions.is_some() {
        quick.push("shared-versions");
    }
    if m.personal_data || !m.personal_data_allowed.is_empty() {
        quick.push("personal-data");
    }
    if !m.check_rule.is_empty() {
        quick.push("rules");
    }
    let _ = write!(
        out,
        "# The sweeps that read the tree before anything runs.\nquick = [{}]\n",
        quoted_list(quick)
    );
    if !m.personal_data_allowed.is_empty() {
        let _ = write!(
            out,
            "# The addresses the personal-data rule allows.\npersonal_data_allowed = [{}]\n",
            quoted_list(m.personal_data_allowed.iter().map(String::as_str))
        );
    }
    if let Some(ledger) = &m.korean_ledger {
        let _ = write!(
            out,
            "# The debt of Korean left in a code file; a file it does not name is allowed none.\nkorean_ledger = {}\n",
            quote(ledger)
        );
    }
    let mut libraries = vec!["bmo-app-service"];
    libraries.extend(m.base_libraries.iter().map(String::as_str));
    let _ = write!(
        out,
        "# The base library the service crate takes by a path beside this checkout.\nbase_libraries = [{}]\n",
        quoted_list(libraries)
    );
    for rule in &m.check_rule {
        let _ = write!(
            out,
            "\n[[check.rule]]\nid = {}\nfiles = [{}]\n",
            quote(&rule.id),
            quoted_list(rule.files.iter().map(String::as_str))
        );
        if !rule.except.is_empty() {
            let _ = writeln!(
                out,
                "except = [{}]",
                quoted_list(rule.except.iter().map(String::as_str))
            );
        }
        let _ = writeln!(
            out,
            "line = {}\nwhy = {}",
            quote(&rule.line),
            quote(&rule.why)
        );
    }
    if let Some(repository) = &m.shared_versions {
        let _ = write!(
            out,
            "\n# The repository whose root holds the shared versions the manifests and the lock hold to.\n[check.shared_versions]\nrepository = {}\n",
            quote(repository)
        );
    }
    if let Family::Console(console) = m.family()
        && console.typecheck
    {
        let _ = write!(
            out,
            "\n# The console bundle is typechecked against its own install, as its check script does.\n[[check.step]]\nid = \"{}-typecheck\"\ndir = {}\ncommand = {}\nwhen = [{}]\n",
            console.project,
            quote(&console.project),
            quote(&format!("{} && bun run typecheck", console.install)),
            quote(&format!("{}/**", console.project))
        );
    }
    out
}
