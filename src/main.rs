use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use demiurge::composition::CompositionRoot;
use demiurge_presentation_cli::Cli;
use demiurge_presentation_daemon::Daemon;
use demiurge_presentation_tui::{TuiModel, TuiRenderer};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    cell::RefCell,
    env,
    error::Error,
    io::{self, BufReader},
    time::Duration,
};

type TuiTerminal = RefCell<Terminal<CrosstermBackend<io::Stdout>>>;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let root = CompositionRoot::from_environment();
    match selected_mode()?.as_str() {
        "review" => run_review(&root),
        "daemon" => run_daemon(&root),
        "tui" => run_tui(&root).map_err(Into::into),
        _ => Err("expected one of: review, daemon, tui".into()),
    }
}

fn selected_mode() -> Result<String, Box<dyn Error>> {
    env::args_os()
        .nth(1)
        .and_then(|argument| argument.into_string().ok())
        .ok_or_else(|| "expected one of: review, daemon, tui".into())
}

fn run_review(root: &CompositionRoot) -> Result<(), Box<dyn Error>> {
    let output = Cli::run_review(env::args_os(), root.review_service())?;
    print!("{output}");
    Ok(())
}

fn run_daemon(root: &CompositionRoot) -> Result<(), Box<dyn Error>> {
    let input = BufReader::new(io::stdin().lock());
    let output = Daemon::new(root.review_service()).run(input)?;
    print!("{output}");
    Ok(())
}

fn run_tui(root: &CompositionRoot) -> io::Result<()> {
    enter_tui_terminal()?;
    let terminal = RefCell::new(Terminal::new(CrosstermBackend::new(io::stdout()))?);
    let model = tui_model_from_environment();
    let result = run_tui_loop(root, &terminal, &model);
    restore_tui_terminal(&terminal)?;
    result
}

fn enter_tui_terminal() -> io::Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)
}

fn restore_tui_terminal(terminal: &TuiTerminal) -> io::Result<()> {
    disable_raw_mode()?;
    terminal.borrow_mut().show_cursor()?;
    execute!(io::stdout(), LeaveAlternateScreen)
}

fn tui_model_from_environment() -> TuiModel {
    TuiModel::new(
        env::var("DEMIURGE_REPOSITORY").unwrap_or_default(),
        env::var("DEMIURGE_PULL_REQUEST")
            .ok()
            .and_then(|number| number.parse().ok())
            .unwrap_or_default(),
        env::var("DEMIURGE_TITLE").unwrap_or_default(),
        env::var("DEMIURGE_DIFF").unwrap_or_default(),
    )
}

fn run_tui_loop(
    root: &CompositionRoot,
    terminal: &TuiTerminal,
    model: &TuiModel,
) -> io::Result<()> {
    loop {
        TuiRenderer::draw(terminal, model)?;
        if handle_tui_event(root, model)? {
            break;
        }
    }
    Ok(())
}

fn handle_tui_event(root: &CompositionRoot, model: &TuiModel) -> io::Result<bool> {
    if !event::poll(Duration::from_millis(100))? {
        return Ok(false);
    }
    match event::read()? {
        Event::Key(key) => Ok(handle_key(root, model, key.code)),
        _ => Ok(false),
    }
}

fn handle_key(root: &CompositionRoot, model: &TuiModel, key: KeyCode) -> bool {
    match key {
        KeyCode::Enter => {
            model.submit(root.review_service());
            false
        }
        KeyCode::Esc => true,
        _ => false,
    }
}
