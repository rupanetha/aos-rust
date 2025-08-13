use alloc::{string::String, vec::Vec, collections::BTreeMap, format};
use serde::{Deserialize, Serialize};
use crate::{AosError, AosResult, TagMap};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AosMessage {
    #[serde(rename = "Id")]
    pub id: String,

    #[serde(rename = "Target")]
    pub target: String,

    #[serde(rename = "From")]
    pub from: String,
    
    #[serde(rename = "Owner")]
    pub owner: String,

    #[serde(rename = "Tags")]
    pub tags: Vec<MessageTag>,
    
    #[serde(rename = "Data")]
    pub data: String,

    #[serde(rename = "Timestamp", skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
    
    #[serde(rename = "Hash-Chain", skip_serializing_if = "Option::is_none")]
    pub hash_chain: Option<String>,
    
    #[serde(rename = "Epoch", skip_serializing_if = "Option::is_none")]
    pub epoch: Option<u64>,
    
    #[serde(rename = "Nonce", skip_serializing_if = "Option::is_none")]
    pub nonce: Option<u64>,
    
    #[serde(rename = "Signature", skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    
    #[serde(rename = "Reference", skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    
    #[serde(rename = "X-Reference", skip_serializing_if = "Option::is_none")]
    pub x_reference: Option<String>,
    
    #[serde(rename = "X-Origin", skip_serializing_if = "Option::is_none")]
    pub x_origin: Option<String>,
    
    #[serde(rename = "Reply-To", skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,

}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MessageTag {
    pub name: String,
    pub value: String,
}

impl MessageTag {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self{
            name: name.into(),
            value: value.into(),
        }
    }

    pub fn matches(&self, name: &str, value: Option<&str>) -> bool {
        if self.name != name {
            return false;
        }
        match value {
             Some(v) => self.value == v,
             None => true,
        }
    }

    pub fn validate(&self) -> AosResult<()> {
        if self.name.is_empty() {
            return Err(AosError::validation("Tag name cannot be empty"));
        }

        if self.name.len() > crate::MAX_TAG_NAME_LENGTH {
            return Err(AosError::validation("Tag name too long"));
        }

        if self.value.len() > crate::MAX_TAG_VALUE_LENGTH {
            return Err(AosError::validation("Tag value too long"));
        }

        if self.name.chars().any(|c| c.is_control() || c == '\0') {
            return Err(AosError::validation("Tag name contains invalid characters"));
        }

        Ok(())
    } 
}

