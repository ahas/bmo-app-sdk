//! What the opening of a caller's path reaches: the folders handed as its own ground, and nothing
//! outside them, whatever a link, a step up or a missing file makes of the name it was given.

use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use bmo_app_transport::Ground;

/// The one sentence a path outside the ground is answered with.
const OUTSIDE: &str = "the path is not one of the caller's own";

/// A folder of this machine's own, made for one test and taken away when it ends.
struct Place(PathBuf);

impl Place {
    /// Makes a folder of this name under the machine's temporary folder.
    fn new(name: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let folder = std::env::temp_dir().join(format!(
            "bmo-ground-{}-{}-{name}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&folder).expect("a test's own folder is made");
        Self(folder)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// The path of a place under this folder, which need not stand.
    fn within(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// A file under this folder, with these words in it, at any depth the name asks for.
    fn file(&self, name: &str, words: &str) -> PathBuf {
        let path = self.within(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("a test's folder is made beside its file");
        }
        fs::write(&path, words).expect("a test's file is written");
        path
    }

    /// Whether anything stands at this path.
    fn stands(&self, name: &str) -> bool {
        self.within(name).exists()
    }

    /// Reads a whole file, however it is reached.
    fn read(&self, path: &Path) -> String {
        fs::read_to_string(path).expect("a test's own file is read")
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A ground of one folder.
fn one_folder(folder: &Path) -> Ground {
    Ground::Own(vec![folder.to_path_buf()])
}

/// A ground of two folders.
fn two_folders(first: &Path, second: &Path) -> Ground {
    Ground::Own(vec![first.to_path_buf(), second.to_path_buf()])
}

/// The sentence and the kind of a refusal, so two refusals can be held to be the same words.
fn refusal(why: &std::io::Error) -> (String, std::io::ErrorKind) {
    (why.to_string(), why.kind())
}

#[test]
fn a_file_under_the_ground_is_read_however_deep_it_stands() {
    let ground = Place::new("read");
    let kept = ground.file("room/kept.txt", "kept words");
    let caller = one_folder(ground.path());

    let opened = caller
        .open_read(&kept)
        .expect("a file under the ground opens");
    assert_eq!(
        read_opened(opened),
        "kept words",
        "the file opened is the file read"
    );
}

#[test]
fn a_file_of_another_folder_is_refused_saying_nothing_of_whether_it_stands() {
    let ground = Place::new("outside-ground");
    let elsewhere = Place::new("outside-other");
    let present = elsewhere.file("present.txt", "not the caller's");
    let absent = elsewhere.within("absent.txt");
    let caller = one_folder(ground.path());

    let held = caller
        .open_read(&present)
        .expect_err("a file of another folder is not the caller's");
    let missing = caller
        .open_read(&absent)
        .expect_err("a file of another folder that is not there is not the caller's either");
    assert_eq!(
        refusal(&held),
        refusal(&missing),
        "a refusal says no more of a file that stands than of one that does not"
    );
    assert_eq!(
        refusal(&held),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
}

#[test]
fn a_link_out_of_the_ground_leads_nowhere() {
    let ground = Place::new("link-out-ground");
    let elsewhere = Place::new("link-out-other");
    elsewhere.file("wanted.txt", "not the caller's");
    let ground_file = ground.path().join("wanted.txt");
    symlink(elsewhere.within("wanted.txt"), &ground_file)
        .expect("a link is laid inside the ground");
    let caller = one_folder(ground.path());

    let refused = caller
        .open_read(&ground_file)
        .expect_err("a link out of the ground is no way through it");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied),
        "the link is answered with the same sentence as any other path outside"
    );
}

#[test]
fn a_link_laid_between_the_folder_and_its_file_is_refused() {
    let ground = Place::new("between-ground");
    ground.file("inner/kept.txt", "kept words");
    symlink(ground.within("inner"), ground.within("step"))
        .expect("a link within the ground is laid");
    let through = ground.within("step/kept.txt");
    let caller = one_folder(ground.path());

    let refused = caller.open_read(&through).expect_err(
        "a path walked through a link is refused where the file stands under the folder",
    );
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied),
        "a link is never followed, into the same folder or out of the machine"
    );
    assert!(
        caller.open_read(&ground.within("inner/kept.txt")).is_ok(),
        "the same file is read by its own path, linkless"
    );
}

#[test]
fn a_step_up_climbs_nothing() {
    let ground = Place::new("climb-ground");
    let elsewhere = Place::new("climb-other");
    elsewhere.file("wanted.txt", "not the caller's");
    ground.file("room/kept.txt", "kept words");
    let caller = one_folder(ground.path());

    for climbing in ["room/../../wanted.txt", "../wanted.txt"] {
        let path = ground.within(climbing);
        let refused = caller
            .open_read(&path)
            .expect_err("a path that steps out of the ground is refused");
        assert_eq!(
            refusal(&refused),
            (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied),
            "a step up is answered with the one sentence"
        );
    }
}

#[test]
fn a_file_missing_inside_the_ground_is_still_not_found() {
    let ground = Place::new("missing-ground");
    let caller = one_folder(ground.path());

    let why = caller
        .open_read(&ground.within("absent.txt"))
        .expect_err("a file that is not in the caller's own folder is not found");
    assert_eq!(why.kind(), std::io::ErrorKind::NotFound);
    assert_ne!(
        why.to_string(),
        OUTSIDE,
        "what the caller may reach is answered by what the machine says of it"
    );
}

#[test]
fn writing_makes_a_file_under_the_ground_and_replaces_what_stands() {
    let ground = Place::new("write-ground");
    let made = ground.within("out/drawn.txt");
    let caller = one_folder(ground.path());

    caller
        .create_dir_all(&ground.within("out"))
        .expect("the folder a written file stands in is made first");
    {
        let mut opened = caller
            .open_write(&made)
            .expect("a file under the ground is made for writing");
        opened
            .write_all(b"the first words")
            .expect("the opened file is written");
    }
    assert_eq!(ground.read(&made), "the first words");

    let mut again = caller
        .open_write(&made)
        .expect("the same path is written again");
    again.write_all(b"new").expect("the file is written again");
    drop(again);
    assert_eq!(ground.read(&made), "new", "what stood there is emptied");
}

#[test]
fn writing_outside_the_ground_makes_nothing_at_all() {
    let ground = Place::new("write-out-ground");
    let elsewhere = Place::new("write-out-other");
    let wanted = elsewhere.within("made.txt");
    let caller = one_folder(ground.path());

    let refused = caller
        .open_write(&wanted)
        .expect_err("no file of another folder is made for the caller");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    assert!(
        !elsewhere.stands("made.txt"),
        "a refusal leaves nothing behind where it refused"
    );
}

#[test]
fn folders_are_made_under_the_ground_and_nowhere_else() {
    let ground = Place::new("dir-ground");
    let elsewhere = Place::new("dir-other");
    let caller = one_folder(ground.path());

    caller
        .create_dir_all(&ground.within("out/deeper"))
        .expect("the folders a written file needs are made under the ground");
    assert!(ground.within("out/deeper").is_dir());

    let refused = caller
        .create_dir_all(&elsewhere.within("out"))
        .expect_err("no folder of another place is made for the caller");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    assert!(!elsewhere.stands("out"), "a refusal makes no folder either");
}

#[test]
fn a_step_up_makes_no_folder() {
    let ground = Place::new("dir-climb");
    let elsewhere = Place::new("dir-climb-other");
    let caller = one_folder(ground.path());

    let refused = caller
        .create_dir_all(&ground.within("../made"))
        .expect_err("a folder named out of the ground is refused");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    assert!(
        !elsewhere.stands("made"),
        "the folder the step up named is not made"
    );
}

#[test]
fn a_name_reaches_the_one_folder_it_was_handed_and_no_other() {
    let models = Place::new("name-models");
    let other = Place::new("name-other");
    models.file("deep/one.ckpt", "one checkpoint");
    let relative = Path::new("deep/one.ckpt");

    let held = one_folder(models.path());
    let opened = held
        .open_read(relative)
        .expect("a name is opened under the one folder the ground is");
    assert_eq!(read_opened(opened), "one checkpoint");

    let several = two_folders(models.path(), other.path());
    let refused = several
        .open_read(relative)
        .expect_err("a name of no folder reaches nothing where the ground holds several folders");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied),
        "which folder a bare name means is nobody else's to guess"
    );
}

#[test]
fn a_folder_that_does_not_stand_reaches_nothing() {
    let gone = std::env::temp_dir().join(format!("bmo-ground-{}-gone", std::process::id()));
    let caller = one_folder(&gone);

    let refused = caller
        .open_read(&gone.join("inside.txt"))
        .expect_err("a ground folder that does not stand is no ground");
    assert_eq!(
        refusal(&refused),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied),
        "the refusal says nothing of the folder the caller was promised"
    );
}

