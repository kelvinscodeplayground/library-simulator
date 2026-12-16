use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepoError {
    #[error("Conflict: {0}")]
    Conflict(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Database error: {0}")]
    DatabaseError(String),
    #[error("Parameter error: {0}")]
    ParameterError(String),
}
