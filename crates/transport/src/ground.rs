//! The one opening of a path a caller names, as the repository's `docs/transport.md` states it:
//! the path is opened beneath a folder of the ground handed to the opening, nothing outward is
//! followed, and anything outside is refused in one sentence that tells nothing of the file.
//!
//! [`Ground`] is the reach of the caller, handed in by the unit that serves it:
//! [`Ground::WholeMachine`] for the caller that keeps the machine whole, [`Ground::Own`] for one
//! that reaches the folders handed to it and nothing else. Which folders those are, and whose they
//! are, is no part of this crate: the unit answers that from its own record of the account a call
//! acts for, and hands the folders here.
//!
//! The judgement is held by the opening and not by the name. The ground folder is opened and held,
//! and the rest of the path is walked from that handle with the kernel's own resolution that keeps
//! every step beneath it and follows nothing outward, so a link laid inside the ground leads
//! nowhere, `..` climbs nothing, and no path is resolved to a name and opened after.

use std::ffi::{CString, OsStr};
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

/// The sentence for every path the ground does not reach. One sentence answers a path that stands
/// under none of the folders, one that climbs out, one that runs through a link, and one whose file
/// stands and does not stand alike, so a refusal never tells a caller what it asked for.
const OUTSIDE: &str = "the path is not one of the caller's own";

/// Every step stays beneath the opened folder and nothing is followed outward: no symlink, no magic
/// link, no crossing to another device, and no step up.
const BENEATH: u64 = libc::RESOLVE_BENEATH
    | libc::RESOLVE_NO_SYMLINKS
    | libc::RESOLVE_NO_MAGICLINKS
    | libc::RESOLVE_NO_XDEV;

/// Opening a folder to walk from: read-only, a folder, and no closer on an exec.
const WALK: u64 = (libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) as u64;

/// The kernel's `open_how`: the layout `openat2` reads and the size it checks. A file made by a
/// write is made with this mode, which the machine's own mask narrows.
#[repr(C)]
struct OpenHow {
    flags: u64,
    mode: u64,
    resolve: u64,
}

/// How far a call reaches on this machine. A unit hands in what it knows of the caller and nothing
/// else, and the opening judges by that and by no name of an account, a unit or an entry.
pub enum Ground {
    /// The caller keeps the machine whole: a path is opened as the machine's own user opens it,
    /// links and all, as it was before this opening stood.
    WholeMachine,
    /// The caller reaches these folders and nothing else. The folders are absolute paths of this
    /// machine, answered by the unit for the account the call acts for, never taken from the call.
    Own(Vec<PathBuf>),
}

impl Ground {
    /// Opens the path for reading. Outside the ground nothing is said of it: the one refusal answers.
    pub fn open_read(&self, path: &Path) -> io::Result<fs::File> {
        self.open(path, (libc::O_RDONLY | libc::O_CLOEXEC) as u64, 0)
    }

    /// Opens the path for writing, making it where it does not stand and emptying it where it does.
    /// Nothing is made outside the ground, and a path outside it meets the one refusal.
    pub fn open_write(&self, path: &Path) -> io::Result<fs::File> {
        self.open(
            path,
            (libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC) as u64,
            0o666,
        )
    }

