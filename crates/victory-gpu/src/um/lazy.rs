use super::*;
use std::sync::RwLock;
use std::sync::atomic::AtomicBool;

const BOUND: u64 = 1;
const REAL: u64 = 1 << 1;
const BUSY: u64 = 1 << 2;
const HELD: u64 = 1 << 3;
const EAGER: u64 = 1 << 4;
const SEEN: u64 = 1 << 5;
const KEPT: u64 = 1 << 6;
const ZAPPED: u64 = 1 << 7;
/// A move of the page's frame is under way ([`moving_begin`]): the CPU
/// keeps off the page until it ends.
const MOVING: u64 = 1 << 63;
const POOL: u32 = 8;
const POOLS: usize = 1 << 16;
const INDEX: u32 = 24;

static TABLE: [AtomicU64; PAGES] = [const { AtomicU64::new(0) }; PAGES];
static CELLS: [AtomicU64; SPACE.1 / CELL / 64] = [const { AtomicU64::new(0) }; SPACE.1 / CELL / 64];
static WINDOWS: [AtomicUsize; POOLS] = [const { AtomicUsize::new(0) }; POOLS];
static SIZES: [AtomicU64; POOLS] = [const { AtomicU64::new(0) }; POOLS];
static WARMED: [AtomicU64; POOLS] = [const { AtomicU64::new(0) }; POOLS];
static WARMING: RwLock<()> = RwLock::new(());
static ACTIVE: AtomicBool = AtomicBool::new(false);
static WANT: [AtomicU64; PAGES / 64] = [const { AtomicU64::new(0) }; PAGES / 64];
static ONWARD: [AtomicU64; PAGES / 64] = [const { AtomicU64::new(0) }; PAGES / 64];

const BINDS: usize = 0;
const UNBINDS: usize = 1;
const BY_TITLE: usize = 2;
const BY_US: usize = 3;
const FOR_KERNEL: usize = 4;
const READ: usize = 5;
const WRITTEN: usize = 6;
const REFUSED: usize = 7;
const NOW_BOUND: usize = 8;
const NOW_REAL: usize = 9;
const NOT_MADE: usize = 10;
const WARM: usize = 11;
const AHEAD: usize = 12;
const NOW_SEEN: usize = 13;
const SEEN_AT_ONCE: usize = 14;
const NOT_SEEN: usize = 15;
const SEEN_LATER: usize = 16;
const NOT_REVEALED: usize = 17;
const RETIRED: usize = 18;
static COUNTS: [AtomicU64; 19] = [const { AtomicU64::new(0) }; 19];

/// Who says that the card reads an address ([`want`]).
#[derive(Clone, Copy)]
pub(crate) enum Who {
    Root = 1,
    Table,
    Buffer,
    CardWrite,
    Directory,
    Record,
    LookupOnward,
    Lookup,
    Geometry,
    Mirror,
    RootConstants,
    RootBuffer,
}

const WHO: [&str; 13] = [
    "nobody",
    "a root buffer onward",
    "a descriptor table",
    "an in-place buffer refreshed",
    "a write of the card",
    "the directory",
    "a view record",
    "a lookup onward",
    "a lookup",
    "geometry",
    "a mirror asked for",
    "a root constant buffer",
    "a root buffer to its end",
];

// For one question, how many of the pages shown to the card are read by it
// before the title unmaps them (section 15 of the record): measuring only.
/// Pages some [`want`] named while they were mapped: set for the range of
/// every call (of [`want_onward`], for its first cell; of [`want_root`], for
/// what it wanted), cleared at a bind.
static ASKED: [AtomicU64; PAGES / 64] = [const { AtomicU64::new(0) }; PAGES / 64];
/// Who first wanted a page's address ([`Who`]; 0: nobody yet).
static FIRST: [std::sync::atomic::AtomicU8; PAGES] =
    [const { std::sync::atomic::AtomicU8::new(0) }; PAGES];
/// When a page was bound (ms, cut to 32 bits).
static BOUND_AT: [std::sync::atomic::AtomicU32; PAGES] =
    [const { std::sync::atomic::AtomicU32::new(0) }; PAGES];
/// Pages shown at once, by who first wanted their address.
static AT_ONCE_BY: [AtomicU64; 13] = [const { AtomicU64::new(0) }; 13];
/// Pages shown to the card, at their unmap: asked for while mapped, only
/// touched by the processor, neither; then mapped for under 15 ms, under a
/// second, longer.
static UNMAPPED: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

fn asked(at: usize, len: usize) {
    if len == 0 || at >= SPACE.1 {
        return;
    }
    let (first, last) = (at >> 16, (at.saturating_add(len).min(SPACE.1) - 1) >> 16);
    for word in first / 64..=last / 64 {
        let low = if word == first / 64 { first % 64 } else { 0 };
        let high = if word == last / 64 { last % 64 } else { 63 };
        let mask = (u64::MAX << low) & (u64::MAX >> (63 - high));
        if ASKED[word].load(Ordering::Relaxed) & mask != mask {
            ASKED[word].fetch_or(mask, Ordering::Relaxed);
        }
    }
}

const SITES: usize = 64;
static SITE: [AtomicUsize; SITES] = [const { AtomicUsize::new(0) }; SITES];
static SITE_HITS: [AtomicU64; SITES] = [const { AtomicU64::new(0) }; SITES];

fn count(what: usize, n: u64) {
    COUNTS[what].fetch_add(n, Ordering::Relaxed);
}

