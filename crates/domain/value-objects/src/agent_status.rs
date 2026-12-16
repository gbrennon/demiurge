#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    Active,
    Inactive,
}

impl AgentStatus {
    pub const ACTIVE: Self = Self::Active;
    pub const INACTIVE: Self = Self::Inactive;

    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }
}

#[cfg(test)]
mod tests {
    use super::AgentStatus;

    #[test]
    fn active_status_reports_active() {
        assert!(AgentStatus::ACTIVE.is_active());
    }

    #[test]
    fn inactive_status_reports_inactive() {
        assert!(!AgentStatus::INACTIVE.is_active());
    }
}