    /// Makes every folder of the path that does not stand, beneath the ground and no further. A path
    /// outside is refused with the one sentence and nothing is made for it.
    pub fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        match reach(self, path)? {
            Reach::Anywhere => fs::create_dir_all(path),
            Reach::TheGround => Ok(()),
            Reach::Beneath(folder, steps) => {
                // Every folder the walk came through is held until it ends, so no step is taken by a
                // number left over from a folder that has since been closed.
                let mut held = vec![hold_ground(&folder)?];
                for step in steps.0 {
                    let here = held
                        .last()
                        .expect("the walk always holds the folder it stands in")
                        .as_raw_fd();
                    if let Err(why) = beneath(here, &step, WALK, 0) {
                        if why.kind() != io::ErrorKind::NotFound {
                            return Err(why);
                        }
                        make_dir(here, &step)?;
                    }
                    held.push(beneath(here, &step, WALK, 0)?);
                }
                Ok(())
            }
        }
    }

    /// Moves the file at `from` to `to`, replacing what stands there, both beneath the ground: the
    /// folder each last name stands in is held, and the move is made between those held folders, so
    /// a link at either name is moved as the link it is and never followed. A path outside meets the
    /// one refusal and nothing is moved.
    pub fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let from = last_name(self, from)?;
        let to = last_name(self, to)?;
        // SAFETY: both names are terminated strings alive for the call, and each folder is one this
        // module opened and still holds, or the working folder's own mark for a whole machine.
        let moved = unsafe {
            libc::renameat(
                from.folder(),
                from.name.as_ptr(),
                to.folder(),
                to.name.as_ptr(),
            )
        };
        if moved == 0 {
            return Ok(());
        }
        Err(io::Error::last_os_error())
    }

    /// Takes the file at the path away, beneath the ground and no further: the folder its last name
    /// stands in is held and the name is taken away within it, so a link is taken away as the link
    /// it is and never followed. A path outside meets the one refusal and nothing is taken away.
    pub fn remove_file(&self, path: &Path) -> io::Result<()> {
        let last = last_name(self, path)?;
        // SAFETY: the name is a terminated string alive for the call, and the folder is one this
        // module opened and still holds, or the working folder's own mark for a whole machine.
        if unsafe { libc::unlinkat(last.folder(), last.name.as_ptr(), 0) } == 0 {
            return Ok(());
        }
        Err(io::Error::last_os_error())
    }

    /// Opens the path with these flags, judging first where it stands for this ground.
    fn open(&self, path: &Path, flags: u64, mode: libc::mode_t) -> io::Result<fs::File> {
        let opened = match reach(self, path)? {
            Reach::Anywhere => plain(path, flags, mode)?,
            Reach::TheGround => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "a ground folder is a folder, not a file to open",
                ));
            }
            Reach::Beneath(folder, steps) => {
                let held = hold_ground(&folder)?;
                beneath(held.as_raw_fd(), &joined(&steps)?, flags, mode)?
            }
        };
        Ok(fs::File::from(opened))
    }
}

/// Where a call's path stands.
enum Reach {
    /// The caller keeps the machine whole, so the path is opened where it stands.
    Anywhere,
    /// The path names a ground folder itself, which is no file to open.
    TheGround,
    /// The path stands under this folder, and these are its steps down from it.
    Beneath(PathBuf, Steps),
}

/// The steps from a ground folder down to what is opened, none of them out of the ground.
struct Steps(Vec<CString>);

/// Where the path stands: anywhere for a caller that keeps the machine; for the rest the longest
/// folder of its ground the path stands under, with the steps down from it.
fn reach(ground: &Ground, path: &Path) -> io::Result<Reach> {
    let Ground::Own(folders) = ground else {
        return Ok(Reach::Anywhere);
    };
    if !path.is_absolute() {
        // A name of no folder reaches the ground only where the ground is the one folder, which is
        // how a unit serves a name its caller gives for a folder the unit itself keeps.
        let [only] = folders.as_slice() else {
            return Err(outside());
        };
        return Ok(Reach::Beneath(only.clone(), steps(path)?));
    }
    let mut chosen: Option<&PathBuf> = None;
    for folder in folders {
        if !path.starts_with(folder) {
            continue;
        }
        if chosen.is_none_or(|was| folder.components().count() > was.components().count()) {
            chosen = Some(folder);
        }
    }
    let Some(folder) = chosen else {
        return Err(outside());
    };
    let rest = path
        .strip_prefix(folder)
        .expect("the folder was chosen because the path stands under it");
    if rest.as_os_str().is_empty() {
        return Ok(Reach::TheGround);
    }
    Ok(Reach::Beneath(folder.clone(), steps(rest)?))
}

/// A path's last name and the folder it stands in, held: walked beneath the ground as any opening
/// is, or for a caller that keeps the machine whole the path as it stands, from the working folder.
struct LastName {
    held: Option<OwnedFd>,
    name: CString,
}

impl LastName {
    /// The folder the name is taken in: the held one, or the working folder's own mark.
    fn folder(&self) -> RawFd {
        self.held
            .as_ref()
            .map_or(libc::AT_FDCWD, AsRawFd::as_raw_fd)
    }
}

/// The folder a path's last name stands in, held beneath the ground, beside that name.
fn last_name(ground: &Ground, path: &Path) -> io::Result<LastName> {
    match reach(ground, path)? {
        Reach::Anywhere => Ok(LastName {
            held: None,
            name: cstring(path.as_os_str())?,
        }),
        Reach::TheGround => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a ground folder is a folder, not a file to move or take away",
        )),
        Reach::Beneath(folder, Steps(mut steps)) => {
            let name = steps
                .pop()
                .expect("a path beneath its ground folder holds a step");
            let top = hold_ground(&folder)?;
            let held = if steps.is_empty() {
                top
            } else {
                beneath(top.as_raw_fd(), &joined(&Steps(steps))?, WALK, 0)?
            };
            Ok(LastName {
                held: Some(held),
                name,
            })
        }
    }
}

