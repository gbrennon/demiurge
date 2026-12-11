use crate::config_args::ConfigArgs;

pub type CompositionError = std::convert::Infallible;

pub struct Application {
    _config_args: ConfigArgs,
}

impl Application {
    pub fn from_args() -> Result<Application, CompositionError> {
        Ok(Self {
            _config_args: ConfigArgs::default(),
        })
    }

    pub fn run(self) -> Result<(), CompositionError> {
        Ok(())
    }
}
