use serde::Serialize;

#[derive(Serialize)]
pub struct FileResult {
    pub size: u64,
    pub hash: String,
    pub text: String,
}

pub struct FileProcessor;

impl FileProcessor {
    pub fn process(data: &[u8]) -> FileResult {
        let size = data.len() as u64;
        let text = String::from_utf8_lossy(data).to_string();

        let mut hasher = crate::hash::HashCalculator::new();
        hasher.update(data);
        let hash = hasher.finalize();

        FileResult { size, hash, text }
    }
}