fn uncount(what: usize) {
    COUNTS[what].fetch_sub(1, Ordering::Relaxed);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    Hole,
    Pending,
    Real,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Piece {
    Plain,
    Through(usize),
    Hole,
}

pub(super) fn probe(um: &Um) -> bool {
    const MARK: u64 = 0x6c61_7a79_7061_6765;
    if !crate::safecopy::on() {
        tracing::info!("lazy pages: off, copies of title memory go through the kernel");
        return false;
    }
    let at = unsafe {
        mem::VirtualAlloc(
            std::ptr::null(),
            K64,
            mem::MEM_RESERVE | mem::MEM_COMMIT,
            mem::PAGE_READWRITE,
        )
    };
    if at.is_null() {
        return false;
    }
    unsafe { at.cast::<u64>().write_volatile(MARK) };
    let mut seen = 0u64;
    let kept = um.show_card(um.anchor, K64, at as usize)
        && unsafe { crate::safecopy::copy((&raw mut seen).cast(), at.cast(), 8) }
        && seen == MARK;
    um.hide(at as usize, K64);
    unsafe { mem::VirtualFree(at, 0, mem::MEM_RELEASE) };
    if kept {
        tracing::info!(
            "lazy pages: a mapping of the title's is a line in a table; its address is mapped when the title touches it"
        );
    } else {
        tracing::warn!(
            "lazy pages: off, the driver maps title addresses for the processor whatever it is asked"
        );
    }
    kept
}

pub(super) fn probe_card(um: &Um) -> bool {
    const MARK: u64 = 0x6c61_7a79_6361_7264;
    let at = unsafe {
        mem::VirtualAlloc(
            std::ptr::null(),
            K64,
            mem::MEM_RESERVE | mem::MEM_COMMIT,
            mem::PAGE_READWRITE,
        )
    };
    if at.is_null() {
        return false;
    }
    unsafe { at.cast::<u64>().write_volatile(MARK) };
    let mut seen = 0u64;
    let kept = um.show_as((um.anchor, 0), 0, K64, at as usize, HIDDEN)
        && unsafe { crate::safecopy::copy((&raw mut seen).cast(), at.cast(), 8) }
        && seen == MARK
        && um.reveal(at as usize, K64);
    um.hide(at as usize, K64);
    unsafe { mem::VirtualFree(at, 0, mem::MEM_RELEASE) };
    if kept {
        tracing::info!(
            "lazy pages: the card is shown a mapping of the title's when something it runs reads the memory by address"
        );
    } else {
        tracing::warn!("lazy pages: the driver shows the card every mapping at once; as before");
    }
    kept
}

fn wanted(page: usize) -> bool {
    WANT[page / 64].load(Ordering::Acquire) & 1 << (page % 64) != 0
}

fn reveal(page: usize) {
    let seen = TABLE[page].load(Ordering::Acquire);
    if seen & BUSY == 0 && seen & (BOUND | EAGER | SEEN) != BOUND {
        return;
    }
    let entry = lock(page);
    if entry & (BOUND | EAGER | SEEN) != BOUND {
        unlock(page, entry);
        return;
    }
    let shown = get().is_some_and(|um| um.reveal(page << 16, K64));
    unlock(page, if shown { entry | SEEN } else { entry });
    if shown {
        count(SEEN_LATER, 1);
        count(NOW_SEEN, 1);
    } else if COUNTS[NOT_REVEALED].fetch_add(1, Ordering::Relaxed) < 8 {
        tracing::warn!(
            at = format_args!("{:#x}", page << 16),
            "lazy pages: a page the card is to read could not be shown to it"
        );
    }
}

pub(crate) fn want(at: usize, len: usize, who: Who) {
    asked(at, len);
    want_as(at, len, who);
}

fn want_as(at: usize, len: usize, who: Who) {
    if len == 0 || at >= SPACE.1 {
        return;
    }
    let (first, last) = (at >> 16, (at.saturating_add(len).min(SPACE.1) - 1) >> 16);
    for word in first / 64..=last / 64 {
        let low = if word == first / 64 { first % 64 } else { 0 };
        let high = if word == last / 64 { last % 64 } else { 63 };
        let mask = (u64::MAX << low) & (u64::MAX >> (63 - high));
        if WANT[word].load(Ordering::Relaxed) & mask == mask {
            continue;
        }
        let mut new = mask & !WANT[word].fetch_or(mask, Ordering::AcqRel);
        while new != 0 {
            let page = word * 64 + new.trailing_zeros() as usize;
            FIRST[page].store(who as u8, Ordering::Relaxed);
            reveal(page);
            new &= new - 1;
        }
    }
}

/// How far onward of a root view's address the card is taken to read, in
/// bytes: `VICTORY_ONWARD_MB`, 64 without it (1024 is what it was). With 64
/// the user saw all of a walk and a drive but the text of some signs, which
/// may have been missing before (run `play-20261203-210227`); with 16 more
/// flicker and wrong textures, and no figure better than with 64 (run
/// `play-20261203-211406`). Nine in
/// ten pages shown to the card at once lay in such a stretch, and half of
/// the shown pages of a drive, 1,578 a second, were unmapped again without
/// any reader having named them (run `play-20261203-205207`); each is a
/// `GEM_VA` call. The card reads zeros or what was there before in what
/// lies past the stretch and no one else wants.
fn onward() -> usize {
    static BYTES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *BYTES.get_or_init(|| {
        let mb = std::env::var("VICTORY_ONWARD_MB")
            .ok()
            .and_then(|mb| mb.trim().parse::<usize>().ok())
            .unwrap_or(64)
            .clamp(CELL >> 20, 1024);
        tracing::info!(mb, "lazy pages: the card is taken to read this far onward of a root view's address");
        mb << 20
    })
}

pub(crate) fn want_onward(at: usize, who: Who) {
    if at >= SPACE.1 {
        return;
    }
    asked(at, CELL - at % CELL);
    let (word, bit) = ((at >> 16) / 64, 1u64 << ((at >> 16) % 64));
    if ONWARD[word].load(Ordering::Relaxed) & bit != 0 {
        return;
    }
    let end = (super::reach(at as u64) as usize).min(at.saturating_add(onward()));
    want_as(at, end.saturating_sub(at).max(CELL - at % CELL), who);
    ONWARD[word].fetch_or(bit, Ordering::Release);
}

/// What the program that is handed a root view's address reads from it
/// ([`want_root`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RootReads {
    /// A constant buffer: [`CONSTANTS`] at most.
    Constants,
    /// A buffer view: to the end of the title buffer the address lies in.
    Buffer,
    /// Anything onward: the program follows addresses it loads (the
    /// directory, the card's node test), which no buffer's end bounds.
    Onward,
}

