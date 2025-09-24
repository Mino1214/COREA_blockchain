use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path};
use serde_json;
use crate::block::BlockHeader;
use crate::blockchain::Blockchain;

pub fn save_chain<P: AsRef<Path>>(path: P, chain: &Blockchain) -> std::io::Result<()> {
    let json = serde_json::to_string(chain).unwrap();
    let path_ref = path.as_ref();

    if let Some(parent) = path_ref.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut f = File::create(path_ref)?;
    f.write_all(json.as_bytes())?;
    Ok(())
}

pub fn load_chain<P: AsRef<Path>>(path: P) -> Option<Blockchain> {
    let mut f = File::open(path.as_ref()).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    serde_json::from_str(&s).ok()
}

pub fn save_headers<P: AsRef<Path>>(path: P, headers: &[BlockHeader]) -> std::io::Result<()> {
    let json = serde_json::to_string(headers).unwrap();
    let path_ref = path.as_ref();

    if let Some(parent) = path_ref.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut f = File::create(path_ref)?;
    f.write_all(json.as_bytes())?;
    Ok(())
}

pub fn load_headers<P: AsRef<Path>>(path: P) -> Option<Vec<BlockHeader>> {
    let mut f = File::open(path.as_ref()).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    serde_json::from_str(&s).ok()
}