#![forbid(unsafe_op_in_unsafe_fn)]

//! Certivva OS build, image, and test runner (`ADR-0004`).

mod esp;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant};

use esp::{EspFile, build_esp_image};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("tools/xtask must live two levels below workspace root")
        .to_path_buf()
}

fn run_cmd(mut cmd: Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("failed to spawn {label}: {e}"))?;
    if !status.success() {
        return Err(format!("{label} exited with {status}"));
    }
    Ok(())
}

fn build_kernel(root: &Path, release: bool, features: &[&str]) -> Result<PathBuf, String> {
    let target_json = root.join("targets/x86_64-certivva-kernel.json");
    let linker_ld = root.join("kernel/linker.ld");
    let kernel_manifest = root.join("kernel/Cargo.toml");

    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .arg("build")
        .arg("--manifest-path")
        .arg(&kernel_manifest)
        .arg("--target")
        .arg(&target_json)
        .arg("-Z")
        .arg("json-target-spec")
        .arg("-Z")
        .arg("build-std=core,alloc")
        .arg("-Z")
        .arg("build-std-features=compiler-builtins-mem")
        .env(
            "CARGO_ENCODED_RUSTFLAGS",
            format!(
                "-C\x1flink-arg=-T{}\x1f-C\x1fforce-frame-pointers=yes",
                linker_ld.display()
            ),
        );

    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }
    if release {
        cmd.arg("--release");
    }

    run_cmd(cmd, "cargo build (certivva-kernel)")?;

    let profile = if release { "release" } else { "debug" };
    let elf = root
        .join("kernel/target/x86_64-certivva-kernel")
        .join(profile)
        .join("certivva-kernel");
    if !elf.exists() {
        return Err(format!(
            "expected kernel ELF not found at {}",
            elf.display()
        ));
    }
    println!("Built kernel ELF: {}", elf.display());
    Ok(elf)
}

fn lint_kernel(root: &Path) -> Result<(), String> {
    let target_json = root.join("targets/x86_64-certivva-kernel.json");
    let kernel_manifest = root.join("kernel/Cargo.toml");

    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .arg("clippy")
        .arg("--manifest-path")
        .arg(&kernel_manifest)
        .arg("--target")
        .arg(&target_json)
        .arg("-Z")
        .arg("json-target-spec")
        .arg("-Z")
        .arg("build-std=core,alloc")
        .arg("-Z")
        .arg("build-std-features=compiler-builtins-mem")
        .arg("--")
        .arg("-D")
        .arg("warnings");

    run_cmd(cmd, "cargo clippy (certivva-kernel)")
}

fn build_image(root: &Path, features: &[&str]) -> Result<PathBuf, String> {
    let kernel_elf = build_kernel(root, false, features)?;
    let limine_efi = root.join("boot/limine/BOOTX64.EFI");
    if !limine_efi.exists() {
        return Err(format!(
            "missing Limine UEFI binary at {} (download BOOTX64.EFI from Limine v8.x/v9.x release and record its SHA-256 in docs/architecture/dependencies.md)",
            limine_efi.display()
        ));
    }
    let limine_conf = root.join("boot/limine.conf");

    let efi_bytes = fs::read(&limine_efi).map_err(|e| format!("read BOOTX64.EFI: {e}"))?;
    let conf_bytes = fs::read(&limine_conf).map_err(|e| format!("read limine.conf: {e}"))?;
    let kernel_bytes = fs::read(&kernel_elf).map_err(|e| format!("read kernel ELF: {e}"))?;

    let esp_bytes = build_esp_image(&[
        EspFile {
            path: "EFI/BOOT/BOOTX64.EFI",
            data: &efi_bytes,
        },
        EspFile {
            path: "boot/limine.conf",
            data: &conf_bytes,
        },
        EspFile {
            path: "boot/certivva-kernel",
            data: &kernel_bytes,
        },
    ])?;

    let build_dir = root.join("build");
    fs::create_dir_all(&build_dir).map_err(|e| format!("create build/: {e}"))?;
    let img_path = build_dir.join("certivva-esp.img");
    fs::write(&img_path, esp_bytes).map_err(|e| format!("write ESP image: {e}"))?;
    println!("Built ESP image: {}", img_path.display());
    Ok(img_path)
}

fn find_qemu_and_ovmf() -> Result<(PathBuf, PathBuf), String> {
    let qemu = if let Ok(p) = env::var("QEMU_BIN") {
        PathBuf::from(p)
    } else if Path::new(r"C:\Program Files\qemu\qemu-system-x86_64.exe").exists() {
        PathBuf::from(r"C:\Program Files\qemu\qemu-system-x86_64.exe")
    } else {
        PathBuf::from("qemu-system-x86_64")
    };

    let ovmf_candidates = [
        env::var("OVMF_CODE").ok().map(PathBuf::from),
        Some(PathBuf::from(
            r"C:\Program Files\qemu\share\edk2-x86_64-code.fd",
        )),
        Some(PathBuf::from("/usr/share/OVMF/OVMF_CODE.fd")),
    ];
    let ovmf = ovmf_candidates
        .into_iter()
        .flatten()
        .find(|p| p.exists())
        .ok_or_else(|| "OVMF_CODE / edk2-x86_64-code.fd not found".to_string())?;

    Ok((qemu, ovmf))
}

