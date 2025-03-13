use crate::errors::into_error::ToErrorInfo;
use crate::observability::errors::EnhanceErrorInfo;
use crate::structs::{ErrorInfo, VersionInfo};
use crate::{ErrorInfoContext, RgResult};
use serde::Serialize;
use serde_json::{Map, Value};

// #[async_trait]
pub trait EasyJson {
    fn clean_json(&self) -> String;
    fn json_or_no_clean(&self) -> String;
    fn json(&self) -> anyhow::Result<String, ErrorInfo>;
    fn json_or(&self) -> String;
    fn json_pretty(&self) -> anyhow::Result<String, ErrorInfo>;
    fn json_pretty_or(&self) -> String;
    fn write_json(&self, path: &str) -> RgResult<()>;
}

pub trait EasyJsonDeser {
    fn json_from<'a, T: serde::Deserialize<'a>>(&'a self) -> anyhow::Result<T, ErrorInfo>;
}

impl EasyJsonDeser for String {
    fn json_from<'a, T: serde::Deserialize<'a>>(&'a self) -> anyhow::Result<T, ErrorInfo> {
        json_from(self)
    }
}

impl EasyJsonDeser for &str {
    fn json_from<'a, T: serde::Deserialize<'a>>(&'a self) -> anyhow::Result<T, ErrorInfo> {
        json_from(self)
    }
}

// #[async_trait]
impl<T> EasyJson for T
where T: Serialize {
    fn json(&self) -> anyhow::Result<String, ErrorInfo> {
        json(&self)
    }

    fn json_or(&self) -> String {
        json_or(&self)
    }

    fn json_or_no_clean(&self) -> String {
        json_or_no_clean(&self)
    }

    fn clean_json(&self) -> String {
        clean_json(&self).unwrap_or("json clean failure".to_string())
    }

    fn json_pretty(&self) -> anyhow::Result<String, ErrorInfo> {
        json_pretty(&self)
    }
    fn json_pretty_or(&self) -> String {
        json_pretty(&self).unwrap_or("json pretty failure".to_string())
    }

    fn write_json(&self, path: &str) -> RgResult<()> {
        let string = self.json_or();
        std::fs::write(path, string.clone()).error_info("error write json to path ").add(path.to_string()).add(" ").add(string)
    }

}

#[test]
pub fn json_trait_ser_test() {
    let mut vers = VersionInfo::default();
    vers.executable_checksum = "asdf".to_string();
    println!("{}", vers.json_or());
}

pub fn json<T: Serialize>(t: &T) -> anyhow::Result<String, ErrorInfo> {
    serde_json::to_string(&t).map_err(|e| ErrorInfo::error_info(format!("serde json ser error: {:?}", e)))
}

pub fn json_result<T: Serialize, E: Serialize>(t: &anyhow::Result<T, E>) -> String {
    match t {
        Ok(t) => json_or(t),
        Err(e) => json_or(e),
    }
}


fn clean_value(value: Value) -> Value {
    match value {
        Value::Object(obj) => {
            let mut new_map = Map::new();
            
            for (k, v) in obj {
                // Skip null values
                if v.is_null() {
                    continue;
                }
                
                // Skip numbers that are zero
                if let Value::Number(ref n) = v {
                    if (n.is_i64() && n.as_i64().unwrap() == 0) || 
                       (n.is_u64() && n.as_u64().unwrap() == 0) ||
                       (n.is_f64() && n.as_f64().unwrap() == 0.0) {
                        continue;
                    }
                }
                
                // Skip empty arrays
                if let Value::Array(ref arr) = v {
                    if arr.is_empty() {
                        continue;
                    }
                }
                
                // Skip empty strings
                if let Value::String(ref s) = v {
                    if s.is_empty() {
                        continue;
                    }
                }
                
                // Clean nested values
                let cleaned = clean_value(v);
                
                // Skip empty objects after cleaning
                if let Value::Object(ref map) = cleaned {
                    if map.is_empty() {
                        continue;
                    }
                }
                
                // Skip empty arrays after cleaning
                if let Value::Array(ref arr) = cleaned {
                    if arr.is_empty() {
                        continue;
                    }
                }
                
                new_map.insert(k, cleaned);
            }
            
            Value::Object(new_map)
        },
        Value::Array(arr) => {
            let mut new_arr = Vec::new();
            
            for item in arr {
                if item.is_null() {
                    continue;
                }
                
                let cleaned = clean_value(item);
                
                // Skip empty objects
                if let Value::Object(ref map) = cleaned {
                    if map.is_empty() {
                        continue;
                    }
                }
                
                // Skip empty arrays
                if let Value::Array(ref sub_arr) = cleaned {
                    if sub_arr.is_empty() {
                        continue;
                    }
                }
                
                new_arr.push(cleaned);
            }
            
            Value::Array(new_arr)
        },
        // Return other value types unchanged
        _ => value,
    }
}

pub fn clean_json<T: Serialize>(t: &T) -> RgResult<String> {
    let v = serde_json::to_value(&t).error_info("json ser failure")?;
    let cleaned = clean_value(v);
    serde_json::to_string(&cleaned).error_info("json clean failure")
}

pub fn json_or<T: Serialize>(t: &T) -> String {
    json(t).unwrap_or("json ser failure of error".to_string())
}


pub fn json_or_no_clean<T: Serialize>(t: &T) -> String {
    json(t).unwrap_or("json ser failure of error".to_string())
}

pub fn json_pretty<T: Serialize>(t: &T) -> anyhow::Result<String, ErrorInfo> {
    serde_json::to_string_pretty(&t).map_err(|e| ErrorInfo::error_info(format!("serde json ser error: {:?}", e)))
}

pub fn json_from<'a, T: serde::Deserialize<'a>>(t: &'a str) -> anyhow::Result<T, ErrorInfo> {
    serde_json::from_str(t).map_err(|e| ErrorInfo::error_info(format!("serde json ser error: {:?}", e)))
}


#[test]
pub fn json_clean_test() {
    let err = "test_error".to_error_info();
    err.description.clone();
    let ser = err.clean_json();
    let deser = json_from::<ErrorInfo>(&ser).unwrap();
    assert_eq!(err, deser);
}

