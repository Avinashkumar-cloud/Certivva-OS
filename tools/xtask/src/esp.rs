//! Deterministic, rootless FAT32 EFI System Partition (ESP) image builder.
//!
//! Produces a 32 MiB MBR-partitioned image with an EFI System Partition (`0xEF`)
//! at LBA 2048 using fixed timestamps so identical inputs yield identical SHA-256 hashes.

const SECTOR_SIZE: usize = 512;
const TOTAL_SECTORS: usize = 131_072; // 64 MiB (>= 65,525 clusters required for valid FAT32)
const PART_START_LBA: usize = 2048;
const PART_SECTORS: usize = TOTAL_SECTORS - PART_START_LBA; // 129,024 sectors
const RESERVED_SECTORS: usize = 32;
const NUM_FATS: usize = 2;
const SECTORS_PER_CLUSTER: usize = 1; // 512-byte clusters (~126,944 clusters)
// FAT entries needed <= 131,072; 4 bytes/entry => <= 524,288 bytes => 1024 sectors.
const SECTORS_PER_FAT: usize = 1024;
const DATA_START_SECTOR: usize = PART_START_LBA + RESERVED_SECTORS + NUM_FATS * SECTORS_PER_FAT;

pub struct EspFile<'a> {
    pub path: &'a str, // e.g. "EFI/BOOT/BOOTX64.EFI"
    pub data: &'a [u8],
}

