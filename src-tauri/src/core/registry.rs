use crate::core::types::{
    ImplementationStatus, ModuleDescriptor, ModuleId, ModuleState, SecurityProfile,
};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("Módulo não encontrado: {0}")]
    ModuleNotFound(String),
    #[error("Módulo indisponível no estado atual ({0})")]
    ModuleUnavailable(String),
}

/// Gerenciador central de estado dos módulos com isolamento de falhas.
pub struct ModuleRegistry {
    modules: HashMap<ModuleId, ModuleDescriptor>,
    active_profile: SecurityProfile,
}

impl ModuleRegistry {
    pub fn new(initial_modules: Vec<ModuleDescriptor>) -> Self {
        let mut modules = HashMap::new();
        for m in initial_modules {
            modules.insert(m.id, m);
        }
        Self {
            modules,
            active_profile: SecurityProfile::Balanced,
        }
    }

    pub fn list(&self) -> Vec<ModuleDescriptor> {
        let mut list: Vec<ModuleDescriptor> = self.modules.values().cloned().collect();
        list.sort_by_key(|m| (m.milestone, m.id.as_str()));
        list
    }

    pub fn get(&self, id: ModuleId) -> Option<&ModuleDescriptor> {
        self.modules.get(&id)
    }

    pub fn active_profile(&self) -> SecurityProfile {
        self.active_profile
    }

    /// Alterna um módulo sem permitir que uma falha derrube o núcleo.
    pub fn set_enabled(&mut self, id: ModuleId, enabled: bool) -> Result<ModuleDescriptor, RegistryError> {
        let module = self
            .modules
            .get_mut(&id)
            .ok_or_else(|| RegistryError::ModuleNotFound(id.as_str().to_string()))?;

        if enabled
            && matches!(
                module.implementation_status,
                ImplementationStatus::Planned | ImplementationStatus::Blocked
            )
        {
            module.enabled = false;
            module.state = ModuleState::Unavailable;
            return Err(RegistryError::ModuleUnavailable(format!(
                "{} ainda está planejado/bloqueado e não pode ser ativado como proteção ativa.",
                module.name
            )));
        }

        module.enabled = enabled;
        module.state = if enabled {
            ModuleState::Active
        } else {
            ModuleState::Disabled
        };
        module.last_error = None;
        self.active_profile = SecurityProfile::Custom;
        Ok(module.clone())
    }

    /// Restaura o estado persistido no banco de dados.
    pub fn restore_state(&mut self, id: ModuleId, enabled: bool) {
        if let Some(module) = self.modules.get_mut(&id) {
            if matches!(
                module.implementation_status,
                ImplementationStatus::Planned | ImplementationStatus::Blocked
            ) {
                module.enabled = false;
                module.state = ModuleState::Unavailable;
                return;
            }
            module.enabled = enabled;
            module.state = if enabled {
                ModuleState::Active
            } else {
                ModuleState::Disabled
            };
        }
    }

    pub fn set_profile(&mut self, profile: SecurityProfile) {
        self.active_profile = profile;
    }

    pub fn record_module_error(&mut self, id: ModuleId, error_message: String) {
        if let Some(module) = self.modules.get_mut(&id) {
            module.state = ModuleState::Error;
            module.last_error = Some(error_message);
        }
    }
}
