// This is an experimental feature to generate Rust binding from Candid.
// You may want to manually adjust some of the types.
#![allow(dead_code, unused_imports)]
use candid::{self, CandidType, Decode, Deserialize, Encode, Principal};
type Result<T> = std::result::Result<T, ic_agent::AgentError>;

pub type FileId = String;
pub type Chunk = serde_bytes::ByteBuf;
pub type Err = String;
pub type Result2 = candid::MotokoResult<Chunk, Err>;
pub type FileId1 = String;
#[derive(CandidType, Deserialize)]
pub struct FileMeta {
    pub id: FileId1,
    pub owners: Vec<Principal>,
    pub path: String,
    #[serde(rename = "chunkCount")]
    pub chunk_count: candid::Nat,
}
pub type Result1 = candid::MotokoResult<FileMeta, Err>;
#[derive(CandidType, Deserialize)]
pub struct StorageStats {
    #[serde(rename = "fileCount")]
    pub file_count: candid::Nat,
    #[serde(rename = "cyclesBalance")]
    pub cycles_balance: candid::Nat,
    #[serde(rename = "memorySize")]
    pub memory_size: candid::Nat,
}
pub type Result_ = candid::MotokoResult<(), Err>;
candid::define_service!(pub Storage : {
  "acceptCycles" : candid::func!(() -> ());
  "deleteFile" : candid::func!((FileId) -> ());
  "downloadChunk" : candid::func!((FileId, candid::Nat) -> (Result2) query);
  "finishUpload" : candid::func!((FileId) -> ());
  "getFileIdsRange" : candid::func!(
    (candid::Nat, candid::Nat) -> (Vec<FileId>) query
  );
  "getFileMeta" : candid::func!((FileId) -> (Result1) query);
  "getStats" : candid::func!(() -> (StorageStats) query);
  "startUpload" : candid::func!((FileMeta) -> (Result_));
  "updateFileOwners" : candid::func!((FileId, Vec<Principal>) -> ());
  "uploadChunk" : candid::func!((FileId, candid::Nat, Chunk) -> ());
});

pub struct Service<'a>(pub Principal, pub &'a ic_agent::Agent);
impl<'a> Service<'a> {
    pub async fn accept_cycles(&self) -> Result<()> {
        let args = Encode!()?;
        let bytes = self
            .1
            .update(&self.0, "acceptCycles")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes)?)
    }
    pub async fn delete_file(&self, arg0: &FileId) -> Result<()> {
        let args = Encode!(&arg0)?;
        let bytes = self
            .1
            .update(&self.0, "deleteFile")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes)?)
    }
    pub async fn download_chunk(&self, arg0: &FileId, arg1: &candid::Nat) -> Result<Result2> {
        let args = Encode!(&arg0, &arg1)?;
        let bytes = self
            .1
            .query(&self.0, "downloadChunk")
            .with_arg(args)
            .call()
            .await?;
        Ok(Decode!(&bytes, Result2)?)
    }
    pub async fn finish_upload(&self, arg0: &FileId) -> Result<()> {
        let args = Encode!(&arg0)?;
        let bytes = self
            .1
            .update(&self.0, "finishUpload")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes)?)
    }
    pub async fn get_file_ids_range(
        &self,
        arg0: &candid::Nat,
        arg1: &candid::Nat,
    ) -> Result<Vec<FileId>> {
        let args = Encode!(&arg0, &arg1)?;
        let bytes = self
            .1
            .query(&self.0, "getFileIdsRange")
            .with_arg(args)
            .call()
            .await?;
        Ok(Decode!(&bytes, Vec<FileId>)?)
    }
    pub async fn get_file_meta(&self, arg0: &FileId) -> Result<Result1> {
        let args = Encode!(&arg0)?;
        let bytes = self
            .1
            .query(&self.0, "getFileMeta")
            .with_arg(args)
            .call()
            .await?;
        Ok(Decode!(&bytes, Result1)?)
    }
    pub async fn get_stats(&self) -> Result<StorageStats> {
        let args = Encode!()?;
        let bytes = self
            .1
            .query(&self.0, "getStats")
            .with_arg(args)
            .call()
            .await?;
        Ok(Decode!(&bytes, StorageStats)?)
    }
    pub async fn start_upload(&self, arg0: &FileMeta) -> Result<Result_> {
        let args = Encode!(&arg0)?;
        let bytes = self
            .1
            .update(&self.0, "startUpload")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes, Result_)?)
    }
    pub async fn update_file_owners(&self, arg0: &FileId, arg1: &Vec<Principal>) -> Result<()> {
        let args = Encode!(&arg0, &arg1)?;
        let bytes = self
            .1
            .update(&self.0, "updateFileOwners")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes)?)
    }
    pub async fn upload_chunk(
        &self,
        arg0: &FileId,
        arg1: &candid::Nat,
        arg2: &Chunk,
    ) -> Result<()> {
        let args = Encode!(&arg0, &arg1, &arg2)?;
        let bytes = self
            .1
            .update(&self.0, "uploadChunk")
            .with_arg(args)
            .call_and_wait()
            .await?;
        Ok(Decode!(&bytes)?)
    }
}
