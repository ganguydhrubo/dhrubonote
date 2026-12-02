#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to spawn codex: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("failed to kill codex process: {0}")]
    Kill(#[source] std::io::Error),
    #[error("codex process missing stdin")]
    MissingStdin,
    #[error("codex process missing stdout")]
    MissingStdout,
    #[error("failed to write prompt to codex stdin: {0}")]
    StdinWrite(#[source] std::io::Error),
    #[error("failed to read codex stdout: {0}")]
    StdoutRead(#[source] std::io::Error),
    #[error("failed to wait for codex process: {0}")]
    Wait(#[source] std::io::Error),
    #[error("failed to parse event JSON: {0}")]
    ParseEvent(#[from] serde_json::Error),
    #[error("output_schema must be a JSON object")]
    InvalidOutputSchema,
    #[error("failed to create output schema file: {0}")]
    OutputSchemaIo(#[source] std::io::Error),
    #[error("codex exec exited unsuccessfully: {detail}")]
    ProcessFailed { detail: String },
    #[error("turn cancelled")]
    Cancelled,
    #[error("turn failed: {0}")]
    TurnFailed(String),
    #[error("mutex poisoned")]
    Poisoned,
}

impl From<dhrn_cli_process::ProcessError> for Error {
    fn from(value: dhrn_cli_process::ProcessError) -> Self {
        match value {
            dhrn_cli_process::ProcessError::MissingStdin => Self::MissingStdin,
            dhrn_cli_process::ProcessError::MissingStdout => Self::MissingStdout,
            dhrn_cli_process::ProcessError::StdinWrite(error) => Self::StdinWrite(error),
            dhrn_cli_process::ProcessError::StdoutRead(error) => Self::StdoutRead(error),
            dhrn_cli_process::ProcessError::Wait(error) => Self::Wait(error),
            dhrn_cli_process::ProcessError::Kill(error) => Self::Kill(error),
            dhrn_cli_process::ProcessError::ProcessFailed { detail } => {
                Self::ProcessFailed { detail }
            }
            dhrn_cli_process::ProcessError::Cancelled => Self::Cancelled,
        }
    }
}
