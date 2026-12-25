use std::collections::HashMap;
use std::path::Path;

use bmo_app_settings::{base_address, data_root_of, read};
use serde::Deserialize;

use crate::scratch::Scratch;

#[derive(Deserialize)]
struct Settings {
    first: String,
    second: String,
    third: String,
    server: Server,
}

#[derive(Deserialize)]
struct Server {
    token: String,
}

#[test]
fn a_later_layer_stands_over_an_earlier_one() {
    let folder = Scratch::new("layers");
    folder.write("settings.toml", "second = \"file\"\nthird = \"file\"\n");
    folder.write("settings.local.toml", "third = \"local\"\n");
    let environment =
        HashMap::from([("BMO_SAMPLE_SERVER__TOKEN".to_owned(), "from-env".to_owned())]);
    let defaults =
        "first = \"built\"\nsecond = \"built\"\nthird = \"built\"\n[server]\ntoken = \"\"\n";

    let settings: Settings =
        read(defaults, "BMO_SAMPLE", folder.path(), Some(environment)).expect("the settings read");

    assert_eq!(settings.first, "built");
    assert_eq!(settings.second, "file");
    assert_eq!(settings.third, "local");
    assert_eq!(settings.server.token, "from-env");
}

#[test]
fn a_data_root_named_nowhere_is_an_error() {
    assert!(data_root_of(Path::new(""), None).is_err());
    assert!(data_root_of(Path::new(""), Some("".into())).is_err());
    assert_eq!(
        data_root_of(Path::new("/srv/bmo"), Some("/home/tester".into())),
        Ok("/srv/bmo".into())
    );
    assert_eq!(
        data_root_of(Path::new(""), Some("/home/tester".into())),
        Ok("/home/tester/.local/share/bmo/data".into())
    );
}

#[test]
fn a_service_listening_everywhere_is_called_on_the_loopback() {
    let address = |listen: &str| base_address(listen.parse().expect("an address"));

    assert_eq!(address("0.0.0.0:80"), "http://127.0.0.1:80");
    assert_eq!(address("[::]:80"), "http://127.0.0.1:80");
    assert_eq!(address("192.0.2.2:80"), "http://192.0.2.2:80");
}