impl AosMessage {
    pub fn new (
        id: impl Into<String>,
        target: impl Into<String>,
        from: impl Into<String>,
        owner: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            target: target.into(),
            from: from.into(),
            owner: owner.into(),
            tags: Vec::new(),
            data: String::new(),
            timestamp: None,
            hash_chain: None,
            epoch: None,
            nonce: None,
            signature: None,
            reference: None,
            x_reference: None,
            x_origin: None,
            reply_to: None,
        }
    }

    pub fn get_tag(&self, name:&str) -> Option<&String> {
        self.tags
            .iter()
            .find(|tag| tag.name == name)
            .map(|tag| &tag.value)
    }

    pub fn action(&self) -> Option<&String> {
        self.get_tag("Action")
    }

    pub fn has_tag(&self, name:&str) -> bool {
        self.tags.iter().any(|tag| tag.name == name)
    }

    pub fn has_tag_value(&self, name:&str, value:&str) -> bool {
        self.tags
            .iter()
            .any(|tag| tag.name == name && tag.value == value)
    }

    pub fn tags_as_map(&self) -> TagMap {
        self.tags
            .iter()
            .map(|tag| tag.name.clone(), tag.value.clone())
            .collect()
    }

    pub fn add_tag(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.tags.push(MessageTag::new(name, value));
    }

    pub fn remove_tag(&mut self, name: &str) {
        self.tags.retain(|tag| tag.name != name);
    }

    pub fn set_tag(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();

        for tag in &mut self.tags {
            if tag.name == name {
                tag.value = value;
                return;
            }
        }

        self.tags.push(MessageTag::new(name, value));
    }

    pub fn is_from_authority(&self, authorities: &[String], owner: &str) -> bool {
        authorities.contains(&self.from)
            || authorities.contains(&self.owner)
            || self.from == owner
            || self.owner == owner
    }

     pub fn validate(&self) -> AosResult<()> {
        if self.id.is_empty() {
            return Err(AosError::validation("Message ID is required"));
        }
        
        if self.target.is_empty() {
            return Err(AosError::validation("Message Target is required"));
        }
        
        if self.from.is_empty() {
            return Err(AosError::validation("Message From is required"));
        }
        
        if self.owner.is_empty() {
            return Err(AosError::validation("Message Owner is required"));
        }
        
        if self.tags.len() > crate::MAX_TAGS_PER_MESSAGE {
            return Err(AosError::validation("Too many tags"));
        }
    
        for tag in &self.tags {
            tag.validate()?;
        }

        let mut tag_names = BTreeMap::new();
        for tag in &self.tags {
            if tag_names.contains_key(&tag.name) {
                return Err(AosError::validation(format!("Duplicate tag: {}", tag.name)));
            }
            tag_names.insert(tag.name.clone(), ());
        }
        
        Ok(())
    }

    pub fn reply_to_address(&self) -> &String {
        self.reply_to.as_ref().unwrap_or(&self.from)
    }

    pub fn is_reply(&self) -> bool {
        self.reference.is_some() || self.x_reference.is_some()
    }

    pub fn reply_reference(&self) -> Option<&String> {
        self.x_reference.as_ref().or(self.reference.as_ref())
    }

    pub fn clone_for_forward(&self, new_id: String, new_target: String) -> Self {
        let mut forwarded = self.clone();
        forwarded.id = new_id;
        forwarded.target = new_target;
        forwarded
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutboundMessage {
    #[serde(rename = "Target")]
    pub target: String,

    #[serde(rename = "Data")]
    pub data: String,

    #[serde(rename = "Tags")]
    pub tags: Vec<MessageTag>,

    #[serde(rename = "Reference", skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

impl OutboundMessage {
    pub fn new(target: impl Into<String>) -> Self {
        Self {
            target: target.into(),
            data: String::new(),
            tags: Vec::new(),
            reference: None,
        }
    }

    pub fn with_data(mut self, data: impl Into<String>) -> Self {
        self.data = data.into();
        self
    }

    pub fn with_tag(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.push(MessageTag::new(name, value));
        self
    }

    pub fn with_action(self, action: impl Into<String>) -> Self {
        self.with_tag("Action", action)
    }

    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    pub fn with_tags(mut self, tags: impl IntoIterator<Item = (String, String)>) -> Self {
        for (name, value) in tags {
            self.tags.push(MessageTag::new(name, value));
        }
        self
    }

    pub fn tags_as_map(&self) -> TagMap {
        self.tags
            .iter()
            .map(|tag| (tag.name.clone(), tag.value.clone()))
            .collect()
    }

    pub fn validate(&self) -> AosResult<()> {
        if self.target.is_empty() {
            return Err(AosError::validation("Target is required"));
        }
        
        if self.tags.len() > crate::MAX_TAGS_PER_MESSAGE {
            return Err(AosError::validation("Too many tags"));
        }
        
        for tag in &self.tags {
            tag.validate()?;
        }
        
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SpawnMessage {
    #[serde(rename = "Module")]
    pub module: String,

    #[serde(rename = "Data")]
    pub data: serde_json::Value,

    #[serde(rename = "Tags")]
    pub tags: Vec<MessageTag>,
}

impl SpawnMessage {
    pub fn new(module: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            data: serde_json::Value::Null,
            tags: Vec::new(),
        }
    }

    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = data;
        self
    }

    pub fn with_tag(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.push(MessageTag::new(name, value));
        self
    }

    pub fn validate(&self) -> AosResult<()> {
        if self.module.is_empty() {
            return Err(AosError::validation("Module is required for spawn"));
        }
        
        for tag in &self.tags {
            tag.validate()?;
        }
        
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssignmentMessage {
    #[serde(rename = "Processes")]
    pub processes: Vec<String>,

    #[serde(rename = "Message")]
    pub message: String,
}

impl AssignmentMessage {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            processes: Vec::new(),
            message: message.into(),
        }
    }

    pub fn with_process(mut self, process_id: impl Into<String>) -> Self {
        self.processes.push(process_id.into());
        self
    }

    pub fn with_processes(mut self, process_ids: impl IntoIterator<Item = String>) -> Self {
        self.processes.extend(process_ids);
        self
    }

    pub fn validate(&self) -> AosResult<()> {
        if self.processes.is_empty() {
            return Err(AosError::validation("At least one process is required for assignment"));
        }
        
        if self.message.is_empty() {
            return Err(AosError::validation("Message ID is required for assignment"));
        }
        
        Ok(())
    }
}

pub mod utils {
    use super::*;
 
    pub fn create_ping_message(target: impl Into<String>) -> OutboundMessage {
        OutboundMessage::new(target)
            .with_action("Ping")
            .with_data("ping")
    }

    pub fn create_info_message(target: impl Into<String>) -> OutboundMessage {
        OutboundMessage::new(target)
            .with_action("Info")
    }

    pub fn create_error_message(
        target: impl Into<String>, 
        error: impl Into<String>
    ) -> OutboundMessage {
        OutboundMessage::new(target)
            .with_action("Error")
            .with_data(error.into())
    }

    pub fn extract_action(tags: &[MessageTag]) -> Option<String> {
        tags.iter()
            .find(|tag| tag.name == "Action")
            .map(|tag| tag.value.clone())
    }
    
    pub fn is_system_message(msg: &AosMessage) -> bool {
        msg.action()
            .map(|action| action.starts_with("_") || action.starts_with("System-"))
            .unwrap_or(false)
    }
    
    #[cfg(feature = "std")]
    pub fn generate_message_id() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        format!("msg-{}-{}", timestamp, rand::random::<u32>())
    }
    
    #[cfg(not(feature = "std"))]
    pub fn generate_message_id() -> String {
        format!("msg-{}", rand::random::<u64>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_message_creation() {
        let msg = AosMessage::new("msg-1", "target-1", "from-1", "owner-1");
        assert_eq!(msg.id, "msg-1");
        assert_eq!(msg.target, "target-1");
        assert_eq!(msg.from, "from-1");
        assert_eq!(msg.owner, "owner-1");
    }
    
    #[test]
    fn test_tag_operations() {
        let mut msg = AosMessage::new("msg-1", "target-1", "from-1", "owner-1");
        
        msg.add_tag("Action", "Test");
        assert_eq!(msg.get_tag("Action"), Some(&"Test".to_string()));
        assert!(msg.has_tag("Action"));
        assert!(msg.has_tag_value("Action", "Test"));
        
        msg.set_tag("Action", "Updated");
        assert_eq!(msg.get_tag("Action"), Some(&"Updated".to_string()));
    }
    
    #[test]
    fn test_outbound_message_builder() {
        let msg = OutboundMessage::new("target-1")
            .with_action("Test")
            .with_data("test data")
            .with_tag("Custom", "value");
            
        assert_eq!(msg.target, "target-1");
        assert_eq!(msg.data, "test data");
        assert_eq!(msg.tags.len(), 2);
    }
    
    #[test]
    fn test_message_validation() {
        let mut msg = AosMessage::new("", "target-1", "from-1", "owner-1");
        assert!(msg.validate().is_err()); // Empty ID should fail
        
        msg.id = "valid-id".to_string();
        assert!(msg.validate().is_ok());
    }
}
