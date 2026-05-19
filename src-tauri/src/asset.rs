use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct AssetInfo {
    pub uuid: Uuid,
    pub path: String,
    pub offset: u64,
    pub size: u64,
}

pub struct AssetPack {
    pub file_path: PathBuf,
    pub entries_by_path: HashMap<String, AssetInfo>,
    pub entries_by_uuid: HashMap<Uuid, AssetInfo>,
}

impl AssetPack {
    /// Load and index an assets.pak file.
    /// Very quick and light since we only read the header, seek to the end index table, and load entries.
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        
        // 1. Read header (20 bytes)
        let mut header = [0u8; 20];
        file.read_exact(&mut header).map_err(|e| format!("Failed to read header: {}", e))?;
        
        // Magic verification "NEZ\x00"
        if &header[0..4] != b"NEZ\x00" {
            return Err("Invalid asset pack signature".to_string());
        }
        
        let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if version != 1 {
            return Err(format!("Unsupported asset pack version: {}", version));
        }
        
        let num_files = u32::from_le_bytes(header[8..12].try_into().unwrap());
        let index_offset = u64::from_le_bytes(header[12..20].try_into().unwrap());
        
        // 2. Seek to the index offset
        file.seek(SeekFrom::Start(index_offset))
            .map_err(|e| format!("Failed to seek to index table: {}", e))?;
        
        let mut entries_by_path = HashMap::new();
        let mut entries_by_uuid = HashMap::new();
        
        // 3. Read index entries
        for _ in 0..num_files {
            // Read UUID (16 bytes)
            let mut uuid_bytes = [0u8; 16];
            file.read_exact(&mut uuid_bytes).map_err(|e| format!("Failed to read asset UUID: {}", e))?;
            let uuid = Uuid::from_bytes(uuid_bytes);
            
            // Read path length (2 bytes)
            let mut path_len_buf = [0u8; 2];
            file.read_exact(&mut path_len_buf).map_err(|e| format!("Failed to read path length: {}", e))?;
            let path_len = u16::from_le_bytes(path_len_buf) as usize;
            
            // Read path string
            let mut path_buf = vec![0u8; path_len];
            file.read_exact(&mut path_buf).map_err(|e| format!("Failed to read path: {}", e))?;
            let path = String::from_utf8(path_buf).map_err(|e| format!("Invalid UTF-8 path: {}", e))?;
            
            // Read offset (8 bytes) and size (8 bytes)
            let mut offset_buf = [0u8; 8];
            file.read_exact(&mut offset_buf).map_err(|e| format!("Failed to read offset: {}", e))?;
            let offset = u64::from_le_bytes(offset_buf);
            
            let mut size_buf = [0u8; 8];
            file.read_exact(&mut size_buf).map_err(|e| format!("Failed to read size: {}", e))?;
            let size = u64::from_le_bytes(size_buf);
            
            let info = AssetInfo {
                uuid,
                path: path.clone(),
                offset,
                size,
            };
            
            entries_by_path.insert(path.clone(), info.clone());
            entries_by_uuid.insert(uuid, info);
        }
        
