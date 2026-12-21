//! Hardware-key shortcut for switching a folding phone's inner and cover
//! panels without a working touchscreen.
//!
//! The sequence is Volume Up, Volume Down, Power, Power, Volume Down,
//! Volume Up. The first two keys are passed to the pages normally; from the
//! first Power press onward the sequence is held back until it either
//! completes or stops matching/times out, then replayed in order so normal
//! key navigation and the existing screenshot chord keep working.

use crate::app::Key;

/// Maximum gap between two keys in the sequence.
pub const GAP_MS: u64 = 900;
/// Maximum time from the first key to the last.
pub const TOTAL_MS: u64 = 3500;

const SEQ: [Key; 6] = [
    Key::VolumeUp,
    Key::VolumeDown,
    Key::Power,
    Key::Power,
    Key::VolumeDown,
    Key::VolumeUp,
];

pub struct PanelKeys {
    enabled: bool,
    /// How many keys of [`SEQ`] matched so far: 0 none, 1..=2 passed to the
    /// pages, 3..=5 held, 6 completed and reset.
    stage: u8,
    first_at: u64,
    last_at: u64,
    /// Events from the first held key onward, replayed if the sequence
    /// fails.
    buffered: Vec<(Key, bool)>,
    /// After a completed sequence, swallow the final Volume Up release.
    swallow_release: Option<Key>,
}

impl PanelKeys {
    pub fn new(enabled: bool) -> Self {
        PanelKeys {
            enabled,
            stage: 0,
            first_at: 0,
            last_at: 0,
            buffered: Vec::new(),
            swallow_release: None,
        }
    }

    /// Feed one key event at `now`. Returns the events to pass to the pages,
    /// and whether the panel shortcut completed.
    pub fn feed(&mut self, key: Key, down: bool, now: u64) -> (Vec<(Key, bool)>, bool) {
        if !self.enabled {
            return (vec![(key, down)], false);
        }
        if let Some(wait) = self.swallow_release {
            if key == wait && !down {
                self.swallow_release = None;
                return (Vec::new(), false);
            }
            // A new press starts detection afresh; releases of other keys
            // pass through.
            if down {
                self.swallow_release = None;
            } else {
                return (vec![(key, down)], false);
            }
        }
        let expired = self.expired(now);
        if expired {
            let flushed = self.abort();
            let (mut out, toggle) = self.feed_enabled(key, down, now);
            let mut all = flushed;
            all.append(&mut out);
            return (all, toggle);
        }
        self.feed_enabled(key, down, now)
    }

    fn feed_enabled(&mut self, key: Key, down: bool, now: u64) -> (Vec<(Key, bool)>, bool) {
        if down {
            if self.stage == 0 {
                if key == SEQ[0] {
                    self.stage = 1;
                    self.first_at = now;
                    self.last_at = now;
                }
            } else if self.stage == 1 {
                if key == SEQ[1] {
                    self.stage = 2;
                    self.last_at = now;
                } else if key == SEQ[0] {
                    self.first_at = now;
                    self.last_at = now;
                } else {
                    self.stage = 0;
                }
            } else if self.stage == 2 {
                if key == SEQ[2] {
                    self.stage = 3;
                    self.last_at = now;
                    self.buffered.push((key, down));
                    return (Vec::new(), false);
                }
                self.stage = 0;
                if key == SEQ[0] {
                    self.stage = 1;
                    self.first_at = now;
                    self.last_at = now;
                }
            } else if self.stage >= 3 {
                let expected = SEQ[self.stage as usize];
                if key == expected {
                    self.stage += 1;
                    self.last_at = now;
                    if self.stage as usize == SEQ.len() {
                        // Drop every held event: the pages never see the
                        // four trailing keys of the shortcut.
                        self.buffered.clear();
                        self.stage = 0;
                        self.swallow_release = Some(SEQ[SEQ.len() - 1]);
                        return (Vec::new(), true);
                    }
                    self.buffered.push((key, down));
                    return (Vec::new(), false);
                }
                let mut out = std::mem::take(&mut self.buffered);
                self.stage = 0;
                out.push((key, down));
                if key == SEQ[0] {
                    self.stage = 1;
                    self.first_at = now;
                    self.last_at = now;
                }
                return (out, false);
            }
            return (vec![(key, down)], false);
        }
        // Releases while holding the tail are buffered with their presses;
        // earlier releases pass straight through.
        if self.stage >= 3 {
            self.last_at = now;
            self.buffered.push((key, down));
            (Vec::new(), false)
        } else {
            (vec![(key, down)], false)
        }
    }

