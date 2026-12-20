use crate::message_handler_error::MessageHandlerError;

pub trait CommandHandler<C>: Send + Sync + 'static
where
    C: Send + Sync + 'static,
{
    fn handle(&self, command: &C) -> Result<(), MessageHandlerError>;
}
