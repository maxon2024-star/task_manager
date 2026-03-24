use serde::{Deserialize, Serialize};

// Используем tag = "type" для соответствия формату {"type": "add", ...}
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum Request {
    #[serde(rename = "add")]
    Add { task_name: String },
    
    #[serde(rename = "get")]
    Get { task_id: u32 },
    
    #[serde(rename = "delete")]
    Delete { task_id: u32 },
}

// Поля, обернутые в Option, не будут сериализоваться в JSON, если они равны None
#[derive(Serialize, Deserialize, Debug)]
pub struct Response {
    pub response_status: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<u32>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_name: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl Response {
    pub fn success_add(task_id: u32) -> Self {
        Self {
            response_status: "success".to_string(),
            task_id: Some(task_id),
            task_name: None,
            message: None,
        }
    }

    pub fn success_get_del(task_id: u32, task_name: String) -> Self {
        Self {
            response_status: "success".to_string(),
            task_id: Some(task_id),
            task_name: Some(task_name),
            message: None,
        }
    }

    pub fn fail(message: &str) -> Self {
        Self {
            response_status: "fail".to_string(),
            task_id: None,
            task_name: None,
            message: Some(message.to_string()),
        }
    }
}