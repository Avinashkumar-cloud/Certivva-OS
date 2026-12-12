//! Signature CERTIVVAA OS experience primitives: Beam (command/object search)
//! and Permission Lens (plain-language capability inspection and revocation).

use certivva_cap::{CapHandle, CapTable, Rights};

/// Entry searchable via Beam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeamItem<'a> {
    pub id: u64,
    pub label: &'a str,
}

/// Bounded Beam search index.
pub struct BeamIndex<'a, const N: usize> {
    items: [Option<BeamItem<'a>>; N],
}

impl<'a, const N: usize> Default for BeamIndex<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const N: usize> BeamIndex<'a, N> {
    pub const fn new() -> Self {
        Self { items: [None; N] }
    }

    pub fn register(&mut self, id: u64, label: &'a str) -> bool {
        for slot in self.items.iter_mut() {
            if slot.is_none() {
                *slot = Some(BeamItem { id, label });
                return true;
            }
        }
        false
    }

    /// Case-insensitive substring search returning matching item IDs into `out`.
    pub fn search(&self, query: &str, out: &mut [u64]) -> usize {
        let mut count = 0;
        for item in self.items.iter().flatten() {
            if count >= out.len() {
                break;
            }
            if contains_ascii_ignore_case(item.label, query) {
                out[count] = item.id;
                count += 1;
            }
        }
        count
    }
}

fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.len() > h.len() {
        return false;
    }
    h.windows(n.len())
        .any(|w| w.iter().zip(n).all(|(a, b)| a.eq_ignore_ascii_case(b)))
}

/// Plain-language capability summary for Permission Lens (no padlock icons).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapSummary {
    pub handle: CapHandle,
    pub can_read: bool,
    pub can_write: bool,
    pub can_grant: bool,
}

/// Inspects and revokes capabilities in plain language.
pub struct PermissionLens;

impl PermissionLens {
    pub fn inspect<const N: usize>(caps: &CapTable<N>, handle: CapHandle) -> Option<CapSummary> {
        let cap = caps.lookup(handle)?;
        Some(CapSummary {
            handle,
            can_read: cap.rights.contains(Rights::READ),
            can_write: cap.rights.contains(Rights::WRITE),
            can_grant: cap.rights.contains(Rights::GRANT),
        })
    }

    pub fn revoke<const N: usize>(caps: &mut CapTable<N>, handle: CapHandle) -> bool {
        caps.revoke(handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use certivva_cap::{ObjectKind, ObjectRef};

    #[test]
    fn beam_fuzzy_matches_and_ranks_commands() {
        let mut beam: BeamIndex<'_, 4> = BeamIndex::new();
        beam.register(1, "System Settings");
        beam.register(2, "Object Explorer");
        beam.register(3, "Permission Lens");

        let mut results = [0u64; 4];
        let n = beam.search("perm", &mut results);
        assert_eq!(n, 1);
        assert_eq!(results[0], 3);
    }

    #[test]
    fn permission_lens_lists_and_revokes_cap() {
        let mut caps: CapTable<4> = CapTable::new();
        let h = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let summary = PermissionLens::inspect(&caps, h).unwrap();
        assert!(summary.can_read);
        assert!(!summary.can_write);
        assert!(PermissionLens::revoke(&mut caps, h));
        assert!(PermissionLens::inspect(&caps, h).is_none());
    }
}
