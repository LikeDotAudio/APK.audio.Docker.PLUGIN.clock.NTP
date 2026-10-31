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

    /// The clock is live: the OS NTP tab (POD.THIN/OS/Clock/ntp/mount-ntp-clock.js)
    /// loads CLOCK.NTP.json, and the manifest names it. A live manifest that
    /// names no consumer would fail the shared reader; this holds the one name.
    #[test]
    fn the_os_ntp_tab_is_named_as_its_consumer() {
        let all = read().unwrap();
        assert!(all.iter().all(|m| m.phase == Phase::Live));
        assert!(all.iter().all(|m| m.implemented_by.as_deref().unwrap_or("").contains("OS/Clock/ntp/mount-ntp-clock.js")));
    }
}
