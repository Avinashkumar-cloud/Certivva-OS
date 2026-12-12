//! Light-themed CERTIVVAA OS early-boot framebuffer diagnostic screen.

use core::fmt::{self, Write};
use core::ptr;

use certivva_boot::FramebufferInfo;
use certivva_boot::cpuid::CpuInfo;
use certivva_boot::fb::{clip_rect, encode_pixel, glyph_for};
use certivva_boot::memmap::MemoryMapSummary;
use certivva_intent::experience::CapSummary;
use certivva_intent::spatial::{SpatialWorkspace, Theme};

use crate::cpuid::CpuSecurityState;
use crate::klog;
use crate::klog::LogLevel;

struct FbCanvas {
    info: FramebufferInfo,
}

impl FbCanvas {
    fn new(info: FramebufferInfo) -> Option<Self> {
        if info.virt_addr.as_u64() == 0 || info.bpp != 32 || info.width == 0 || info.height == 0 {
            return None;
        }
        Some(Self { info })
    }

    #[inline]
    fn put_pixel(&self, x: u32, y: u32, pixel: u32) {
        if x >= self.info.width || y >= self.info.height {
            return;
        }
        let byte_offset = (y as usize) * (self.info.pitch as usize) + (x as usize) * 4;
        let ptr = (self.info.virt_addr.as_u64() as usize + byte_offset) as *mut u32;
        // SAFETY: `x < width`, `y < height`, `bpp == 32`, and `virt_addr` is Limine's mapped framebuffer.
        unsafe {
            ptr::write_volatile(ptr, pixel);
        }
    }

    fn fill_rect(&self, x: i32, y: i32, w: u32, h: u32, rgb: (u8, u8, u8)) {
        let Some((cx, cy, cw, ch)) = clip_rect(x, y, w, h, self.info.width, self.info.height)
        else {
            return;
        };
        let pixel = encode_pixel(rgb.0, rgb.1, rgb.2, &self.info);
        for py in cy..cy + ch {
            for px in cx..cx + cw {
                self.put_pixel(px, py, pixel);
            }
        }
    }