/// The bytes of a constant buffer at most: 4,096 vectors of 16 bytes (as
/// `crate::draw`'s `root_view` takes one).
const CONSTANTS: usize = 64 << 10;
const ROOT_MEMO: usize = 1 << 14;
/// [`want_root`]'s memo of what it wanted already, by address: the address
/// (37 bits), [`ROOTS_CHANGED`] as it was (25 bits), whether it was wanted
/// onward, and a bit no empty entry has.
static ROOTS_WANTED: [AtomicU64; ROOT_MEMO] = [const { AtomicU64::new(0) }; ROOT_MEMO];
/// The bytes wanted for the entry beside it, for [`ASKED`] (two threads at
/// one entry may leave the bytes of the other's address: measuring only).
static ROOT_BYTES: [AtomicUsize; ROOT_MEMO] = [const { AtomicUsize::new(0) }; ROOT_MEMO];
/// How often the title's buffers or reservations changed ([`roots_changed`]).
static ROOTS_CHANGED: AtomicU64 = AtomicU64::new(0);
/// Root views [`want_root`] did not find in its memo (measuring only: each
/// is a look at the title's buffers on a recording thread).
static ROOT_LOOKUPS: AtomicU64 = AtomicU64::new(0);

/// A root view's address goes to a program as it is (a host word,
/// `victory_shader::emit::USER_ROOT_ADDRESS`), and the program reads the
/// mirror from there with no end emitted: the card is shown what the
/// program is taken to read. `left_in_buffer` gives the bytes from the
/// address to the end of its title buffer, if it lies in one; it is asked
/// once for an address until [`roots_changed`]. A constant buffer has no
/// memo: its two pages are two words looked at.
/// shortcut: nothing the program runs holds it to either end. A constant
/// buffer is taken as 64 KiB, the most a program can declare [inference: no
/// program was seen to index past it], and not cut at its buffer's end. A
/// buffer view is taken to end with the innermost title buffer around its
/// address, as the host's own view of it does where the address is not
/// handed on (`crate::draw`, `root_srv_table`), and at the stretch onward
/// at most, as before. What the card reads past either end and no one else
/// wants is zeros or what was there before.
pub(crate) fn want_root(
    at: usize,
    reads: RootReads,
    left_in_buffer: impl FnOnce() -> Option<u64>,
) {
    if at >= SPACE.1 {
        return;
    }
    if reads == RootReads::Constants {
        return want(at, CONSTANTS, Who::RootConstants);
    }
    let key = 1 << 63
        | u64::from(reads == RootReads::Onward) << 62
        | (ROOTS_CHANGED.load(Ordering::Relaxed) & 0x1FF_FFFF) << 37
        | at as u64;
    // (Views lie on 16 bytes.)
    let entry = (at >> 4 ^ at >> 18) % ROOT_MEMO;
    if ROOTS_WANTED[entry].load(Ordering::Relaxed) == key {
        return asked(at, ROOT_BYTES[entry].load(Ordering::Relaxed));
    }
    ROOT_LOOKUPS.fetch_add(1, Ordering::Relaxed);
    let in_buffer = if reads == RootReads::Buffer {
        left_in_buffer()
    } else {
        None
    };
    let bytes = match in_buffer {
        Some(left) => {
            let bytes = (left as usize).min(onward());
            want(at, bytes, Who::RootBuffer);
            bytes
        }
        None => {
            want_onward(at, Who::Root);
            CELL - at % CELL
        }
    };
    ROOT_BYTES[entry].store(bytes, Ordering::Relaxed);
    ROOTS_WANTED[entry].store(key, Ordering::Relaxed);
}

/// The title's buffers or reservations changed: what [`want_root`] found
/// for an address may no longer hold.
pub(crate) fn roots_changed() {
    ROOTS_CHANGED.fetch_add(1, Ordering::Relaxed);
}

fn marked(at: usize) -> bool {
    let cell = at / CELL;
    CELLS[cell / 64].load(Ordering::Relaxed) & 1 << (cell % 64) != 0
}

fn mark(at: usize, len: usize) {
    for cell in at / CELL..(at + len).div_ceil(CELL) {
        let bit = 1 << (cell % 64);
        if CELLS[cell / 64].load(Ordering::Relaxed) & bit == 0 {
            CELLS[cell / 64].fetch_or(bit, Ordering::Release);
        }
    }
    ACTIVE.store(true, Ordering::Release);
}

fn lock(page: usize) -> u64 {
    let mut spins = 0u32;
    loop {
        let entry = TABLE[page].fetch_or(BUSY, Ordering::AcqRel);
        if entry & BUSY == 0 {
            return entry;
        }
        spins += 1;
        if spins < 64 {
            std::hint::spin_loop();
        } else {
            std::thread::yield_now();
        }
    }
}

fn unlock(page: usize, entry: u64) {
    TABLE[page].store(entry & !BUSY, Ordering::Release);
}

/// [`lock`] if nobody holds the page now. The mover and the retirer take
/// this: they hold other locks (the retirer the write watch's guards) that a
/// holder of the page may wait for.
fn try_lock(page: usize) -> Option<u64> {
    let entry = TABLE[page].fetch_or(BUSY, Ordering::AcqRel);
    (entry & BUSY == 0).then_some(entry)
}

