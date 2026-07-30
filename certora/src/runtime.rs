//! Allocator and panic handler the `wasm32-unknown-unknown` target needs.
//!
//! `base-common-precompiles` builds `no_std` — its `std` feature needs `getrandom`, which has no
//! `wasm32-unknown-unknown` backend — but still uses `alloc`: reverts encode into `Bytes`, events
//! into `LogData`.

use core::{
    alloc::{GlobalAlloc, Layout},
    cell::UnsafeCell,
};

use cvlr_asserts::cvlr_assume;

/// Size of the static arena, in bytes. Far more than the few short-lived `Vec`s a rule allocates.
const HEAP_SIZE: usize = 1 << 16;

/// Static arena backing [`BumpAllocator`].
struct Arena {
    bytes: UnsafeCell<[u8; HEAP_SIZE]>,
    cursor: UnsafeCell<usize>,
}

// SAFETY: the verification target is single-threaded, so the interior mutability below is never
// contended. No thread is ever spawned.
unsafe impl Sync for Arena {}

static ARENA: Arena = Arena { bytes: UnsafeCell::new([0; HEAP_SIZE]), cursor: UnsafeCell::new(0) };

/// Monotonic bump allocator: allocation is a pointer add, deallocation is a no-op.
///
/// A free list would give the solver branching and aliasing on every `Vec` growth, none of it
/// relevant to the properties.
#[derive(Debug, Clone, Copy)]
pub struct BumpAllocator;

// SAFETY: every call hands out a fresh, aligned, non-overlapping region of `ARENA`. The cursor only
// advances, so no live allocation is handed out twice.
unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: single-threaded, and no reference into the arena outlives this block.
        unsafe {
            let cursor = &mut *ARENA.cursor.get();
            let align = layout.align();
            let start = (*cursor).wrapping_add(align - 1) & !(align - 1);
            let end = start.wrapping_add(layout.size());

            // Assume rather than fail: the arena bound is a harness artefact, and returning null
            // would put `handle_alloc_error` in the search space. Its trap would drop part of the
            // success path, since every successful transfer ends in an allocating `emit_event`.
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
