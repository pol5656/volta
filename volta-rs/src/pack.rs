// Reads the packed world files written by tools/build_map.py: the LDN1 format of src/data.js. A file is either a JSON
// list of base64 strings or the pack itself: 'LDN1', u32 header length, JSON head, then the typed sections.
use base64::Engine;
use bytemuck::Pod;
use serde_json::Value;

pub fn b64(s: &str) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(s).expect("base64") }

pub struct Pack { pub head: Value, buf: Vec<u8>, base: usize }

impl Pack {
    pub fn read(path: &str) -> Result<Pack, String> {
        let raw = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let buf = if raw.first() == Some(&b'[') {
            let list: Vec<String> = serde_json::from_slice(&raw).map_err(|e| format!("{path}: {e}"))?;
            list.iter().flat_map(|s| b64(s)).collect()
        } else { raw };
        if buf.len() < 8 || &buf[0..4] != b"LDN1" { return Err(format!("{path}: not a world file")); }
        let hl = u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
        let head = serde_json::from_slice(&buf[8..8 + hl]).map_err(|e| format!("{path}: {e}"))?;
        Ok(Pack { head, buf, base: 8 + hl })
    }
    /// One section as its own list: the file gives no promise about alignment. Empty when the pack has no such section.
    pub fn get<T: Pod>(&self, key: &str) -> Vec<T> {
        let s = &self.head["sections"][key];
        let (Some(off), Some(n)) = (s[1].as_u64(), s[2].as_u64()) else { return Vec::new() };
        let a = self.base + off as usize;
        bytemuck::pod_collect_to_vec(&self.buf[a..a + n as usize * std::mem::size_of::<T>()])
    }
    pub fn lines(&self, key: &str) -> Lines { Lines { at: self.get(&format!("{key}.at")), xy: self.get(&format!("{key}.xy")) } }
}

/// Polylines: a table of starts and one flat list of x, z.
pub struct Lines { at: Vec<u32>, xy: Vec<f32> }
impl Lines {
    pub fn len(&self) -> usize { self.at.len().saturating_sub(1) }
    pub fn of(&self, i: usize) -> Vec<[f32; 2]> { self.xy[self.at[i] as usize * 2..self.at[i + 1] as usize * 2].chunks_exact(2).map(|p| [p[0], p[1]]).collect() }
}