pub fn build_esp_image(files: &[EspFile<'_>]) -> Result<Vec<u8>, String> {
    let mut img = vec![0u8; TOTAL_SECTORS * SECTOR_SIZE];

    // 1. MBR at LBA 0
    write_mbr(&mut img[..SECTOR_SIZE]);

    // 2. FAT32 BPB at PART_START_LBA
    let part_off = PART_START_LBA * SECTOR_SIZE;
    write_bpb(&mut img[part_off..part_off + SECTOR_SIZE]);
    write_fsinfo(&mut img[part_off + SECTOR_SIZE..part_off + 2 * SECTOR_SIZE]);
    // Backup boot sector at sector 6 of partition
    let (bpb_src, rest) = img.split_at_mut(part_off + 6 * SECTOR_SIZE);
    rest[..SECTOR_SIZE].copy_from_slice(&bpb_src[part_off..part_off + SECTOR_SIZE]);

    // 3. Allocate clusters starting at cluster 2 (root directory)
    let mut allocator = FatAllocator::new(&mut img);
    let root_cluster = allocator.alloc_chain(1)?;
    debug_assert_eq!(root_cluster, 2);

    // Build directory tree in memory: root -> { EFI -> { BOOT -> BOOTX64.EFI }, boot -> { ... } }
    let mut root_entries: Vec<DirEntrySpec> = Vec::new();
    let mut efi_entries: Vec<DirEntrySpec> = Vec::new();
    let mut efi_boot_entries: Vec<DirEntrySpec> = Vec::new();
    let mut boot_entries: Vec<DirEntrySpec> = Vec::new();

    for file in files {
        let cluster = if file.data.is_empty() {
            0
        } else {
            let clusters_needed = file.data.len().div_ceil(SECTOR_SIZE);
            let start = allocator.alloc_chain(clusters_needed)?;
            allocator.write_chain(start, file.data);
            start
        };

        let parts: Vec<&str> = file.path.split('/').collect();
        match parts.as_slice() {
            ["EFI", "BOOT", name] => {
                efi_boot_entries.push(DirEntrySpec::file(name, cluster, file.data.len() as u32)?);
            }
            ["boot", name] => {
                boot_entries.push(DirEntrySpec::file(name, cluster, file.data.len() as u32)?);
            }
            [name] => {
                root_entries.push(DirEntrySpec::file(name, cluster, file.data.len() as u32)?);
            }
            _ => {
                return Err(format!("unsupported ESP path layout: {}", file.path));
            }
        }
    }

    if !efi_boot_entries.is_empty() {
        let efi_boot_cluster = allocator.write_dir(&efi_boot_entries, 0)?; // parent patched below
        let efi_cluster = allocator.alloc_chain(1)?;
        // Patch `..` of EFI/BOOT to point to `EFI`
        allocator.patch_dotdot(efi_boot_cluster, efi_cluster);
        efi_entries.push(DirEntrySpec::dir("BOOT", efi_boot_cluster)?);
        let efi_dir_bytes = encode_dir(&efi_entries, efi_cluster, root_cluster);
        allocator.write_chain(efi_cluster, &efi_dir_bytes);
        root_entries.push(DirEntrySpec::dir("EFI", efi_cluster)?);
    }

    if !boot_entries.is_empty() {
        let boot_cluster = allocator.write_dir(&boot_entries, root_cluster)?;
        root_entries.push(DirEntrySpec::dir("BOOT", boot_cluster)?);
    }

    let root_bytes = encode_dir(&root_entries, root_cluster, root_cluster);
    allocator.write_chain(root_cluster, &root_bytes);

    // Mirror FAT 0 to FAT 1
    let fat0_off = (PART_START_LBA + RESERVED_SECTORS) * SECTOR_SIZE;
    let fat_len = SECTORS_PER_FAT * SECTOR_SIZE;
    let (left, right) = img.split_at_mut(fat0_off + fat_len);
    right[..fat_len].copy_from_slice(&left[fat0_off..fat0_off + fat_len]);

    Ok(img)
}

fn write_mbr(mbr: &mut [u8]) {
    let p = &mut mbr[446..462];
    p[0] = 0x00; // non-bootable (UEFI ignores active flag)
    p[1..4].copy_from_slice(&[0xFE, 0xFF, 0xFF]);
    p[4] = 0xEF; // EFI System Partition
    p[5..8].copy_from_slice(&[0xFE, 0xFF, 0xFF]);
    p[8..12].copy_from_slice(&(PART_START_LBA as u32).to_le_bytes());
    p[12..16].copy_from_slice(&(PART_SECTORS as u32).to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;
}

fn write_bpb(bpb: &mut [u8]) {
    bpb[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
    bpb[3..11].copy_from_slice(b"CERTIVVA");
    bpb[11..13].copy_from_slice(&(SECTOR_SIZE as u16).to_le_bytes());
    bpb[13] = SECTORS_PER_CLUSTER as u8;
    bpb[14..16].copy_from_slice(&(RESERVED_SECTORS as u16).to_le_bytes());
    bpb[16] = NUM_FATS as u8;
    // root_entry_count = 0, total_sectors_16 = 0
    bpb[21] = 0xF8; // fixed disk
    bpb[24..26].copy_from_slice(&63u16.to_le_bytes());
    bpb[26..28].copy_from_slice(&255u16.to_le_bytes());
    bpb[28..32].copy_from_slice(&(PART_START_LBA as u32).to_le_bytes());
    bpb[32..36].copy_from_slice(&(PART_SECTORS as u32).to_le_bytes());
    bpb[36..40].copy_from_slice(&(SECTORS_PER_FAT as u32).to_le_bytes());
    bpb[44..48].copy_from_slice(&2u32.to_le_bytes()); // root cluster
    bpb[48..50].copy_from_slice(&1u16.to_le_bytes()); // FSInfo sector
    bpb[50..52].copy_from_slice(&6u16.to_le_bytes()); // backup boot sector
    bpb[64] = 0x80;
    bpb[66] = 0x29;
    bpb[67..71].copy_from_slice(&0x2026_1211u32.to_le_bytes());
    bpb[71..82].copy_from_slice(b"CERTIVVAESP");
    bpb[82..90].copy_from_slice(b"FAT32   ");
    bpb[510] = 0x55;
    bpb[511] = 0xAA;
}

fn write_fsinfo(fsi: &mut [u8]) {
    fsi[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes());
    fsi[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes());
    fsi[488..492].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    fsi[492..496].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    fsi[510] = 0x55;
    fsi[511] = 0xAA;
}

struct FatAllocator<'a> {
    img: &'a mut [u8],
    next_cluster: u32,
}

impl<'a> FatAllocator<'a> {
    fn new(img: &'a mut [u8]) -> Self {
        let mut alloc = Self {
            img,
            next_cluster: 2,
        };
        // FAT[0] and FAT[1] reserved entries
        alloc.set_fat(0, 0x0FFF_FFF8);
        alloc.set_fat(1, 0x0FFF_FFFF);
        alloc
    }

    fn set_fat(&mut self, cluster: u32, val: u32) {
        let fat0_off = (PART_START_LBA + RESERVED_SECTORS) * SECTOR_SIZE;
        let off = fat0_off + (cluster as usize) * 4;
        self.img[off..off + 4].copy_from_slice(&val.to_le_bytes());
    }

    fn alloc_chain(&mut self, count: usize) -> Result<u32, String> {
        let max_clusters = (TOTAL_SECTORS - DATA_START_SECTOR) + 2;
        if (self.next_cluster as usize) + count > max_clusters {
            return Err("ESP image out of clusters".to_string());
        }
        let first = self.next_cluster;
        for i in 0..count {
            let cur = first + i as u32;
            let next = if i + 1 == count { 0x0FFF_FFFF } else { cur + 1 };
            self.set_fat(cur, next);
        }
        self.next_cluster += count as u32;
        Ok(first)
    }

    fn cluster_offset(cluster: u32) -> usize {
        (DATA_START_SECTOR + (cluster as usize - 2) * SECTORS_PER_CLUSTER) * SECTOR_SIZE
    }

    fn write_chain(&mut self, start_cluster: u32, data: &[u8]) {
        for (i, chunk) in data.chunks(SECTOR_SIZE).enumerate() {
            let off = Self::cluster_offset(start_cluster + i as u32);
            self.img[off..off + chunk.len()].copy_from_slice(chunk);
        }
    }

    fn write_dir(&mut self, entries: &[DirEntrySpec], parent_cluster: u32) -> Result<u32, String> {
        let cluster = self.alloc_chain(1)?;
        let bytes = encode_dir(entries, cluster, parent_cluster);
        self.write_chain(cluster, &bytes);
        Ok(cluster)
    }

    fn patch_dotdot(&mut self, dir_cluster: u32, parent_cluster: u32) {
        let off = Self::cluster_offset(dir_cluster) + 32; // second 32-byte entry is `..`
        self.img[off + 20..off + 22]
            .copy_from_slice(&((parent_cluster >> 16) as u16).to_le_bytes());
        self.img[off + 26..off + 28]
            .copy_from_slice(&((parent_cluster & 0xFFFF) as u16).to_le_bytes());
    }
}

struct DirEntrySpec {
    short_name: [u8; 11],
    lfn_name: Option<String>,
    attr: u8,
    cluster: u32,
    size: u32,
}

impl DirEntrySpec {
    fn dir(name: &str, cluster: u32) -> Result<Self, String> {
        Ok(Self {
            short_name: make_short_name(name)?,
            lfn_name: None,
            attr: 0x10,
            cluster,
            size: 0,
        })
    }

    fn file(name: &str, cluster: u32, size: u32) -> Result<Self, String> {
        let short_name = make_short_name(name)?;
        let needs_lfn = !is_exact_83_upper(name);
        Ok(Self {
            short_name,
            lfn_name: if needs_lfn {
                Some(name.to_string())
            } else {
                None
            },
            attr: 0x20,
            cluster,
            size,
        })
    }
}

fn is_exact_83_upper(name: &str) -> bool {
    let mut parts = name.split('.');
    let stem = parts.next().unwrap_or("");
    let ext = parts.next();
    if parts.next().is_some() {
        return false;
    }
    stem.len() <= 8
        && ext.is_none_or(|e| e.len() <= 3)
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'.')
}

fn make_short_name(name: &str) -> Result<[u8; 11], String> {
    let mut out = [b' '; 11];
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s, e),
        None => (name, ""),
    };
    let clean_stem: Vec<u8> = stem
        .bytes()
        .filter(|b| b.is_ascii_alphanumeric())
        .map(|b| b.to_ascii_uppercase())
        .collect();
    if clean_stem.is_empty() {
        return Err(format!("invalid FAT32 filename: {name}"));
    }
    if clean_stem.len() <= 8 {
        out[..clean_stem.len()].copy_from_slice(&clean_stem);
    } else {
        out[..6].copy_from_slice(&clean_stem[..6]);
        out[6] = b'~';
        out[7] = b'1';
    }
    let clean_ext: Vec<u8> = ext
        .bytes()
        .filter(|b| b.is_ascii_alphanumeric())
        .map(|b| b.to_ascii_uppercase())
        .take(3)
        .collect();
    out[8..8 + clean_ext.len()].copy_from_slice(&clean_ext);
    Ok(out)
}

