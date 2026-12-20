use crate::{EventMessage, MessageDispatchError};

pub trait EventPublisher: Send + Sync {
    /// Publishes the event to registered handlers in registration order.
    ///
    /// If a handler fails, earlier handlers have already run and are not rolled back.
    fn publish(&self, event: EventMessage) -> Result<(), MessageDispatchError>;
}
