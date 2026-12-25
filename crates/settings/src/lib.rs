//! A service's settings and the files around them, as the repository's `docs/settings.md` states them.

mod env;
mod read;
mod retired;

#[cfg(unix)]
pub use env::write_env;
pub use env::{Written, env_file_value, env_file_values, env_text};
pub use read::{LOCAL_SETTINGS_FILE, SETTINGS_FILE, base_address, data_root_of, folder, read};
pub use retired::{drop_settings, retire_console_lines, retire_console_lines_in};
