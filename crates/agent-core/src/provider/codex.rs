use crate::{
    HealthCheckOptions, InstallCliResponse, ProviderAuthStatus, ProviderHealth,
    ProviderHealthStatus, ProviderKind, UninstallCliResponse,
};

pub fn health(options: &HealthCheckOptions) -> ProviderHealth {
    let health = dhrn_codex::health_check_with_options(&dhrn_codex::CodexOptions {
        codex_path_override: options.codex_path_override.clone(),
        ..Default::default()
    });

    ProviderHealth {
        provider: ProviderKind::Codex,
        binary_path: health.binary_path,
        installed: health.installed,
        integration_installed: integration_installed().unwrap_or(false),
        version: health.version,
        status: health.status.into(),
        auth_status: health.auth_status.into(),
        message: health.message,
    }
}

pub fn install_cli() -> Result<InstallCliResponse, String> {
    let config_path = dhrn_codex::config_path();
    let command = dhrn_codex::notify_command();

    let mut table = dhrn_codex::read_config(&config_path)?;

    if table.contains_key("notify") && !dhrn_codex::has_notify(&table, &command) {
        return Err(format!(
            "refusing to replace existing notify handler in {}",
            config_path.display()
        ));
    }

    dhrn_codex::set_notify(&mut table, command);
    dhrn_codex::write_config(&config_path, &table)?;

    Ok(InstallCliResponse {
        provider: ProviderKind::Codex,
        target_path: config_path.clone(),
        message: format!(
            "Installed char as Codex notify handler in {}",
            config_path.display()
        ),
    })
}

pub fn upgrade() {
    upgrade_at(&dhrn_codex::config_path());
}

fn upgrade_at(config_path: &std::path::Path) {
    let command = dhrn_codex::notify_command();
    let Ok(mut table) = dhrn_codex::read_config(config_path) else {
        return;
    };
    if !dhrn_codex::has_notify(&table, &command) {
        return;
    }
    dhrn_codex::set_notify(&mut table, command);
    let _ = dhrn_codex::write_config(config_path, &table);
}

pub fn uninstall_cli() -> Result<UninstallCliResponse, String> {
    let config_path = dhrn_codex::config_path();
    let command = dhrn_codex::notify_command();
    let mut table = dhrn_codex::read_config(&config_path)?;

    if table.contains_key("notify") && !dhrn_codex::has_notify(&table, &command) {
        return Err(format!(
            "refusing to remove existing notify handler in {}",
            config_path.display()
        ));
    }

    dhrn_codex::remove_notify(&mut table);
    dhrn_codex::write_config(&config_path, &table)?;

    Ok(UninstallCliResponse {
        provider: ProviderKind::Codex,
        target_path: config_path.clone(),
        message: format!(
            "Removed char as Codex notify handler from {}",
            config_path.display()
        ),
    })
}

fn integration_installed() -> Result<bool, String> {
    let config_path = dhrn_codex::config_path();
    let table = dhrn_codex::read_config(&config_path)?;
    Ok(dhrn_codex::has_notify(
        &table,
        &dhrn_codex::notify_command(),
    ))
}

impl From<dhrn_codex::HealthStatus> for ProviderHealthStatus {
    fn from(value: dhrn_codex::HealthStatus) -> Self {
        match value {
            dhrn_codex::HealthStatus::Ready => Self::Ready,
            dhrn_codex::HealthStatus::Warning => Self::Warning,
            dhrn_codex::HealthStatus::Error => Self::Error,
        }
    }
}

impl From<dhrn_codex::HealthAuthStatus> for ProviderAuthStatus {
    fn from(value: dhrn_codex::HealthAuthStatus) -> Self {
        match value {
            dhrn_codex::HealthAuthStatus::Authenticated => Self::Authenticated,
            dhrn_codex::HealthAuthStatus::Unauthenticated => Self::Unauthenticated,
            dhrn_codex::HealthAuthStatus::Unknown => Self::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_is_a_noop_when_not_installed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        upgrade_at(&path);
        assert!(!path.exists());
        std::fs::write(&path, "").unwrap();

        upgrade_at(&path);

        let table = dhrn_codex::read_config(&path).unwrap();
        assert!(!dhrn_codex::has_notify(
            &table,
            &dhrn_codex::notify_command()
        ));
    }

    #[test]
    fn upgrade_refreshes_existing_hook() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let mut table = toml::Table::new();
        let command = dhrn_codex::notify_command();
        dhrn_codex::set_notify(&mut table, command.clone());
        dhrn_codex::write_config(&path, &table).unwrap();

        upgrade_at(&path);

        let table = dhrn_codex::read_config(&path).unwrap();
        assert!(dhrn_codex::has_notify(&table, &command));
    }
}
