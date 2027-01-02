use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub vendor: String,
    pub name: String,
    pub vid: String,
    pub pid: String,
    pub kind: String,
    pub zones: u8,
    pub protocol: String,
    pub verified: bool,
}

pub const CATALOG_CATEGORIES: [&str; 7] = [
    "keyboard",
    "mouse",
    "headset",
    "case",
    "aio",
    "ram",
    "rgb_kit",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCatalog {
    pub version: u32,
    pub devices: Vec<CatalogEntry>,
}

impl DeviceCatalog {
    pub fn by_kind(&self, kind: &str) -> Vec<&CatalogEntry> {
        self.devices
            .iter()
            .filter(|d| d.kind.eq_ignore_ascii_case(kind))
            .collect()
    }
}

const EMBEDDED_CATALOG: &str = include_str!("../../../packaging/devices_catalog.json");

pub fn load_catalog() -> DeviceCatalog {
    let exe_catalog = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .map(|d| d.join("devices_catalog.json"));
    if let Some(path) = exe_catalog {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<DeviceCatalog>(raw.trim_start_matches('\u{feff}')) {
                return parsed;
            }
        }
    }
    serde_json::from_str(EMBEDDED_CATALOG).unwrap_or(DeviceCatalog {
        version: 1,
        devices: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_parses_cleanly() {
        let cat = load_catalog();
        assert_eq!(cat.version, 1);
        assert!(cat.devices.len() >= 25);
        assert!(cat.devices.iter().any(|d| d.name.contains("MX Master 3S")));
        assert!(cat.devices.iter().any(|d| d.vendor == "QMK/VIA"));
    }

    #[test]
    fn embedded_catalog_covers_all_seven_categories_cleanly() {
        let cat = load_catalog();
        for kind in CATALOG_CATEGORIES {
            let entries = cat.by_kind(kind);
            assert!(
                !entries.is_empty(),
                "expected catalog entries for category '{kind}'"
            );
        }
        for entry in &cat.devices {
            assert!(!entry.vendor.trim().is_empty());
            assert!(!entry.name.trim().is_empty());
            assert!(!entry.vid.trim().is_empty());
            assert!(!entry.pid.trim().is_empty());
            assert!(!entry.protocol.trim().is_empty());
            assert!(
                CATALOG_CATEGORIES.contains(&entry.kind.as_str()),
                "unexpected catalog kind '{}' on {}",
                entry.kind,
                entry.name
            );
        }
        assert!(cat.devices.iter().any(|d| d.name.contains("QcK Prism")));
        assert!(cat.devices.iter().any(|d| d.name.contains("Hanbo")));
    }
}