    fn expired(&self, now: u64) -> bool {
        self.stage > 0 && (now.saturating_sub(self.last_at) > GAP_MS || now.saturating_sub(self.first_at) > TOTAL_MS)
    }

    fn abort(&mut self) -> Vec<(Key, bool)> {
        let out = std::mem::take(&mut self.buffered);
        self.stage = 0;
        out
    }

    /// Replay any held events once the timeout has passed.
    pub fn expire(&mut self, now: u64) -> Vec<(Key, bool)> {
        if self.enabled && self.expired(now) { self.abort() } else { Vec::new() }
    }

    /// When held events must be replayed if nothing else arrives.
    pub fn deadline(&self) -> Option<u64> {
        if self.enabled && self.stage > 0 {
            Some((self.last_at + GAP_MS).min(self.first_at + TOTAL_MS))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq() -> Vec<(Key, bool)> {
        SEQ.iter().flat_map(|k| [(*k, true), (*k, false)]).collect()
    }

    #[test]
    fn complete_sequence_toggles_once_and_swallows_trailing_keys() {
        let mut p = PanelKeys::new(true);
        let mut delivered = Vec::new();
        let mut toggles = 0;
        for (i, (k, d)) in seq().into_iter().enumerate() {
            let (out, toggle) = p.feed(k, d, i as u64 * 50);
            delivered.extend(out);
            toggles += usize::from(toggle);
        }
        assert_eq!(toggles, 1);
        // The first two keys (up/down including releases) reach the pages;
        // the Power pair and trailing keys are consumed.
        assert_eq!(delivered, vec![(Key::VolumeUp, true), (Key::VolumeUp, false), (Key::VolumeDown, true), (Key::VolumeDown, false)]);
        assert!(p.flush_for_test().is_empty());
    }

    #[test]
    fn wrong_key_replays_buffered_events_in_order() {
        let mut p = PanelKeys::new(true);
        for (i, (k, d)) in seq().into_iter().take(9).enumerate() {
            let _ = p.feed(k, d, i as u64 * 50);
        }
        let (out, toggle) = p.feed(Key::Back, true, 300);
        assert!(!toggle);
        assert_eq!(
            out,
            vec![
                (Key::Power, true),
                (Key::Power, false),
                (Key::Power, true),
                (Key::Power, false),
                (Key::VolumeDown, true),
                (Key::Back, true)
            ]
        );
    }

    #[test]
    fn timeout_replays_the_held_keys() {
        let mut p = PanelKeys::new(true);
        for (i, (k, d)) in seq().into_iter().take(8).enumerate() {
            let _ = p.feed(k, d, i as u64 * 50);
        }
        let out = p.expire(2000);
        assert_eq!(out, vec![(Key::Power, true), (Key::Power, false), (Key::Power, true), (Key::Power, false)]);
    }

    #[test]
    fn disabled_for_non_folding_devices() {
        let mut p = PanelKeys::new(false);
        for (i, (k, d)) in seq().into_iter().enumerate() {
            let (out, toggle) = p.feed(k, d, i as u64);
            assert_eq!(out, vec![(k, d)]);
            assert!(!toggle);
        }
    }

    impl PanelKeys {
        fn flush_for_test(&mut self) -> Vec<(Key, bool)> {
            self.abort()
        }
    }
}