fn kind(entry: u64) -> Kind {
    if entry & EAGER != 0 {
        Kind::Plain
    } else if entry & BOUND != 0 {
        if entry & REAL != 0 {
            Kind::Real
        } else {
            Kind::Pending
        }
    } else if entry & HELD != 0 {
        Kind::Hole
    } else {
        Kind::Plain
    }
}

fn index(entry: u64) -> u64 {
    (entry & !MOVING) >> INDEX
}

fn through(entry: u64, at: usize) -> Option<usize> {
    if entry & (BOUND | EAGER) != BOUND {
        return None;
    }
    let window = WINDOWS[(entry >> POOL) as usize & (POOLS - 1)].load(Ordering::Acquire);
    (window != 0).then(|| window + index(entry) as usize * K64 + (at & (K64 - 1)))
}

/// Waits until no move of the page is under way, for that page alone.
fn wait_moving(page: usize) {
    let waited = crate::clock::Instant::now();
    loop {
        let entry = TABLE[page].load(Ordering::Acquire);
        if entry & MOVING == 0 {
            break;
        }
        super::residency::wait_word(&TABLE[page], entry, "a first touch of title memory");
    }
    MOVING_WAIT_LONGEST_US.fetch_max(waited.elapsed().as_micros() as u64, Ordering::Relaxed);
}

fn entry(at: usize) -> u64 {
    if at >= SPACE.1 || !ACTIVE.load(Ordering::Relaxed) {
        return 0;
    }
    TABLE[at >> 16].load(Ordering::Acquire)
}

pub fn state(at: usize) -> Kind {
    kind(entry(at))
}

pub(crate) fn pending(at: usize) -> bool {
    state(at) == Kind::Pending
}

/// For a page never touched by the CPU at this address (pending and not
/// retired), whether the card has already been shown it (`SEEN`); `None` if
/// the CPU touched or retired it, or it is not lazily bound.
pub(super) fn untouched_seen(at: usize) -> Option<bool> {
    let e = entry(at);
    (e & (BOUND | EAGER | REAL | KEPT | ZAPPED) == BOUND).then_some(e & SEEN != 0)
}

pub(crate) fn touches(at: usize, len: usize) -> bool {
    if !ACTIVE.load(Ordering::Relaxed) || at >= SPACE.1 || len == 0 {
        return false;
    }
    let end = at.saturating_add(len).min(SPACE.1);
    (at / CELL..end.div_ceil(CELL))
        .any(|cell| CELLS[cell / 64].load(Ordering::Relaxed) & 1 << (cell % 64) != 0)
}

pub(crate) fn run(at: usize, most: usize) -> (Piece, usize) {
    if most == 0 || at >= SPACE.1 || !ACTIVE.load(Ordering::Relaxed) {
        return (Piece::Plain, most);
    }
    let last = at.saturating_add(most).min(SPACE.1);
    if !marked(at) {
        let mut end = (at / CELL + 1) * CELL;
        while end < last && !marked(end) {
            end += CELL;
        }
        return (
            Piece::Plain,
            if end >= SPACE.1 {
                most
            } else {
                most.min(end - at)
            },
        );
    }
    let first = TABLE[at >> 16].load(Ordering::Acquire);
    let mut end = (at | (K64 - 1)) + 1;
    let next = |end: usize| TABLE[end >> 16].load(Ordering::Acquire);
    let piece = match (kind(first), through(first, at)) {
        (Kind::Pending | Kind::Real, Some(window)) => {
            while end < last && through(next(end), end) == Some(window + (end - at)) {
                end += K64;
            }
            Piece::Through(window)
        }
        (Kind::Hole, _) => {
            while end < last && kind(next(end)) == Kind::Hole {
                end += K64;
            }
            Piece::Hole
        }
        _ => {
            while end < last && marked(end) && {
                let e = next(end);
                kind(e) != Kind::Hole && through(e, end).is_none()
            } {
                end += K64;
            }
            Piece::Plain
        }
    };
    (piece, most.min(end - at))
}

pub fn linear(at: usize, len: usize) -> Option<usize> {
    match run(at, len) {
        (Piece::Through(window), n) if n == len && len != 0 => Some(window),
        _ => None,
    }
}

pub(crate) fn there(at: usize, len: usize) -> Option<bool> {
    if !touches(at, len) {
        return None;
    }
    let mut done = 0;
    while done < len {
        match run(at + done, len - done) {
            (Piece::Through(_), n) => done += n,
            (Piece::Hole, _) => return Some(false),
            (Piece::Plain, _) => return None,
        }
    }
    Some(true)
}

pub(crate) fn contiguous(at: usize, most: usize) -> usize {
    match run(at, most) {
        (Piece::Through(_), n) => n,
        _ => 0,
    }
}

pub(crate) fn touched_ahead(pages: u64) {
    count(AHEAD, pages);
}

pub fn bound(at: usize, len: usize) -> bool {
    there(at, len) == Some(true)
}

pub fn bound_run(at: usize, most: usize) -> usize {
    match run(at, most) {
        (Piece::Through(_), n) => {
            let mut done = n;
            while done < most {
                match run(at + done, most - done) {
                    (Piece::Through(_), n) => done += n,
                    _ => break,
                }
            }
            done
        }
        _ => 0,
    }
}

pub fn put(at: usize, data: &[u8]) -> bool {
    data.is_empty() || unsafe { crate::safecopy::copy(at as *mut u8, data.as_ptr(), data.len()) }
}

pub(crate) fn read_through(n: usize) {
    count(READ, n as u64);
}

pub(crate) fn wrote_through(n: usize) {
    count(WRITTEN, n as u64);
}

pub(crate) fn refused() {
    count(REFUSED, 1);
}

fn aligned(at: usize, len: usize) -> bool {
    (at | len) & (K64 - 1) == 0 && len != 0 && inside(at, len)
}