#[test]
fn the_ground_folder_itself_stands_and_opens_no_file() {
    let ground = Place::new("itself");
    let caller = one_folder(ground.path());

    caller
        .create_dir_all(ground.path())
        .expect("the ground folder stands already");
    let why = caller
        .open_read(ground.path())
        .expect_err("a folder is not a file to open");
    assert_eq!(why.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn the_caller_that_keeps_the_machine_opens_any_path_and_follows_a_link() {
    let elsewhere = Place::new("whole-other");
    let kept = elsewhere.file("kept.txt", "the owner's own");
    let through = elsewhere.within("through.txt");
    symlink(&kept, &through).expect("a link stands in the same folder");
    let ground = Place::new("whole-ground");

    assert_eq!(
        Ground::WholeMachine
            .open_read(&kept)
            .map(read_opened)
            .expect("a caller that keeps the machine reads any path"),
        "the owner's own"
    );
    assert_eq!(
        Ground::WholeMachine
            .open_read(&through)
            .map(read_opened)
            .expect("a caller that keeps the machine follows a link as before"),
        "the owner's own"
    );
    let made = ground.within("made.txt");
    Ground::WholeMachine
        .open_write(&made)
        .expect("a caller that keeps the machine writes where it will");
    assert!(ground.stands("made.txt"));
    assert_eq!(
        Ground::WholeMachine
            .open_read(&elsewhere.within("absent.txt"))
            .expect_err("a file that is not there is still not found")
            .kind(),
        std::io::ErrorKind::NotFound,
        "the machine's own answers are kept for this caller"
    );
}

/// The whole words of a file opened for reading.
fn read_opened(opened: fs::File) -> String {
    let mut words = String::new();
    std::io::Read::read_to_string(&mut &opened, &mut words).expect("the opened file is read");
    words
}

#[test]
fn a_file_written_whole_is_moved_into_its_place_and_replaces_what_stands() {
    let ground = Place::new("move-ground");
    let caller = one_folder(ground.path());
    let standing = ground.file("out/kept.txt", "what stood");
    let part = ground.within("out/kept.txt.part");

    {
        let mut opened = caller
            .open_write(&part)
            .expect("the part is made beneath the ground");
        opened
            .write_all(b"the whole of it")
            .expect("the part is written");
    }
    caller
        .rename(&part, &standing)
        .expect("the part is moved into its place");

    assert_eq!(ground.read(&standing), "the whole of it");
    assert!(
        !ground.stands("out/kept.txt.part"),
        "nothing of the part is left"
    );
}

#[test]
fn a_move_out_of_the_ground_moves_nothing() {
    let ground = Place::new("move-out-ground");
    let elsewhere = Place::new("move-out-other");
    let caller = one_folder(ground.path());
    let inside = ground.file("inside.txt", "the caller's");
    let theirs = elsewhere.file("theirs.txt", "another's");

    let out = caller
        .rename(&inside, &elsewhere.within("moved.txt"))
        .expect_err("nothing is moved out of the ground");
    assert_eq!(
        refusal(&out),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    let over = caller
        .rename(&inside, &theirs)
        .expect_err("nothing outside is replaced");
    assert_eq!(refusal(&over), refusal(&out), "one sentence for both");
    let taken = caller
        .rename(&theirs, &ground.within("taken.txt"))
        .expect_err("nothing outside is moved in");
    assert_eq!(refusal(&taken), refusal(&out));

    assert_eq!(ground.read(&inside), "the caller's");
    assert_eq!(elsewhere.read(&theirs), "another's");
    assert!(!elsewhere.stands("moved.txt"));
    assert!(!ground.stands("taken.txt"));
}

#[test]
fn a_move_through_a_link_laid_between_puts_nothing_where_it_leads() {
    let ground = Place::new("move-link-ground");
    let elsewhere = Place::new("move-link-other");
    let caller = one_folder(ground.path());
    let inside = ground.file("inside.txt", "the caller's");

    symlink(elsewhere.path(), ground.within("away")).expect("a link out is laid");

    let why = caller
        .rename(&inside, &ground.within("away/moved.txt"))
        .expect_err("a folder reached through a link is no place to move to");
    assert_eq!(
        refusal(&why),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    assert!(
        !elsewhere.stands("moved.txt"),
        "nothing is put where the link leads"
    );
    assert_eq!(ground.read(&inside), "the caller's");
}

#[test]
fn a_link_at_the_last_name_is_moved_over_or_taken_away_as_the_link_it_is() {
    let ground = Place::new("last-link-ground");
    let elsewhere = Place::new("last-link-other");
    let caller = one_folder(ground.path());
    let theirs = elsewhere.file("theirs.txt", "another's");
    let part = ground.file("part.txt", "the caller's");

    symlink(&theirs, ground.within("at-name")).expect("a link at the name is laid");
    caller
        .rename(&part, &ground.within("at-name"))
        .expect("the link at the name is replaced");
    assert_eq!(
        elsewhere.read(&theirs),
        "another's",
        "what the link led to is untouched"
    );
    assert_eq!(ground.read(&ground.within("at-name")), "the caller's");

    symlink(&theirs, ground.within("gone")).expect("another link is laid");
    caller
        .remove_file(&ground.within("gone"))
        .expect("the link is taken away");
    assert!(
        fs::symlink_metadata(ground.within("gone")).is_err(),
        "the link is gone"
    );
    assert_eq!(
        elsewhere.read(&theirs),
        "another's",
        "and what it led to stands"
    );
}

#[test]
fn a_removal_takes_away_beneath_the_ground_alone() {
    let ground = Place::new("remove-ground");
    let elsewhere = Place::new("remove-other");
    let caller = one_folder(ground.path());
    let inside = ground.file("deep/inside.txt", "the caller's");
    let theirs = elsewhere.file("theirs.txt", "another's");

    caller
        .remove_file(&inside)
        .expect("a file beneath the ground is taken away");
    assert!(!ground.stands("deep/inside.txt"));

    let why = caller
        .remove_file(&theirs)
        .expect_err("nothing outside is taken away");
    assert_eq!(
        refusal(&why),
        (OUTSIDE.to_string(), std::io::ErrorKind::PermissionDenied)
    );
    let up = caller
        .remove_file(&ground.within("deep/../../theirs.txt"))
        .expect_err("a step up climbs nothing");
    assert_eq!(refusal(&up), refusal(&why));
    assert_eq!(elsewhere.read(&theirs), "another's");

    let itself = caller
        .remove_file(ground.path())
        .expect_err("a ground folder is no file to take away");
    assert_eq!(itself.kind(), std::io::ErrorKind::InvalidInput);
    let moved = caller
        .rename(ground.path(), &ground.within("moved"))
        .expect_err("nor one to move");
    assert_eq!(moved.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn the_caller_that_keeps_the_machine_moves_and_takes_away_where_it_names() {
    let first = Place::new("whole-move-a");
    let second = Place::new("whole-move-b");
    let caller = Ground::WholeMachine;
    let from = first.file("from.txt", "moved");

    caller
        .rename(&from, &second.within("to.txt"))
        .expect("a whole machine moves anywhere");
    assert_eq!(second.read(&second.within("to.txt")), "moved");
    caller
        .remove_file(&second.within("to.txt"))
        .expect("and takes away anywhere");
    assert!(!second.stands("to.txt"));
}
