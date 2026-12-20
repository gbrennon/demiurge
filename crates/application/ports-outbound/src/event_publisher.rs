use crate::{EventMessage, MessageDispatchError};

pub trait EventPublisher: Send + Sync {
    fn publish(&self, event: EventMessage) -> Result<(), MessageDispatchError>;
}
