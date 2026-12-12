//! File Sutra engine, the Rust port of sorter.py. Nothing leaves the computer and nothing is deleted:
//! only ticked files go to the Trash, every move is journalled, and any past sort can be undone.

mod demo;
mod engine;

pub use demo::{demo_folder, temp_folder};
pub use engine::*;
