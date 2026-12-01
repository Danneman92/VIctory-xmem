//! Diagnostics: how long the card works on each compute dispatch, by its own
//! timestamps (`VICTORY_RT_STAMPS=1`, diagnostics builds; for the ray-tracing port
//! (`crate::port_rt`)). A timestamp goes in front of and behind every
//! dispatch the title records (direct and indirect), and the pair is read
//! back some frames later. The sums are kept by pipeline and by kind: a stage
//! of the ray-tracing structure builder, a program that walks the structures
//! (it reads title memory by address), and the others.
//!
//! What a pair measures: from the moment the work ahead of the first stamp
//! was done to the moment the dispatch's was. Work of other queues that runs
//! at the same time is in it; a dispatch that overlaps the one ahead of it is
//! counted from the end of that one. Sums of many dispatches are the card's
//! time on them to within that.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

use super::Host;

/// Pairs of stamps in the ring: they are read long before they come round.
const PAIRS: usize = 1 << 17;

/// What kind of dispatch a pair is of.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Kind {
    /// A stage of the structure builder.
    Builder,
    /// A program that reads title memory by address (walks the structures).
    Walks,
    /// Any other compute dispatch.
    Other,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Builder => "the structure builder",
            Kind::Walks => "programs that walk the structures",
            Kind::Other => "other dispatches",
        }
    }
}

struct Ring {
    heap: ID3D12QueryHeap,
    back: ID3D12Resource,
    /// The mapping of `back`: two tick counts a pair.
    data: usize,
    ticks_per_ms: f64,
}

// SAFETY: free-threaded objects, and a mapping read and cleared behind a lock.
unsafe impl Send for Ring {}
// SAFETY: as above.
unsafe impl Sync for Ring {}

static RING: std::sync::OnceLock<Option<Ring>> = std::sync::OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(0);

/// A pair of stamps asked for and not read yet.
struct Pending {
    pair: usize,
    kind: Kind,
    /// The pipeline (its state object's address) and its name.
    pso: usize,
    frame: u64,
    weight: u64,
    /// The thread groups asked for, 0 if the card reads them from a record.
    groups: u64,
}

/// What the stamps of one pipeline's dispatches add up to.
struct Per {
    kind: Kind,
    dispatches: u64,
    ticks: u64,
    /// The shortest single dispatch, in ticks.
    least: u64,
    /// Dispatches whose groups are known, and those groups.
    counted: u64,
    groups: u64,
}

#[derive(Default)]
struct Sums {
    pending: Vec<Pending>,
    names: HashMap<usize, String>,
    /// By kind: dispatches, ticks.
    kinds: HashMap<Kind, (u64, u64)>,
    /// By pipeline.
    pipelines: HashMap<usize, Per>,
    /// Pairs never written (their list did not run).
    lost: u64,
}

static SUMS: Mutex<Option<Sums>> = Mutex::new(None);

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RT_STAMPS").is_some_and(|v| v == "1"))
}

fn ring() -> Option<&'static Ring> {
    RING.get_or_init(|| {
        let host = super::host()?;
        host.make_rt_ring()
            .inspect_err(|e| tracing::warn!(error = %e, "no stamps around dispatches"))
            .ok()
    })
    .as_ref()
}

impl Host {
    fn make_rt_ring(&self) -> windows::core::Result<Ring> {
        // SAFETY: plain object creation; the mapping holds `PAIRS` pairs.
        unsafe {
            let mut heap: Option<ID3D12QueryHeap> = None;
            self.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: 2 * PAIRS as u32,
                    NodeMask: 0,
                },
                &mut heap,
            )?;
            let heap = heap.ok_or_else(windows::core::Error::empty)?;
            let back = self
                .read_back_buffer(16 * PAIRS as u64)
                .ok_or_else(windows::core::Error::empty)?;
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data))?;
            std::ptr::write_bytes(data.cast::<u8>(), 0, 16 * PAIRS);
            Ok(Ring {
                heap,
                back,
                data: data as usize,
                ticks_per_ms: self.queue.GetTimestampFrequency()? as f64 / 1000.0,
            })
        }
    }
}

