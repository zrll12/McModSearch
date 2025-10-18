use std::collections::HashMap;
use sha2::{Digest, Sha512};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use tokio::fs;
use tokio::sync::Mutex;
use crate::model::ModDetailPage;
// /// 计算单个文件的 SHA512
// pub fn sha512_of_file(path: &Path) -> std::io::Result<String> {
//     let file = File::open(path)?;
//     let mut reader = BufReader::new(file);
//     let mut hasher = Sha512::new();
//     let mut buffer = [0u8; 8192];
//
//     loop {
//         let n = reader.read(&mut buffer)?;
//         if n == 0 {
//             break;
//         }
//         hasher.update(&buffer[..n]);
//     }
//
//     Ok(format!("{:x}", hasher.finalize()))
// }
//
// /// 计算某目录下所有 .jar 文件的总 SHA512
// pub fn sha512_of_all_jars(folder: &Path) -> std::io::Result<String> {
//     let mut entries = Vec::new();
//
//     // 遍历目录
//     for entry in fs::read_dir(folder)? {
//         let file = entry?;
//         let path = file.path();
//         if path.is_file() && path.extension() == Some(std::ffi::OsStr::new("jar")) {
//             let file_hash = sha512_of_file(&path)?;
//             entries.push(file_hash);
//         }
//     }
//
//     // 排序并计算总 SHA512
//     entries.sort();
//     let mut hasher = Sha512::new();
//     for entry in entries {
//         hasher.update(entry.as_bytes());
//     }
//
//     Ok(format!("{:x}", hasher.finalize())[0..=20].to_string())
// }
//
// pub fn try_read_cache(dir: &Path) -> Option<HashMap<String, ModDetailPage>> {
//     let dir_sha512 = sha512_of_all_jars(dir).ok()?;
//     let cache_path = Path::new(CACHE_DIR).join(format!("detail_{}.toml", dir_sha512));
//
//     if !cache_path.exists() {
//         return None;
//     }
//
//     let data = fs::read_to_string(cache_path).ok()?;
//     let mods: HashMap<String, ModDetailPage> = toml::from_str(&data).ok()?;
//     Some(mods)
// }
//
// pub fn save_cache(dir: &Path, mods: &HashMap<String, ModDetailPage>) -> std::io::Result<()> {
//     let dir_sha512 = sha512_of_all_jars(dir)?;
//     let cache_path = Path::new(CACHE_DIR).join(format!("detail_{}.toml", dir_sha512));
//
//     let data = toml::to_string(mods).unwrap();
//     fs::create_dir_all(CACHE_DIR)?;
//     fs::write(cache_path, data)?;
//     Ok(())
// }
//
// #[test]
// fn test_sha512_of_all_jars() {
//     let hash = sha512_of_all_jars(Path::new(MODS_URL)).unwrap();
//     println!("Combined SHA512: {}", hash);
// }


type ModId = String;
type Value = ModDetailPage;

#[derive(Clone)]
pub struct Cache {
    dir: PathBuf,
    mem: Arc<Mutex<HashMap<ModId, Value>>>,
    dirty_count: Arc<AtomicU8>,
}

impl Cache {
    pub fn new<P: AsRef<Path>>(dir: P) -> Self {
        let dir = dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir).unwrap();
        Self {
            dir,
            mem: Arc::new(Mutex::new(HashMap::new())),
            dirty_count: Arc::new(AtomicU8::new(0)),
        }
    }

    /// 异步获取缓存
    pub async fn get(&self, mod_id: &str) -> Option<Value> {
        let mem = self.mem.lock().await;
        if let Some(v) = mem.get(mod_id) {
            return Some(v.clone());
        }
        drop(mem);

        // 根据 modId 计算文件
        let file_path = self.file_path_for(mod_id);
        if file_path.exists() {
            if let Ok(bytes) = fs::read(&file_path).await {
                if let Ok(file_map) = toml::from_slice::<HashMap<ModId, Value>>(&bytes) {
                    let mut mem = self.mem.lock().await;
                    for (k, v) in &file_map {
                        mem.insert(k.clone(), v.clone());
                    }
                    return file_map.get(mod_id).cloned();
                }
            }
        }
        None
    }

    /// 保存到内存
    pub async fn save(&self, mod_id: &str, value: Value) {
        let mut mem = self.mem.lock().await;
        mem.insert(mod_id.to_string(), value);
        drop(mem);

        let dc = self.dirty_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if dc > 10 {
            let cache_clone = self.clone();
            self.dirty_count.store(0, std::sync::atomic::Ordering::SeqCst);
            tokio::spawn(async move {
                cache_clone.finalize().await.unwrap();
                println!("Cache updated.");
            });
        }
    }

    /// 最终写入磁盘
    pub async fn finalize(&self) -> anyhow::Result<()> {
        let mem = self.mem.lock().await;

        // 分块写入
        let mut file_map: HashMap<PathBuf, HashMap<ModId, Value>> = HashMap::new();
        for (mod_id, value) in mem.iter() {
            let path = self.file_path_for(mod_id);
            file_map.entry(path).or_default().insert(mod_id.clone(), value.clone());
        }

        for (path, map) in file_map {
            let toml_str = toml::to_string(&map)?;
            fs::write(path, toml_str).await?;
        }

        Ok(())
    }

    /// 按 modId 分块生成文件路径（可优化策略：按首字母或哈希）
    fn file_path_for(&self, mod_id: &str) -> PathBuf {
        let first = mod_id.chars().next().unwrap_or('_');
        self.dir.join(format!("{}.toml", first.to_lowercase()))
    }


    pub async fn iter(&self) -> HashMap<ModId, Value> {
        let mem = self.mem.lock().await;
        mem.clone()
    }
}