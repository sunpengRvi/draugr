.PHONY: build build-qemu build-sifive release release-qemu release-sifive test test-qemu test-sifive run clean

FEATURE ?= qemu

build:
	cargo build --features $(FEATURE)

build-qemu:
	cargo build --features qemu

build-sifive:
	cargo build --features sifive

release:
	cargo build --release --features $(FEATURE)

release-qemu:
	cargo build --release --features qemu

release-sifive:
	cargo build --release --features sifive

test:
	cargo test --features $(FEATURE)

test-qemu:
	cargo test --features qemu

test-sifive:
	cargo test --features sifive

run:
	cargo run --features $(FEATURE)

clean:
	cargo clean
