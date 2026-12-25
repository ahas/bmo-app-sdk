use bmo_app_attach::{address_of, read_packs};

#[test]
fn a_listener_everywhere_states_the_loopback() {
    let address = |listening: &str| address_of(listening.parse().expect("an address"));

    assert_eq!(address("[::]:80"), "http://127.0.0.1:80");
    assert_eq!(address("192.0.2.2:80"), "http://192.0.2.2:80");
}

#[test]
fn packs_gather_each_sentence_by_language_and_refuse_anything_else() {
    let read = read_packs(&[
        ("en", "name = \"One\"\n[words]\nask = \"Ask\"\n"),
        ("fr", "name = \"Un\"\n[words]\nask = \"Demander\"\n"),
    ])
    .expect("the packs read");

    assert_eq!(read.name["fr"], "Un");
    assert_eq!(read.words["ask"]["en"], "Ask");
    assert_eq!(read.words["ask"]["fr"], "Demander");
    assert!(read_packs(&[("en", "name = \"One\"\nother = 1\n[words]\n")]).is_err());
}
