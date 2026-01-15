//! # Undo Tree
//!
//! A library for adding undo/redo functionality to Rust structs through an attribute macro.
//!
//! ## Features
//!
//! - Automatic undo/redo functionality via attribute macro
//! - State history stored in hidden fields within the struct
//! - Type-safe field updates through the UndoTree trait
//! - Support for branching undo trees
//!
//! ## Example
//!
//! ```ignore
//! use undo_tree::{UndoTree, undo_tree};
//!
//! #[undo_tree]
//! #[derive(Clone)]
//! struct Counter {
//!     value: i32,
//!     name: String,
//! }
//!
//! let mut counter = Counter::from_fields(0, "MyCounter".to_string());
//!
//! // Update fields with type-safe methods (compile-time type checking!)
//! counter.update_value(10);
//! counter.update_value(20);
//!
//! // Undo changes
//! counter.undo();
//! assert_eq!(counter.value, 10);
//!
//! counter.undo();
//! assert_eq!(counter.value, 0);
//!
//! // Redo changes
//! counter.redo();
//! assert_eq!(counter.value, 10);
//! ```

pub use undo_tree_derive::undo_tree;

use std::collections::VecDeque;

/// Maximum number of states to keep in the undo history
pub const DEFAULT_MAX_HISTORY: usize = 100;

/// Represents a snapshot of the entire struct state
#[derive(Debug, Clone, PartialEq)]
pub struct StateSnapshot<T> {
    pub state: T,
}

/// The undo/redo history manager
#[derive(Debug, Clone, PartialEq)]
pub struct UndoHistory<T> {
    /// Past states (most recent at the end)
    past: VecDeque<StateSnapshot<T>>,
    /// Current state
    current: StateSnapshot<T>,
    /// Future states for redo (most recent at the end)
    future: VecDeque<StateSnapshot<T>>,
    /// Maximum number of history entries to keep
    max_history: usize,
}

impl<T: Clone> UndoHistory<T> {
    /// Create a new undo history with the initial state
    pub fn new(initial_state: T) -> Self {
        Self::with_capacity(initial_state, DEFAULT_MAX_HISTORY)
    }

    /// Create a new undo history with a specific capacity
    pub fn with_capacity(initial_state: T, max_history: usize) -> Self {
        Self {
            past: VecDeque::new(),
            current: StateSnapshot {
                state: initial_state,
            },
            future: VecDeque::new(),
            max_history,
        }
    }

    /// Get a reference to the current state
    pub fn current(&self) -> &T {
        &self.current.state
    }

    /// Get a mutable reference to the current state
    pub fn current_mut(&mut self) -> &mut T {
        &mut self.current.state
    }

    /// Record a new state, clearing the redo history
    pub fn record(&mut self, new_state: T) {
        // Move current state to past
        let old_current = std::mem::replace(&mut self.current, StateSnapshot { state: new_state });
        self.past.push_back(old_current);

        // Clear future since we're creating a new branch
        self.future.clear();

        // Limit history size
        if self.past.len() > self.max_history {
            self.past.pop_front();
        }
    }

    /// Undo the last change, returning true if successful
    pub fn undo(&mut self) -> bool {
        if let Some(past_state) = self.past.pop_back() {
            // Move current to future
            let old_current = std::mem::replace(&mut self.current, past_state);
            self.future.push_back(old_current);
            true
        } else {
            false
        }
    }

    /// Redo the last undone change, returning true if successful
    pub fn redo(&mut self) -> bool {
        if let Some(future_state) = self.future.pop_back() {
            // Move current to past
            let old_current = std::mem::replace(&mut self.current, future_state);
            self.past.push_back(old_current);
            true
        } else {
            false
        }
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Get the number of states in the past
    pub fn past_len(&self) -> usize {
        self.past.len()
    }

    /// Get the number of states in the future
    pub fn future_len(&self) -> usize {
        self.future.len()
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }

    /// Get the maximum history size
    pub fn max_history(&self) -> usize {
        self.max_history
    }

    /// Set the maximum history size
    pub fn set_max_history(&mut self, max: usize) {
        self.max_history = max;
        while self.past.len() > max {
            self.past.pop_front();
        }
        while self.future.len() > max {
            self.future.pop_front();
        }
    }
}

/// Trait for structs that support undo/redo functionality
///
/// This trait is typically used with the `#[undo_tree]` attribute macro.
/// It provides methods for managing undo/redo history.
///
/// Field updates are done through generated `update_<field_name>` methods,
/// not through this trait.
pub trait UndoTree: Sized + Clone {
    /// Create a new instance with undo/redo support
    fn new(initial: Self) -> Self;

    /// Create a new instance with a specific history capacity
    fn with_capacity(initial: Self, max_history: usize) -> Self;

    /// Undo the last change
    ///
    /// Returns `true` if a change was undone, `false` if there's nothing to undo.
    fn undo(&mut self) -> bool;

    /// Redo the last undone change
    ///
    /// Returns `true` if a change was redone, `false` if there's nothing to redo.
    fn redo(&mut self) -> bool;

    /// Check if undo is available
    fn can_undo(&self) -> bool;

    /// Check if redo is available
    fn can_redo(&self) -> bool;

    /// Get the number of past states
    fn past_len(&self) -> usize;

    /// Get the number of future states (redo)
    fn future_len(&self) -> usize;

    /// Clear all undo/redo history
    fn clear_history(&mut self);

    /// Get the maximum history size
    fn max_history(&self) -> usize;

    /// Set the maximum history size
    fn set_max_history(&mut self, max: usize);

    /// Get a reference to the underlying history
    fn history(&self) -> &UndoHistory<Self>;

    /// Get a mutable reference to the underlying history
    fn history_mut(&mut self) -> &mut UndoHistory<Self>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_undo_history() {
        let mut history = UndoHistory::new(0);

        assert_eq!(*history.current(), 0);
        assert!(!history.can_undo());
        assert!(!history.can_redo());

        history.record(1);
        assert_eq!(*history.current(), 1);
        assert!(history.can_undo());
        assert!(!history.can_redo());

        history.record(2);
        assert_eq!(*history.current(), 2);

        history.undo();
        assert_eq!(*history.current(), 1);
        assert!(history.can_redo());

        history.undo();
        assert_eq!(*history.current(), 0);
        assert!(!history.can_undo());

        history.redo();
        assert_eq!(*history.current(), 1);

        history.redo();
        assert_eq!(*history.current(), 2);
        assert!(!history.can_redo());
    }

    #[test]
    fn test_history_branching() {
        let mut history = UndoHistory::new(0);

        history.record(1);
        history.record(2);
        history.undo();
        assert_eq!(*history.current(), 1);
        assert!(history.can_redo());

        // Creating a new branch should clear redo
        history.record(3);
        assert!(!history.can_redo());
        assert_eq!(*history.current(), 3);
    }

    #[test]
    fn test_max_history() {
        let mut history = UndoHistory::with_capacity(0, 2);

        history.record(1);
        history.record(2);
        history.record(3);

        assert_eq!(history.past_len(), 2);
        assert_eq!(*history.current(), 3);

        history.undo();
        assert_eq!(*history.current(), 2);

        history.undo();
        assert_eq!(*history.current(), 1);

        // Can't undo further
        assert!(!history.can_undo());
    }
}
