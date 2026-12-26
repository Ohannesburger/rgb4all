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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCatalog {
    pub version: u32,
    pub devices: Vec<CatalogEntry>,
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
        assert!(cat.devices.len() >= 10);
        assert!(cat.devices.iter().any(|d| d.name.contains("MX Master 3S")));
        assert!(cat.devices.iter().any(|d| d.vendor == "QMK/VIA"));
    }
}
