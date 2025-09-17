use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::{io, process::Command};

mod models;

#[derive(Error, Debug)]
pub enum ApiCallError {
    #[error("failed to serialize/deserialize json")]
    Json(#[from] simd_json::Error),

    #[error("garage command exited with non-zero status: {0:?}")]
    ExitStatus(Option<i32>),

    #[error("io error")]
    Io(#[from] io::Error),
}

//XXX: use BorrowedValue?
pub async fn call<A, R>(command: &str, body: &A) -> Result<R, ApiCallError>
where
    A: Serialize,
    R: for<'de> Deserialize<'de>,
{
    let body = simd_json::serde::to_string(body)?;
    let output = Command::new("garage")
        .arg("json-api")
        .arg(command)
        .arg(body)
        .output()
        .await?;
    if !output.status.success() {
        return Err(ApiCallError::ExitStatus(output.status.code()));
    }
    let mut stdout = output.stdout;
    let response = simd_json::serde::from_slice(&mut stdout)?;
    Ok(response)
}
