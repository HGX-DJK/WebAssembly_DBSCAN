use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
pub struct WasmError {
    pub code: u32,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorCode {
    JsonSerializeFailed = 1001,
    HashCalculationFailed = 1002,
    Utf8ConversionFailed = 1003,
    ClusteringFailed = 2002,
    InsufficientData = 2003,
    InvalidParams = 2004,
    InvalidBuffer = 2005,
    InvalidFieldMapping = 2006,
}

impl ErrorCode {
    pub fn message(&self) -> &'static str {
        match self {
            ErrorCode::JsonSerializeFailed => "JSON serialization failed",
            ErrorCode::HashCalculationFailed => "SHA-256 hash calculation failed",
            ErrorCode::Utf8ConversionFailed => "UTF-8 text conversion failed",
            ErrorCode::ClusteringFailed => "HDBSCAN clustering failed",
            ErrorCode::InsufficientData => "Insufficient data points for clustering",
            ErrorCode::InvalidParams => "Invalid clustering parameters",
            ErrorCode::InvalidBuffer => "Invalid buffer data",
            ErrorCode::InvalidFieldMapping => "CSV field mapping not found",
        }
    }

    pub fn as_u32(&self) -> u32 {
        *self as u32
    }
}

impl From<serde_json::Error> for ErrorCode {
    fn from(_: serde_json::Error) -> Self {
        ErrorCode::JsonSerializeFailed
    }
}

pub fn create_error(code: ErrorCode, detail: Option<&str>) -> JsValue {
    let message = match detail {
        Some(d) => format!("{}: {}", code.message(), d),
        None => code.message().to_string(),
    };
    let error = WasmError {
        code: code.as_u32(),
        message,
    };
    JsError::new(
        &serde_json::to_string(&error).unwrap_or_else(|_| {
            r#"{"code":9999,"message":"failed to serialize error"}"#.to_string()
        })
    ).into()
}
