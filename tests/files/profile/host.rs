// Linux test profile only. One thread, one reusable transfer buffer per open.
// Faults are injected by the test client, never selected by a user's path.
use std::{
    cell::RefCell,
    ffi::{c_char, CStr},
    fs,
    fs::{File, OpenOptions},
    io::{Error, ErrorKind, Read, Write},
    os::{
        fd::IntoRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
};

unsafe extern "C" {
    fn close(fd: i32) -> i32;
}

const EXISTS: i64 = 4;
const FULL: i64 = 11;
const MISSING: i64 = 3;
const DENIED: i64 = 5;
const DIRECTORY: i64 = 6;
const UNSUPPORTED: i64 = 12;
const OTHER: i64 = 13;
const O_NONBLOCK: i32 = 0o4000;

struct Slot {
    file: File,
    data: [u8; 512],
}
#[derive(Default)]
struct Host {
    slots: Vec<Option<Slot>>,
    opens: i64,
    reads: i64,
    closes: i64,
    max_read: usize,
    fail_read: bool,
    fail_at: i64,
    fail_close: bool,
    last_key: i64,
    writes: i64,
    installs: i64,
    cleanups: i64,
    max_write: i64,
    remaining: Option<usize>,
    fault: i64,
    stages: std::collections::HashMap<usize, Stage>,
}
thread_local! { static HOST: RefCell<Host> = RefCell::default(); }

fn reason(e: Error) -> i64 {
    match e.kind() {
        ErrorKind::AlreadyExists => EXISTS,
        ErrorKind::IsADirectory => DIRECTORY,
        ErrorKind::StorageFull => FULL,
        ErrorKind::NotFound => MISSING,
        ErrorKind::PermissionDenied => DENIED,
        _ => OTHER,
    }
}

struct Stage {
    path: PathBuf,
    target: PathBuf,
    identity: (u64, u64),
}

impl Stage {
    fn owned(&self) -> bool {
        fs::symlink_metadata(&self.path)
            .is_ok_and(|m| m.is_file() && (m.dev(), m.ino()) == self.identity)
    }
}

// The tests use trusted temporary directories. Never follow a final
// symlink during staging. Exclusive creation arbitrates name collisions.
fn stage(target: &Path) -> Result<(File, Stage), i64> {
    match fs::symlink_metadata(target) {
        Ok(m) if m.is_dir() => return Err(DIRECTORY),
        Ok(m) if !m.is_file() && !m.is_symlink() => return Err(UNSUPPORTED),
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(reason(e)),
        _ => {}
    }
    for n in 0..128 {
        let path = target.with_file_name(format!(".ob-stage-{}-{n}", std::process::id()));
        if path == target {
            continue;
        }
        let file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(reason(e)),
        };
        let m = match file.metadata() {
            Ok(m) => m,
            Err(e) => {
                let _ = fs::remove_file(path);
                return Err(reason(e));
            }
        };
        return Ok((
            file,
            Stage {
                path,
                target: target.to_owned(),
                identity: (m.dev(), m.ino()),
            },
        ));
    }
    Err(EXISTS)
}

fn open(path: &Path, mode: i64) -> Result<File, i64> {
    let mut opts = OpenOptions::new();
    opts.custom_flags(O_NONBLOCK).mode(0o600);
    match mode {
        0 => opts.read(true),
        1 => opts.write(true).create_new(true),
        2 => opts.write(true).create(true),
        3 => opts.append(true).create(true),
        _ => return Err(UNSUPPORTED),
    };
    // Never request O_TRUNC before checking the opened object.
    if mode == 2 || mode == 3 {
        match fs::metadata(path) {
            Ok(m) if m.is_dir() => return Err(DIRECTORY),
            Ok(m) if !m.is_file() => return Err(UNSUPPORTED),
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(reason(e)),
            _ => {}
        }
    }
    let f = opts.open(path).map_err(reason)?;
    let m = f.metadata().map_err(reason)?;
    if m.is_dir() {
        return Err(DIRECTORY);
    }
    if !m.is_file() {
        return Err(UNSUPPORTED);
    }
    if mode == 2 {
        f.set_len(0).map_err(reason)?;
    }
    Ok(f)
}

#[no_mangle]
pub unsafe extern "C" fn fixture_open(path: *const c_char, mode: i64) -> i64 {
    let name = CStr::from_ptr(path).to_str().unwrap();
    let path = Path::new(name);
    let (file, staged) = if mode == 4 {
        if name.ends_with('/') || name.ends_with("/.") || path.file_name().is_none() {
            return -1;
        }
        if HOST.with_borrow(|h| h.fault == 4) {
            return -UNSUPPORTED;
        }
        match stage(path) {
            Ok((f, t)) => (f, Some(t)),
            Err(e) => return -e,
        }
    } else {
        match open(path, mode) {
            Ok(f) => (f, None),
            Err(e) => return -e,
        }
    };
    HOST.with_borrow_mut(|h| {
        let i = (0..h.slots.len())
            .find(|i| h.slots[*i].is_none() && !h.stages.contains_key(&(i + 1)))
            .unwrap_or(h.slots.len());
        if i == h.slots.len() {
            h.slots.push(None);
        }
        h.slots[i] = Some(Slot {
            file,
            data: [0; 512],
        });
        if let Some(t) = staged {
            h.stages.insert(i + 1, t);
        }
        h.opens += 1;
        h.last_key = (i + 1) as i64;
        (i + 1) as i64
    })
}

