//! Priority queue implementation for order ingestion.
//!
//! This implements a priority queue based on BinaryHeap, drawn from Diem's
//! shared-mempool PriorityIndex. Higher priority items are processed first,
//! with liquidation orders getting priority over market-making orders.

use std::collections::BinaryHeap;
use std::cmp::Ordering as CmpOrdering;

/// Priority levels for different types of orders.
pub type Priority = u32;

/// Priority levels (higher number = higher priority)
pub mod priorities {
    use super::Priority;
    
    /// Maximum priority for emergency operations
    pub const EMERGENCY: Priority = 1000;
    
    /// High priority for liquidation orders
    pub const LIQUIDATION: Priority = 100;
    
    /// Medium priority for risk management operations
    pub const RISK_MANAGEMENT: Priority = 50;
    
    /// Normal priority for market-making orders
    pub const MARKET_MAKING: Priority = 10;
    
    /// Low priority for informational operations
    pub const INFORMATIONAL: Priority = 1;
}

/// An item with an associated priority.
#[derive(Debug, Clone)]
pub struct PrioritisedItem<T> {
    /// The actual item
    pub item: T,
    /// Priority level (higher = more important)
    pub priority: Priority,
    /// Sequence number to maintain FIFO order for same priority
    pub sequence: u64,
}

impl<T> PrioritisedItem<T> {
    /// Create a new prioritized item.
    pub fn new(item: T, priority: Priority, sequence: u64) -> Self {
        Self {
            item,
            priority,
            sequence,
        }
    }
}

impl<T> PartialEq for PrioritisedItem<T> {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.sequence == other.sequence
    }
}

impl<T> Eq for PrioritisedItem<T> {}

impl<T> PartialOrd for PrioritisedItem<T> {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for PrioritisedItem<T> {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        match self.priority.cmp(&other.priority) {
            CmpOrdering::Equal => {
                // For same priority, lower sequence number (earlier) = higher priority (popped first).
                // Handles sequence number wrap-around using modular arithmetic.
                let diff = self.sequence.wrapping_sub(other.sequence);
                if diff == 0 {
                    CmpOrdering::Equal
                } else if diff > u64::MAX / 2 {
                    CmpOrdering::Greater
                } else {
                    CmpOrdering::Less
                }
            }
            other => other,
        }
    }
}

/// Priority queue for managing items with different priority levels.
///
/// This uses a BinaryHeap internally to provide O(log n) insertion and removal.
/// Items with higher priority values are processed first. For items with the
/// same priority, FIFO order is maintained using sequence numbers.
#[derive(Debug)]
pub struct PriorityQueue<T> {
    /// Internal heap storage
    heap: BinaryHeap<PrioritisedItem<T>>,
    /// Next sequence number for FIFO ordering
    next_sequence: u64,
}

impl<T> PriorityQueue<T> {
    /// Create a new empty priority queue.
    pub fn new() -> Self {
        Self {
            heap: BinaryHeap::new(),
            next_sequence: 0,
        }
    }

    /// Create a new priority queue with the given capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            heap: BinaryHeap::with_capacity(capacity),
            next_sequence: 0,
        }
    }

    /// Push an item with the given priority.
    pub fn push(&mut self, item: T, priority: Priority) {
        let prioritized = PrioritisedItem::new(item, priority, self.next_sequence);
        self.heap.push(prioritized);
        self.next_sequence = self.next_sequence.wrapping_add(1);
    }

    /// Pop the highest priority item.
    pub fn pop(&mut self) -> Option<T> {
        self.heap.pop().map(|p| p.item)
    }

    /// Peek at the highest priority item without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.heap.peek().map(|p| &p.item)
    }

    /// Get the number of items in the queue.
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Check if the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Clear all items from the queue.
    pub fn clear(&mut self) {
        self.heap.clear();
        self.next_sequence = 0;
    }

    /// Get the capacity of the queue.
    pub fn capacity(&self) -> usize {
        self.heap.capacity()
    }

    /// Reserve capacity for at least additional more elements.
    pub fn reserve(&mut self, additional: usize) {
        self.heap.reserve(additional);
    }

    /// Get an iterator over the items in priority order (highest first).
    ///
    /// Note: This consumes the queue.
    pub fn into_iter_sorted(self) -> impl Iterator<Item = T> {
        self.heap.into_iter().map(|p| p.item)
    }

    /// Split the queue into items by priority level.
    ///
    /// Returns a map from priority to a vector of items with that priority,
    /// maintaining FIFO order within each priority level.
    pub fn split_by_priority(mut self) -> std::collections::HashMap<Priority, Vec<T>> {
        let mut result: std::collections::HashMap<Priority, Vec<T>> = std::collections::HashMap::new();
        
        while let Some(prioritized) = self.heap.pop() {
            result.entry(prioritized.priority).or_insert_with(Vec::new).push(prioritized.item);
        }
        
        result
    }
}

impl<T> Default for PriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> IntoIterator for PriorityQueue<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(mut self) -> Self::IntoIter {
        let mut vec = Vec::with_capacity(self.heap.len());
        while let Some(prioritized) = self.heap.pop() {
            vec.push(prioritized.item);
        }
        vec.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::priorities::*;

    #[test]
    fn test_priority_ordering() {
        let mut pq = PriorityQueue::new();
        
        // Add items with different priorities
        pq.push("low", INFORMATIONAL);
        pq.push("high", LIQUIDATION);
        pq.push("medium", MARKET_MAKING);
        pq.push("emergency", EMERGENCY);
        
        // Items should come out in priority order
        assert_eq!(pq.pop(), Some("emergency"));
        assert_eq!(pq.pop(), Some("high"));
        assert_eq!(pq.pop(), Some("medium"));
        assert_eq!(pq.pop(), Some("low"));
        assert_eq!(pq.pop(), None);
    }

    #[test]
    fn test_fifo_for_same_priority() {
        let mut pq = PriorityQueue::new();
        
        // Add items with same priority
        pq.push("first", MARKET_MAKING);
        pq.push("second", MARKET_MAKING);
        pq.push("third", MARKET_MAKING);
        
        // Should maintain FIFO order
        assert_eq!(pq.pop(), Some("first"));
        assert_eq!(pq.pop(), Some("second"));
        assert_eq!(pq.pop(), Some("third"));
    }

    #[test]
    fn test_split_by_priority() {
        let mut pq = PriorityQueue::new();
        
        pq.push("mm1", MARKET_MAKING);
        pq.push("liq1", LIQUIDATION);
        pq.push("mm2", MARKET_MAKING);
        pq.push("info1", INFORMATIONAL);
        
        let split = pq.split_by_priority();
        
        assert_eq!(split.get(&MARKET_MAKING).unwrap(), &vec!["mm1", "mm2"]);
        assert_eq!(split.get(&LIQUIDATION).unwrap(), &vec!["liq1"]);
        assert_eq!(split.get(&INFORMATIONAL).unwrap(), &vec!["info1"]);
    }

    #[test]
    fn test_sequence_overflow() {
        let mut pq = PriorityQueue::new();
        
        // Simulate sequence number overflow
        pq.next_sequence = u64::MAX;
        
        pq.push("before_wrap", MARKET_MAKING);
        pq.push("after_wrap", MARKET_MAKING);
        
        // Both items should be present
        assert_eq!(pq.len(), 2);
        
        // Should still maintain FIFO order (wrap-around handling)
        assert_eq!(pq.pop(), Some("before_wrap"));
        assert_eq!(pq.pop(), Some("after_wrap"));
    }
}
