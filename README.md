# nRF52840 Embassy + MCUBoot + BLE Template

A production-ready Rust firmware template for nRF52840 featuring:
- **Rust** with Embassy async runtime
- **Bluetooth LE** via Nordic SoftDevice Controller + trouble-host
- **MCUBoot** bootloader support for secure firmware updates
- **Async/await** for efficient multitasking
- **Ready to customize** - minimal but complete foundation

## Features

- Embassy async runtime (no RTOS needed)
- Bluetooth LE 5.x with GATT server
- Battery service example
- MCUBoot memory layout (bootloader-ready)
- LED blinky example (P0.13, P0.14)
- defmt logging via RTT
- Panic handler with system reset
- ~120KB binary size

## Quick Start

### Prerequisites

```bash
# Install Rust and required components
rustup target add thumbv7em-none-eabi
rustup component add llvm-tools-preview

# Install probe-rs
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh

# Install cargo-binutils
cargo install cargo-binutils
```

### Build & Flash

```bash
# From root directory (workspace)
cargo run --release --features baremetal

# Or from app/ directory
cd app
cargo run -r --features baremetal

# With panic debugging
cargo run -r --features panic-probe,baremetal
```

## Hardware Configuration

**Target Board:** nRF52840-DK (or compatible)

**Peripherals:**
- LED1: P0.13
- LED2: P0.14
- BLE: Built-in radio
- Debug: RTT via probe-rs

**Memory Layout (Baremetal):**
- Flash: 1MB @ 0x00000000
- RAM: 256KB @ 0x20000000

**Memory Layout (MCUBoot):**
- Bootloader: 32KB @ 0x00000000
- App Slot: 992KB @ 0x00008000
- RAM: 256KB @ 0x20000000

## Project Structure

```
nrf52840-embassy-template/
├── app/                    # Main application
│   ├── src/
│   │   ├── main.rs        # Entry point, MPSL, LED blinky
│   │   └── ble.rs         # BLE stack, GATT services
│   ├── Cargo.toml         # Dependencies
│   ├── memory-bm.x        # Baremetal memory layout
│   └── memory-img.x       # MCUBoot memory layout
├── tools/mcuboot/         # MCUBoot image tools
├── scripts/               # Build & flash helpers
└── Cargo.toml             # Workspace config
```

## Testing BLE

1. **Flash the firmware**
2. **Open nRF Connect app** (iOS/Android)
3. **Scan** for "nRF52840-App"
4. **Connect** and explore services
5. **Read** Battery Service → Battery Level (87%)

## Resources

- [Embassy Documentation](https://embassy.dev/)
- [nRF52840 Datasheet](https://www.nordicsemi.com/products/nrf52840)
- [MCUBoot Documentation](https://docs.mcuboot.com/)
- [trouble BLE Host](https://github.com/embassy-rs/trouble)
- [probe-rs Documentation](https://probe.rs/)
