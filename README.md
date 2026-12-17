# Rust Crosshair Wayland

A lightweight, native Wayland crosshair overlay written in Rust, designed for KDE Plasma.

## Features

- Centered green crosshair (3px radius).
- Transparent background using ARGB8888 buffers.
- Wayland Layer Shell overlay.
- Click-through: does not intercept mouse input.
- No keyboard focus.
- Full-output coverage.
- No GTK, Qt or Cairo dependencies.

## Requirements

- Linux running Wayland.
- KDE Plasma 6 (KWin).
- Rust and Cargo.
- Wayland compositor with `wlr-layer-shell` support.

### Arch Linux

Install the required packages:

```bash
sudo pacman -S --needed rust wayland
```

## Build

Clone the repository:

```bash
git clone https://github.com/JuhVS/rust-crosshair-wayland.git
cd rust-crosshair-wayland
```

Compile the project in release mode:

```bash
cargo build --release
```

## Run

Execute the compiled binary:

```bash
./target/release/rust-crosshair-wayland
```

Alternatively, run directly through Cargo:

```bash
cargo run --release
```

Press `Ctrl+C` to terminate the application.

## Implementation

The application uses:

- **Rust** - application logic.
- **Smithay Client Toolkit** - Wayland client abstractions.
- **Wayland Layer Shell** - overlay positioning and compositor integration.
- **ARGB8888 shared-memory buffers** - transparent rendering.

The crosshair is drawn directly into a shared-memory buffer. Only the center pixels corresponding to the crosshair are made opaque; the remaining pixels stay transparent.

The surface uses an empty input region to allow mouse events to pass through to underlying applications.

## Configuration

The crosshair radius is defined in `src/main.rs`:

```rust
const RADIUS: i32 = 3;
```

The crosshair color is defined in ARGB format:

```rust
let color = 0xFF00FF00u32;
```

`0xFF00FF00` represents fully opaque green.

## Limitations

- Requires compositor support for the Wayland Layer Shell protocol.
- Monitor selection is currently left to the compositor.
- Gamma adjustment through `wlr-gamma-control` is not implemented.

## License

Unlicensed.
