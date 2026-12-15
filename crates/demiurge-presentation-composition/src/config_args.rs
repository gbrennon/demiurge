use std::cell::{Cell, RefCell};
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use crate::application::CompositionError;

#[cfg(unix)]
fn attached_config_path(argument: &OsStr) -> Option<Result<PathBuf, CompositionError>> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    let suffix = argument.as_bytes().strip_prefix(b"--config=")?;
    if suffix.is_empty() || suffix.first() == Some(&b'-') {
        return Some(Err(CompositionError::MissingConfigPath));
    }
    Some(Ok(PathBuf::from(OsString::from_vec(suffix.to_vec()))))
}

#[cfg(not(unix))]
fn attached_config_path(argument: &OsStr) -> Option<Result<PathBuf, CompositionError>> {
    let value = argument.to_str()?.strip_prefix("--config=")?;
    if value.is_empty() || value.starts_with('-') {
        return Some(Err(CompositionError::MissingConfigPath));
    }
    Some(Ok(PathBuf::from(value)))
}

fn is_option_like_path(argument: &OsStr) -> bool {
    argument
        .as_encoded_bytes()
        .first()
        .is_some_and(|first| *first == b'-')
}

#[derive(Debug, Default)]
pub struct ConfigArgs;

impl ConfigArgs {
    pub fn extract<I>(args: I) -> Result<(PathBuf, Vec<OsString>), CompositionError>
    where
        I: IntoIterator,
        I::Item: Into<OsString>,
    {
        let config_path = Cell::new(None);
        let expecting_path = Cell::new(false);
        let seen_config = Cell::new(false);
        let remaining = RefCell::new(Vec::new());

        args.into_iter().map(Into::into).try_for_each(|argument| {
            if expecting_path.replace(false) {
                if argument.is_empty() || is_option_like_path(&argument) {
                    return Err(CompositionError::MissingConfigPath);
                }
                config_path.set(Some(PathBuf::from(argument)));
                return Ok(());
            }
            if argument == "--config" {
                if seen_config.replace(true) {
                    return Err(CompositionError::DuplicateConfig);
                }
                expecting_path.set(true);
                return Ok(());
            }
            if argument.as_encoded_bytes().starts_with(b"--config=-") {
                if seen_config.replace(true) {
                    return Err(CompositionError::DuplicateConfig);
                }
                return Err(CompositionError::MissingConfigPath);
            }
            if let Some(path) = attached_config_path(&argument) {
                if seen_config.replace(true) {
                    return Err(CompositionError::DuplicateConfig);
                }
                config_path.set(Some(path?));
                return Ok(());
            }
            remaining.borrow_mut().push(argument);
            Ok(())
        })?;

        if expecting_path.get() {
            return Err(CompositionError::MissingConfigPath);
        }

        Ok((
            config_path
                .take()
                .unwrap_or_else(|| PathBuf::from(".config/demiurge/config.toml")),
            remaining.into_inner(),
        ))
    }
}