pub fn reserved(at: usize, len: usize) {
    if !aligned(at, len) {
        return;
    }
    mark(at, len);
    for page in at >> 16..(at + len) >> 16 {
        TABLE[page].fetch_or(HELD, Ordering::AcqRel);
    }
}

pub(super) fn released(at: usize, len: usize) {
    if !ACTIVE.load(Ordering::Relaxed) || !aligned(at, len) || !touches(at, len) {
        return;
    }
    let mut left = 0u64;
    for page in at >> 16..(at + len) >> 16 {
        if TABLE[page].load(Ordering::Acquire) & BOUND != 0 {
            left += 1;
            unbind(page << 16, K64);
        }
        TABLE[page].fetch_and(BUSY, Ordering::AcqRel);
        WANT[page / 64].fetch_and(!(1 << (page % 64)), Ordering::AcqRel);
        ONWARD[page / 64].fetch_and(!(1 << (page % 64)), Ordering::AcqRel);
    }
    roots_changed();
    if left != 0 {
        tracing::warn!(
            at = format_args!("{at:#x}"),
            len,
            pages = left,
            "lazy pages: a reservation freed with pages still mapped in it; they were unmapped"
        );
    }
}

pub fn eager(at: usize, len: usize, set: bool) {
    if !ACTIVE.load(Ordering::Relaxed) || len == 0 || !inside(at, len) || !touches(at, len) {
        return;
    }
    for page in at >> 16..(at + len).div_ceil(K64) {
        let entry = TABLE[page].load(Ordering::Acquire);
        if set && entry & HELD != 0 && entry & EAGER == 0 {
            TABLE[page].fetch_or(EAGER, Ordering::AcqRel);
        } else if !set && entry & EAGER != 0 {
            TABLE[page].fetch_and(!EAGER, Ordering::AcqRel);
        }
    }
}

