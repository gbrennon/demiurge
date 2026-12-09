mod composition;

use composition::CompositionRoot;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use demiurge_presentation_cli::Cli;
use demiurge_presentation_daemon::Daemon;
use demiurge_presentation_tui::{TuiModel, TuiRenderer};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    cell::RefCell,
    env,
    error::Error,
    io::{self, BufReader, Write},
    time::Duration,
};

type TuiTerminal = RefCell<Terminal<CrosstermBackend<io::Stdout>>>;

struct Application {
    composition: CompositionRoot,
}

impl Application {
    fn from_environment() -> Self {
        Self {
            composition: CompositionRoot::from_environment(),
        }
    }

    fn run(&self) -> Result<(), Box<dyn Error>> {
        match Self::selected_mode()?.as_str() {
            "review" => self.run_review(),
            "daemon" => self.run_daemon(),
            "tui" => self.run_tui().map_err(Into::into),
            _ => Err("expected one of: review, daemon, tui".into()),
        }
    }

    fn selected_mode() -> Result<String, Box<dyn Error>> {
        env::args_os()
            .nth(1)
            .and_then(|argument| argument.into_string().ok())
            .ok_or_else(|| "expected one of: review, daemon, tui".into())
    }

    fn run_review(&self) -> Result<(), Box<dyn Error>> {
        let output = Cli::run_review(env::args_os(), self.composition.review_service())?;
        print!("{output}");
        Ok(())
    }

    fn run_daemon(&self) -> Result<(), Box<dyn Error>> {
        let input = BufReader::new(io::stdin().lock());
        let output = RefCell::new(io::stdout().lock());
        Daemon::new(self.composition.review_service()).run(input, |line| {
            output.borrow_mut().write_all(line.as_bytes())?;
            output.borrow_mut().flush()
        })?;
        Ok(())
    }

    fn run_tui(&self) -> io::Result<()> {
        let model = self.tui_model_from_environment()?;
        Self::enter_tui_terminal()?;
        let terminal = RefCell::new(Terminal::new(CrosstermBackend::new(io::stdout()))?);
        let result = self.run_tui_loop(&terminal, &model);
        Self::restore_tui_terminal(&terminal)?;
        result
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

    fn tui_model_from_environment(&self) -> io::Result<TuiModel> {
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

    fn run_tui_loop(&self, terminal: &TuiTerminal, model: &TuiModel) -> io::Result<()> {
        loop {
            TuiRenderer::draw(terminal, model)?;
            if self.handle_tui_event(model)? {
                break;
            }
        }
        Ok(())
    }

    fn handle_tui_event(&self, model: &TuiModel) -> io::Result<bool> {
        if !event::poll(Duration::from_millis(100))? {
            return Ok(false);
        }
        match event::read()? {
            Event::Key(key) => Ok(self.handle_key(model, key.code)),
            _ => Ok(false),
        }
    }

    fn handle_key(&self, model: &TuiModel, key: KeyCode) -> bool {
        match key {
            KeyCode::Enter => {
                model.submit(self.composition.review_service());
                false
            }
            KeyCode::Esc => true,
            _ => false,
        }
    }
}

fn main() {
    if let Err(error) = Application::from_environment().run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