#[no_mangle]
pub extern "C" fn fixture_read(key: usize, count: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.reads += 1;
        if h.fail_read || h.reads == h.fail_at {
            return -DENIED;
        }
        let size = count
            .min(512)
            .min(if h.max_read == 0 { 512 } else { h.max_read });
        let s = h.slots[key - 1].as_mut().unwrap();
        match s.file.read(&mut s.data[..size]) {
            Ok(n) => n as i64,
            Err(e) => -reason(e),
        }
    })
}

#[no_mangle]
pub extern "C" fn fixture_byte(key: usize, i: usize) -> i64 {
    HOST.with_borrow(|h| h.slots[key - 1].as_ref().unwrap().data[i] as i64)
}

#[no_mangle]
pub extern "C" fn fixture_close(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        let fd = h.slots[key - 1].take().unwrap().file.into_raw_fd();
        // Consume the slot once even if Linux reports a delayed error.
        let failed = unsafe { close(fd) } != 0;
        h.closes += 1;
        if failed || h.fail_close {
            OTHER
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn fixture_config(limit: usize, read: i64, close: i64) {
    HOST.with_borrow_mut(|h| {
        h.max_read = limit;
        h.fail_read = read != 0;
        h.fail_close = close != 0;
    })
}

#[no_mangle]
pub extern "C" fn fixture_count(which: i64) -> i64 {
    HOST.with_borrow(|h| match which {
        0 => h.opens,
        1 => h.reads,
        2 => h.closes,
        3 => h.writes,
        4 => h.installs,
        5 => h.cleanups,
        7 => h.last_key,
        _ => h.stages.len() as i64,
    })
}

#[no_mangle]
pub extern "C" fn fixture_put(key: usize, i: usize, byte: i64) {
    HOST.with_borrow_mut(|h| h.slots[key - 1].as_mut().unwrap().data[i] = byte as u8)
}

#[no_mangle]
pub extern "C" fn fixture_send(key: usize, count: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.writes += 1;
        match h.fault {
            1 => return 0,
            2 => return count as i64 + 1,
            3 => return -100,
            _ => {}
        }
        let limit = match h.max_write {
            -1 => {
                if h.writes == 2 {
                    2
                } else {
                    1
                }
            }
            0 => 512,
            n => n as usize,
        };
        let n = count.min(limit).min(h.remaining.unwrap_or(512));
        if n == 0 {
            return -FULL;
        }
        let slot = h.slots[key - 1].as_mut().unwrap();
        match slot.file.write(&slot.data[..n]) {
            Ok(done) => {
                if let Some(remaining) = &mut h.remaining {
                    *remaining -= done;
                }
                done as i64
            }
            Err(e) => -reason(e),
        }
    })
}

#[no_mangle]
pub extern "C" fn fixture_install(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.installs += 1;
        let t = &h.stages[&key];
        if h.fault == 5 || !t.owned() {
            return OTHER;
        }
        if let Err(e) = fs::rename(&t.path, &t.target) {
            return reason(e);
        }
        if h.fault == 6 {
            -OTHER
        } else {
            h.stages.remove(&key);
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn fixture_discard(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.cleanups += 1;
        let t = h.stages.remove(&key).unwrap();
        if h.fault == 6 && !t.path.exists() {
            return MISSING;
        }
        if h.fault == 7 || !t.owned() {
            return DENIED;
        }
        fs::remove_file(t.path).map_or_else(reason, |_| 0)
    })
}

#[no_mangle]
pub extern "C" fn fixture_writes(limit: i64, budget: i64, fault: i64) {
    HOST.with_borrow_mut(|h| {
        h.max_write = limit;
        h.remaining = usize::try_from(budget).ok();
        h.writes = 0;
        h.installs = 0;
        h.cleanups = 0;
        h.fault = fault;
    })
}

#[no_mangle]
pub extern "C" fn fixture_pid() -> i64 {
    std::process::id() as i64
}

// Fail exactly one later read: the at-th read call after this one.
#[no_mangle]
pub extern "C" fn fixture_fail_read(at: i64) {
    HOST.with_borrow_mut(|h| h.fail_at = if at > 0 { h.reads + at } else { 0 })
}

// Integer command-line arguments for measurement clients.
#[no_mangle]
pub extern "C" fn fixture_arg(i: usize) -> i64 {
    std::env::args().nth(i).and_then(|a| a.parse().ok()).unwrap_or(-1)
}
