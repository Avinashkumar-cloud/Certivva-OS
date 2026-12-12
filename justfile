# Certivva OS Build & Test Entry Point (ADR-0004)
set shell := ["powershell.exe", "-NoLogo", "-Command"]

default:
    @just --list

fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path "{{justfile_directory()}}/kernel/Cargo.toml" -- --check

lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- lint-kernel

build:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- build

image:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- image

iso:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- iso

run:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- run

run-debug:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- run --debug

test-host:
    cargo test --workspace

test-kernel:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- test-kernel

test-boot:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- test-boot

test-boot-max:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- test-boot-max

test-panic:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- test-panic

test-double-fault:
    cargo run --manifest-path "{{justfile_directory()}}/tools/xtask/Cargo.toml" -- test-double-fault

test: fmt-check lint test-host test-boot test-panic test-double-fault

doc:
    cargo doc --workspace --no-deps

gate N:
    cargo run --manifest-path tools/xtask/Cargo.toml -- gate {{N}}

clean:
    cargo clean
