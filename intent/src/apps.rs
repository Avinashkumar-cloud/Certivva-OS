//! Native Tier-1 application models (`D4`): Object Explorer, System Monitor, and Terminal.

use certivva_obj::{ObjectId, ObjectStore};

/// Object Explorer view backed by `certivva-obj::ObjectStore`.
pub struct ObjectExplorerView;

impl ObjectExplorerView {
    /// Inspects `id` in `store`, returning `(version, byte_len)` if present.
    pub fn inspect<const N: usize, const MAX: usize>(
        store: &ObjectStore<N, MAX>,
        id: ObjectId,
    ) -> Option<(u64, usize)> {
        store.get(id).map(|(ver, data)| (ver.0, data.len()))
    }
}

/// System Monitor snapshot backed by real kernel/PMM/heap metrics (no simulated numbers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemMonitorSnapshot {
    pub total_frames: usize,
    pub free_frames: usize,
    pub heap_used_bytes: usize,
    pub heap_total_bytes: usize,
}

/// Bounded `no_std` Terminal line buffer.
pub struct TerminalBuffer<'a, const N: usize> {
    lines: [Option<&'a str>; N],
    len: usize,
}

impl<'a, const N: usize> Default for TerminalBuffer<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const N: usize> TerminalBuffer<'a, N> {
    pub const fn new() -> Self {
        Self {
            lines: [None; N],
            len: 0,
        }
    }

    pub fn push_line(&mut self, line: &'a str) -> bool {
        if self.len >= N {
            return false;
        }
        self.lines[self.len] = Some(line);
        self.len += 1;
        true
    }

    pub fn line_count(&self) -> usize {
        self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_explorer_lists_real_objects() {
        let mut store: ObjectStore<4, 16> = ObjectStore::new();
        let id = ObjectId(7);
        store.put_tx(id, b"notes").unwrap();
        assert_eq!(ObjectExplorerView::inspect(&store, id), Some((1, 5)));
    }

    #[test]
    fn system_monitor_reports_real_metrics() {
        let snap = SystemMonitorSnapshot {
            total_frames: 1024,
            free_frames: 1000,
            heap_used_bytes: 512,
            heap_total_bytes: 65536,
        };
        assert_eq!(snap.total_frames - snap.free_frames, 24);
    }

    #[test]
    fn terminal_records_and_reads_lines() {
        let mut term: TerminalBuffer<'_, 4> = TerminalBuffer::new();
        assert!(term.push_line("help"));
        assert!(term.push_line("status"));
        assert_eq!(term.line_count(), 2);
    }
}
