//! Inflight command management for the matching engine.
//!
//! This module manages commands that are waiting to be processed
//! based on their timestamp and latency requirements.

use std::cmp::Ordering as CmpOrdering;
use std::collections::BinaryHeap;
use uuid::Uuid;

use super::commands::TradingCommand;

/// Inflight command with timestamp for latency simulation.
#[derive(Debug, Clone)]
pub struct InflightCommand {
    /// The trading command to execute
    pub command: TradingCommand,
    /// Timestamp when the command should be executed
    pub execute_at_ns: u64,
    /// Sequence number for FIFO ordering
    pub sequence: u64,
}

impl InflightCommand {
    /// Create a new inflight command.
    ///
    /// # Arguments
    /// * `command` - The trading command
    /// * `execute_at_ns` - When to execute the command
    /// * `sequence` - Sequence number for ordering
    ///
    /// # Returns
    /// A new inflight command
    pub fn new(command: TradingCommand, execute_at_ns: u64, sequence: u64) -> Self {
        Self {
            command,
            execute_at_ns,
            sequence,
        }
    }

    /// Check if the command is ready to execute.
    ///
    /// # Arguments
    /// * `current_time_ns` - Current simulation time
    ///
    /// # Returns
    /// True if ready to execute
    pub fn is_ready(&self, current_time_ns: u64) -> bool {
        current_time_ns >= self.execute_at_ns
    }
}

impl PartialEq for InflightCommand {
    fn eq(&self, other: &Self) -> bool {
        self.execute_at_ns == other.execute_at_ns && self.sequence == other.sequence
    }
}

impl Eq for InflightCommand {}

impl PartialOrd for InflightCommand {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

impl Ord for InflightCommand {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        // Reverse ordering: earliest timestamp = highest priority
        match other.execute_at_ns.cmp(&self.execute_at_ns) {
            CmpOrdering::Equal => {
                // For same timestamp, lower sequence number (earlier) = higher priority
                other.sequence.cmp(&self.sequence)
            }
            other => other,
        }
    }
}

/// Manager for inflight commands.
#[derive(Debug)]
pub struct InflightManager {
    /// Priority queue of inflight commands
    commands: BinaryHeap<InflightCommand>,
    /// Next sequence number
    next_sequence: u64,
}

impl InflightManager {
    /// Create a new inflight manager.
    pub fn new() -> Self {
        Self {
            commands: BinaryHeap::new(),
            next_sequence: 0,
        }
    }

    /// Add a command to the inflight queue.
    ///
    /// # Arguments
    /// * `command` - The command to add
    /// * `delay_ns` - Delay before execution
    ///
    /// # Returns
    /// The sequence number assigned to the command
    pub fn add_command(&mut self, command: TradingCommand, delay_ns: u64) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        
        let execute_at = command.ts_event() + delay_ns;
        let inflight = InflightCommand::new(command, execute_at, sequence);
        
        self.commands.push(inflight);
        sequence
    }

    /// Get the next ready command.
    ///
    /// # Arguments
    /// * `current_time_ns` - Current simulation time
    ///
    /// # Returns
    /// The next ready command, if any
    pub fn next_ready(&mut self, current_time_ns: u64) -> Option<TradingCommand> {
        while let Some(command) = self.commands.peek() {
            if command.is_ready(current_time_ns) {
                let ready_command = self.commands.pop().unwrap();
                return Some(ready_command.command);
            } else {
                // No more ready commands (heap is ordered by timestamp)
                break;
            }
        }
        None
    }

    /// Get the timestamp of the next command.
    ///
    /// # Returns
    /// Timestamp of the next command, if any
    pub fn next_timestamp(&self) -> Option<u64> {
        self.commands.peek().map(|cmd| cmd.execute_at_ns)
    }

    /// Get the number of inflight commands.
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Check if there are any inflight commands.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Clear all inflight commands.
    pub fn clear(&mut self) {
        self.commands.clear();
        self.next_sequence = 0;
    }
}

impl Default for InflightManager {
    fn default() -> Self {
        Self::new()
    }
}
