//! Coalescing free-list kernel heap allocator (`no_std`, host-testable).

use core::alloc::Layout;
use core::ptr::{self, NonNull};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeapStats {
    pub total_bytes: usize,
    pub used_bytes: usize,
    pub free_bytes: usize,
    pub alloc_count: usize,
    pub dealloc_count: usize,
}

#[repr(C)]
struct FreeNode {
    size: usize,
    next: Option<NonNull<FreeNode>>,
}

pub struct HeapAllocator {
    head: Option<NonNull<FreeNode>>,
    total_bytes: usize,
    used_bytes: usize,
    alloc_count: usize,
    dealloc_count: usize,
}

// SAFETY: `HeapAllocator` is synchronized externally by an interrupt-safe lock.
unsafe impl Send for HeapAllocator {}

impl HeapAllocator {
    pub const fn empty() -> Self {
        Self {
            head: None,
            total_bytes: 0,
            used_bytes: 0,
            alloc_count: 0,
            dealloc_count: 0,
        }
    }

    /// Initializes the heap over `[start .. start + size)`.
    ///
    /// # Safety
    /// Caller must guarantee `[start .. start + size)` is valid, writable, and exclusively owned.
    pub unsafe fn init(&mut self, start: usize, size: usize) {
        let align = core::mem::align_of::<FreeNode>();
        let aligned_start = (start + align - 1) & !(align - 1);
        let lost = aligned_start.saturating_sub(start);
        let usable = size.saturating_sub(lost);
        if usable < core::mem::size_of::<FreeNode>() {
            return;
        }
        let node = aligned_start as *mut FreeNode;
        // SAFETY: `aligned_start..aligned_start+usable` is valid and writable per caller.
        unsafe {
            ptr::write(
                node,
                FreeNode {
                    size: usable,
                    next: None,
                },
            );
        }
        self.head = NonNull::new(node);
        self.total_bytes = usable;
        self.used_bytes = 0;
        self.alloc_count = 0;
        self.dealloc_count = 0;
    }

    pub fn stats(&self) -> HeapStats {
        HeapStats {
            total_bytes: self.total_bytes,
            used_bytes: self.used_bytes,
            free_bytes: self.total_bytes.saturating_sub(self.used_bytes),
            alloc_count: self.alloc_count,
            dealloc_count: self.dealloc_count,
        }
    }

    pub fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let min_size = core::mem::size_of::<FreeNode>();
        let req_size = layout.size().max(min_size);
        let req_align = layout.align().max(core::mem::align_of::<FreeNode>());

        let mut prev: Option<NonNull<FreeNode>> = None;
        let mut cur = self.head;

        while let Some(node_ptr) = cur {
            // SAFETY: `node_ptr` is a valid free block in our heap.
            let node = unsafe { node_ptr.as_ref() };
            let block_start = node_ptr.as_ptr() as usize;
            let block_end = block_start + node.size;
            let alloc_start = (block_start + req_align - 1) & !(req_align - 1);
            let alloc_end = match alloc_start.checked_add(req_size) {
                Some(e) if e <= block_end => e,
                _ => {
                    prev = cur;
                    cur = node.next;
                    continue;
                }
            };

            let front_pad = alloc_start - block_start;
            let back_pad = block_end - alloc_end;

            // If front_pad is too small to hold a FreeNode, we cannot split the front.
            if front_pad > 0 && front_pad < min_size {
                prev = cur;
                cur = node.next;
                continue;
            }

            let next_node = node.next;
            let mut replacement: Option<NonNull<FreeNode>> = next_node;

            if back_pad >= min_size {
                let back_ptr = alloc_end as *mut FreeNode;
                // SAFETY: `alloc_end..block_end` is >= `min_size` and within the free block.
                unsafe {
                    ptr::write(
                        back_ptr,
                        FreeNode {
                            size: back_pad,
                            next: next_node,
                        },
                    );
                }
                replacement = NonNull::new(back_ptr);
            }

            if front_pad >= min_size {
                let front_ptr = block_start as *mut FreeNode;
                // SAFETY: `block_start..alloc_start` is >= `min_size`.
                unsafe {
                    ptr::write(
                        front_ptr,
                        FreeNode {
                            size: front_pad,
                            next: replacement,
                        },
                    );
                }
                replacement = NonNull::new(front_ptr);
            }

            match prev {
                None => self.head = replacement,
                Some(mut p) => {
                    // SAFETY: `p` is a valid previous node in the free list.
                    unsafe { p.as_mut().next = replacement };
                }
            }

            let actual_used = if back_pad >= min_size {
                req_size
            } else {
                req_size + back_pad
            };
            self.used_bytes += actual_used;
            self.alloc_count += 1;
            return alloc_start as *mut u8;
        }

