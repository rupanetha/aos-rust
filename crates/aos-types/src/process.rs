use alloc::{string::String, vec::Vec, collections::BTreeMap};
use serde::{Deserialize, Serialize};
use crate::{OutboundMessage, SpawnMessage, AssignmentMessage, ProcessEnvironment, AosError, AosResult};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProcessOutbox {
    #[serde(rename = "Messages")]
    pub messages: Vec<OutboundMessage>,

    #[serde(rename = "Spawns")]
    pub spawns: Vec<SpawnMessage>,

    #[serde(rename = "Assignments")]
    pub assignments: Vec<AssignmentMessage>,
}

impl ProcessOutbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.spawns.clear();
        self.assignments.clear();
    }

    pub fn add_message(&mut self, message: OutboundMessage) {
        self.messages.push(message);
    }

    pub fn add_spawn(&mut self, spawn: SpawnMessage) {
        self.spawns.push(spawn);
    }

    pub fn add_assignment(&mut self, assignment: AssignmentMessage) {
        self.assignments.push(assignment);
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty() && self.spawns.is_empty() && self.assignments.is_empty()
    }

    pub fn total_items(&self) -> usize {
       self.messages.len() + self.spawns.len() + self.assignments.len()
    }

    pub fn messages_by_action(&self, action:&str) -> Vec<&OutboundMessage> {
        self.messages 
            .iter()
            .filter(|msg| {
                msg.tags
                    .iter()
                    .any(|tag| tag.name == "Action" && tag.value == action)
            })
            .collect()
    }

    pub fn remove_messages_to(&mut self, target: &str) {
        self.messages.retain(|msg| msg.target != target);
    }

    pub fn validate(&self) -> AosResult<()> {
        for message in &self.messages {
            message.validate()?;
        }
        
        for spawn in &self.spawns {
            spawn.validate()?;
        }

        for assignment in &self.assignments {
            assignment.validate()?;
        }
        Ok(())
    }

    pub fn to_json(&self) -> AosResult<String> {
        serde_json::to_string(self).map_err(AosError::from)
    }

    pub fn from_json(json: &str) -> AosResult<Self> {
        serde_json::from_str(json).map_err(AosError::from)
    }

    pub fn merge(&mut self, other: ProcessResult) {
        if !other.output.data.is_empty() {
            self.output.append(&other.output.data);
        }

        if self.output.prompt.is_empty() && !other.output.prompt.is_empty() {
            self.output.prompt = other.output.prompt;
        }

        self.messages.extend(other.messages);
        self.spawns.extend(other.spawns);
        self.assignments.extend(other.assignments);

        if let Some(other_gas) = other.gas_used {
            self.gas_used = Some(self.gas_used.unwrap_or(0) + other_gas);
        }

        if self.error.is_none() && other.error.is_some() {
            self.error = other.error;
        }
    }
}

#[derive(Debug, Clone)]
pub struct SendResult {
    pub message: OutboundMessage,
    pub reference: String,
}

impl SendResult {
    pub fn new(message: OutboundMessage, reference: String) -> Self {
        Self { message, reference }
    }

    pub fn target(&self) -> &String {
        &self.message.target
    }

    pub fn action(&self) -> Option<String> {
        self.message
            .tags
            .iter()
            .find(|tag| tag.name == "Action")
            .map(|tag| tag.value.clone())
    }

    pub fn has_action(&self, action: &str) -> bool {
        self.action()
            .map(|a| a == action)
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessState {
    pub id: String,

    pub owner: String,

    pub module: String,

    pub version: String,

    pub authorities: Vec<String>,

    pub outbox: ProcessOutbox,

    pub env: ProcessEnvironment,

    pub assignables: BTreeMap<String, String>,

    pub custom_state: BTreeMap<String, serde_json::Value>,
}

impl ProcessState {
    pub fn new(env: ProcessEnvironment) -> Self {
        Self {
            id: env.process.id.clone(),
            owner: env.process.owner.clone(),
            module: env.process.module.clone().unwrap_or_default(),
            version: crate::VERSION.to_string(),
            authorities: env.authorities(),
            outbox: ProcessOutbox::new(),
            env,
            assignables: BTreeMap::new(),
            custom_state: BTreeMap::new(),
        }
    }

    pub fn get_state<T>(&self, key: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        self.custom_state
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    pub fn set_state<T>(&mut self, key: impl Into<String>, value: T) -> AosResult<()>
    where
        T: serde::Serialize,
    {
        let json_value = serde_json::to_value(value)?;
        self.custom_state.insert(key.into(), json_value);
        Ok(())
    }

    pub fn remove_state(&mut self, key: &str) -> Option<serde_json::Value> {
        self.custom_state.remove(key)
    }

    pub fn has_state(&self, key: &str) -> bool {
        self.custom_state.contains_key(key)
    }

    pub fn clear_state(&mut self) {
        self.custom_state.clear();
    }

    pub fn to_json(&self) -> AosResult<String> {
        serde_json::to_string(self).map_err(AosError::from)
    }
 
    pub fn from_json(json: &str) -> AosResult<Self> {
        serde_json::from_str(json).map_err(AosError::from)
    }

    pub fn is_trusted(&self, address: &str) -> bool {
        self.authorities.contains(&address.to_string()) || address == self.owner
    }

    pub fn add_authority(&mut self, authority: String) {
        if !self.authorities.contains(&authority) {
            self.authorities.push(authority);
        }
    }

    pub fn remove_authority(&mut self, authority: &str) {
        self.authorities.retain(|a| a != authority);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProcessEnvironment;
    
    #[test]
    fn test_process_outbox() {
        let mut outbox = ProcessOutbox::new();
        assert!(outbox.is_empty());
        
        let msg = OutboundMessage::new("target-1").with_action("Test");
        outbox.add_message(msg);
        
        assert!(!outbox.is_empty());
        assert_eq!(outbox.total_items(), 1);
    }
    
    #[test]
    fn test_process_output() {
        let output = ProcessOutput::new("test data")
            .with_prompt("test>")
            .with_print(false);
            
        assert_eq!(output.data, "test data");
        assert_eq!(output.prompt, "test>");
        assert!(!output.print);
    }
    
    #[test]
    fn test_process_result() {
        let result = ProcessResult::simple("success");
        assert!(!result.is_error());
        assert_eq!(result.output.data, "success");
        
        let error_result = ProcessResult::error("test error");
        assert!(error_result.is_error());
        assert!(error_result.error_message().is_some());
    }
    
    #[test]
    fn test_process_state() {
        let env = ProcessEnvironment::new("proc-1", "owner-1");
        let mut state = ProcessState::new(env);

        state.set_state("balance", 100u64).unwrap();
        assert_eq!(state.get_state::<u64>("balance"), Some(100));
        
        assert!(state.has_state("balance"));
        assert!(!state.has_state("nonexistent"));
        
        state.remove_state("balance");
        assert!(!state.has_state("balance"));
    }
    
    #[test]
    fn test_result_merge() {
        let mut result1 = ProcessResult::simple("first");
        let result2 = ProcessResult::simple("second");
        
        result1.merge(result2);
        assert_eq!(result1.output.data, "first\nsecond");
    }
}

