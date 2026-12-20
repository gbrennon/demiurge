use crate::{CommandMessage, MessageDispatchError};

pub trait CommandSender: Send + Sync {
    fn send(&self, command: CommandMessage) -> Result<(), MessageDispatchError>;
}
