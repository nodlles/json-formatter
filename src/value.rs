use std::collections::HashMap;

/// JSON值的表示
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

impl Value {
    /// 创建一个null值
    pub fn null() -> Self {
        Value::Null
    }

    /// 创建一个布尔值
    pub fn boolean(b: bool) -> Self {
        Value::Boolean(b)
    }

    /// 创建一个数字值
    pub fn number(n: f64) -> Self {
        Value::Number(n)
    }

    /// 创建一个字符串值
    pub fn string<S: Into<String>>(s: S) -> Self {
        Value::String(s.into())
    }

    /// 创建一个空数组
    pub fn array() -> Self {
        Value::Array(Vec::new())
    }

    /// 创建一个带有初始值的数组
    pub fn array_with_values(values: Vec<Value>) -> Self {
        Value::Array(values)
    }

    /// 创建一个空对象
    pub fn object() -> Self {
        Value::Object(HashMap::new())
    }

    /// 创建一个带有初始值的对象
    pub fn object_with_values(map: HashMap<String, Value>) -> Self {
        Value::Object(map)
    }

    /// 检查值是否为null
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// 检查值是否为布尔值
    pub fn is_boolean(&self) -> bool {
        matches!(self, Value::Boolean(_))
    }

    /// 检查值是否为数字
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }

    /// 检查值是否为字符串
    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }

    /// 检查值是否为数组
    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }

    /// 检查值是否为对象
    pub fn is_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    /// 获取布尔值（如果是布尔类型）
    pub fn as_boolean(&self) -> Option<bool> {
        match self {
            Value::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    /// 获取数字值（如果是数字类型）
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// 获取字符串值的引用（如果是字符串类型）
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// 获取数组值的引用（如果是数组类型）
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// 获取对象值的引用（如果是对象类型）
    pub fn as_object(&self) -> Option<&HashMap<String, Value>> {
        match self {
            Value::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// 获取数组值的可变引用（如果是数组类型）
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        match self {
            Value::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// 获取对象值的可变引用（如果是对象类型）
    pub fn as_object_mut(&mut self) -> Option<&mut HashMap<String, Value>> {
        match self {
            Value::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// 获取值的类型名称（用于调试和错误消息）
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Boolean(_) => "boolean",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_creation() {
        // Test null value creation
        let null_val = Value::null();
        assert_eq!(null_val, Value::Null);
        assert!(null_val.is_null());
        assert_eq!(null_val.type_name(), "null");

        // Test boolean value creation
        let bool_val = Value::boolean(true);
        assert_eq!(bool_val, Value::Boolean(true));
        assert!(bool_val.is_boolean());
        assert_eq!(bool_val.type_name(), "boolean");

        // Test number value creation
        let num_val = Value::number(42.5);
        assert_eq!(num_val, Value::Number(42.5));
        assert!(num_val.is_number());
        assert_eq!(num_val.type_name(), "number");

        // Test string value creation
        let str_val = Value::string("hello");
        assert_eq!(str_val, Value::String("hello".to_string()));
        assert!(str_val.is_string());
        assert_eq!(str_val.type_name(), "string");

        // Test array value creation
        let arr_val = Value::array();
        assert_eq!(arr_val, Value::Array(Vec::new()));
        assert!(arr_val.is_array());
        assert_eq!(arr_val.type_name(), "array");

        // Test object value creation
        let obj_val = Value::object();
        assert_eq!(obj_val, Value::Object(HashMap::new()));
        assert!(obj_val.is_object());
        assert_eq!(obj_val.type_name(), "object");
    }

    #[test]
    fn test_value_creation_with_initial_values() {
        // Test array with initial values
        let values = vec![Value::number(1.0), Value::string("test")];
        let arr_val = Value::array_with_values(values.clone());
        assert_eq!(arr_val, Value::Array(values));

        // Test object with initial values
        let mut map = HashMap::new();
        map.insert("key".to_string(), Value::string("value"));
        let obj_val = Value::object_with_values(map.clone());
        assert_eq!(obj_val, Value::Object(map));
    }

    #[test]
    fn test_value_type_checks() {
        let null_val = Value::null();
        let bool_val = Value::boolean(false);
        let num_val = Value::number(0.0);
        let str_val = Value::string("");
        let arr_val = Value::array();
        let obj_val = Value::object();

        // Test null checks
        assert!(null_val.is_null());
        assert!(!bool_val.is_null());
        assert!(!num_val.is_null());
        assert!(!str_val.is_null());
        assert!(!arr_val.is_null());
        assert!(!obj_val.is_null());

        // Test boolean checks
        assert!(!null_val.is_boolean());
        assert!(bool_val.is_boolean());
        assert!(!num_val.is_boolean());
        assert!(!str_val.is_boolean());
        assert!(!arr_val.is_boolean());
        assert!(!obj_val.is_boolean());

        // Test number checks
        assert!(!null_val.is_number());
        assert!(!bool_val.is_number());
        assert!(num_val.is_number());
        assert!(!str_val.is_number());
        assert!(!arr_val.is_number());
        assert!(!obj_val.is_number());

        // Test string checks
        assert!(!null_val.is_string());
        assert!(!bool_val.is_string());
        assert!(!num_val.is_string());
        assert!(str_val.is_string());
        assert!(!arr_val.is_string());
        assert!(!obj_val.is_string());

        // Test array checks
        assert!(!null_val.is_array());
        assert!(!bool_val.is_array());
        assert!(!num_val.is_array());
        assert!(!str_val.is_array());
        assert!(arr_val.is_array());
        assert!(!obj_val.is_array());

        // Test object checks
        assert!(!null_val.is_object());
        assert!(!bool_val.is_object());
        assert!(!num_val.is_object());
        assert!(!str_val.is_object());
        assert!(!arr_val.is_object());
        assert!(obj_val.is_object());
    }

    #[test]
    fn test_value_accessors() {
        // Test boolean accessor
        let bool_val = Value::boolean(true);
        assert_eq!(bool_val.as_boolean(), Some(true));
        assert_eq!(Value::null().as_boolean(), None);

        // Test number accessor
        let num_val = Value::number(3.14);
        assert_eq!(num_val.as_number(), Some(3.14));
        assert_eq!(Value::null().as_number(), None);

        // Test string accessor
        let str_val = Value::string("test");
        assert_eq!(str_val.as_string(), Some("test"));
        assert_eq!(Value::null().as_string(), None);

        // Test array accessor
        let arr_val = Value::array();
        assert_eq!(arr_val.as_array(), Some(&Vec::new()));
        assert_eq!(Value::null().as_array(), None);

        // Test object accessor
        let obj_val = Value::object();
        assert_eq!(obj_val.as_object(), Some(&HashMap::new()));
        assert_eq!(Value::null().as_object(), None);
    }

    #[test]
    fn test_value_mutable_accessors() {
        // Test mutable array accessor
        let mut arr_val = Value::array();
        if let Some(arr) = arr_val.as_array_mut() {
            arr.push(Value::number(1.0));
        }
        assert_eq!(arr_val.as_array().unwrap().len(), 1);

        // Test mutable object accessor
        let mut obj_val = Value::object();
        if let Some(obj) = obj_val.as_object_mut() {
            obj.insert("key".to_string(), Value::string("value"));
        }
        assert_eq!(obj_val.as_object().unwrap().len(), 1);

        // Test that non-matching types return None
        let mut null_val = Value::null();
        assert_eq!(null_val.as_array_mut(), None);
        assert_eq!(null_val.as_object_mut(), None);
    }

    #[test]
    fn test_value_equality() {
        // Test that equal values are equal
        assert_eq!(Value::null(), Value::null());
        assert_eq!(Value::boolean(true), Value::boolean(true));
        assert_eq!(Value::number(42.0), Value::number(42.0));
        assert_eq!(Value::string("test"), Value::string("test"));
        assert_eq!(Value::array(), Value::array());
        assert_eq!(Value::object(), Value::object());

        // Test that different values are not equal
        assert_ne!(Value::null(), Value::boolean(false));
        assert_ne!(Value::boolean(true), Value::boolean(false));
        assert_ne!(Value::number(1.0), Value::number(2.0));
        assert_ne!(Value::string("a"), Value::string("b"));
    }

    #[test]
    fn test_value_clone() {
        let original = Value::string("test");
        let cloned = original.clone();
        assert_eq!(original, cloned);
        
        // Ensure they are separate instances
        assert_eq!(original.as_string(), Some("test"));
        assert_eq!(cloned.as_string(), Some("test"));
    }
}