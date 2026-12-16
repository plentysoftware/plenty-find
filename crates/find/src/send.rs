//! Sending (handover §8.1, §5.6): while moving, fixes are batched and sent every 60 s, or every 15 s while driving;
//! arrive, leave, help and crash go at once; live sends every fix. Offline, everything waits in a queue (kept in
//! `plenty-store` by the app) and goes when back, oldest first.
//!
//! ```
//! use find::send::{Queue, Item};
//! let mut q = Queue::default();
//! q.push(Item::Fix(1), 1_000);
//! assert!(!q.due(30_000, 60));
//! assert!(q.due(61_000, 60));
//! ```

use serde::{Deserialize, Serialize};

/// What's waiting to go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Item {
    /// A fix (its time).
    Fix(i64),
    /// An alert event at once (its record id).
    Alert(String),
}

/// The queue.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Queue {
    items: Vec<(i64, Item)>,
    last_sent: i64,
}

impl Queue {
    /// Adds something at `now`.
    pub fn push(&mut self, item: Item, now: i64) {
        if self.items.is_empty() && self.last_sent == 0 {
            self.last_sent = now;
        }
        self.items.push((now, item));
    }

    /// Whether to send now: an alert waiting, or the batch time passed (`every_s` 0 = at once).
    pub fn due(&self, now: i64, every_s: u32) -> bool {
        if self.items.is_empty() {
            return false;
        }
        self.items.iter().any(|(_, i)| matches!(i, Item::Alert(_)))
            || now - self.last_sent >= i64::from(every_s) * 1000
    }

    /// Takes everything to send, oldest first (put back with [`Queue::failed`] if sending fails).
    pub fn take(&mut self, now: i64) -> Vec<Item> {
        self.last_sent = now;
        let mut items = std::mem::take(&mut self.items);
        items.sort_by_key(|(t, _)| *t);
        items.into_iter().map(|(_, i)| i).collect()
    }

    /// Sending failed: the items go back in front, still oldest first.
    pub fn failed(&mut self, items: Vec<Item>, at: i64) {
        let mut back: Vec<(i64, Item)> = items.into_iter().map(|i| (at, i)).collect();
        back.append(&mut self.items);
        self.items = back;
    }

    /// How many are waiting.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Nothing waiting.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_alerts_and_offline() {
        let mut q = Queue::default();
        assert!(!q.due(0, 0));
        q.push(Item::Fix(1), 1_000);
        q.push(Item::Fix(2), 16_000);
        assert!(q.due(16_000, 15));
        assert!(!q.due(16_000, 60));
        q.push(Item::Alert("crash".into()), 17_000);
        assert!(q.due(17_000, 60), "alerts go at once");
        let sent = q.take(17_000);
        assert_eq!(sent.len(), 3);
        assert!(q.is_empty());
        q.push(Item::Fix(3), 20_000);
        q.failed(sent, 17_000);
        assert_eq!(q.len(), 4);
        let again = q.take(90_000);
        assert_eq!(again.first(), Some(&Item::Fix(1)), "oldest first");
        assert_eq!(again.last(), Some(&Item::Fix(3)));
    }
}
