use bmo_app_tool::entry::{Answer, Entry, Held, Schemas, entry_faults, handed, held, schemas_of};

struct Sample;

impl Entry<()> for Sample {
    const NAME: &'static str = "sample_list";

    fn schemas(&self) -> Schemas {
        schemas_of::<String, String>()
    }

    async fn answer(&self, (): ()) -> Result<Answer, String> {
        Ok(Answer::reading([], serde_json::Value::Null))
    }
}

#[test]
fn only_a_protocol_1_call_is_read() {
    for text in [
        r#"{"protocol":2,"kind":"call","session":{}}"#,
        r#"{"protocol":1,"kind":"other","session":{}}"#,
        r#"{"protocol":1,"kind":"call"}"#,
    ] {
        let ended = handed(text).err().expect(text);

        assert_eq!(ended["isError"], true);
    }
}

#[test]
fn an_entry_is_found_by_its_full_name_and_a_name_held_twice_is_a_fault() {
    let entries = [&Sample as &dyn Held<()>, &Sample];

    assert!(held(entries, "bmo", "bmo/sample_list").is_some());
    assert!(held(entries, "bmo", "sample_list").is_none());
    assert_eq!(
        entry_faults(entries, "bmo"),
        ["bmo/sample_list: registered twice"]
    );
}
