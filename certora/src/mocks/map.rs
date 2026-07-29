//! Bounded association table standing in for an EVM storage mapping.

use cvlr_asserts::cvlr_assert;

/// Fixed-capacity `key -> value` table with linear lookup.
///
/// EVM mappings are unbounded, but a single precompile operation touches a handful of keys, so a
/// small array with a linear scan models one exactly — and, unlike a hash map, it unrolls
/// completely and gives the solver no allocation or hashing to reason about.
///
/// A rule seeds the table with the keys its operation will touch (each bound to a
/// nondeterministic value) before driving the logic. Reading or writing an unseeded key means the
/// model is too narrow for the path being explored, which surfaces as a rule violation rather than
/// as a silently invented value.
#[derive(Debug, Clone, Copy)]
pub struct SymbolicMap<K, V, const N: usize> {
    keys: [K; N],
    values: [V; N],
    len: usize,
}

impl<K: Copy + PartialEq, V: Copy, const N: usize> SymbolicMap<K, V, N> {
    /// Creates an empty table. The `filler` entries are never observable — `len` gates every read.
    pub const fn new(filler_key: K, filler_value: V) -> Self {
        Self { keys: [filler_key; N], values: [filler_value; N], len: 0 }
    }

    /// Binds `key` to `value`, adding a slot if `key` is not already present.
    ///
    /// Used both to seed the pre-state and to service the logic's writes.
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(index) = self.index_of(key) {
            self.values[index] = value;
            return;
        }
        // Exhausting the table means the operation under verification touched more keys than the
        // harness budgeted for. Fail loudly: silently dropping the write would make any property
        // that reads the key back trivially true.
        cvlr_assert!(self.len < N);
        self.keys[self.len] = key;
        self.values[self.len] = value;
        self.len += 1;
    }

    /// Returns the value bound to `key`.
    ///
    /// A miss is a modelling gap, not a zero value — see the type-level documentation.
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