/// The steps of a path from a ground folder down: one name at a time, and none of them out.
fn steps(path: &Path) -> io::Result<Steps> {
    let mut out = Vec::new();
    for part in path.components() {
        let Component::Normal(name) = part else {
            return Err(outside());
        };
        out.push(cstring(name)?);
    }
    Ok(Steps(out))
}

/// The whole way down from the ground folder, as one name for a single opening.
fn joined(steps: &Steps) -> io::Result<CString> {
    let mut whole = Vec::new();
    for (index, step) in steps.0.iter().enumerate() {
        if index > 0 {
            whole.push(b'/');
        }
        whole.extend_from_slice(step.as_bytes());
    }
    CString::new(whole).map_err(|_| outside())
}

/// The one refusal, with no word of the file.
fn outside() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, OUTSIDE)
}

/// Opens a ground folder to walk from. A folder that does not stand is no ground to reach, so the
/// one refusal answers it and says nothing of what the unit's own record promised.
fn hold_ground(folder: &Path) -> io::Result<OwnedFd> {
    let name = cstring(folder.as_os_str())?;
    // SAFETY: the name is a terminated string alive for the whole call, and the answer is either a
    // fresh descriptor of this folder or a failure.
    let answered = unsafe { libc::open(name.as_ptr(), WALK as libc::c_int) };
    if answered < 0 {
        return Err(outside());
    }
    // SAFETY: the call above made this descriptor this thread's own and nothing else holds it.
    Ok(unsafe { OwnedFd::from_raw_fd(answered as libc::c_int) })
}

/// Opens a name beneath a held folder, keeping every step beneath it and following nothing outward.
/// A file made by the opening is made with this mode, narrowed by the machine's own mask.
fn beneath(here: RawFd, name: &CString, flags: u64, mode: libc::mode_t) -> io::Result<OwnedFd> {
    let how = OpenHow {
        flags,
        mode: u64::from(mode),
        resolve: BENEATH,
    };
    // SAFETY: the name and the `open_how` stay alive across the call and are laid out and sized as
    // the kernel reads them; the answer is either a fresh descriptor or a failure.
    let answered = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            here,
            name.as_ptr(),
            &how as *const OpenHow,
            size_of::<OpenHow>(),
        )
    };
    if answered >= 0 {
        // SAFETY: the call above made this descriptor this thread's own and nothing else holds it.
        return Ok(unsafe { OwnedFd::from_raw_fd(answered as libc::c_int) });
    }
    let why = io::Error::last_os_error();
    match why.raw_os_error() {
        // Out of the ground: a step up, a symlink, a magic link or a device crossing. One sentence.
        Some(libc::ELOOP) | Some(libc::EXDEV) => Err(outside()),
        Some(libc::ENOSYS) => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "this kernel opens no path beneath a folder, and the plain opening is no substitute",
        )),
        _ => Err(why),
    }
}

/// Opens a path as the machine's own user does, for a caller that keeps the machine whole.
fn plain(path: &Path, flags: u64, mode: libc::mode_t) -> io::Result<OwnedFd> {
    let name = cstring(path.as_os_str())?;
    // SAFETY: the name is a terminated string alive for the whole call, and the mode is read by the
    // kernel only where the flags make a file. The answer is a fresh descriptor or a failure.
    let answered = unsafe { libc::open(name.as_ptr(), flags as libc::c_int, mode) };
    if answered < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call above made this descriptor this thread's own and nothing else holds it.
    Ok(unsafe { OwnedFd::from_raw_fd(answered as libc::c_int) })
}

/// Makes a folder beneath a held one, passing over one that stands already.
fn make_dir(here: RawFd, name: &CString) -> io::Result<()> {
    // SAFETY: the name is a terminated string alive for the call and `here` is a folder this module
    // opened and still holds.
    if unsafe { libc::mkdirat(here, name.as_ptr(), 0o777) } == 0 {
        return Ok(());
    }
    let why = io::Error::last_os_error();
    match why.raw_os_error() {
        Some(libc::EEXIST) => Ok(()),
        Some(libc::ELOOP) | Some(libc::EXDEV) => Err(outside()),
        _ => Err(why),
    }
}

/// A name as the machine takes it: a C string, so nothing may stand in the middle of it.
fn cstring(name: &OsStr) -> io::Result<CString> {
    CString::new(name.as_bytes()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "a path holds nothing between its parts",
        )
    })
}