/// The first stamp of a dispatch about to be recorded into `list`; the pair's
/// place, for [`after`].
pub(crate) fn before(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    if !on() {
        return None;
    }
    start(list)
}

fn start(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    let ring = ring()?;
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    Some(pair)
}

pub(crate) struct Scope<'a>(
    Option<(&'a ID3D12GraphicsCommandList, usize, &'static str, u64)>,
    #[allow(dead_code)] Option<super::tiles::Scope>,
);

impl Drop for Scope<'_> {
    fn drop(&mut self) {
        if let Some((list, pair, label, weight)) = self.0 {
            after_weighted(
                list,
                Some(pair),
                Kind::Other,
                label.as_ptr() as usize,
                label,
                weight,
                0,
            );
        }
    }
}

pub(crate) fn port<'a>(
    get: impl FnOnce() -> &'a ID3D12GraphicsCommandList,
    label: &'static str,
) -> Option<Scope<'a>> {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let timed =
        *ON.get_or_init(|| std::env::var_os("VICTORY_PORT_TIMES").is_some_and(|v| v == "1"));
    if !timed && !super::tiles::open() {
        return None;
    }
    let list = get();
    let tile = super::tiles::scope(list, label);
    let pair = if timed { start(list) } else { None };
    (pair.is_some() || tile.is_some())
        .then(|| Scope(pair.map(|pair| (list, pair, label, 1)), tile))
}

pub(crate) fn sample<'a>(
    get: impl FnOnce() -> &'a ID3D12GraphicsCommandList,
    label: &'static str,
) -> Option<Scope<'a>> {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static SEQ: AtomicU64 = AtomicU64::new(0);
    if !*ON.get_or_init(|| std::env::var_os("VICTORY_PASS_SAMPLE").is_some_and(|v| v == "1")) {
        return None;
    }
    let mut x = SEQ.fetch_add(1, Relaxed);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    if x >> 59 != 0 {
        return None;
    }
    let list = get();
    start(list).map(|pair| Scope(Some((list, pair, label, 32)), None))
}

/// The second stamp of the dispatch just recorded, and its pair read back.
/// `groups`: the thread groups it asked for, 0 if the card reads them from a
/// record.
pub(crate) fn after(
    list: &ID3D12GraphicsCommandList,
    pair: Option<usize>,
    kind: Kind,
    pso: usize,
    name: &str,
    groups: u64,
) {
    after_weighted(list, pair, kind, pso, name, 1, groups);
}

fn after_weighted(
    list: &ID3D12GraphicsCommandList,
    pair: Option<usize>,
    kind: Kind,
    pso: usize,
    name: &str,
    weight: u64,
    groups: u64,
) {
    let (Some(pair), Some(ring)) = (pair, RING.get().and_then(Option::as_ref)) else {
        return;
    };
    // SAFETY: an open list; queries and destination inside heap and buffer
    // (a read-back buffer is always a copy's destination).
    unsafe {
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32 + 1);
        list.ResolveQueryData(
            &ring.heap,
            D3D12_QUERY_TYPE_TIMESTAMP,
            2 * pair as u32,
            2,
            &ring.back,
            16 * pair as u64,
        );
    }
    let mut sums = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    let sums = sums.get_or_insert_with(Default::default);
    if !sums.names.contains_key(&pso) {
        sums.names.insert(pso, name.to_owned());
    }
    sums.pending.push(Pending {
        pair,
        weight,
        groups,
        kind,
        pso,
        frame: crate::frame::current(),
    });
    if sums.pending.len() % 4096 == 0 {
        read(ring, sums, crate::frame::current());
    }
}

