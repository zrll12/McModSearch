
use crate::fetch::fetch_page;
use crate::html::{decode_detail_page, decode_search_page};
use crate::model::{ForgeModEntry, ForgeModInfo};
use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::io::Read;
use std::str::FromStr;
use std::time::Duration;
use tokio::time::sleep;
use zip::ZipArchive;
use crate::cache::Cache;

mod cache;
mod fetch;
mod html;
mod model;

const MODS_URL: &str = "/Users/zrll/Library/Application Support/ModrinthApp/profiles/Neo Vastest Client - Optimized/mods";
const CACHE_DIR: &str = "./cache";
const SEARCH_URL: &str = "https://search.mcmod.cn/s?key=";

#[tokio::main]
async fn main() {
    let files = fs::read_dir(MODS_URL).unwrap();
    let mut mods = vec![];
    let mut dep_table = HashMap::new();
    let mut file_mod_table = HashMap::new();
    let mod_id_details_table = Cache::new(CACHE_DIR);

    // if let Some(val) = try_read_cache(Path::new(MODS_URL)) {
    //     mod_id_details_table = val;
    //     println!("Total: {}", mod_id_details_table.len());
    //     for (mod_id, detail) in mod_id_details_table {
    //         println!("Mod ID: {}", mod_id);
    //         println!("Mod Name: {}", detail.mod_name);
    //         println!("Tags: {:?}", detail.tags);
    //         println!("Need Server: {}", detail.need_server);
    //         println!("Need Client: {}", detail.need_client);
    //         println!("-----------------------------------");
    //     }
    //
    //     return;
    // }

    for file in files {
        let file = file.unwrap();
        let name = file.file_name();
        let file_name = name.to_str().unwrap();
        if !file_name.ends_with(".jar") {
            continue;
        }
        let file = get_forge_mod_info(&format!("{}/{}", MODS_URL, file_name));

        if let Some(forge_mod) = file {
            mods.extend(forge_mod.mods.clone());
            for dep in forge_mod.dependencies {
                dep_table.entry(dep.0).or_insert(vec![]).extend(dep.1);
            }

            for mod_entry in forge_mod.mods {
                file_mod_table.insert(mod_entry.mod_id.clone(), file_name.to_string());
                if mod_id_details_table.get(&mod_entry.mod_id).await.is_some() {
                    continue;
                }

                let detail_page_link = mod_entry.get_mc_mod_detail_page().await;
                if detail_page_link.is_none() {
                    eprintln!("[ERROR] Failed to search for mod ID: {}", mod_entry.mod_id);
                    continue;
                }
                let detail_page_link = detail_page_link.unwrap();
                let mc_mod_id = detail_page_link
                    .split("/")
                    .last()
                    .unwrap()
                    .split(".")
                    .next()
                    .unwrap();

                let page = fetch_page(&detail_page_link, Duration::from_millis(500)).await;
                if page.is_none() {
                    eprintln!(
                        "[ERROR] Failed to fetch detail page for mod ID: {}",
                        mod_entry.mod_id
                    );
                    continue;
                }
                let result =
                    decode_detail_page(page.unwrap().as_str(), u32::from_str(mc_mod_id).unwrap());
                if result.is_none() {
                    eprintln!(
                        "[ERROR] Failed to decode detail page for mod ID: {}",
                        mod_entry.mod_id
                    );
                    continue;
                }
                mod_id_details_table.save(&mod_entry.mod_id, result.unwrap()).await;
            }
        }
    }

    for (mod_id, detail) in mod_id_details_table.iter().await {
        let file_name = file_mod_table.get(&mod_id).unwrap();
        println!("Mod ID: {}", mod_id);
        println!("File: {}", file_name);
        println!("Mod Name: {}", detail.mod_name);
        println!("Tags: {:?}", detail.tags);
        println!("Need Server: {}", detail.need_server);
        println!("Need Client: {}", detail.need_client);
        println!("-----------------------------------");
    }
    mod_id_details_table.finalize().await.unwrap();
}

fn get_forge_mod_info(file_name: &str) -> Option<ForgeModInfo> {
    let file = File::open(file_name).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;

    // 按路径查找内部文件
    let mut txt_file = archive.by_name("META-INF/mods.toml").ok()?;
    let mut contents = String::new();
    txt_file.read_to_string(&mut contents).ok()?;

    let info: ForgeModInfo = toml::from_str(&contents).ok()?;

    Some(info)
}

impl ForgeModEntry {
    pub async fn get_mc_mod_detail_page(&self) -> Option<String> {
        let binding = self
            .mod_id
            .replace(" ", "+")
            .replace("-", "+")
            .replace("_", "+");
        // let mod_id_encoded = urlencoding::encode(&binding);
        let search_url = format!("{}{}", SEARCH_URL, binding);
        println!("searching for mod: {}", search_url);
        for time in 0..=2 {
            let search_page = fetch_page(&search_url, Duration::from_millis(500)).await?;
            let detail_page = decode_search_page(&search_page);
            if let Some(detail_page) = detail_page {
                return Some(detail_page);
            } else {
                println!("Retrying search...({})", time);
                sleep(Duration::from_secs(3)).await;
            }
        }
        None
    }
}
