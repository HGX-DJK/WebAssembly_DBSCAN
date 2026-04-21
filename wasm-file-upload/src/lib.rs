mod error;
mod file;
mod hash;
mod cluster;

use wasm_bindgen::prelude::*;

pub use error::{create_error, ErrorCode};

#[wasm_bindgen]
pub fn process_file(data: &[u8]) -> Result<String, JsValue> {
    let result = file::FileProcessor::process(data);
    serde_json::to_string(&result)
        .map_err(|_| create_error(ErrorCode::JsonSerializeFailed, None))
}

#[wasm_bindgen]
pub fn cluster_csv(
    csv_data: &[u8],
    lng_field: &str,
    lat_field: &str,
    min_cluster_size: usize,
    min_samples: Option<usize>,
    epsilon: Option<f64>,
) -> Result<String, JsValue> {
    if csv_data.is_empty() {
        return Err(create_error(ErrorCode::InvalidBuffer, Some("Empty CSV data")));
    }

    if min_cluster_size < 2 {
        return Err(create_error(ErrorCode::InvalidParams, Some("min_cluster_size must be >= 2")));
    }

    let result = cluster::cluster_csv(csv_data, lng_field, lat_field, min_cluster_size, min_samples, epsilon)
        .map_err(|e| create_error(e, None))?;

    serde_json::to_string(&result)
        .map_err(|_| create_error(ErrorCode::JsonSerializeFailed, None))
}
