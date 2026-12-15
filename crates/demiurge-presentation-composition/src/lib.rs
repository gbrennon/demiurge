mod application;
mod config_args;

pub use application::{Application, CompositionError};
pub use config_args::ConfigArgs;

pub fn run() {
    if let Err(error) = Application::from_args().and_then(Application::run) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
