//! Freestanding runtime the `wasm32-unknown-unknown` verification target needs.
//!
//! `base-common-precompiles` builds `no_std` (its `std` feature pulls in `getrandom`, which has no
//! `wasm32-unknown-unknown` backend) but still uses `alloc`: every revert ABI-encodes into `Bytes`
//! and every event encodes a `LogData`. So the harness supplies an allocator and a panic handler.
//!
//! On the host — where the `rt` feature runs the rules as ordinary tests — `std` provides both and
//! everything in this module compiles out.

use core::{
    alloc::{GlobalAlloc, Layout},
    cell::UnsafeCell,
};

use cvlr_asserts::cvlr_assume;

/// Size of the static arena, in bytes.
///
/// A single rule allocates a handful of short-lived `Vec`s (one `LogData`, at most one ABI-encoded
/// revert), so this is roughly three orders of magnitude more than a rule needs.
const HEAP_SIZE: usize = 1 << 16;

/// Static arena backing [`BumpAllocator`].
struct Arena {
    bytes: UnsafeCell<[u8; HEAP_SIZE]>,
    cursor: UnsafeCell<usize>,
}

// SAFETY: the verification target is single-threaded — the prover explores one rule invocation at a
// time and no thread is ever spawned — so the interior mutability below is never contended.
unsafe impl Sync for Arena {}

static ARENA: Arena = Arena { bytes: UnsafeCell::new([0; HEAP_SIZE]), cursor: UnsafeCell::new(0) };

/// Monotonic bump allocator: allocation is a bounds-checked pointer add, deallocation is a no-op.
///
/// Deliberately the simplest allocator that works. A free list would give the solver branching and
/// aliasing to reason about on every `Vec` growth, none of which is relevant to the properties.
#[derive(Debug, Clone, Copy)]
pub struct BumpAllocator;

// SAFETY: `alloc` hands out a fresh, suitably aligned, non-overlapping region of `ARENA` on every
// call, or null when the arena is exhausted; the cursor only ever advances, so no live allocation
// is handed out twice.
unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: single-threaded, and no reference into the arena outlives this block.
        unsafe {
            let cursor = &mut *ARENA.cursor.get();
            let align = layout.align();
            let start = (*cursor).wrapping_add(align - 1) & !(align - 1);
            let end = start.wrapping_add(layout.size());

            // Never fail. The arena is a harness artefact — the precompile allocates from the
            // EVM's heap, which has no such bound — so exhausting it says nothing about the code
            // under test. Returning null instead would put `handle_alloc_error` in the search
            // space, and its trap would silently prune part of the success path: every successful
            // transfer ends in `emit_event`, which allocates.
            cvlr_assume!(*cursor <= start && start <= end && end <= HEAP_SIZE);

            *cursor = end;
            ARENA.bytes.get().cast::<u8>().add(start)
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: BumpAllocator = BumpAllocator;

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
