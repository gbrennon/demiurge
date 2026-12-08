use demiurge_domain_value_objects::{AgentCapability, AgentId, AgentRole, AgentStatus};

/// An immutable domain agent with a role, capabilities, and lifecycle status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    id: AgentId,
    role: AgentRole,
    capabilities: Vec<AgentCapability>,
    status: AgentStatus,
}

impl Agent {
    /// Creates an active agent with no capabilities.
    pub fn new(id: AgentId, role: AgentRole) -> Self {
        Self {
            id,
            role,
            capabilities: Vec::new(),
            status: AgentStatus::ACTIVE,
        }
    }

    /// Returns the agent identity.
    pub fn id(&self) -> &AgentId {
        &self.id
    }

    /// Returns the role, capabilities, and lifecycle status as one profile.
    pub fn profile(&self) -> (&AgentRole, &[AgentCapability], AgentStatus) {
        (&self.role, &self.capabilities, self.status)
    }

    /// Returns a new agent with the capability granted once.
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

    /// Returns a new inactive agent without mutating the original.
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
        let (role, capabilities, status) = agent.profile();
        assert_eq!(role.as_str(), "reviewer");
        assert_eq!(status, AgentStatus::ACTIVE);
        assert!(capabilities.is_empty());
    }

    #[test]
    fn grants_each_capability_once() {
        let capability = AgentCapability::new("inspect-diff").expect("capability should be valid");
        let agent = agent()
            .grant_capability(capability.clone())
            .grant_capability(capability);

        assert_eq!(
            agent.profile().1,
            &[AgentCapability::new("inspect-diff").unwrap()]
        );
    }

    #[test]
    fn deactivates_without_mutating_original() {
        let original = agent();
        let inactive = original.deactivate();

        assert_eq!(original.profile().2, AgentStatus::ACTIVE);
        assert_eq!(inactive.profile().2, AgentStatus::INACTIVE);
    }
}