        ptr::null_mut()
    }

    /// # Safety
    /// `ptr` must have been returned by `Self::alloc` with the same `layout` and not yet freed.
    pub unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        if ptr.is_null() {
            return;
        }
        let min_size = core::mem::size_of::<FreeNode>();
        let size = layout.size().max(min_size);
        let addr = ptr as usize;

        // Insert sorted by address and coalesce with adjacent neighbors.
        let mut prev: Option<NonNull<FreeNode>> = None;
        let mut cur = self.head;
        while let Some(c) = cur {
            if (c.as_ptr() as usize) > addr {
                break;
            }
            prev = cur;
            // SAFETY: `c` is a valid node in the free list.
            cur = unsafe { c.as_ref().next };
        }

        let new_ptr = addr as *mut FreeNode;
        // SAFETY: `ptr` is a valid freed block of at least `min_size` bytes.
        unsafe { ptr::write(new_ptr, FreeNode { size, next: cur }) };
        let mut new_nn = NonNull::new(new_ptr).expect("non-null");

        // Coalesce with `cur` (next)
        if let Some(next_nn) = cur
            && addr + size == next_nn.as_ptr() as usize
        {
            // SAFETY: `next_nn` is adjacent and valid.
            unsafe {
                let next_ref = next_nn.as_ref();
                new_nn.as_mut().size += next_ref.size;
                new_nn.as_mut().next = next_ref.next;
            }
        }

        // Link to `prev` and coalesce if adjacent
        match prev {
            None => self.head = Some(new_nn),
            Some(mut p_nn) => {
                // SAFETY: `p_nn` is valid.
                unsafe {
                    let p_addr = p_nn.as_ptr() as usize;
                    if p_addr + p_nn.as_ref().size == addr {
                        let new_ref = new_nn.as_ref();
                        p_nn.as_mut().size += new_ref.size;
                        p_nn.as_mut().next = new_ref.next;
                    } else {
                        p_nn.as_mut().next = Some(new_nn);
                    }
                }
            }
        }

        self.used_bytes = self.used_bytes.saturating_sub(size);
        self.dealloc_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_dealloc_and_coalesce() {
        let mut buf = [0u64; 512]; // 4096 bytes
        let mut heap = HeapAllocator::empty();
        // SAFETY: `buf` is 4096 bytes, 8-byte aligned, exclusively owned by this test.
        unsafe { heap.init(buf.as_mut_ptr() as usize, 4096) };

        let l1 = Layout::from_size_align(64, 16).unwrap();
        let l2 = Layout::from_size_align(128, 64).unwrap();
        let p1 = heap.alloc(l1);
        let p2 = heap.alloc(l2);
        assert!(!p1.is_null() && !p2.is_null());
        assert_eq!((p2 as usize) % 64, 0);

        // SAFETY: `p1` and `p2` were allocated with `l1` and `l2`.
        unsafe {
            heap.dealloc(p1, l1);
            heap.dealloc(p2, l2);
        }
        assert_eq!(heap.stats().used_bytes, 0);

        // Full coalesced block should satisfy a large allocation.
        let big = Layout::from_size_align(3800, 16).unwrap();
        let p3 = heap.alloc(big);
        assert!(!p3.is_null());
    }

    #[test]
    fn exhaustion_returns_null() {
        let mut buf = [0u64; 64]; // 512 bytes
        let mut heap = HeapAllocator::empty();
        // SAFETY: `buf` is 512 bytes, exclusively owned.
        unsafe { heap.init(buf.as_mut_ptr() as usize, 512) };
        let too_big = Layout::from_size_align(1024, 8).unwrap();
        assert!(heap.alloc(too_big).is_null());
    }
}
