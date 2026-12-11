use demiurge_presentation_composition::Application;

fn main() {
    if let Err(error) = Application::from_args().and_then(Application::run) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