        Ok(Self {
            file_path: path.to_path_buf(),
            entries_by_path,
            entries_by_uuid,
        })
    }

    /// Read raw asset bytes by its path.
    pub fn read_asset(&self, path: &str) -> Result<Vec<u8>, String> {
        // Ensure path uses forward slashes
        let normalized = path.replace('\\', "/");
        let entry = self.entries_by_path.get(&normalized)
            .ok_or_else(|| format!("Asset path not found in pack: {}", normalized))?;
        self.read_entry_data(entry)
    }

    /// Read raw asset bytes by its UUID.
    pub fn read_asset_by_uuid(&self, uuid: Uuid) -> Result<Vec<u8>, String> {
        let entry = self.entries_by_uuid.get(&uuid)
            .ok_or_else(|| format!("Asset UUID not found in pack: {}", uuid))?;
        self.read_entry_data(entry)
    }

    fn read_entry_data(&self, entry: &AssetInfo) -> Result<Vec<u8>, String> {
        let mut file = File::open(&self.file_path).map_err(|e| e.to_string())?;
        file.seek(SeekFrom::Start(entry.offset))
            .map_err(|e| format!("Failed to seek to asset offset: {}", e))?;
        
        let mut buffer = vec![0u8; entry.size as usize];
        file.read_exact(&mut buffer)
            .map_err(|e| format!("Failed to read asset data block: {}", e))?;
        
        Ok(buffer)
    }

    /// Bundle a directory of assets into a `.pak` archive, generating/updating the assets.json UUID registry.
    pub fn create(src_dir: &Path, dest_pak: &Path) -> Result<(), String> {
        // 1. Load or initialize assets.json registry
        let registry_path = src_dir.join("assets.json");
        let mut registry: HashMap<String, String> = if registry_path.exists() {
            let content = std::fs::read_to_string(&registry_path)
                .map_err(|e| format!("Failed to read assets.json: {}", e))?;
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            HashMap::new()
        };

        // 2. Collect files recursively (skipping assets.json itself)
        let mut files_to_pack = Vec::new();
        collect_files(src_dir, src_dir, &mut files_to_pack)?;

        let mut dest_file = File::create(dest_pak)
            .map_err(|e| format!("Failed to create destination package file: {}", e))?;
        
        // Write placeholder header (20 bytes)
        dest_file.write_all(&[0u8; 20]).map_err(|e| e.to_string())?;
        
        let mut entries = Vec::new();
        let mut registry_updated = false;

        // 3. Write data blocks and collect index entries
        for rel_path in files_to_pack {
            let normalized_path = rel_path.replace('\\', "/");
            
            // Resolve or generate UUID
            let uuid = match registry.get(&normalized_path) {
                Some(uuid_str) => Uuid::parse_str(uuid_str).unwrap_or_else(|_| {
                    let new_uuid = Uuid::new_v4();
                    registry.insert(normalized_path.clone(), new_uuid.to_string());
                    registry_updated = true;
                    new_uuid
                }),
                None => {
                    let new_uuid = Uuid::new_v4();
                    registry.insert(normalized_path.clone(), new_uuid.to_string());
                    registry_updated = true;
                    new_uuid
                }
            };

            let full_path = src_dir.join(&rel_path);
            let mut file = File::open(&full_path)
                .map_err(|e| format!("Failed to open asset file {:?}: {}", full_path, e))?;
            
            let current_offset = dest_file.seek(SeekFrom::Current(0)).map_err(|e| e.to_string())?;
            
            let mut data = Vec::new();
            file.read_to_end(&mut data).map_err(|e| e.to_string())?;
            
            dest_file.write_all(&data).map_err(|e| e.to_string())?;
            
            entries.push(AssetInfo {
                uuid,
                path: normalized_path,
                offset: current_offset,
                size: data.len() as u64,
            });
        }

        // 4. Write Index Table at the end
        let index_offset = dest_file.seek(SeekFrom::Current(0)).map_err(|e| e.to_string())?;
        
        for entry in &entries {
            // Write UUID bytes (16 bytes)
            dest_file.write_all(entry.uuid.as_bytes()).map_err(|e| e.to_string())?;
            
            // Write path string length (u16)
            let path_bytes = entry.path.as_bytes();
            let path_len = path_bytes.len() as u16;
            dest_file.write_all(&path_len.to_le_bytes()).map_err(|e| e.to_string())?;
            
            // Write path string
            dest_file.write_all(path_bytes).map_err(|e| e.to_string())?;
            
            // Write offset (u64)
            dest_file.write_all(&entry.offset.to_le_bytes()).map_err(|e| e.to_string())?;
            
            // Write size (u64)
            dest_file.write_all(&entry.size.to_le_bytes()).map_err(|e| e.to_string())?;
        }

        // 5. Backfill header at the beginning
        dest_file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        dest_file.write_all(b"NEZ\x00").map_err(|e| e.to_string())?;
        dest_file.write_all(&1u32.to_le_bytes()).map_err(|e| e.to_string())?; // version
        dest_file.write_all(&(entries.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?; // file count
        dest_file.write_all(&index_offset.to_le_bytes()).map_err(|e| e.to_string())?; // index table offset

        // 6. Save UUID registry back to disk if updated
        if registry_updated || !registry_path.exists() {
            let pretty_registry = serde_json::to_string_pretty(&registry)
                .map_err(|e| format!("Failed to serialize registry: {}", e))?;
            std::fs::write(&registry_path, pretty_registry)
                .map_err(|e| format!("Failed to write assets.json: {}", e))?;
        }

        Ok(())
    }
}

/// Recursively collect all file paths within a directory, ignoring `assets.json` and folders.
fn collect_files(base_dir: &Path, current_dir: &Path, file_paths: &mut Vec<String>) -> Result<(), String> {
    if current_dir.is_dir() {
        for entry in std::fs::read_dir(current_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                collect_files(base_dir, &path, file_paths)?;
            } else {
                let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if filename == "assets.json" {
                    continue;
                }
                let relative = path.strip_prefix(base_dir)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .into_owned();
                file_paths.push(relative);
            }
        }
    }
    Ok(())
}

