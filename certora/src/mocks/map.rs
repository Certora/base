//! Bounded association table standing in for an EVM storage mapping.

use cvlr_asserts::cvlr_assert;

/// Fixed-capacity `key -> value` table with linear lookup.
///
/// EVM mappings are unbounded, but one precompile operation touches only a few keys. A small array
/// models that exactly and, unlike a hash map, unrolls completely — no hashing or allocation for
/// the solver.
///
/// Rules seed the keys their operation will touch before driving the logic. An unseeded read or
/// write means the model is too narrow, so both assert rather than default to zero. Those asserts
/// only fire on paths that still succeed: `CVT` assumptions apply to the whole rule, so the
/// `cvlr_assume!(result.is_ok())` each rule ends in also hides asserts before it.
#[derive(Debug, Clone, Copy)]
pub struct SymbolicMap<K, V, const N: usize> {
    keys: [K; N],
    values: [V; N],
    len: usize,
}

impl<K: Copy + PartialEq, V: Copy, const N: usize> SymbolicMap<K, V, N> {
    /// Creates an empty table. The filler entries are never read: `len` gates every lookup.
    pub const fn new(filler_key: K, filler_value: V) -> Self {
        Self { keys: [filler_key; N], values: [filler_value; N], len: 0 }
    }

    /// Binds `key` to `value`, adding a slot if not already present.
    ///
    /// Seeds the pre-state and services the logic's writes.
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(index) = self.index_of(key) {
            self.values[index] = value;
            return;
        }
        // More keys than the harness budgeted for. Dropping the write would make any property that
        // reads the key back trivially true.
        cvlr_assert!(self.len < N);
        self.keys[self.len] = key;
        self.values[self.len] = value;
        self.len += 1;
    }

    /// Returns the value bound to `key`. A miss is a modelling gap, not zero, so it asserts.
    pub fn get(&self, key: K) -> V {
        match self.index_of(key) {
            Some(index) => self.values[index],
            None => {
                cvlr_assert!(false);
                self.values[0]
            }
        }
    }

    /// Returns whether `key` has been bound.
    pub fn contains(&self, key: K) -> bool {
        self.index_of(key).is_some()
    }

    /// Returns the number of bound keys.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether no key has been bound yet.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn index_of(&self, key: K) -> Option<usize> {
        let mut index = 0;
        while index < self.len {
            if self.keys[index] == key {
                return Some(index);
            }
            index += 1;
        }
        None
    }
}
