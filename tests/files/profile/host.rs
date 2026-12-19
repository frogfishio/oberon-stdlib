// Linux test profile only. One thread, one reusable transfer buffer per open.
// Faults are injected by the test client, never selected by a user's path.
use std::{
    cell::RefCell,
    ffi::{c_char, CStr},
    fs,
    fs::{File, OpenOptions},
    io::{Error, ErrorKind, Read, Seek, SeekFrom, Write},
    os::{
        fd::IntoRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
};

unsafe extern "C" {
    fn close(fd: i32) -> i32;
    fn renameat2(olddir: i32, old: *const c_char, newdir: i32, new: *const c_char, flags: u32) -> i32;
}

const EXISTS: i64 = 4;
const FULL: i64 = 11;
const MISSING: i64 = 3;
const DENIED: i64 = 5;
const DIRECTORY: i64 = 6;
const UNSUPPORTED: i64 = 12;
const OTHER: i64 = 13;
const O_NONBLOCK: i32 = 0o4000;
const INVALID_PATH: i64 = 1;
const INVALID_LIMIT: i64 = 2;
const WRONG_MODE: i64 = 7;
const INACTIVE: i64 = 9;
const TOO_LARGE: i64 = 10;
const CROSS_DEVICE: i64 = 14;
const AT_FDCWD: i32 = -100;
const RENAME_NOREPLACE: u32 = 1;

struct Slot {
    file: File,
    data: [u8; 512],
    mode: i64,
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
    op_fault: i64,
    op_reason: i64,
    op_calls: [i64; 8],
    directory: i64,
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
    synced: i64,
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
                synced: 0,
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
            mode,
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
        8..=14 => h.op_calls[(which - 7) as usize],
        _ => h.stages.len() as i64,
    })
}

#[no_mangle]
pub extern "C" fn fixture_put(key: usize, i: usize, byte: i64) {
    HOST.with_borrow_mut(|h| h.slots[key - 1].as_mut().unwrap().data[i] = byte as u8)
}

#[no_mangle]
pub extern "C" fn fixture_send(key: usize, count: usize) -> i64 {
    let r = send(key, count);
    // A write to a staged writer needs a fresh sync; a failed one blocks durability.
    HOST.with_borrow_mut(|h| {
        if let Some(t) = h.stages.get_mut(&key) {
            if (-13..0).contains(&r) && t.synced >= 0 {
                t.synced = r;
            } else if t.synced == 1 {
                t.synced = 0;
            }
        }
    });
    r
}

fn send(key: usize, count: usize) -> i64 {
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

// --- management operations (Size, Seek, Truncate, Sync, Remove, Rename,
// InstallDurable) with the compiler provider's reason table and checks.

// The Linux profile's errno table (platform/FILES.md, file reasons).
fn os_reason(e: &Error) -> i64 {
    match e.raw_os_error() {
        Some(2 | 20) => MISSING,
        Some(17) => EXISTS,
        Some(1 | 13 | 30) => DENIED,
        Some(21) => DIRECTORY,
        Some(16 | 26) => 8,
        Some(27 | 75) => TOO_LARGE,
        Some(28 | 122) => FULL,
        Some(6 | 19 | 95) => UNSUPPORTED,
        Some(22 | 36 | 40) => INVALID_PATH,
        _ => OTHER,
    }
}

// An injected fault for one operation, until reset with fixture_ops(0, 0).
fn injected(h: &Host, op: i64) -> Option<i64> {
    (h.op_fault == op).then_some(h.op_reason)
}

// Modes as fixture_open numbers them: 0 read, 3 append, 4 staged writer.
fn mode_of(h: &Host, key: usize) -> Option<i64> {
    h.slots.get(key.wrapping_sub(1))?.as_ref().map(|s| s.mode)
}

#[no_mangle]
pub extern "C" fn fixture_size(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[1] += 1;
        if h.op_fault == 8 {
            return -1000;
        }
        if let Some(r) = injected(h, 1) {
            return -r;
        }
        let Some(s) = h.slots.get(key.wrapping_sub(1)).and_then(|s| s.as_ref()) else {
            return -INACTIVE;
        };
        match s.file.metadata() {
            Ok(m) if m.is_dir() => -DIRECTORY,
            Ok(m) if !m.is_file() => -UNSUPPORTED,
            Ok(m) => i64::try_from(m.len()).unwrap_or(-TOO_LARGE),
            Err(e) => -os_reason(&e),
        }
    })
}

// Seek and Truncate share the provider's checks: inactive, negative,
// then mode. Truncate marks a staged writer unsynced before the call.
fn change(key: usize, n: i64, resize: bool) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[if resize { 3 } else { 2 }] += 1;
        let Some(mode) = mode_of(h, key) else { return INACTIVE };
        if n < 0 {
            return INVALID_LIMIT;
        }
        if mode == 3 || (resize && mode == 0) {
            return WRONG_MODE;
        }
        if resize {
            if let Some(t) = h.stages.get_mut(&key) {
                if t.synced == 1 {
                    t.synced = 0;
                }
            }
        }
        if let Some(r) = injected(h, if resize { 3 } else { 2 }) {
            return r;
        }
        let s = h.slots[key - 1].as_mut().unwrap();
        let done = if resize {
            s.file.set_len(n as u64)
        } else {
            s.file.seek(SeekFrom::Start(n as u64)).map(|_| ())
        };
        match done {
            Ok(()) => 0,
            Err(e) if e.raw_os_error() == Some(22) => TOO_LARGE,
            Err(e) => os_reason(&e),
        }
    })
}

