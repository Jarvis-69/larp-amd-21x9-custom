//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var)
            .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// Opt-in (`LARP_HEAP_COALESCE=1`): defaults to OFF because moving fed-heap
/// staging copies and arena allocations onto the single submit thread regresses
/// submission prep time and frame pacing without reducing copy-queue fence waits.
#[inline]
pub(crate) fn opt_heap_coalesce() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("LARP_HEAP_COALESCE")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        tracing::info!(on, "perf: fed graphics heap mirror coalescing & overlap elimination (LARP_HEAP_COALESCE)");
        on
    })
}

/// The fed graphics heap is written by the CPU straight into the card's
/// memory, through a `D3D12_HEAP_TYPE_GPU_UPLOAD` heap the CPU maps
/// (`LARP_FED_GPU_UPLOAD=0` turns it off). Off where the device has no such
/// heaps (no resizable BAR), where the feed stages through upload arenas and
/// the copy queue as before.
///
/// The feed queues thousands of small `CopyBufferRegion`s a frame through the
/// staging arenas, and every host submission's graphics queue then waits on
/// the copy queue's fence for them: 0.85 ms a frame on a smooth 5 s window and
/// 2.1 ms on a choppy one, up to 124 ms, with the card standing idle. Writing
/// the bytes where they are read removes the copies, the arenas, and the
/// cross-queue wait whole.
#[inline]
pub(crate) fn fed_gpu_upload() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FED_GPU_UPLOAD", "the fed graphics heap written by the CPU in the card's memory")
}

/// Streamed geometry's pieces are committed whole rather than mapped tile by
/// tile (`LARP_GEOMETRY_WHOLE=0` turns it off). Only where the card has
/// [`GEOMETRY_WHOLE_VRAM`] or more: the buffers are 256 MiB each and a drive
/// holds four.
///
/// A mapping is an operation on the graphics queue that the copy queue then
/// waits for (`Host::copies_behind_tiles`), so a piece taken or given back
/// stalls both queues: the profile showed 62.6 ms and 123.8 ms stretches of
/// "a submission sent and not begun, behind a wait for the copy queue" beside
/// "mip handles' copies" and "a submission not yet sent", at the moments the
/// title streams a new part of the map in.
#[inline]
pub(crate) fn geometry_whole() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_GEOMETRY_WHOLE", "streamed geometry's pieces committed whole, not mapped tile by tile")
}

/// The card memory, in bytes, from which [`geometry_whole`] is worth it:
/// 14 GiB (larpcity#5499). A 16 GB card reports a few dozen MiB less than
/// 16 GiB (an RX 6900 XT 16,337 MiB), which `16 << 30` left on mapped
/// tiles; 8 to 12 GB cards stay there.
pub(crate) const GEOMETRY_WHOLE_VRAM: u64 = 14 << 30;

/// Whether a card of `dedicated` bytes of its own memory has the room for
/// [`geometry_whole`].
#[inline]
pub(crate) fn geometry_whole_fits(dedicated: u64) -> bool {
    dedicated >= GEOMETRY_WHOLE_VRAM
}

/// Textures the title reads with shaders keep its SHADER_RESOURCE layout on
/// the host, so the card keeps them compressed (DCC, HTILE); the layer's
/// few copies of such a texture bracket it to COPY_SOURCE and back
/// (larpcity#5502). `LARP_KEEP_SHADER_RESOURCE=0`: GENERIC_READ with
/// COPY_SOURCE access, as before.
#[inline]
pub(crate) fn keep_shader_resource() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_KEEP_SHADER_RESOURCE",
        "textures shaders read keep their layout and compression (larpcity#5502)",
    )
}

/// The twins of depth textures the title also writes as unordered access
/// are made with enhanced barriers, and the title's barriers on them become
/// barriers on the twins alone instead of global ones (larpcity#5501).
/// `LARP_SCOPED_TWIN_BARRIERS=0`: legacy twins and global barriers, as
/// before.
#[inline]
pub(crate) fn scoped_twin_barriers() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_SCOPED_TWIN_BARRIERS",
        "depth twins ordered by their own barriers, not global ones (larpcity#5501)",
    )
}

/// Bottom-level ray tracing structures that are never updated (static and
/// rehydrated world geometry) are built with PREFER_FAST_TRACE in place of
/// the title's flags (larpcity#5498): rays cross them faster, the same
/// geometry is hit. `LARP_RT_FAST_TRACE=0`: the title's flags, as before.
#[inline]
pub(crate) fn rt_fast_trace() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_FAST_TRACE",
        "static bottom-level ray tracing structures built for fast tracing (larpcity#5498)",
    )
}

/// The title's distant-window emissive cull (`a1f6cdf8874960a9`) is followed
/// by a global barrier, so the window list and draw arguments it writes are
/// visible to later work on its queue (larpcity#5243, against the windows of
/// closed interiors flickering at night, larpcity#3622).
/// `LARP_WINDOW_CULL_ORDER=0`: no barrier, as before.
#[inline]
pub(crate) fn window_cull_order() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_WINDOW_CULL_ORDER",
        "the distant-window emissive cull's writes ordered before later work (larpcity#5243)",
    )
}

#[inline]
pub(crate) fn opt_skip_untouched_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_SKIP_UNTOUCHED_LISTS",
        "skip submitting untouched title command lists",
    )
}
