# TWRS — Tailwind colors in Rust

run `py gen.py -i .\tailwind_colors.json -o src/colors.rs` to generate colors.
Uses `qvek::types::u8vec4` as `Color` (opaque).

```rust
use twrs::colors::{pink};
let c = pink(200);
```