#[no_mangle]
pub extern "C" fn fixture_seek(key: usize, offset: i64) -> i64 {
    change(key, offset, false)
}

#[no_mangle]
pub extern "C" fn fixture_resize(key: usize, length: i64) -> i64 {
    change(key, length, true)
}

// A staged writer records its sync state: 0 unsynced, 1 synced, negative
// the first failed write or sync, which a later sync cannot erase.
#[no_mangle]
pub extern "C" fn fixture_sync(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[4] += 1;
        let Some(mode) = mode_of(h, key) else { return INACTIVE };
        if mode == 0 {
            return WRONG_MODE;
        }
        if let Some(t) = h.stages.get(&key) {
            if t.synced < 0 {
                return -t.synced;
            }
        }
        let r = match injected(h, 4) {
            Some(r) => r,
            None => match h.slots[key - 1].as_ref().unwrap().file.sync_all() {
                Ok(()) => 0,
                Err(e) if matches!(e.raw_os_error(), Some(22 | 38)) => UNSUPPORTED,
                Err(e) => os_reason(&e),
            },
        };
        if let Some(t) = h.stages.get_mut(&key) {
            t.synced = if r == 0 { 1 } else { -r };
        }
        r
    })
}

// The final component of a removal or rename: no trailing separator and no
// dot entry. Earlier components resolve normally.
fn entry(path: *const c_char) -> Option<&'static str> {
    let name = unsafe { CStr::from_ptr(path) }.to_str().ok()?;
    let leaf = name.rsplit('/').next()?;
    (!leaf.is_empty() && leaf != "." && leaf != "..").then_some(name)
}

#[no_mangle]
pub extern "C" fn fixture_remove(path: *const c_char) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[5] += 1;
        let Some(name) = entry(path) else { return INVALID_PATH };
        if let Some(r) = injected(h, 5) {
            return r;
        }
        // unlink(2): a final link is removed itself; a directory is refused.
        fs::remove_file(name).map_or_else(|e| os_reason(&e), |_| 0)
    })
}

#[no_mangle]
pub extern "C" fn fixture_rename(from: *const c_char, to: *const c_char, replace: i64) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[6] += 1;
        let (Some(_), Some(_)) = (entry(from), entry(to)) else { return INVALID_PATH };
        // An injected errno goes through the same translation as a real one.
        let rc = match injected(h, 6) {
            Some(errno) => -errno,
            None => {
                let flags = if replace != 0 { 0 } else { RENAME_NOREPLACE };
                if unsafe { renameat2(AT_FDCWD, from, AT_FDCWD, to, flags) } == 0 {
                    0
                } else {
                    -(Error::last_os_error().raw_os_error().unwrap_or(5) as i64)
                }
            }
        };
        match -rc {
            0 => 0,
            18 => CROSS_DEVICE,
            38 => UNSUPPORTED,
            22 if replace == 0 => UNSUPPORTED,
            errno => os_reason(&Error::from_raw_os_error(errno as i32)),
        }
    })
}

// Install after a successful sync of the closed stage, then sync the
// destination directory. Results as fixture_install; the directory's
// reason is kept for fixture_directory.
#[no_mangle]
pub extern "C" fn fixture_durable(key: usize) -> i64 {
    HOST.with_borrow_mut(|h| {
        h.op_calls[7] += 1;
        h.installs += 1;
        h.directory = 0;
        let t = &h.stages[&key];
        if t.synced < 0 {
            return -t.synced;
        }
        if t.synced != 1 {
            return WRONG_MODE;
        }
        if h.fault == 5 || !t.owned() {
            return OTHER;
        }
        if let Err(e) = fs::rename(&t.path, &t.target) {
            return reason(e);
        }
        if h.fault == 6 {
            return -OTHER;
        }
        let parent = match t.target.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_owned(),
            _ => PathBuf::from("."),
        };
        h.stages.remove(&key);
        h.directory = match injected(h, 7) {
            Some(r) => r,
            None => match File::open(&parent).and_then(|d| d.sync_all()) {
                Ok(()) => 0,
                Err(e) if matches!(e.raw_os_error(), Some(22 | 38)) => UNSUPPORTED,
                Err(e) => os_reason(&e),
            },
        };
        0
    })
}

#[no_mangle]
pub extern "C" fn fixture_directory() -> i64 {
    HOST.with_borrow(|h| h.directory)
}

// Select an operation fault: 1 size, 2 seek, 3 truncate, 4 sync, 5 remove
// (reason), 6 rename (errno), 7 durable directory sync (reason), 8 size
// provider violation. Calls are counted per operation (fixture_count 8 to 14).
#[no_mangle]
pub extern "C" fn fixture_ops(op: i64, reason: i64) {
    HOST.with_borrow_mut(|h| {
        h.op_fault = op;
        h.op_reason = reason;
    })
}
