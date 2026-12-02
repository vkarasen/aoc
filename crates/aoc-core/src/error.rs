#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("parse error: {0}")]
    Parse(String),
}
