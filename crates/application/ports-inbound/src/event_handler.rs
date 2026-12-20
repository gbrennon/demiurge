use crate::message_handler_error::MessageHandlerError;

pub trait EventHandler<E>: Send + Sync + 'static
where
    E: Send + Sync + 'static,
{
    fn handle(&self, event: &E) -> Result<(), MessageHandlerError>;
}
