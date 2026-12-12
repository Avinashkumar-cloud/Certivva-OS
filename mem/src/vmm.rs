//! 4-level x86_64 Virtual Memory Manager (VMM) primitives with W^X by construction (`INV-MEM-4`).

use certivva_boot::{PhysAddr, VirtAddr};

pub const PAGE_SIZE: u64 = 4096;

const PTE_PRESENT: u64 = 1 << 0;
const PTE_WRITABLE: u64 = 1 << 1;
const PTE_USER: u64 = 1 << 2;
const PTE_NO_EXECUTE: u64 = 1 << 63;
const PTE_ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmmError {
    UnalignedAddress,
    NonCanonicalAddress,
    AlreadyMapped,
    NotMapped,
    OutOfMemory,
}

/// Typed W^X page permissions: no `ReadWriteExecute` variant exists (`INV-MEM-4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagePerms {
    ReadOnly,
    ReadWrite,
    ReadExecute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageUser {
    Supervisor,
    User,
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageTableEntry(pub u64);

impl PageTableEntry {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn is_present(self) -> bool {
        (self.0 & PTE_PRESENT) != 0
    }

    pub const fn is_writable(self) -> bool {
        (self.0 & PTE_WRITABLE) != 0
    }

    pub const fn is_user(self) -> bool {
        (self.0 & PTE_USER) != 0
    }

    pub const fn is_executable(self) -> bool {
        self.is_present() && (self.0 & PTE_NO_EXECUTE) == 0
    }

    pub const fn phys_addr(self) -> PhysAddr {
        PhysAddr::new(self.0 & PTE_ADDR_MASK)
    }

    pub fn from_mapping(
        phys: PhysAddr,
        perms: PagePerms,
        user: PageUser,
    ) -> Result<Self, VmmError> {
        if !phys.is_aligned(PAGE_SIZE) {
            return Err(VmmError::UnalignedAddress);
        }
        let mut flags = PTE_PRESENT;
        match perms {
            PagePerms::ReadOnly => flags |= PTE_NO_EXECUTE,
            PagePerms::ReadWrite => flags |= PTE_WRITABLE | PTE_NO_EXECUTE,
            PagePerms::ReadExecute => {}
        }
        if matches!(user, PageUser::User) {
            flags |= PTE_USER;
        }
        Ok(Self((phys.as_u64() & PTE_ADDR_MASK) | flags))
    }

    pub const fn table_entry(phys: PhysAddr, user: bool) -> Self {
        let u = if user { PTE_USER } else { 0 };
        Self((phys.as_u64() & PTE_ADDR_MASK) | PTE_PRESENT | PTE_WRITABLE | u)
    }
}

#[repr(C, align(4096))]
pub struct PageTable {
    pub entries: [PageTableEntry; 512],
}

impl PageTable {
    pub const fn empty() -> Self {
        Self {
            entries: [PageTableEntry::empty(); 512],
        }
    }
}

/// Extracts `(pml4, pdpt, pd, pt)` 9-bit indices from a 4-level canonical `VirtAddr`.
pub const fn vaddr_indices(vaddr: VirtAddr) -> (usize, usize, usize, usize) {
    let v = vaddr.as_u64();
    (
        ((v >> 39) & 0x1FF) as usize,
        ((v >> 30) & 0x1FF) as usize,
        ((v >> 21) & 0x1FF) as usize,
        ((v >> 12) & 0x1FF) as usize,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wx_and_user_bits_enforced() {
        let p = PhysAddr::new(0x20_0000);
        let ro =
            PageTableEntry::from_mapping(p, PagePerms::ReadOnly, PageUser::Supervisor).unwrap();
        assert!(ro.is_present() && !ro.is_writable() && !ro.is_executable() && !ro.is_user());

        let rw = PageTableEntry::from_mapping(p, PagePerms::ReadWrite, PageUser::User).unwrap();
        assert!(rw.is_present() && rw.is_writable() && !rw.is_executable() && rw.is_user());

        let rx = PageTableEntry::from_mapping(p, PagePerms::ReadExecute, PageUser::User).unwrap();
        assert!(rx.is_present() && !rx.is_writable() && rx.is_executable() && rx.is_user());

        assert_eq!(
            PageTableEntry::from_mapping(
                PhysAddr::new(0x1001),
                PagePerms::ReadOnly,
                PageUser::Supervisor
            ),
            Err(VmmError::UnalignedAddress)
        );
    }

    #[test]
    fn vaddr_index_extraction() {
        assert_eq!(
            vaddr_indices(VirtAddr::new(0xFFFF_FFFF_8000_0000)),
            (511, 510, 0, 0)
        );
        assert_eq!(
            vaddr_indices(VirtAddr::new(0x0000_7FFF_FFFF_F000)),
            (255, 511, 511, 511)
        );
    }
}
