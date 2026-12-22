//! The protocol answer: the four nouns, each marked `home`, and nothing else. The world it reads
//! is written out by a script made runnable, so this test stands only where a platform runs one.
#![cfg(unix)]

use crate::support;

#[test]
fn nouns_answer_the_protocol() {
    let world = support::World::new("nouns");
    let answered = support::run(&["nouns"], &world, &world.root);

    assert_eq!(answered.code, Some(0), "{}", answered.stderr);
    assert_eq!(
        answered.stdout,
        "app new\thome\napp declare\thome\napp list\thome\napp check\thome\n"
    );
}
