use std::{cell::RefCell, env, error::Error, ffi::OsString, io, path::PathBuf, time::Duration};

use clap::Parser;
use cli::{Cli, CliError};
use container::{Container, ContainerError, WebhookRuntimeSettings};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use daemon::Daemon;
use ports_inbound::{PlatformReviewPort, ReviewPort, StoreCredentialPort, WebhookReviewPort};
use ratatui::{Terminal, backend::CrosstermBackend};
use tui::{TuiModel, TuiRenderer};

use crate::config_args::ConfigArgs;

type TuiTerminal = RefCell<Terminal<CrosstermBackend<io::Stdout>>>;

#[derive(Debug)]
pub enum CompositionError {
    MissingConfigPath,
    DuplicateConfig,
    InvalidMode,
    Container(ContainerError),
    Cli(CliError),
    Io(io::Error),
}

impl std::fmt::Display for CompositionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingConfigPath => formatter.write_str("--config requires a path"),
            Self::DuplicateConfig => formatter.write_str("--config may only be provided once"),
            Self::InvalidMode => formatter.write_str(
                "expected one of: review, platform-review, store-credential, daemon, tui",
            ),
            Self::Container(error) => error.fmt(formatter),
            Self::Cli(error) => error.fmt(formatter),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl Error for CompositionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Container(error) => Some(error),
            Self::Cli(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ContainerError> for CompositionError {
    fn from(error: ContainerError) -> Self {
        Self::Container(error)
    }
}

impl From<CliError> for CompositionError {
    fn from(error: CliError) -> Self {
        Self::Cli(error)
    }
}

impl From<io::Error> for CompositionError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub struct Application {
    config_path: Option<PathBuf>,
    args: Vec<OsString>,
}

impl Application {
    pub fn from_args() -> Result<Application, CompositionError> {
        Self::from_arguments(env::args_os())
    }

    pub fn from_arguments<I>(args: I) -> Result<Application, CompositionError>
    where
        I: IntoIterator,
        I::Item: Into<OsString>,
    {
        let (config_path, args) = ConfigArgs::extract(args)?;
        if has_help(&args) {
            return Ok(Self {
                config_path: None,
                args,
            });
        }
        Ok(Self {
            config_path: Some(config_path),
            args,
        })
    }

    pub fn run(self) -> Result<(), CompositionError> {
        if self.config_path.is_none() {
            return self.run_help();
        }

        let mode = selected_mode(&self.args)?;
        if !matches!(
            mode,
            "review" | "platform-review" | "store-credential" | "daemon" | "tui"
        ) {
            return Err(CompositionError::InvalidMode);
        }

        let container = Container::from_settings_path(self.config_path.as_ref().unwrap())?;
        self.run_selected_mode(mode, &container)
    }

    fn run_selected_mode(&self, mode: &str, container: &Container) -> Result<(), CompositionError> {
        match mode {
            "review" => {
                let review_service = container.provide_review_service();
                self.run_review(&review_service)
            }
            "platform-review" => {
                let platform_service = container.provide_platform_review_service()?;
                self.run_platform_review(&platform_service)
            }
            "store-credential" => {
                let credential_port = container.provide_store_credential_port();
                self.run_store_credential(credential_port.as_ref())
            }
            "daemon" => {
                let runtime_settings = container.webhook_runtime_settings()?;
                let webhook_service = container.provide_webhook_review_service()?;
                self.run_daemon(&webhook_service, &runtime_settings)
            }
            "tui" => {
                let review_service = container.provide_review_service();
                self.run_tui(&review_service)
            }
            _ => Err(CompositionError::InvalidMode),
        }
    }

    fn run_help(&self) -> Result<(), CompositionError> {
        match Cli::try_parse_from(self.args.clone()) {
            Ok(_) => Err(CompositionError::InvalidMode),
            Err(error) if error.kind() == clap::error::ErrorKind::DisplayHelp => {
                print!("{error}");
                Ok(())
            }
            Err(error) => Err(CompositionError::from(CliError::arguments(error))),
        }
    }

    fn run_review(&self, port: &dyn ReviewPort) -> Result<(), CompositionError> {
        let output = Cli::run_review(self.args.clone(), port)?;
        print!("{output}");
        Ok(())
    }

    fn run_platform_review(&self, port: &dyn PlatformReviewPort) -> Result<(), CompositionError> {
        let output = Cli::run_platform_review(self.args.clone(), port)?;
        print!("{output}");
        Ok(())
    }

    fn run_store_credential(&self, port: &dyn StoreCredentialPort) -> Result<(), CompositionError> {
        let output = Cli::run_store_credential(self.args.clone(), port)?;
        print!("{output}");
        Ok(())
    }

    fn run_daemon(
        &self,
        port: &dyn WebhookReviewPort,
        runtime_settings: &WebhookRuntimeSettings,
    ) -> Result<(), CompositionError> {
        Daemon::new(
            port,
            runtime_settings.path().to_owned(),
            runtime_settings.secret().to_owned(),
        )
        .run(runtime_settings.bind())?;
        Ok(())
    }

    fn run_tui(&self, port: &dyn ReviewPort) -> Result<(), CompositionError> {
        let model = tui_model_from_environment()?;
        let terminal = start_tui_terminal()?;
        run_tui_session(&terminal, &model, port)?;
        Ok(())
    }
}

fn start_tui_terminal() -> io::Result<TuiTerminal> {
    enter_tui_terminal()?;
    Ok(RefCell::new(Terminal::new(CrosstermBackend::new(
        io::stdout(),
    ))?))
}

fn run_tui_session(
    terminal: &TuiTerminal,
    model: &TuiModel,
    port: &dyn ReviewPort,
) -> io::Result<()> {
    let result = run_tui_loop(terminal, model, port);
    restore_tui_terminal(terminal)?;
    result
}

fn selected_mode(args: &[OsString]) -> Result<&str, CompositionError> {
    args.get(1)
        .and_then(|argument| argument.to_str())
        .ok_or(CompositionError::InvalidMode)
}

fn has_help(args: &[OsString]) -> bool {
    matches!(
        args.get(1).and_then(|argument| argument.to_str()),
        Some("review" | "--help" | "-h")
    ) && args
        .iter()
        .any(|argument| argument == "--help" || argument == "-h")
}

fn enter_tui_terminal() -> io::Result<()> {
    enable_raw_mode()?;
    match execute!(io::stdout(), EnterAlternateScreen) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = disable_raw_mode();
            Err(error)
        }
    }
}