#[derive(Clone, Copy)]
enum QemuMode {
    Interactive { debug: bool },
    TestBoot,
    TestBootMax,
    TestPanic,
    TestDoubleFault,
}

fn run_qemu(root: &Path, mode: QemuMode) -> Result<(), String> {
    let features: &[&str] = match mode {
        QemuMode::Interactive { .. } => &[],
        QemuMode::TestBoot | QemuMode::TestBootMax => &["boot-exit-test"],
        QemuMode::TestPanic => &["panic-test"],
        QemuMode::TestDoubleFault => &["double-fault-test"],
    };
    let img_path = build_image(root, features)?;
    let (qemu, ovmf) = find_qemu_and_ovmf()?;

    let mut cmd = Command::new(&qemu);
    cmd.arg("-machine")
        .arg("q35")
        .arg("-m")
        .arg("512M")
        .arg("-drive")
        .arg(format!(
            "if=pflash,format=raw,readonly=on,file={}",
            ovmf.display()
        ))
        .arg("-drive")
        .arg(format!("format=raw,file={}", img_path.display()))
        .arg("-no-reboot");

    if matches!(mode, QemuMode::Interactive { debug: true }) {
        cmd.arg("-no-shutdown")
            .arg("-s")
            .arg("-S")
            .arg("-d")
            .arg("int,cpu_reset");
    }

    if matches!(mode, QemuMode::Interactive { .. }) {
        cmd.arg("-serial").arg("stdio");
        return run_cmd(cmd, "qemu-system-x86_64");
    }

    if matches!(mode, QemuMode::TestBootMax) {
        cmd.arg("-cpu").arg("max");
    }

    let serial_log = root.join("build/serial-test.log");
    let _ = fs::remove_file(&serial_log);
    cmd.arg("-display")
        .arg("none")
        .arg("-serial")
        .arg(format!("file:{}", serial_log.display()))
        .arg("-device")
        .arg("isa-debug-exit,iobase=0xf4,iosize=0x04");

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn QEMU: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|e| format!("QEMU wait error: {e}"))?
        {
            let serial_output = fs::read_to_string(&serial_log).unwrap_or_default();
            print!("{serial_output}");
            return match (mode, status.code()) {
                (QemuMode::TestBoot | QemuMode::TestBootMax, Some(33)) => {
                    for marker in [
                        "CERTIVVA-TEST: PASS serial",
                        "CERTIVVA-TEST: PASS cpuid",
                        "CERTIVVA-TEST: PASS gdt",
                        "CERTIVVA-TEST: PASS idt",
                        "CERTIVVA-TEST: PASS memmap",
                        "CERTIVVA-TEST: PASS fb",
                        "CERTIVVA-TEST: PASS acpi",
                        "CERTIVVA-TEST: PASS pmm",
                        "CERTIVVA-TEST: PASS vmm",
                        "CERTIVVA-TEST: PASS heap",
                        "CERTIVVA-TEST: PASS task",
                        "CERTIVVA-TEST: PASS apic",
                        "CERTIVVA-TEST: PASS cap",
                        "CERTIVVA-TEST: PASS ipc",
                        "CERTIVVA-TEST: PASS ring3",
                        "CERTIVVA-BOOT: OK phase=1 build=",
                    ] {
                        if !serial_output.contains(marker) {
                            return Err(format!(
                                "QEMU exited 33 but serial marker '{marker}' was missing"
                            ));
                        }
                    }
                    println!("CERTIVVA-BOOT-ENTRY: OK (QEMU isa-debug-exit=33)");
                    Ok(())
                }
                (QemuMode::TestPanic, Some(63)) => {
                    for required in [
                        "=== KERNEL PANIC ===",
                        "deliberate M1.5 panic test",
                        "RSP=",
                        "Backtrace:",
                    ] {
                        if !serial_output.contains(required) {
                            return Err(format!(
                                "panic test missing '{required}' in serial output"
                            ));
                        }
                    }
                    if serial_output.contains("CERTIVVA-TEST: PASS serial")
                        || serial_output.contains("CERTIVVA-BOOT: OK")
                    {
                        return Err(
                            "negative check failed: success marker appeared during panic test"
                                .to_string(),
                        );
                    }
                    println!("CERTIVVA-TEST: PASS panic (QEMU isa-debug-exit=63)");
                    Ok(())
                }
                (QemuMode::TestDoubleFault, Some(67)) => {
                    for required in [
                        "#DF Double Fault",
                        "on_ist1=true",
                        "CERTIVVA-TEST: PASS double-fault",
                    ] {
                        if !serial_output.contains(required) {
                            return Err(format!(
                                "double-fault test missing '{required}' in serial output"
                            ));
                        }
                    }
                    if serial_output.contains("CERTIVVA-TEST: PASS serial")
                        || serial_output.contains("CERTIVVA-BOOT: OK")
                    {
                        return Err(
                            "negative check failed: boot success marker appeared during #DF test"
                                .to_string(),
                        );
                    }
                    println!("CERTIVVA-TEST: PASS double-fault (QEMU isa-debug-exit=67)");
                    Ok(())
                }
                (_, other) => Err(format!("QEMU exited with unexpected code {other:?}")),
            };
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            return Err("QEMU boot test timed out after 30s".to_string());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn run_gate_1(root: &Path) -> Result<(), String> {
    type GateCheck = (&'static str, fn(&Path) -> Result<(), String>);
    let checks: [GateCheck; 3] = [
        ("test-boot", |r| run_qemu(r, QemuMode::TestBoot)),
        ("test-panic", |r| run_qemu(r, QemuMode::TestPanic)),
        ("test-double-fault", |r| {
            run_qemu(r, QemuMode::TestDoubleFault)
        }),
    ];

    let mut results = Vec::new();
    let mut all_passed = true;
    for (name, func) in checks {
        let ok = func(root).is_ok();
        if !ok {
            all_passed = false;
        }
        results.push((name, ok));
    }

    let ev_dir = root.join("evidence/2026-12-12");
    fs::create_dir_all(&ev_dir).map_err(|e| format!("create evidence dir: {e}"))?;
    let gate_path = ev_dir.join("gate-1.json");

    let mut json = String::from(
        "{\n  \"gate\": 1,\n  \"date\": \"2026-12-12\",\n  \"accelerator\": \"QEMU TCG\",\n  \"checks\": [\n",
    );
    for (i, (name, ok)) in results.iter().enumerate() {
        let comma = if i + 1 < results.len() { "," } else { "" };
        json.push_str(&format!(
            "    {{ \"name\": \"{name}\", \"passed\": {ok} }}{comma}\n"
        ));
    }
    json.push_str(&format!("  ],\n  \"overall_passed\": {all_passed}\n}}\n"));
    fs::write(&gate_path, json).map_err(|e| format!("write gate-1.json: {e}"))?;
    println!("Wrote Gate 1 evidence: {}", gate_path.display());

    if all_passed {
        Ok(())
    } else {
        Err("Gate 1 failed; see evidence/2026-12-12/gate-1.json".to_string())
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = workspace_root();

    let result = match args.first().map(String::as_str) {
        Some("build") => {
            let release = args.iter().any(|a| a == "--release");
            build_kernel(&root, release, &[]).map(|_| ())
        }
        Some("lint-kernel") => lint_kernel(&root),
        Some("image") => build_image(&root, &[]).map(|_| ()),
        Some("iso") => build_image(&root, &[]).and_then(|esp| {
            let iso_path = root.join("build/certivva-os.iso");
            let mut cmd = Command::new("xorriso");
            cmd.arg("-as")
                .arg("mkisofs")
                .arg("-R")
                .arg("-J")
                .arg("-e")
                .arg("certivva-esp.img")
                .arg("-no-emul-boot")
                .arg("-o")
                .arg(&iso_path)
                .arg(esp.parent().unwrap_or(&root));
            match cmd.status() {
                Ok(s) if s.success() => {
                    println!("Built UEFI ISO: {}", iso_path.display());
                    Ok(())
                }
                _ => Err(format!(
                    "xorriso not found or failed; you can still flash {} directly to USB/SSD with Rufus",
                    esp.display()
                )),
            }
        }),
        Some("run") => {
            let debug = args.iter().any(|a| a == "--debug");
            run_qemu(&root, QemuMode::Interactive { debug })
        }
        Some("test-boot") => run_qemu(&root, QemuMode::TestBoot),
        Some("test-boot-max") => run_qemu(&root, QemuMode::TestBootMax),
        Some("test-panic") => run_qemu(&root, QemuMode::TestPanic),
        Some("test-double-fault") => run_qemu(&root, QemuMode::TestDoubleFault),
        Some("gate") if args.get(1).map(String::as_str) == Some("1") => run_gate_1(&root),
        Some(other) => Err(format!(
            "unknown xtask command '{other}' (available: build, lint-kernel, image, run, test-boot, test-panic)"
        )),
        None => Err(
            "usage: cargo run --manifest-path tools/xtask/Cargo.toml -- <build|lint-kernel|image|run|test-boot|test-panic>"
                .to_string(),
        ),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xtask error: {err}");
            ExitCode::FAILURE
        }
    }
}
