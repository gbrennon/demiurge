use std::sync::{Arc, Mutex};

use message_bus::InMemoryMessageBus;
use ports_inbound::{CommandHandler, EventHandler, MessageHandlerError};
use ports_outbound::{
    CommandMessage, CommandSender, EventMessage, EventPublisher, MessageDispatchError,
};

struct RecordingHandler {
    label: &'static str,
    messages: Arc<Mutex<Vec<String>>>,
    fail: bool,
}

impl EventHandler<String> for RecordingHandler {
    fn handle(&self, event: &String) -> Result<(), MessageHandlerError> {
        if self.fail {
            return Err(MessageHandlerError::Failed("event failed".to_owned()));
        }
        self.messages
            .lock()
            .expect("message storage should not be poisoned")
            .push(format!("event:{}:{}", self.label, event));
        Ok(())
    }
}

impl CommandHandler<u32> for RecordingHandler {
    fn handle(&self, command: &u32) -> Result<(), MessageHandlerError> {
        if self.fail {
            return Err(MessageHandlerError::Failed("command failed".to_owned()));
        }
        self.messages
            .lock()
            .expect("message storage should not be poisoned")
            .push(format!("command:{}:{}", self.label, command));
        Ok(())
    }
}

fn handler(
    label: &'static str,
    messages: &Arc<Mutex<Vec<String>>>,
    fail: bool,
) -> RecordingHandler {
    RecordingHandler {
        label,
        messages: Arc::clone(messages),
        fail,
    }
}

#[test]
fn publishes_events_to_registered_handlers_in_registration_order() {
    let bus = InMemoryMessageBus::new();
    let messages = Arc::new(Mutex::new(Vec::new()));
    bus.register_event_handler::<String, _>(handler("first", &messages, false))
        .expect("first event handler registration should succeed");
    bus.register_event_handler::<String, _>(handler("second", &messages, false))
        .expect("second event handler registration should succeed");

    bus.publish(EventMessage::new("reviewed".to_owned()))
        .expect("event publication should succeed");

    assert_eq!(
        *messages
            .lock()
            .expect("message storage should not be poisoned"),
        vec!["event:first:reviewed", "event:second:reviewed"]
    );
}

#[test]
fn sends_a_command_to_its_single_registered_handler() {
    let bus = InMemoryMessageBus::new();
    let messages = Arc::new(Mutex::new(Vec::new()));
    bus.register_command_handler::<u32, _>(handler("only", &messages, false))
        .expect("command handler registration should succeed");

    bus.send(CommandMessage::new(7_u32))
        .expect("command sending should succeed");

    assert_eq!(
        *messages
            .lock()
            .expect("message storage should not be poisoned"),
        vec!["command:only:7"]
    );
}

#[test]
fn rejects_duplicate_command_handlers() {
    let bus = InMemoryMessageBus::new();
    let messages = Arc::new(Mutex::new(Vec::new()));
    bus.register_command_handler::<u32, _>(handler("first", &messages, false))
        .expect("first command handler registration should succeed");

    let error = bus
        .register_command_handler::<u32, _>(handler("second", &messages, false))
        .expect_err("duplicate command handlers must be rejected");

    assert_eq!(
        error,
        MessageDispatchError::DuplicateCommandHandler {
            message_type: "u32"
        }
    );
}

#[test]
fn reports_missing_handlers() {
    let bus = InMemoryMessageBus::new();

    let error = bus
        .send(CommandMessage::new(7_u32))
        .expect_err("sending without a handler must fail");

    assert_eq!(
        error,
        MessageDispatchError::NoHandler {
            message_type: "u32"
        }
    );
}

#[test]
fn propagates_handler_failures() {
    let bus = InMemoryMessageBus::new();
    let messages = Arc::new(Mutex::new(Vec::new()));
    bus.register_event_handler::<String, _>(handler("failed", &messages, true))
        .expect("event handler registration should succeed");

    let error = bus
        .publish(EventMessage::new("reviewed".to_owned()))
        .expect_err("handler failure must fail publication");

    assert_eq!(
        error,
        MessageDispatchError::HandlerFailed {
            message_type: "alloc::string::String",
            error: "event failed".to_owned(),
        }
    );
}
