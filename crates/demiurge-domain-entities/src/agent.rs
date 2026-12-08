use demiurge_domain_value_objects::{AgentCapability, AgentId, AgentRole, AgentStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    id: AgentId,
    role: AgentRole,
    capabilities: Vec<AgentCapability>,
    status: AgentStatus,
}

impl Agent {
    pub fn new(id: AgentId, role: AgentRole) -> Self {
        Self {
            id,
            role,
            capabilities: Vec::new(),
            status: AgentStatus::ACTIVE,
        }
    }

    pub fn id(&self) -> &AgentId {
        &self.id
    }

    pub fn role(&self) -> &AgentRole {
        &self.role
    }

    pub fn capabilities(&self) -> &[AgentCapability] {
        &self.capabilities
    }

    pub fn status(&self) -> AgentStatus {
        self.status
    }

    pub fn grant_capability(&self, capability: AgentCapability) -> Self {
        let capabilities = self
            .capabilities
            .iter()
            .cloned()
            .chain((!self.capabilities.contains(&capability)).then_some(capability))
            .collect();

        Self {
            capabilities,
            ..self.clone()
        }
    }

    pub fn deactivate(&self) -> Self {
        Self {
            status: AgentStatus::INACTIVE,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Agent;
    use demiurge_domain_value_objects::{AgentCapability, AgentId, AgentRole, AgentStatus};

    fn agent() -> Agent {
        Agent::new(
            AgentId::new("agent-1").expect("agent ID should be valid"),
            AgentRole::new("reviewer").expect("role should be valid"),
        )
    }

    #[test]
    fn creates_an_active_agent() {
        let agent = agent();

        assert_eq!(agent.id().as_str(), "agent-1");
        assert_eq!(agent.role().as_str(), "reviewer");
        assert_eq!(agent.status(), AgentStatus::ACTIVE);
        assert!(agent.capabilities().is_empty());
    }

    #[test]
    fn grants_each_capability_once() {
        let capability = AgentCapability::new("inspect-diff").expect("capability should be valid");
        let agent = agent()
            .grant_capability(capability.clone())
            .grant_capability(capability);

        assert_eq!(
            agent.capabilities(),
            &[AgentCapability::new("inspect-diff").unwrap()]
        );
    }

    #[test]
    fn deactivates_without_mutating_original() {
        let original = agent();
        let inactive = original.deactivate();

        assert_eq!(original.status(), AgentStatus::ACTIVE);
        assert_eq!(inactive.status(), AgentStatus::INACTIVE);
    }
}
