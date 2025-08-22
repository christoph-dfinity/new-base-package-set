use crate::{registry_canister, storage_canister};
use candid::Principal;
use ic_agent::{Agent, export::reqwest::Url};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MOPS_REGISTRY: &str = "oknww-riaaa-aaaam-qaf6a-cai";

pub async fn download_latest(name: &str, out_path: &Path) {
    let name = name.to_string();
    let seed_url = Url::parse("https://ic0.app").unwrap();
    let agent = Agent::builder().with_url(seed_url).build().unwrap();
    println!("Fetching latest version for: {name}");
    let registry = registry_canister::Service(Principal::from_text(MOPS_REGISTRY).unwrap(), &agent);
    let version = registry.get_highest_version(&name).await.unwrap().into_result().unwrap();
    println!("Latest version: {name}@{version}");
    let details = registry.get_package_details(&name, &version).await.unwrap().into_result().unwrap();
    let storage = storage_canister::Service(details.publication.storage, &agent);
    let files = fetch_files(&registry, &storage, &name, &version).await;
    for (path, content) in files {
        let out = out_path.join(PathBuf::from(path));
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(out, &content).unwrap();
    }
}

pub async fn fetch_files<'a>(
    registry: &registry_canister::Service<'a>,
    storage: &storage_canister::Service<'a>,
    name: &String,
    version: &String,
) -> Vec<(String, String)> {
    let file_ids = registry.get_file_ids(name, version).await.unwrap().into_result().unwrap();
    let mut files = vec![];
    for file in file_ids {
        let file_meta = storage
            .get_file_meta(&file)
            .await
            .unwrap()
            .into_result()
            .unwrap();
        let chunk_count: u32 = file_meta.chunk_count.0.try_into().unwrap();
        let mut data: Vec<u8> = vec![];
        for chunk_idx in 0..chunk_count {
            let chunk = storage
                .download_chunk(&file, &candid::Nat(chunk_idx.into()))
                .await
                .unwrap();
            let chunk = chunk.into_result().unwrap();
            data.extend(chunk)
        }
        let content = str::from_utf8(&data).unwrap().to_string();
        files.push((file_meta.path, content))
    }
    files
}
