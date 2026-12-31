//! Max-heap frontier for the v0.9 drop-out expansion planner.
//!
//! Items are ordered by priority (higher first), then by lower `ply`, then by
//! lower Polyglot `key`, so the pop order is deterministic for any input.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// One frontier snapshot: a node's priority at a given `version`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrontierItem {
    pub priority: f64,
    pub ply: u32,
    pub key: u64,
    pub version: u32,
}

impl Eq for FrontierItem {}

impl PartialOrd for FrontierItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FrontierItem {
    /// Greater means popped first: higher priority, then lower ply, lower key.
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .total_cmp(&other.priority)
            .then(other.ply.cmp(&self.ply))
            .then(other.key.cmp(&self.key))
    }
}

/// A max-heap of frontier items. Stale versions are filtered by the DAG.
#[derive(Clone, Debug, Default)]
pub struct DoeHeap {
    inner: BinaryHeap<FrontierItem>,
}

impl DoeHeap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, item: FrontierItem) {
        self.inner.push(item);
    }

    pub fn pop(&mut self) -> Option<FrontierItem> {
        self.inner.pop()
    }

    pub fn peek(&self) -> Option<&FrontierItem> {
        self.inner.peek()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

