#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to spawn claude: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("failed to kill claude process: {0}")]
    Kill(#[source] std::io::Error),
    #[error("claude process missing stdout")]
    MissingStdout,
    #[error("failed to read claude stdout: {0}")]
    StdoutRead(#[source] std::io::Error),
    #[error("failed to wait for claude process: {0}")]
    Wait(#[source] std::io::Error),
    #[error("failed to parse claude JSON: {0}")]
    ParseJson(#[from] serde_json::Error),
    #[error("output_schema must be a JSON object")]
    InvalidOutputSchema,
    #[error("claude exec exited unsuccessfully: {detail}")]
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
            dhrn_cli_process::ProcessError::MissingStdout => Self::MissingStdout,
            dhrn_cli_process::ProcessError::StdoutRead(error) => Self::StdoutRead(error),
            dhrn_cli_process::ProcessError::Wait(error) => Self::Wait(error),
            dhrn_cli_process::ProcessError::Kill(error) => Self::Kill(error),
            dhrn_cli_process::ProcessError::ProcessFailed { detail } => {
                Self::ProcessFailed { detail }
            }
            dhrn_cli_process::ProcessError::Cancelled => Self::Cancelled,
            // Claude runs with stdin null, so stdin failures cannot occur.
            dhrn_cli_process::ProcessError::MissingStdin => Self::ProcessFailed {
                detail: "process missing stdin".to_string(),
            },
            dhrn_cli_process::ProcessError::StdinWrite(error) => Self::ProcessFailed {
                detail: format!("failed to write process stdin: {error}"),
            },
        }
    }
}
