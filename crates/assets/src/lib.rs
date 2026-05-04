#[cfg(not(target_family = "wasm"))]
mod native_assets;

// #[cfg(target_family = "wasm")]
// mod wasm_assets;

#[cfg(not(target_family = "wasm"))]
pub use native_assets::*;

// #[cfg(target_family = "wasm")]
// pub use wasm_assets::Assets;
