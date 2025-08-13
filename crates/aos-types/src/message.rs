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
}