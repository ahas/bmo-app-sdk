//! A call read, its answer written, and a socket asked.

use bmo_app_call::{
    Answer, Asked, CallBack, Content, NonEmpty, Sockets, Unread, ask_line, read_handed,
};
use serde_json::{Value, json};

#[test]
fn another_protocol_and_an_unreadable_request_are_refused() {
    let request = |protocol: u32| {
        json!({ "protocol": protocol, "kind": "call", "entry": "space/name", "session": {} })
            .to_string()
    };

    assert!(read_handed::<Value>(request(1).as_bytes()).is_ok());
    let other = read_handed::<Value>(request(2).as_bytes()).expect_err("another protocol");
    assert!(matches!(other, Unread::Protocol(2)));
    assert_eq!(
        other.to_string(),
        "the request speaks protocol 2, and this tool speaks 1"
    );
    let unread = read_handed::<Value>("{".as_bytes()).expect_err("no request");
    assert!(
        unread
            .to_string()
            .starts_with("the request does not read: ")
    );
}

#[test]
fn each_kind_of_request_reads_as_the_host_writes_it() {
    let read = |mut asked: Value| {
        asked["protocol"] = json!(1);
        asked["session"] = json!({ "holderName": "chat" });
        asked["callback"] = json!("/run/c.sock");

        read_handed::<Value>(asked.to_string().as_bytes()).expect("read")
    };

    let call = read(json!({ "kind": "call", "entry": "space/name", "arguments": { "n": 1 } }));
    assert_eq!(call.session, json!({ "holderName": "chat" }));
    assert_eq!(
        call.asked,
        Asked::Call {
            entry: "space/name".into(),
            arguments: json!({ "n": 1 }),
            first_asked_at: None,
        }
    );
    assert_eq!(
        read(json!({ "kind": "call", "entry": "space/name", "first_asked_at": 7 })).asked,
        Asked::Call {
            entry: "space/name".into(),
            arguments: Value::Null,
            first_asked_at: Some(7),
        }
    );
    assert_eq!(
        read(json!({ "kind": "resources_list" })).asked,
        Asked::ResourcesList
    );
    assert_eq!(
        read(json!({ "kind": "resources_read", "uri": "space://one" })).asked,
        Asked::ResourcesRead {
            uri: "space://one".into()
        }
    );
    assert_eq!(
        read(json!({ "kind": "claim", "address": "https://example.org" })).asked,
        Asked::Other
    );
}

#[test]
fn an_answer_without_a_structured_value_writes_none() {
    let written = |answer: Answer| serde_json::to_string(&answer).expect("written");

    assert_eq!(
        written(Answer::text("read")),
        r#"{"content":[{"type":"text","text":"read"}],"isError":false}"#
    );
    assert_eq!(
        written(Answer::failure("gone")),
        r#"{"content":[{"type":"text","text":"ERROR: gone"}],"isError":true}"#
    );
    assert!(written(Answer::structured(json!({ "n": 1 }))).contains("structuredContent"));
}

#[tokio::test]
async fn a_socket_that_answers_nothing_is_an_error() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let socket = folder.path().join("callback.sock");
    let listener = tokio::net::UnixListener::bind(&socket).expect("bound");
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accepted");
        stream.readable().await.expect("asked");
        // Read what was asked, so closing is an end of the answer and no reset.
        let mut asked = [0; 64];
        let _ = stream.try_read(&mut asked);
    });

    let failed = ask_line::<Value>(&socket, &json!({ "kind": "claim" }))
        .await
        .expect_err("nothing answered");

    assert!(failed.ends_with("answered nothing"), "{failed}");
}

#[test]
fn an_empty_string_is_refused_and_any_other_is_taken_as_it_stands() {
    assert!(serde_json::from_value::<NonEmpty>("".into()).is_err());
    assert_eq!(
        &*serde_json::from_value::<NonEmpty>("\u{e9}".into()).expect("taken"),
        "\u{e9}"
    );
}

#[test]
fn a_picture_is_written_as_the_protocol_writes_one() {
    let picture = Content::Image {
        data: "AAA=".into(),
        mime_type: "image/jpeg".into(),
    };

    assert_eq!(
        serde_json::to_value(picture).expect("written"),
        json!({ "type": "image", "data": "AAA=", "mimeType": "image/jpeg" }),
    );
}

#[tokio::test]
async fn a_claim_is_asked_on_one_line_and_answered_on_one() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let folder = tempfile::tempdir().expect("a scratch folder");
    let socket = folder.path().join("callback.sock");
    let listener = tokio::net::UnixListener::bind(&socket).expect("bound");
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accepted");
        let (reading, mut writing) = stream.into_split();
        let mut line = String::new();

        BufReader::new(reading)
            .read_line(&mut line)
            .await
            .expect("asked");
        writing
            .write_all(format!("{}\n", line.trim_end()).as_bytes())
            .await
            .expect("answered");
    });
    let sockets = Sockets {
        callback: Some(socket),
        ..Sockets::default()
    };
    let claim = CallBack::Claim {
        address: "https://example.org".into(),
    };

    assert_eq!(
        sockets.call_back(&claim).await.expect("answered"),
        json!({ "kind": "claim", "address": "https://example.org" }),
    );
    assert!(
        Sockets::default()
            .call_back(&claim)
            .await
            .expect_err("no socket")
            .contains("no call-back socket")
    );
}