fn lfn_checksum(short: &[u8; 11]) -> u8 {
    let mut sum: u8 = 0;
    for &b in short {
        sum = sum.rotate_right(1).wrapping_add(b);
    }
    sum
}

fn encode_dir(entries: &[DirEntrySpec], self_cluster: u32, parent_cluster: u32) -> Vec<u8> {
    let mut out = Vec::new();
    if self_cluster != 2 {
        let mut dot = [b' '; 11];
        dot[0] = b'.';
        out.extend_from_slice(&encode_83(&dot, 0x10, self_cluster, 0));
        let mut dotdot = [b' '; 11];
        dotdot[0] = b'.';
        dotdot[1] = b'.';
        let p = if parent_cluster == 2 {
            0
        } else {
            parent_cluster
        };
        out.extend_from_slice(&encode_83(&dotdot, 0x10, p, 0));
    }

    for entry in entries {
        if let Some(lfn) = &entry.lfn_name {
            let cksum = lfn_checksum(&entry.short_name);
            let utf16: Vec<u16> = lfn.encode_utf16().collect();
            let chunks: Vec<&[u16]> = utf16.chunks(13).collect();
            for (idx, chunk) in chunks.iter().enumerate().rev() {
                let seq = (idx + 1) as u8 | if idx + 1 == chunks.len() { 0x40 } else { 0 };
                out.extend_from_slice(&encode_lfn(seq, chunk, cksum));
            }
        }
        out.extend_from_slice(&encode_83(
            &entry.short_name,
            entry.attr,
            entry.cluster,
            entry.size,
        ));
    }
    out.resize(SECTOR_SIZE, 0);
    out
}

