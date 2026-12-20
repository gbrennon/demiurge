use std::any::{Any, TypeId};

pub struct CommandMessage {
    value: Box<dyn Any + Send + Sync>,
    type_name: &'static str,
}

impl CommandMessage {
    pub fn new<T>(command: T) -> Self
    where
        T: Any + Send + Sync,
    {
        Self {
            value: Box::new(command),
            type_name: std::any::type_name::<T>(),
        }
    }

    pub fn type_id(&self) -> TypeId {
        self.value.as_ref().type_id()
    }

    pub fn type_name(&self) -> &'static str {
        self.type_name
    }

    pub fn downcast_ref<T>(&self) -> Option<&T>
    where
        T: Any,
    {
        self.value.downcast_ref()
    }
}