/// Reads the pairs of frames that have run.
fn read(ring: &Ring, sums: &mut Sums, now: u64) {
    let pending = std::mem::take(&mut sums.pending);
    for p in pending {
        if p.frame + 3 > now {
            sums.pending.push(p);
            continue;
        }
        // SAFETY: inside the mapping; the card writes whole words.
        let (start, end) = unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            (at.read_volatile(), at.add(1).read_volatile())
        };
        if start == 0 || end == 0 {
            if p.frame + 30 > now {
                sums.pending.push(p);
            } else {
                sums.lost += 1;
            }
            continue;
        }
        // SAFETY: as above.
        unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            at.write_volatile(0);
            at.add(1).write_volatile(0);
        }
        let took = end.saturating_sub(start).saturating_mul(p.weight);
        let k = sums.kinds.entry(p.kind).or_default();
        *k = (k.0 + p.weight, k.1 + took);
        let e = sums.pipelines.entry(p.pso).or_insert(Per {
            kind: p.kind,
            dispatches: 0,
            ticks: 0,
            least: u64::MAX,
            counted: 0,
            groups: 0,
        });
        e.dispatches += p.weight;
        e.ticks += took;
        if p.weight == 1 {
            e.least = e.least.min(took);
        }
        if p.groups > 0 {
            e.counted += 1;
            e.groups += p.groups;
        }
    }
}

/// For the frame-rate line: the sums since the last one, per frame.
pub(crate) fn line(frames: f64) {
    let Some(ring) = RING.get().and_then(Option::as_ref) else {
        return;
    };
    let mut guard = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(sums) = guard.as_mut() else {
        return;
    };
    read(ring, sums, crate::frame::current());
    let ms = |ticks: u64| ticks as f64 / ring.ticks_per_ms / frames;
    let mut kinds: Vec<String> = [Kind::Builder, Kind::Walks, Kind::Other]
        .iter()
        .map(|k| {
            let (n, t) = sums.kinds.get(k).copied().unwrap_or_default();
            format!("{} {:.1} ms in {:.0}", k.name(), ms(t), n as f64 / frames)
        })
        .collect();
    kinds.push(format!(
        "{:.1} pairs not written",
        sums.lost as f64 / frames
    ));
    tracing::info!(
        "renderer port RT: the card's time on dispatches per frame, by their own stamps (VICTORY_RT_STAMPS=1): {}",
        kinds.join(", ")
    );
    let mut top: Vec<(usize, Per)> = sums.pipelines.drain().collect();
    top.sort_unstable_by_key(|(_, per)| std::cmp::Reverse(per.ticks));
    for (pso, per) in top.iter().take(12) {
        let name = sums.names.get(pso).map_or("?", String::as_str);
        tracing::info!(
            "renderer port RT: dispatches by their own stamps per frame: {:.2} ms in {:.1} ({}) {name}",
            ms(per.ticks),
            per.dispatches as f64 / frames,
            per.kind.name()
        );
    }
    // Every pipeline whose dispatches were each stamped (not the sampled
    // kinds of work, which have no shortest one), by time.
    let us = |ticks: u64| ticks as f64 * 1000.0 / ring.ticks_per_ms;
    let all: Vec<String> = top
        .iter()
        .filter(|(_, per)| per.least != u64::MAX && per.dispatches > 0)
        .take(96)
        .map(|(pso, per)| {
            let name = sums.names.get(pso).map_or("?", String::as_str);
            let name = name.trim_start_matches("[compute ").trim_end_matches(']');
            let groups = if per.counted > 0 {
                format!("{:.0}", per.groups as f64 / per.counted as f64)
            } else {
                "-".to_owned()
            };
            format!(
                "{name} {:.2}/{:.1}/{:.1}/{:.1}/{groups}",
                ms(per.ticks),
                per.dispatches as f64 / frames,
                us(per.ticks) / per.dispatches as f64,
                us(per.least)
            )
        })
        .collect();
    if !all.is_empty() {
        tracing::info!(
            "renderer port RT: every stamped pipeline by time, {} of them, as ms a frame/dispatches a frame/microseconds each/the shortest one's microseconds/thread groups each where the title gives them directly: {}",
            all.len(),
            all.join("; ")
        );
    }
    sums.kinds.clear();
    sums.lost = 0;
}
