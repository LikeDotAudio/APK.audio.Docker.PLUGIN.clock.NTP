//! The reader for this repository's OcaBin manifests (Bare Metal rule 1:
//! write the reader first). Every `*.json` under `SRC/` is compiled in by
//! `build.rs`; the rules every manifest keeps are the shared
//! `apkaudio-ocabin` crate's (DATA.ESP32 `SRC/ocabin`), and this crate names
//! only its tree.

include!(concat!(env!("OUT_DIR"), "/manifests.rs"));

pub use apkaudio_ocabin::{Module, Phase, Tree, SCHEMA_VERSION};

/// The contract's BareMetal target this tree publishes under.
pub const TARGET: &str = "NTP";
/// The placeholder a manifest writes where the node's name goes.
pub const NODE_PLACEHOLDER: &str = "{node}";

/// The NTP tree, compiled in.
pub const TREE: Tree = Tree { target: TARGET, placeholder: NODE_PLACEHOLDER, manifests: MANIFESTS, folders: FOLDERS, strays: STRAYS };

/// `APK.audio/System/BareMetal/NTP/{node}`, built from the contract.
pub fn topic_root() -> String {
    TREE.topic_root().expect("NTP is a declared bareMetal target")
}

/// Read every compiled-in manifest; fails on the first broken one.
pub fn read() -> Result<Vec<Module>, String> {
    TREE.read()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_manifest_reads() {
        let all = read().unwrap();
        assert!(!all.is_empty());
        assert_eq!(topic_root(), "APK.audio/System/BareMetal/NTP/{node}");
    }

    /// Declaration-only until something serves it: nothing publishes this
    /// tree, so no manifest may claim to be live without naming who does.
    #[test]
    fn declared_not_served() {
        assert!(read().unwrap().iter().all(|m| m.phase == Phase::Planned));
    }
}
