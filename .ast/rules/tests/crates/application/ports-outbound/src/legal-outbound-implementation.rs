use std::any::TypeId;

struct CommandMessage;
struct EventMessage;
enum MessageDispatchError {}

trait CommandSender {
    fn send(&self, command: CommandMessage) -> Result<(), MessageDispatchError>;
}

trait EventPublisher {
    fn publish(&self, event: EventMessage) -> Result<(), MessageDispatchError>;
}

impl CommandMessage {
    pub fn new<T>(command: T) -> Self {
        let _ = command;
        Self
    }

    pub fn type_id(&self) -> TypeId {
        TypeId::of::<Self>()
    }

    pub fn type_name(&self) -> &'static str {
        "CommandMessage"
    }

    pub fn downcast_ref<T>(&self) -> Option<&T> {
        let _ = self;
        None
    }
}

impl EventMessage {
    pub fn new<T>(event: T) -> Self {
        let _ = event;
        Self
    }

    pub fn type_id(&self) -> TypeId {
        TypeId::of::<Self>()
    }

    pub fn type_name(&self) -> &'static str {
        "EventMessage"
    }

    pub fn downcast_ref<T>(&self) -> Option<&T> {
        let _ = self;
        None
    }
}
