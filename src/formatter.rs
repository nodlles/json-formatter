use crate::Value;
use std::collections::HashMap;

/// 将Value树转换为格式化的JSON字符串
pub fn format(value: &Value, indent: usize) -> String {
    format_value(value, 0, indent)
}

/// 递归格式化值
fn format_value(value: &Value, current_indent: usize, indent_size: usize) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Boolean(b) => b.to_string(),
        Value::Number(n) => {
            // 处理整数和浮点数的格式化
            if n.fract() == 0.0 && n.is_finite() {
                format!("{}", *n as i64)
            } else {
                format!("{}", n)
            }
        }
        Value::String(s) => format!("\"{}\"", escape_string(s)),
        Value::Array(arr) => format_array(arr, current_indent, indent_size),
        Value::Object(obj) => format_object(obj, current_indent, indent_size),
    }
}

/// 格式化数组
fn format_array(arr: &[Value], current_indent: usize, indent_size: usize) -> String {
    if arr.is_empty() {
        return "[]".to_string();
    }

    let mut result = String::from("[\n");
    let new_indent = current_indent + indent_size;
    
    for (i, value) in arr.iter().enumerate() {
        result.push_str(&" ".repeat(new_indent));
        result.push_str(&format_value(value, new_indent, indent_size));
        
        if i < arr.len() - 1 {
            result.push(',');
        }
        result.push('\n');
    }
    
    result.push_str(&" ".repeat(current_indent));
    result.push(']');
    result
}

/// 格式化对象
fn format_object(obj: &HashMap<String, Value>, current_indent: usize, indent_size: usize) -> String {
    if obj.is_empty() {
        return "{}".to_string();
    }

    let mut result = String::from("{\n");
    let new_indent = current_indent + indent_size;
    
    // 为了确保输出的一致性，对键进行排序
    let mut keys: Vec<_> = obj.keys().collect();
    keys.sort();
    
    for (i, key) in keys.iter().enumerate() {
        let value = &obj[*key];
        result.push_str(&" ".repeat(new_indent));
        result.push_str(&format!("\"{}\": {}", escape_string(key), format_value(value, new_indent, indent_size)));
        
        if i < keys.len() - 1 {
            result.push(',');
        }
        result.push('\n');
    }
    
    result.push_str(&" ".repeat(current_indent));
    result.push('}');
    result
}

/// 转义字符串中的特殊字符
fn escape_string(s: &str) -> String {
    let mut result = String::new();
    for ch in s.chars() {
        match ch {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            '\u{08}' => result.push_str("\\b"), // backspace
            '\u{0C}' => result.push_str("\\f"), // form feed
            _ => result.push(ch),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_format_null() {
        let value = Value::Null;
        let result = format(&value, 2);
        assert_eq!(result, "null");
    }

    #[test]
    fn test_format_boolean() {
        let value = Value::Boolean(true);
        let result = format(&value, 2);
        assert_eq!(result, "true");

        let value = Value::Boolean(false);
        let result = format(&value, 2);
        assert_eq!(result, "false");
    }

    #[test]
    fn test_format_number() {
        let value = Value::Number(42.0);
        let result = format(&value, 2);
        assert_eq!(result, "42");

        let value = Value::Number(3.14);
        let result = format(&value, 2);
        assert_eq!(result, "3.14");
    }

    #[test]
    fn test_format_string() {
        let value = Value::String("hello".to_string());
        let result = format(&value, 2);
        assert_eq!(result, "\"hello\"");
    }

    #[test]
    fn test_format_string_with_escapes() {
        let value = Value::String("hello\nworld".to_string());
        let result = format(&value, 2);
        assert_eq!(result, "\"hello\\nworld\"");
    }

    #[test]
    fn test_format_empty_array() {
        let value = Value::Array(vec![]);
        let result = format(&value, 2);
        assert_eq!(result, "[]");
    }

    #[test]
    fn test_format_simple_array() {
        let value = Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0),
        ]);
        let result = format(&value, 2);
        let expected = "[\n  1,\n  2,\n  3\n]";
        assert_eq!(result, expected);
    }

    #[test]
    fn test_format_empty_object() {
        let value = Value::Object(HashMap::new());
        let result = format(&value, 2);
        assert_eq!(result, "{}");
    }

    #[test]
    fn test_format_simple_object() {
        let mut obj = HashMap::new();
        obj.insert("name".to_string(), Value::String("John".to_string()));
        let value = Value::Object(obj);
        let result = format(&value, 2);
        let expected = "{\n  \"name\": \"John\"\n}";
        assert_eq!(result, expected);
    }

    #[test]
    fn test_format_nested_structure() {
        let mut inner_obj = HashMap::new();
        inner_obj.insert("age".to_string(), Value::Number(30.0));
        
        let mut obj = HashMap::new();
        obj.insert("user".to_string(), Value::Object(inner_obj));
        obj.insert("active".to_string(), Value::Boolean(true));
        
        let value = Value::Object(obj);
        let result = format(&value, 2);
        
        // 由于键是排序的，active会在user之前
        let expected = "{\n  \"active\": true,\n  \"user\": {\n    \"age\": 30\n  }\n}";
        assert_eq!(result, expected);
    }
}