fn restore_tui_terminal(terminal: &TuiTerminal) -> io::Result<()> {
    let raw_mode = disable_raw_mode();
    let cursor = terminal.borrow_mut().show_cursor();
    let screen = execute!(io::stdout(), LeaveAlternateScreen);
    raw_mode.and(cursor).and(screen)
}

fn tui_model_from_environment() -> io::Result<TuiModel> {
    let pull_request = match env::var("DEMIURGE_PULL_REQUEST") {
        Ok(number) => number.parse().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "DEMIURGE_PULL_REQUEST must be an integer",
            )
        })?,
        Err(_) => 0,
    };
    Ok(TuiModel::new(
        env::var("DEMIURGE_REPOSITORY").unwrap_or_default(),
        pull_request,
        env::var("DEMIURGE_TITLE").unwrap_or_default(),
        env::var("DEMIURGE_DIFF").unwrap_or_default(),
    ))
}

fn run_tui_loop(terminal: &TuiTerminal, model: &TuiModel, port: &dyn ReviewPort) -> io::Result<()> {
    loop {
        TuiRenderer::draw(terminal, model)?;
        if handle_tui_event(model, port)? {
            break;
        }
    }
    Ok(())
}

fn handle_tui_event(model: &TuiModel, port: &dyn ReviewPort) -> io::Result<bool> {
    if !event::poll(Duration::from_millis(100))? {
        return Ok(false);
    }
    match event::read()? {
        Event::Key(key) => Ok(handle_key(model, port, key.code)),
        _ => Ok(false),
    }
}

fn handle_key(model: &TuiModel, port: &dyn ReviewPort, key: KeyCode) -> bool {
    match key {
        KeyCode::Enter => {
            model.submit(port);
            false
        }
        KeyCode::Esc => true,
        _ => false,
    }
}