/// Standard-library-only base64 encoder to avoid external crate dependencies.
pub fn encode_base64(bytes: &[u8]) -> String {
    const CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let len = chunk.len();
        let b0 = chunk[0] as usize;
        let b1 = if len > 1 { chunk[1] as usize } else { 0 };
        let b2 = if len > 2 { chunk[2] as usize } else { 0 };
        
        result.push(CHARS[b0 >> 2] as char);
        result.push(CHARS[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        result.push(if len > 1 { CHARS[((b1 & 0x0f) << 2) | (b2 >> 6)] as char } else { '=' });
        result.push(if len > 2 { CHARS[b2 & 0x3f] as char } else { '=' });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_encode_base64() {
        assert_eq!(encode_base64(b"hello"), "aGVsbG8=");
        assert_eq!(encode_base64(b"world!"), "d29ybGQh");
        assert_eq!(encode_base64(&[]), "");
    }

    #[test]
    fn test_asset_packaging_lifecycle() {
        let temp_dir = std::env::temp_dir().join("nezumi_test_assets");
        let src_dir = temp_dir.join("res");
        let pak_path = temp_dir.join("assets.pak");

        // Clean up any old test runs
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&src_dir).unwrap();

        // Write mock files
        fs::write(src_dir.join("test_file.txt"), b"Hello Nezumi Engine!").unwrap();
        fs::create_dir_all(src_dir.join("subfolder")).unwrap();
        fs::write(src_dir.join("subfolder/image.png"), b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR").unwrap();

        // 1. Pack the directory
        AssetPack::create(&src_dir, &pak_path).unwrap();

        // Verify package file exists
        assert!(pak_path.exists());
        
        // Verify assets.json metadata exists
        let registry_path = src_dir.join("assets.json");
        assert!(registry_path.exists());
        let registry_content = fs::read_to_string(&registry_path).unwrap();
        assert!(registry_content.contains("test_file.txt"));
        assert!(registry_content.contains("subfolder/image.png"));

        // 2. Load the pack
        let pack = AssetPack::load(&pak_path).unwrap();
        assert_eq!(pack.entries_by_path.len(), 2);

        // Verify retrieval by path
        let txt_data = pack.read_asset("test_file.txt").unwrap();
        assert_eq!(txt_data, b"Hello Nezumi Engine!");

        let png_data = pack.read_asset("subfolder/image.png").unwrap();
        assert_eq!(png_data, b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");

        // Verify retrieval by UUID
        let txt_entry = pack.entries_by_path.get("test_file.txt").unwrap();
        let txt_uuid = txt_entry.uuid;
        let uuid_data = pack.read_asset_by_uuid(txt_uuid).unwrap();
        assert_eq!(uuid_data, b"Hello Nezumi Engine!");

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