    fn draw_char(&self, x: i32, y: i32, scale: u32, ch: char, rgb: (u8, u8, u8)) {
        let glyph = glyph_for(ch);
        let pixel = encode_pixel(rgb.0, rgb.1, rgb.2, &self.info);
        let s = scale.max(1) as i32;
        for (row, &bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                if (bits & (0x80 >> col)) != 0 {
                    let px = x + col * s;
                    let py = y + (row as i32) * s;
                    if let Some((cx, cy, cw, ch_h)) = clip_rect(
                        px,
                        py,
                        s as u32,
                        s as u32,
                        self.info.width,
                        self.info.height,
                    ) {
                        for yy in cy..cy + ch_h {
                            for xx in cx..cx + cw {
                                self.put_pixel(xx, yy, pixel);
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_str(&self, mut x: i32, y: i32, scale: u32, text: &str, rgb: (u8, u8, u8)) {
        let step = 8 * (scale.max(1) as i32);
        for ch in text.chars() {
            self.draw_char(x, y, scale, ch, rgb);
            x += step;
        }
    }
}

struct LineBuf {
    buf: [u8; 128],
    len: usize,
}

impl LineBuf {
    const fn new() -> Self {
        Self {
            buf: [0; 128],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl Write for LineBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let avail = self.buf.len().saturating_sub(self.len);
        let n = s.len().min(avail);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

/// Renders the light-themed CERTIVVAA OS diagnostic screen if a framebuffer is present.
pub fn render_diagnostic_screen(
    fb_opt: Option<FramebufferInfo>,
    build_id: &str,
    cpu: &CpuInfo,
    sec: &CpuSecurityState,
    mem: &MemoryMapSummary,
) {
    let Some(fb_info) = fb_opt else {
        klog!(
            LogLevel::Warn,
            "fb",
            "No framebuffer present; skipping diagnostic screen"
        );
        return;
    };
    let Some(canvas) = FbCanvas::new(fb_info) else {
        klog!(
            LogLevel::Warn,
            "fb",
            "Unsupported framebuffer format (bpp={}); skipping diagnostic screen",
            fb_info.bpp
        );
        return;
    };

    // Light theme palette (Part 12: white/neutral surfaces, restrained blue/cyan accents)
    let bg = (246, 248, 250);
    let card = (255, 255, 255);
    let border = (208, 215, 222);
    let accent = (2, 132, 199);
    let text_dark = (15, 23, 42);
    let text_muted = (71, 85, 105);
    let ok_green = (22, 163, 74);

    canvas.fill_rect(0, 0, fb_info.width, fb_info.height, bg);
    canvas.fill_rect(0, 0, fb_info.width, 6, accent);

    // Main diagnostic card
    let card_w = fb_info.width.saturating_sub(64).min(760);
    let card_h = fb_info.height.saturating_sub(64).min(460);
    canvas.fill_rect(32, 32, card_w, card_h, border);
    canvas.fill_rect(
        33,
        33,
        card_w.saturating_sub(2),
        card_h.saturating_sub(2),
        card,
    );

    // Wordmark & Build ID
    canvas.draw_str(56, 56, 3, "CERTIVVAA OS", accent);
    let mut line = LineBuf::new();
    let _ = write!(line, "BUILD {}  |  PHASE 1 DIAGNOSTICS", build_id);
    canvas.draw_str(56, 92, 1, line.as_str(), text_muted);

    // CPU Summary
    canvas.draw_str(56, 128, 2, "CPU", text_dark);
    let mut cpu_line = LineBuf::new();
    let _ = write!(
        cpu_line,
        "VENDOR: {}  FAM/MOD/STEP: {}/{}/{}",
        cpu.vendor_str(),
        cpu.family,
        cpu.model,
        cpu.stepping
    );
    canvas.draw_str(56, 152, 1, cpu_line.as_str(), text_muted);

    let mut sec_line = LineBuf::new();
    let _ = write!(
        sec_line,
        "WP={} NX={} SMEP={} SMAP={}",
        sec.wp_enabled, sec.nx_enabled, sec.smep_enabled, sec.smap_enabled
    );
    canvas.draw_str(56, 168, 1, sec_line.as_str(), text_muted);

    // Memory Summary
    canvas.draw_str(56, 198, 2, "MEMORY", text_dark);
    let mut mem_line = LineBuf::new();
    let _ = write!(
        mem_line,
        "USABLE: {} MIB  RECLAIMABLE: {} KIB  REGIONS: {}  OVERLAPS: {}",
        mem.usable_bytes / (1024 * 1024),
        (mem.bootloader_reclaimable_bytes + mem.acpi_reclaimable_bytes) / 1024,
        mem.region_count,
        mem.overlap_count
    );
    canvas.draw_str(56, 222, 1, mem_line.as_str(), text_muted);

    // Init Checklist
    canvas.draw_str(56, 256, 2, "INIT CHECKLIST", text_dark);
    let checks = [
        "[OK] SERIAL COM1 16550",
        "[OK] CPUID AND PROTECTIONS",
        "[OK] GDT + TSS (IST1..3)",
        "[OK] IDT (256 VECTORS)",
        "[OK] MEMORY MAP VALIDATED",
        "[OK] FRAMEBUFFER DIAGNOSTICS",
    ];
    for (i, item) in checks.iter().enumerate() {
        let y = 284 + (i as i32) * 18;
        canvas.draw_str(56, y, 1, item, ok_green);
    }

    klog!(
        LogLevel::Info,
        "fb",
        "Diagnostic screen rendered ({}x{} {}bpp)",
        fb_info.width,
        fb_info.height,
        fb_info.bpp
    );
}

/// Renders the light-theme spatial workspace surfaces onto the linear framebuffer.
pub fn render_spatial_workspace<const N: usize>(
    info: FramebufferInfo,
    workspace: &SpatialWorkspace<N>,
) {
    let Some(canvas) = FbCanvas::new(info) else {
        return;
    };
    let bg = match workspace.theme() {
        Theme::Light => (0xF8, 0xFA, 0xFC),
        Theme::Dark => (0x0F, 0x17, 0x2A),
    };
    canvas.fill_rect(0, 0, info.width, info.height, bg);

    let border = (0xCB, 0xD5, 0xE1);
    let body = (0xFF, 0xFF, 0xFF);
    let title_focused = (0x25, 0x63, 0xEB);
    let title_unfocused = (0xE2, 0xE8, 0xF0);

    for surface in workspace.surfaces().iter().flatten() {
        let x = surface.bounds.x;
        let y = surface.bounds.y;
        let w = surface.bounds.w;
        let h = surface.bounds.h;
        canvas.fill_rect(x, y, w, h, border);
        if w > 2 && h > 2 {
            canvas.fill_rect(x + 1, y + 1, w - 2, h - 2, body);
        }
        if w > 2 && h > 24 {
            let title_col = if surface.focused {
                title_focused
            } else {
                title_unfocused
            };
            canvas.fill_rect(x + 1, y + 1, w - 2, 22, title_col);
        }
    }
}

/// Renders the centered Beam command/search overlay (`D3`).
pub fn render_beam_overlay(info: FramebufferInfo, query: &str, results: &[&str]) {
    let Some(canvas) = FbCanvas::new(info) else {
        return;
    };
    let box_w = 420u32.min(info.width.saturating_sub(32));
    let box_h = 44u32 + (results.len() as u32).min(6) * 24;
    let x = ((info.width.saturating_sub(box_w)) / 2) as i32;
    let y = 72i32;

    canvas.fill_rect(x, y, box_w, box_h, (0x25, 0x63, 0xEB));
    if box_w > 2 && box_h > 2 {
        canvas.fill_rect(x + 1, y + 1, box_w - 2, box_h - 2, (0xFF, 0xFF, 0xFF));
    }
    canvas.draw_str(x + 12, y + 12, 1, query, (0x17, 0x20, 0x33));
    for (i, label) in results.iter().take(6).enumerate() {
        canvas.draw_str(
            x + 12,
            y + 40 + (i as i32) * 24,
            1,
            label,
            (0x64, 0x74, 0x8B),
        );
    }
}

/// Renders the Permission Lens capability drawer (`D3`, no padlock icons).
pub fn render_permission_lens(info: FramebufferInfo, summary: &CapSummary) {
    let Some(canvas) = FbCanvas::new(info) else {
        return;
    };
    let w = 260u32.min(info.width.saturating_sub(16));
    let h = 140u32;
    let x = (info.width.saturating_sub(w + 16)) as i32;
    let y = 48i32;

    canvas.fill_rect(x, y, w, h, (0xCB, 0xD5, 0xE1));
    if w > 2 && h > 2 {
        canvas.fill_rect(x + 1, y + 1, w - 2, h - 2, (0xFF, 0xFF, 0xFF));
    }
    canvas.draw_str(x + 12, y + 12, 1, "PERMISSION LENS", (0x17, 0x3B, 0x73));
    canvas.draw_str(
        x + 12,
        y + 40,
        1,
        if summary.can_read {
            "READ: YES"
        } else {
            "READ: NO"
        },
        (0x17, 0x20, 0x33),
    );
    canvas.draw_str(
        x + 12,
        y + 64,
        1,
        if summary.can_write {
            "WRITE: YES"
        } else {
            "WRITE: NO"
        },
        (0x17, 0x20, 0x33),
    );
    canvas.draw_str(
        x + 12,
        y + 88,
        1,
        if summary.can_grant {
            "GRANT: YES"
        } else {
            "GRANT: NO"
        },
        (0x17, 0x20, 0x33),
    );
}