pub fn bind(id: u32, offset: u64, len: usize, at: usize) -> Option<bool> {
    if !aligned(at, len) || offset as usize & (K64 - 1) != 0 || id as usize >= POOLS {
        return None;
    }
    let first = at >> 16;
    let was: Vec<u64> = (first..first + (len >> 16)).map(lock).collect();
    if was.iter().any(|e| e & EAGER != 0) {
        for (k, &e) in was.iter().enumerate() {
            unlock(first + k, e);
        }
        return None;
    }
    mark(at, len);
    for (k, &e) in was.iter().enumerate() {
        if e & KEPT != 0 {
            unsafe {
                mem::VirtualFree(
                    (at + k * K64) as *mut c_void,
                    K64,
                    mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
                )
            };
        }
    }
    let kind = |k: usize| (was[k] & (BOUND | REAL) == BOUND | REAL, wanted(first + k));
    let mut ok = true;
    let mut k = 0;
    while k < was.len() {
        let (touched, seen) = kind(k);
        let n = (k..was.len())
            .take_while(|&i| kind(i) == (touched, seen))
            .count();
        let (base, from) = (at + k * K64, offset + (k * K64) as u64);
        let protection = if touched { READ_WRITE } else { 0 } | if seen { 0 } else { HIDDEN };
        let shown = super::map(id, from, n * K64, base, protection);
        if shown {
            count(if seen { SEEN_AT_ONCE } else { NOT_SEEN }, n as u64);
            let now = crate::host::now_ms() as u32;
            for page in first + k..first + k + n {
                ASKED[page / 64].fetch_and(!(1 << (page % 64)), Ordering::Relaxed);
                BOUND_AT[page].store(now, Ordering::Relaxed);
                if seen {
                    let who = FIRST[page].load(Ordering::Relaxed) as usize;
                    AT_ONCE_BY[who.min(WHO.len() - 1)].fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        if !shown {
            super::unalias(base, n * K64);
        }
        for i in 0..n {
            let e = was[k + i];
            let page_at = base + i * K64;
            if touched {
                let mut old = 0;
                unsafe {
                    if shown {
                        mem::VirtualProtect(
                            page_at as *const c_void,
                            K64,
                            mem::PAGE_READWRITE,
                            &mut old,
                        );
                    } else {
                        mem::VirtualFree(
                            page_at as *mut c_void,
                            K64,
                            mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
                        );
                    }
                }
            }
            if e & (BOUND | SEEN) == BOUND | SEEN {
                uncount(NOW_SEEN);
            }
            let now = if shown {
                if e & BOUND == 0 {
                    count(NOW_BOUND, 1);
                }
                if seen {
                    count(NOW_SEEN, 1);
                }
                e & (HELD | REAL | MOVING)
                    | BOUND
                    | if seen { SEEN } else { 0 }
                    | (id as u64) << POOL
                    | ((from >> 16) + i as u64) << INDEX
            } else {
                if e & BOUND != 0 {
                    uncount(NOW_BOUND);
                }
                if touched {
                    uncount(NOW_REAL);
                }
                e & HELD
            };
            unlock(first + k + i, now);
        }
        ok &= shown;
        k += n;
    }
    count(BINDS, was.len() as u64);
    Some(ok)
}

pub fn unbind(at: usize, len: usize) -> Option<bool> {
    if !aligned(at, len) {
        return None;
    }
    let first = at >> 16;
    let was: Vec<u64> = (first..first + (len >> 16)).map(lock).collect();
    if !was.iter().any(|e| e & BOUND != 0) {
        for (k, &e) in was.iter().enumerate() {
            unlock(first + k, e);
        }
        return None;
    }
    let mut ok = super::unalias(at, len);
    for (k, &e) in was.iter().enumerate() {
        if e & BOUND != 0 {
            uncount(NOW_BOUND);
            count(UNBINDS, 1);
        }
        if e & (BOUND | SEEN) == BOUND | SEEN {
            uncount(NOW_SEEN);
            let page = first + k;
            let how = if ASKED[page / 64].load(Ordering::Relaxed) & 1 << (page % 64) != 0 {
                0
            } else if e & (REAL | KEPT) != 0 {
                1
            } else {
                2
            };
            UNMAPPED[how].fetch_add(1, Ordering::Relaxed);
            let age = (crate::host::now_ms() as u32).wrapping_sub(BOUND_AT[page].load(Ordering::Relaxed));
            let band = if age < 15 { 3 } else if age < 1000 { 4 } else { 5 };
            UNMAPPED[band].fetch_add(1, Ordering::Relaxed);
        }
        if e & (BOUND | REAL) == BOUND | REAL {
            uncount(NOW_REAL);
        }
        if e & BOUND != 0 && e & (REAL | KEPT) != 0 {
            ok &= unsafe {
                mem::VirtualFree(
                    (at + k * K64) as *mut c_void,
                    K64,
                    mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
                )
            } != 0;
        }
        unlock(first + k, e & (HELD | EAGER | MOVING));
    }
    Some(ok)
}

fn reserve(base: usize) -> bool {
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let commit = || unsafe {
        mem::VirtualAlloc2(
            GetCurrentProcess(),
            base as *const c_void,
            K64,
            mem::MEM_RESERVE | mem::MEM_COMMIT | mem::MEM_REPLACE_PLACEHOLDER,
            mem::PAGE_NOACCESS,
            std::ptr::null_mut(),
            0,
        ) as usize
            == base
    };
    commit() || {
        unsafe {
            mem::VirtualFree(
                base as *mut c_void,
                K64,
                mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
            )
        };
        commit()
    }
}

/// Since the last line: pages made ([`make`]), nanoseconds waiting for the
/// memory's lock (`Um::state`, which the residency holds across a batch's
/// call of the driver) and the longest such wait, nanoseconds in the
/// driver's mapping call and the longest.
static MAKE_TIMES: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// [`MAKE_TIMES`], taken.
pub(crate) fn make_times() -> [u64; 5] {
    std::array::from_fn(|i| MAKE_TIMES[i].swap(0, Ordering::Relaxed))
}

fn make(entry: u64, base: usize) -> bool {
    let Some(um) = get() else {
        return false;
    };
    let id = (entry >> POOL) as usize & (POOLS - 1);
    let began = crate::clock::Instant::now();
    let state = um.state();
    let waited = began.elapsed().as_nanos() as u64;
    MAKE_TIMES[0].fetch_add(1, Ordering::Relaxed);
    MAKE_TIMES[1].fetch_add(waited, Ordering::Relaxed);
    MAKE_TIMES[2].fetch_max(waited, Ordering::Relaxed);
    let memory = state
        .pools
        .get(id)
        .and_then(|pool| pool.as_ref())
        .map(|pool| (pool.memory, if pool.paged { pool.window } else { 0 }));
    drop(state);
    let Some(memory) = memory else {
        return false;
    };
    if !reserve(base) {
        return false;
    }
    let protection = READ_WRITE | if entry & SEEN == 0 { HIDDEN } else { 0 };
    let began = crate::clock::Instant::now();
    let shown = um.show_as(memory, index(entry) * K64 as u64, K64, base, protection);
    let took = began.elapsed().as_nanos() as u64;
    MAKE_TIMES[3].fetch_add(took, Ordering::Relaxed);
    MAKE_TIMES[4].fetch_max(took, Ordering::Relaxed);
    if !shown {
        unsafe {
            mem::VirtualFree(
                base as *mut c_void,
                K64,
                mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
            )
        };
        return false;
    }
    let mut old = 0;
    unsafe { mem::VirtualProtect(base as *const c_void, K64, mem::PAGE_READWRITE, &mut old) };
    true
}

/// Marks the view of a pool page at title address `at` for a move of the
/// page: whether it is lazily bound and kept off the CPU (never touched, or
/// retired). A first touch then waits until [`moving_end`]. A retired view
/// loses its mapping here, which shows the frame the page leaves: the frame
/// is given back after the move, and nothing of the title's may still reach
/// it; the view is made again at its next touch (`ZAPPED`), on the page's
/// frame of then.
pub(super) fn moving_begin(at: usize) -> bool {
    if at >= SPACE.1 || !ACTIVE.load(Ordering::Relaxed) {
        return false;
    }
    let page = at >> 16;
    let Some(entry) = try_lock(page) else {
        return false;
    };
    if entry & (BOUND | EAGER | REAL) != BOUND {
        unlock(page, entry);
        return false;
    }
    if entry & KEPT != 0
        && unsafe {
            mem::VirtualFree(
                (page << 16) as *mut c_void,
                K64,
                mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER,
            )
        } == 0
    {
        unlock(page, entry);
        return false;
    }
    let entry = if entry & KEPT != 0 {
        (entry & !KEPT) | ZAPPED
    } else {
        entry
    };
    unlock(page, entry | MOVING);
    true
}

/// Whether the view at `at` is marked for a move ([`moving_begin`]).
pub(super) fn is_moving(at: usize) -> bool {
    entry(at) & MOVING != 0
}

/// Ends the move of the view at `at`, and wakes what waits for it.
pub(super) fn moving_end(at: usize) {
    use windows_sys::Win32::System::Threading::WakeByAddressAll;
    if at >= SPACE.1 {
        return;
    }
    let page = at >> 16;
    let entry = lock(page);
    unlock(page, entry & !MOVING);
    // SAFETY: the address of a static.
    unsafe { WakeByAddressAll(TABLE[page].as_ptr().cast()) };
}

/// Since the last frame line, the longest the CPU waited for the move of a
/// page it touched ([`moving_begin`]), in microseconds.
pub(crate) static MOVING_WAIT_LONGEST_US: AtomicU64 = AtomicU64::new(0);

pub(crate) fn materialize(at: usize) -> bool {
    if at >= SPACE.1 || !ACTIVE.load(Ordering::Relaxed) {
        return false;
    }
    let page = at >> 16;
    let entry = loop {
        let entry = lock(page);
        if entry & (BOUND | EAGER) != BOUND {
            unlock(page, entry);
            return false;
        }
        if entry & REAL != 0 {
            unlock(page, entry);
            return true;
        }
        if entry & MOVING == 0 {
            break entry;
        }
        unlock(page, entry);
        wait_moving(page);
    };
    super::residency::reaching(at);
    // A retired view gets its access back; one whose mapping a move took
    // ([`moving_begin`]) is made again, as one never touched.
    let made = if entry & KEPT != 0 {
        let mut old = 0;
        unsafe {
            mem::VirtualProtect((page << 16) as *const c_void, K64, mem::PAGE_READWRITE, &mut old)
                != 0
        }
    } else {
        make(entry, page << 16)
    };
    unlock(
        page,
        if made {
            (entry | REAL) & !(KEPT | ZAPPED)
        } else {
            entry
        },
    );
    if made {
        count(NOW_REAL, 1);
        super::residency::touched(at);
    } else if COUNTS[NOT_MADE].fetch_add(1, Ordering::Relaxed) < 8 {
        tracing::warn!(
            at = format_args!("{at:#x}"),
            error = %std::io::Error::last_os_error(),
            "lazy pages: a page the title touched could not be mapped at its address"
        );
    }
    made
}

pub(crate) fn retire(at: usize) -> bool {
    if at >= SPACE.1 || !ACTIVE.load(Ordering::Relaxed) {
        return false;
    }
    let page = at >> 16;
    let Some(entry) = try_lock(page) else {
        return false;
    };
    if entry & (BOUND | REAL | EAGER) != BOUND | REAL {
        unlock(page, entry);
        return false;
    }
    TABLE[page].store((entry & !REAL) | KEPT | BUSY, Ordering::Release);
    let mut old = 0;
    let kept = unsafe {
        mem::VirtualProtect((page << 16) as *const c_void, K64, mem::PAGE_NOACCESS, &mut old)
    } != 0;
    unlock(page, if kept { (entry & !REAL) | KEPT } else { entry });
    if kept {
        uncount(NOW_REAL);
        count(RETIRED, 1);
    }
    kept
}

pub(crate) fn each_pending(at: usize, len: usize, mut f: impl FnMut(usize)) {
    if !ACTIVE.load(Ordering::Relaxed) || at >= SPACE.1 || len == 0 {
        return;
    }
    let end = at.saturating_add(len).min(SPACE.1);
    let mut page = at & !(K64 - 1);
    while page < end {
        if !marked(page) {
            page = (page / CELL + 1) * CELL;
            continue;
        }
        if kind(TABLE[page >> 16].load(Ordering::Acquire)) == Kind::Pending {
            f(page);
        }
        page += K64;
    }
}

pub(crate) fn for_kernel(n: u64) {
    count(FOR_KERNEL, n);
}

fn image() -> (usize, usize) {
    static RANGE: OnceLock<(usize, usize)> = OnceLock::new();
    *RANGE.get_or_init(|| {
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
        if base == 0 {
            return (0, 0);
        }
        let size = unsafe {
            let header = base + ((base + 0x3c) as *const u32).read_unaligned() as usize;
            ((header + 0x50) as *const u32).read_unaligned() as usize
        };
        (base, base + size)
    })
}

pub(crate) fn touched(rip: usize) {
    let (base, end) = image();
    let ours = (base..end).contains(&rip);
    count(if ours { BY_US } else { BY_TITLE }, 1);
    if rip == 0 {
        return;
    }
    let key = if ours { rip - base } else { rip | 1 << 63 };
    for probe in 0..SITES {
        let slot = ((key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 58) + probe) % SITES;
        let held = SITE[slot]
            .compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire)
            .unwrap_or_else(|held| held);
        if held == 0 || held == key {
            SITE_HITS[slot].fetch_add(1, Ordering::Relaxed);
            return;
        }
    }
}

pub(super) fn pool_opened(id: usize, window: usize, bytes: u64) {
    if id < POOLS {
        SIZES[id].store(bytes, Ordering::Release);
        WINDOWS[id].store(window, Ordering::Release);
    }
}

pub(super) struct Closed(#[allow(dead_code)] Option<std::sync::RwLockWriteGuard<'static, ()>>);

pub(super) fn pool_closing(id: usize) -> Closed {
    if id >= POOLS {
        return Closed(None);
    }
    WINDOWS[id].store(0, Ordering::Release);
    SIZES[id].store(0, Ordering::Release);
    if WARMED[id].swap(0, Ordering::AcqRel) == 0 {
        return Closed(None);
    }
    Closed(Some(WARMING.write().unwrap_or_else(|e| e.into_inner())))
}

pub fn warm_pool(id: u32) {
    const STEP: usize = 256;
    static TURN: AtomicU64 = AtomicU64::new(1);
    let id = id as usize;
    if id >= POOLS {
        return;
    }
    let (window, bytes) = (
        WINDOWS[id].load(Ordering::Acquire),
        SIZES[id].load(Ordering::Acquire) as usize,
    );
    if window == 0 || bytes == 0 {
        return;
    }
    let turn = TURN.fetch_add(1, Ordering::Relaxed);
    WARMED[id].store(turn, Ordering::Release);
    let spawned = std::thread::Builder::new()
        .name("pool warm".into())
        .spawn(move || {
            use windows_sys::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
            };
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
            let started = crate::clock::Instant::now();
            let mut at = 0;
            while at < bytes {
                let warming = WARMING.read().unwrap_or_else(|e| e.into_inner());
                if WARMED[id].load(Ordering::Acquire) != turn {
                    return;
                }
                let end = (at + STEP * K64).min(bytes);
                while at < end {
                    unsafe { ((window + at) as *const u8).read_volatile() };
                    at += K64;
                }
                drop(warming);
            }
            count(WARM, (bytes >> 20) as u64);
            tracing::info!(
                id,
                mb = bytes >> 20,
                ms = started.elapsed().as_millis() as u64,
                "lazy pages: a pool's window touched whole, ahead of its first use"
            );
        });
    if spawned.is_err() {
        WARMED[id].store(0, Ordering::Release);
    }
}

pub(super) fn line() -> Option<String> {
    use std::fmt::Write;
    if !ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    let n: Vec<u64> = COUNTS.iter().map(|c| c.load(Ordering::Relaxed)).collect();
    let mut sites: Vec<(u64, usize)> = SITE
        .iter()
        .zip(&SITE_HITS)
        .map(|(site, hits)| (hits.load(Ordering::Relaxed), site.load(Ordering::Relaxed)))
        .filter(|&(hits, site)| hits != 0 && site != 0)
        .collect();
    sites.sort_unstable_by(|a, b| b.cmp(a));
    let mut from = String::new();
    for (hits, site) in sites.into_iter().take(12) {
        if site >> 63 != 0 {
            let _ = write!(from, " title {:#x}={hits}", site & !(1 << 63));
        } else {
            let _ = write!(from, " exe+{site:#x}={hits}");
        }
    }
    let u: Vec<u64> = UNMAPPED.iter().map(|c| c.load(Ordering::Relaxed)).collect();
    let mut by = String::new();
    for (who, pages) in WHO.iter().zip(&AT_ONCE_BY) {
        let pages = pages.load(Ordering::Relaxed);
        if pages != 0 {
            let _ = write!(by, " {who}={pages}");
        }
    }
    let card = format!(
        "; {} of the mapped shown to the card, since the start {} at once, {} not, {} of those when first read; of the shown ones unmapped since the start {} were asked for while mapped, {} only touched by the processor, {} neither, and {} were mapped under 15 ms, {} under a second, {} longer; shown at once by who first wanted the address:{by}; {} root views looked up since the start, the title's buffers taken to be changed {} times",
        n[NOW_SEEN], n[SEEN_AT_ONCE], n[NOT_SEEN], n[SEEN_LATER], u[0], u[1], u[2], u[3], u[4], u[5],
        ROOT_LOOKUPS.load(Ordering::Relaxed),
        ROOTS_CHANGED.load(Ordering::Relaxed)
    );
    Some(format!(
        "lazy pages: {} mapped in the table, {} of them at the title's address{card}; since the start {} mappings and {} unmappings, {} pages touched by the title, {} by us, {} beside those, {} for the kernel ({} failed); {} MiB read and {} MiB written through pool windows, {} copies stopped at an unmapped page; {} MiB of windows touched ahead; touched from:{from}",
        n[NOW_BOUND],
        n[NOW_REAL],
        n[BINDS],
        n[UNBINDS],
        n[BY_TITLE],
        n[BY_US],
        n[AHEAD],
        n[FOR_KERNEL],
        n[NOT_MADE],
        n[READ] >> 20,
        n[WRITTEN] >> 20,
        n[REFUSED],
        n[WARM]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: usize = 1 << 20;

    /// Addresses of a test's own, 4 GiB apart (the stretch onward is 1 GiB
    /// at most), that nothing else wants.
    fn region(n: usize) -> usize {
        (64 << 30) + (n << 32)
    }

    #[test]
    fn a_root_constant_buffer_wants_64_kib() {
        let at = region(0) + 0x8000;
        want_root(at, RootReads::Constants, || None);
        assert!(wanted(at >> 16));
        // 64 KiB from the middle of a page end in the next one.
        assert!(wanted((at >> 16) + 1));
        assert!(!wanted((at >> 16) + 2));
    }

    #[test]
    fn a_root_buffer_wants_to_its_buffers_end() {
        let at = region(1) + MB;
        want_root(at, RootReads::Buffer, || Some(MB as u64));
        assert!(wanted(at >> 16));
        assert!(wanted((at + MB - 1) >> 16));
        assert!(!wanted((at + MB) >> 16));
    }

    #[test]
    fn a_root_buffer_longer_than_the_stretch_onward_wants_the_stretch() {
        let at = region(2);
        want_root(at, RootReads::Buffer, || Some(1 << 30));
        assert!(wanted((at + onward() - 1) >> 16));
        assert!(!wanted((at + onward()) >> 16));
    }

    #[test]
    fn root_buffers_in_one_page_each_get_their_own_end() {
        let at = region(3);
        want_root(at + 0x100, RootReads::Buffer, || Some(0x1000));
        assert!(!wanted((at >> 16) + 1));
        want_root(at + 0x2000, RootReads::Buffer, || Some(2 * MB as u64));
        assert!(wanted((at + 0x2000 + 2 * MB - 1) >> 16));
    }

    // (Alone on its thread, as the suite is run: another test's buffer
    // between the two asks would have the second one look up again.)
    #[test]
    fn a_root_buffer_is_looked_up_again_when_the_buffers_changed() {
        let at = region(4);
        want_root(at, RootReads::Buffer, || Some(0x1000));
        want_root(at, RootReads::Buffer, || panic!("looked up twice"));
        roots_changed();
        want_root(at, RootReads::Buffer, || Some(2 * MB as u64));
        assert!(wanted((at + 2 * MB - 1) >> 16));
    }

    #[test]
    fn a_root_outside_buffers_or_followed_wants_onward() {
        // Without a reservation the stretch is the rest of the 4 MiB cell.
        let at = region(5) + MB;
        want_root(at, RootReads::Buffer, || None);
        assert!(wanted((at + 3 * MB - 1) >> 16));
        let at = region(6) + MB;
        want_root(at, RootReads::Onward, || Some(0x1000));
        assert!(wanted((at + 3 * MB - 1) >> 16));
    }
}
