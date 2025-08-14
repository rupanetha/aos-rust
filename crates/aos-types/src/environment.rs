use alloc::{string::String, vec::Vec, collections::BTreeMap};
use serde::{Deserialize, Serialize};
use crate::{MessageTag, AosError, AosResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcessEnvironment {
    #[serde(rename = "Process")]
    pub process: ProcessInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcessInfo {
    #[serde(rename = "Id")]
    pub id: String,

    #[serde(rename = "Owner")]
    pub owner: String,

    #[serde(rename = "TagArray", skip_serializing_if = "Option::is_none")]
    pub tag_array: Option<Vec<MessageTag>>,

    #[serde(rename = "Tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<BTreeMap<String, String>>,

    #[serde(rename = "Authorities", skip_serializing_if = "Option::is_none")]
    pub authorities: Option<Vec<String>>,

    #[serde(rename = "Module", skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,

    #[serde(rename = "Scheduler", skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<String>,

    #[serde(rename = "Block-Height", skip_serializing_if = "Option::is_none")]
    pub block_height: Option<u64>,

    #[serde(rename = "Timestamp", skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
}

impl ProcessEnvironment {
    pub fn new(id: impl Into<String>, owner: impl Into<String>) -> Self {
        Self {
            process: ProcessInfo {
                id: id.into(),
                owner: owner.into(),
                tag_array: None,
                tags: None,
                authorities: None,
                module: None,
                scheduler: None,
                block_height: None,
                timestamp: None,
            }
        }
    }

    pub fn with_authorities(mut self, authorities: Vec<String>) -> Self {
        self.process.authorities = Some(authorities);
        self
    }

    pub fn with_tags(mut self, tags: BTreeMap<String, String>) -> Self {
        self.process.tags = Some(tags);
        self
    }

    pub fn with_tag_array(mut self, tags: Vec<MessageTag>) -> Self {
        self.process.tag_array = Some(tags);
        self
    }

    pub fn with_module(mut self, module: impl Into<String>) -> Self {
        self.process.module = Some(module.into());
        self
    }

    pub fn with_scheduler(mut self, scheduler: impl Into<String>) -> Self {
        self.process.scheduler = Some(scheduler.into());
        self
    }

    pub fn with_block_height(mut self, height: u64) -> Self {
        self.process.block_height = Some(height);
        self
    }

    pub fn with_timestamp(mut self, timestamp: u64) -> Self {
        self.process.timestamp = Some(timestamp);
        self
    }

    pub fn get_tag(&self, name: &str) -> Option<String> {
        if let Some(ref tags) = self.process.tags {
            if let Some(value) = tags.get(name) {
                return Some(value.clone());
            }
        }

        if let Some(ref tag_array) = self.process.tag_array {
            for tag in tag_array {
                if tag.name == name {
                    return Some(tag.value.clone());
                }
            }
        }
        
        None
    }

    pub fn has_tag(&self, name: &str) -> bool {
        self.get_tag(name).is_some()
    }

    pub fn all_tags(&self) -> BTreeMap<String, String> {
        let mut result = BTreeMap::new();
        
        if let Some(ref tags) = self.process.tags {
            result.extend(tags.clone());
        }
        
        if let Some(ref tag_array) = self.process.tag_array {
            for tag in tag_array {
                result.insert(tag.name.clone(), tag.value.clone());
            }
        }
        
        result
    }

    pub fn authorities(&self) -> Vec<String> {
        self.process.authorities.clone().unwrap_or_default()
    }

    pub fn is_authority(&self, address: &str) -> bool {
        self.authorities().contains(&address.to_string()) || address == self.process.owner
    }

    pub fn validate(&self) -> AosResult<()> {
        if self.process.id.is_empty() {
            return Err(AosError::validation("Process ID is required"));
        }
        
        if self.process.owner.is_empty() {
            return Err(AosError::validation("Process Owner is required"));
        }

        if let Some(ref tag_array) = self.process.tag_array {
            for tag in tag_array {
                tag.validate()?;
            }
        }

        if let Some(ref authorities) = self.process.authorities {
            for authority in authorities {
                if authority.is_empty() {
                    return Err(AosError::validation("Authority address cannot be empty"));
                }
            }
        }
        
        Ok(())
    }

    pub fn to_json(&self) -> AosResult<String> {
        serde_json::to_string(self).map_err(AosError::from)
    }

    pub fn from_json(json: &str) -> AosResult<Self> {
        serde_json::from_str(json).map_err(AosError::from)
    }

    #[cfg(test)]
    pub fn test_env(id: &str, owner: &str) -> Self {
        Self::new(id, owner)
            .with_module("test-module")
            .with_scheduler("test-scheduler")
            .with_timestamp(1000000)
    }
}

impl ProcessInfo {
    pub fn name(&self) -> Option<String> {
        if let Some(ref tags) = self.tags {
            if let Some(name) = tags.get("Name") {
                return Some(name.clone());
            }
        }

        if let Some(ref tag_array) = self.tag_array {
            for tag in tag_array {
                if tag.name == "Name" {
                    return Some(tag.value.clone());
                }
            }
        }
        
        None
    }

    pub fn app_name(&self) -> Option<String> {
        if let Some(ref tags) = self.tags {
            if let Some(app) = tags.get("App-Name") {
                return Some(app.clone());
            }
        }

        if let Some(ref tag_array) = self.tag_array {
            for tag in tag_array {
                if tag.name == "App-Name" {
                    return Some(tag.value.clone());
                }
            }
        }
        
        None
    }

    pub fn app_version(&self) -> Option<String> {
        if let Some(ref tags) = self.tags {
            if let Some(version) = tags.get("App-Version") {
                return Some(version.clone());
            }
        }

        if let Some(ref tag_array) = self.tag_array {
            for tag in tag_array {
                if tag.name == "App-Version" {
                    return Some(tag.value.clone());
                }
            }
        }
        
        None
    }
}

pub mod utils {
    use super::*;

    pub fn create_dev_environment(process_id: &str, owner: &str) -> ProcessEnvironment {
        let mut tags = BTreeMap::new();
        tags.insert("App-Name".to_string(), "aos-rust-dev".to_string());
        tags.insert("App-Version".to_string(), crate::VERSION.to_string());
        tags.insert("Environment".to_string(), "development".to_string());
        
        ProcessEnvironment::new(process_id, owner)
            .with_tags(tags)
            .with_module("aos-rust-module")
            .with_authorities(vec![owner.to_string()])
    }

    pub fn create_prod_environment(
        process_id: &str, 
        owner: &str,
        module: &str,
        scheduler: &str,
    ) -> ProcessEnvironment {
        let mut tags = BTreeMap::new();
        tags.insert("App-Name".to_string(), "aos-rust".to_string());
        tags.insert("App-Version".to_string(), crate::VERSION.to_string());
        tags.insert("Environment".to_string(), "production".to_string());
        
        ProcessEnvironment::new(process_id, owner)
            .with_tags(tags)
            .with_module(module)
            .with_scheduler(scheduler)
            .with_authorities(vec![owner.to_string()])
    }

    pub fn get_process_type(env: &ProcessEnvironment) -> Option<String> {
        env.get_tag("Type").or_else(|| env.get_tag("Process-Type"))
    }

    pub fn is_token_process(env: &ProcessEnvironment) -> bool {
        get_process_type(env)
            .map(|t| t.to_lowercase() == "token")
            .unwrap_or(false)
    }

    pub fn is_game_process(env: &ProcessEnvironment) -> bool {
        get_process_type(env)
            .map(|t| t.to_lowercase() == "game")
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_environment_creation() {
        let env = ProcessEnvironment::new("proc-1", "owner-1");
        assert_eq!(env.process.id, "proc-1");
        assert_eq!(env.process.owner, "owner-1");
    }
    
    #[test]
    fn test_environment_with_authorities() {
        let env = ProcessEnvironment::new("proc-1", "owner-1")
            .with_authorities(vec!["auth-1".to_string(), "auth-2".to_string()]);
            
        assert!(env.is_authority("auth-1"));
        assert!(env.is_authority("owner-1")); // Owner is always authority
        assert!(!env.is_authority("random"));
    }
    
    #[test]
    fn test_tag_operations() {
        let mut tags = BTreeMap::new();
        tags.insert("Name".to_string(), "Test Process".to_string());
        
        let env = ProcessEnvironment::new("proc-1", "owner-1")
            .with_tags(tags);
            
        assert_eq!(env.get_tag("Name"), Some("Test Process".to_string()));
        assert!(env.has_tag("Name"));
        assert!(!env.has_tag("NonExistent"));
    }
    
    #[test]
    fn test_validation() {
        let valid_env = ProcessEnvironment::new("proc-1", "owner-1");
        assert!(valid_env.validate().is_ok());
        
        let invalid_env = ProcessEnvironment::new("", "owner-1");
        assert!(invalid_env.validate().is_err());
    }
}