fn encode_83(name: &[u8; 11], attr: u8, cluster: u32, size: u32) -> [u8; 32] {
    let mut e = [0u8; 32];
    e[0..11].copy_from_slice(name);
    e[11] = attr;
    e[20..22].copy_from_slice(&((cluster >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&((cluster & 0xFFFF) as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    e
}

fn encode_lfn(seq: u8, chars: &[u16], cksum: u8) -> [u8; 32] {
    let mut padded = [0xFFFFu16; 13];
    for (i, &c) in chars.iter().enumerate() {
        padded[i] = c;
    }
    if chars.len() < 13 {
        padded[chars.len()] = 0x0000;
    }
    let mut e = [0u8; 32];
    e[0] = seq;
    for i in 0..5 {
        e[1 + i * 2..3 + i * 2].copy_from_slice(&padded[i].to_le_bytes());
    }
    e[11] = 0x0F;
    e[13] = cksum;
    for i in 0..6 {
        e[14 + i * 2..16 + i * 2].copy_from_slice(&padded[5 + i].to_le_bytes());
    }
    for i in 0..2 {
        e[28 + i * 2..30 + i * 2].copy_from_slice(&padded[11 + i].to_le_bytes());
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esp_image_has_valid_mbr_bpb_and_is_deterministic() {
        let files = [
            EspFile {
                path: "EFI/BOOT/BOOTX64.EFI",
                data: b"EFI_STUB",
            },
            EspFile {
                path: "boot/limine.conf",
                data: b"timeout: 0\n",
            },
            EspFile {
                path: "boot/certivva-kernel",
                data: b"\x7fELF",
            },
        ];

        let img1 = build_esp_image(&files).expect("first ESP build");
        let img2 = build_esp_image(&files).expect("second ESP build");

        assert_eq!(img1, img2, "ESP image must be byte-for-byte deterministic");
        assert_eq!(&img1[510..512], &[0x55, 0xAA]);
        assert_eq!(img1[450], 0xEF);
        let bpb = PART_START_LBA * SECTOR_SIZE;
        assert_eq!(&img1[bpb + 82..bpb + 90], b"FAT32   ");
        assert_eq!(&img1[bpb + 510..bpb + 512], &[0x55, 0xAA]);
    }
}
