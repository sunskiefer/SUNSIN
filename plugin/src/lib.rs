//! SUNSIN: Sunbox by Zerosize Audio on MPC OS (Gen 2). The engine is theirs (upstream/); this crate is the port, by L'Cronx.
#![allow(clippy::all)]
pub mod canvas; pub mod engine; #[path = "gen.rs"] pub mod gen_; pub mod patch; pub mod store; pub mod ui; #[path = "../../upstream/wav_rom.rs"] #[allow(dead_code)] pub mod wav_rom;
