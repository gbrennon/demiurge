use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ports_inbound::{CommandHandler, EventHandler, MessageHandlerError};
use ports_outbound::{
    CommandMessage, CommandSender, EventMessage, EventPublisher, MessageDispatchError,
};

type EventCallback = Arc<dyn Fn(&EventMessage) -> Result<(), MessageDispatchError> + Send + Sync>;
type CommandCallback =
    Arc<dyn Fn(&CommandMessage) -> Result<(), MessageDispatchError> + Send + Sync>;
type BusState = (
    HashMap<TypeId, Vec<EventCallback>>,
    HashMap<TypeId, CommandCallback>,
);

#[derive(Clone)]
pub struct InMemoryMessageBus {
    state: Arc<Mutex<BusState>>,
}

impl Default for InMemoryMessageBus {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryMessageBus {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new((HashMap::new(), HashMap::new()))),
        }
    }

    pub fn register_event_handler<E, H>(&self, handler: H) -> Result<(), MessageDispatchError>
    where
        E: Send + Sync + 'static,
        H: EventHandler<E>,
    {
        let callback: EventCallback = Arc::new(move |message| {
            let event =
                message
                    .downcast_ref::<E>()
                    .ok_or_else(|| MessageDispatchError::TypeMismatch {
                        expected: std::any::type_name::<E>(),
                        actual: message.type_name(),
                    })?;
            handler
                .handle(event)
                .map_err(|error| Self::handler_failure::<E>(error))
        });

        self.state
            .lock()
            .map_err(|_| MessageDispatchError::BusUnavailable)?
            .0
            .entry(TypeId::of::<E>())
            .or_default()
            .push(callback);
        Ok(())
    }

    pub fn register_command_handler<C, H>(&self, handler: H) -> Result<(), MessageDispatchError>
    where
        C: Send + Sync + 'static,
        H: CommandHandler<C>,
    {
        let mut state = self
            .state
            .lock()
            .map_err(|_| MessageDispatchError::BusUnavailable)?;
        let message_type = TypeId::of::<C>();
        if state.1.contains_key(&message_type) {
            return Err(MessageDispatchError::DuplicateCommandHandler {
                message_type: std::any::type_name::<C>(),
            });
        }

        let callback: CommandCallback = Arc::new(move |message| {
            let command =
                message
                    .downcast_ref::<C>()
                    .ok_or_else(|| MessageDispatchError::TypeMismatch {
                        expected: std::any::type_name::<C>(),
                        actual: message.type_name(),
                    })?;
            handler
                .handle(command)
                .map_err(|error| Self::handler_failure::<C>(error))
        });
        state.1.insert(message_type, callback);
        Ok(())
    }

    fn event_handlers(
        &self,
        message_type: TypeId,
    ) -> Result<Vec<EventCallback>, MessageDispatchError> {
        self.state
            .lock()
            .map_err(|_| MessageDispatchError::BusUnavailable)?
            .0
            .get(&message_type)
            .cloned()
            .ok_or(MessageDispatchError::NoHandler {
                message_type: "unknown event",
            })
    }

    fn command_handler(
        &self,
        message_type: TypeId,
    ) -> Result<CommandCallback, MessageDispatchError> {
        self.state
            .lock()
            .map_err(|_| MessageDispatchError::BusUnavailable)?
            .1
            .get(&message_type)
            .cloned()
            .ok_or(MessageDispatchError::NoHandler {
                message_type: "unknown command",
            })
    }
}

impl EventPublisher for InMemoryMessageBus {
    fn publish(&self, event: EventMessage) -> Result<(), MessageDispatchError> {
        let handlers = self
            .event_handlers(event.type_id())
            .map_err(|error| Self::replace_unknown_type(error, event.type_name()))?;
        for handler in handlers {
            handler(&event)?;
        }
        Ok(())
    }
}

impl CommandSender for InMemoryMessageBus {
    fn send(&self, command: CommandMessage) -> Result<(), MessageDispatchError> {
        let handler = self
            .command_handler(command.type_id())
            .map_err(|error| Self::replace_unknown_type(error, command.type_name()))?;
        handler(&command)
    }
}

impl InMemoryMessageBus {
    fn handler_failure<T>(error: MessageHandlerError) -> MessageDispatchError {
        MessageDispatchError::HandlerFailed {
            message_type: std::any::type_name::<T>(),
            error: match error {
                MessageHandlerError::Failed(message) => message,
            },
        }
    }

    fn replace_unknown_type(
        error: MessageDispatchError,
        message_type: &'static str,
    ) -> MessageDispatchError {
        match error {
            MessageDispatchError::NoHandler { .. } => {
                MessageDispatchError::NoHandler { message_type }
            }
            other => other,
        }
    }
}
