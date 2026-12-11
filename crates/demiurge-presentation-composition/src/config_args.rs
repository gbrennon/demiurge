use std::ffi::OsString;
use std::path::PathBuf;

use crate::application::CompositionError;

#[derive(Debug, Default)]
pub struct ConfigArgs;

impl ConfigArgs {
    pub fn extract<I>(args: I) -> Result<(PathBuf, Vec<OsString>), CompositionError>
    where
        I: IntoIterator,
        I::Item: Into<OsString>,
    {
        let mut config_path = None;
        let mut remaining = Vec::new();
        let mut arguments = args.into_iter();

        while let Some(argument) = arguments.next() {
            let argument = argument.into();
            if extract_config(&argument, &mut arguments, &mut config_path)? {
                continue;
            }
            remaining.push(argument);
        }

        Ok((
            config_path.unwrap_or_else(|| PathBuf::from(".config/demiurge/config.toml")),
            remaining,
        ))
    }
}

fn is_config_option(argument: &OsString) -> bool {
    argument == "--config"
        || argument
            .to_str()
            .is_some_and(|argument| argument.starts_with("--config="))
}

fn extract_config<I>(
    argument: &OsString,
    arguments: &mut I,
    config_path: &mut Option<PathBuf>,
) -> Result<bool, CompositionError>
where
    I: Iterator,
    I::Item: Into<OsString>,
{
    if !is_config_option(argument) {
        return Ok(false);
    }
    if config_path.is_some() {
        return Err(CompositionError::DuplicateConfig);
    }
    let value = config_value(argument, arguments)?;
    *config_path = Some(PathBuf::from(value));
    Ok(true)
}

fn config_value<I>(argument: &OsString, arguments: &mut I) -> Result<OsString, CompositionError>
where
    I: Iterator,
    I::Item: Into<OsString>,
{
    if argument == "--config" {
        return arguments
            .next()
            .map(Into::into)
            .ok_or(CompositionError::MissingConfigPath);
    }

    let value = argument
        .to_str()
        .and_then(|argument| argument.strip_prefix("--config="))
        .ok_or(CompositionError::MissingConfigPath)?;
    if value.is_empty() {
        return Err(CompositionError::MissingConfigPath);
    }
    Ok(OsString::from(value))
}
