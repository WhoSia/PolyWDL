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

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(priority: f64, ply: u32, key: u64) -> FrontierItem {
        FrontierItem {
            priority,
            ply,
            key,
            version: 0,
        }
    }

    #[test]
    fn pops_by_priority_descending() {
        let mut heap = DoeHeap::new();
        heap.push(item(0.2, 3, 7));
        heap.push(item(0.9, 1, 2));
        heap.push(item(0.5, 2, 1));
        let order: Vec<f64> = std::iter::from_fn(|| heap.pop())
            .map(|i| i.priority)
            .collect();
        assert_eq!(order, vec![0.9, 0.5, 0.2]);
    }

    #[test]
    fn ties_break_on_lower_ply_then_lower_key() {
        let mut heap = DoeHeap::new();
        heap.push(item(1.0, 2, 5));
        heap.push(item(1.0, 2, 3));
        heap.push(item(1.0, 1, 9));
        let keys: Vec<u64> = std::iter::from_fn(|| heap.pop()).map(|i| i.key).collect();
        assert_eq!(keys, vec![9, 3, 5]);
    }

    #[test]
    fn a_merged_snapshot_outranks_the_stale_one() {
        let mut heap = DoeHeap::new();
        heap.push(FrontierItem {
            priority: 0.4,
            ply: 1,
            key: 10,
            version: 0,
        });
        heap.push(FrontierItem {
            priority: 0.6,
            ply: 1,
            key: 10,
            version: 1,
        });
        assert_eq!(heap.len(), 2);
        let first = heap.pop().unwrap();
        assert_eq!((first.version, first.priority), (1, 0.6));
        assert_eq!(heap.pop().unwrap().version, 0);
        assert!(heap.is_empty());
    }
}
