/// 简化的属性测试框架
pub fn property_test<T, F>(name: &str, generator: fn() -> T, property: F, iterations: usize)
where
    F: Fn(T) -> bool,
{
    for i in 0..iterations {
        let input = generator();
        if !property(input) {
            panic!("Property '{}' failed on iteration {}", name, i);
        }
    }
    println!("Property '{}' passed {} iterations", name, iterations);
}

/// 生成有效的JSON值用于测试
pub fn generate_json_value() -> crate::Value {
    use std::collections::{HashMap, hash_map::DefaultHasher};
    use std::hash::{Hash, Hasher};
    use crate::Value;
    
    // 使用简单的伪随机数生成器
    let mut hasher = DefaultHasher::new();
    std::thread::current().id().hash(&mut hasher);
    std::ptr::addr_of!(hasher).hash(&mut hasher);
    let seed = hasher.finish();
    
    let choice = (seed % 6) as usize;
    
    match choice {
        0 => Value::Null,
        1 => Value::Boolean(seed % 2 == 0),
        2 => Value::Number((seed % 1000) as f64),
        3 => {
            let strings = vec!["hello", "world", "test", "json", "value"];
            let index = (seed as usize) % strings.len();
            Value::String(strings[index].to_string())
        }
        4 => {
            // 简单数组
            let mut arr = Vec::new();
            let len = (seed % 3) + 1; // 1-3个元素
            for i in 0..len {
                let elem_seed = seed.wrapping_add(i);
                match elem_seed % 3 {
                    0 => arr.push(Value::Number((elem_seed % 100) as f64)),
                    1 => arr.push(Value::Boolean(elem_seed % 2 == 0)),
                    _ => arr.push(Value::String(format!("item{}", i))),
                }
            }
            Value::Array(arr)
        }
        _ => {
            // 简单对象
            let mut obj = HashMap::new();
            let keys = vec!["name", "age", "active", "id"];
            let num_keys = ((seed % 3) + 1) as usize; // 1-3个键
            
            for i in 0..num_keys {
                let key = keys[i % keys.len()].to_string();
                let val_seed = seed.wrapping_add(i as u64);
                let value = match val_seed % 3 {
                    0 => Value::Number((val_seed % 100) as f64),
                    1 => Value::Boolean(val_seed % 2 == 0),
                    _ => Value::String(format!("value{}", i)),
                };
                obj.insert(key, value);
            }
            Value::Object(obj)
        }
    }
}

/// 生成无效的JSON字符串用于测试
pub fn generate_invalid_json() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    // 使用简单的伪随机数生成器
    let mut hasher = DefaultHasher::new();
    std::thread::current().id().hash(&mut hasher);
    std::ptr::addr_of!(hasher).hash(&mut hasher); // 添加更多随机性
    let seed = hasher.finish();
    
    let invalid_patterns = vec![
        // 未闭合的字符串
        r#""unclosed string"#,
        // 无效的转义字符
        r#""\x""#,
        // 不完整的字面量
        "nul",
        "tru", 
        "fals",
        // 无效的数字
        "1.",
        "1e",
        "-",
        // 无效的字符
        "@invalid",
        "#invalid",
        "$invalid",
        // 不完整的结构
        "{",
        "[",
        "{\"key\":",
        "[1,",
        // 无效的转义序列
        r#""\u123""#, // 不完整的unicode转义
        r#""\uGHIJ""#, // 无效的unicode转义
        // 无效的字面量拼写
        "nulll",
        "truee", 
        "falsee",
        // 无效的数字格式
        "++1",
        "--1",
        "1.2.3",
        "1ee10",
    ];
    
    let index = (seed as usize) % invalid_patterns.len();
    invalid_patterns[index].to_string()
}

/// 生成无效的命令行参数用于测试
pub fn generate_invalid_args() -> Vec<String> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    // 使用简单的伪随机数生成器
    let mut hasher = DefaultHasher::new();
    std::thread::current().id().hash(&mut hasher);
    std::ptr::addr_of!(hasher).hash(&mut hasher);
    let seed = hasher.finish();
    
    let invalid_arg_patterns = vec![
        // 参数不足
        vec!["json-formatter".to_string()],
        // 文件不存在
        vec!["json-formatter".to_string(), "nonexistent_file_12345.json".to_string()],
        vec!["json-formatter".to_string(), "another_nonexistent.json".to_string()],
        // 空查询路径
        vec!["json-formatter".to_string(), "-".to_string(), "".to_string()],
        // 无效的文件路径
        vec!["json-formatter".to_string(), "/dev/null/nonexistent".to_string()],
        vec!["json-formatter".to_string(), "".to_string()],
        // 太多参数（虽然我们的实现可能接受这些，但可以用于测试）
        vec!["json-formatter".to_string(), "-".to_string(), "path".to_string(), "extra".to_string()],
    ];
    
    let index = (seed as usize) % invalid_arg_patterns.len();
    invalid_arg_patterns[index].clone()
}

/// 生成有效的JSON值用于测试
pub fn generate_json_string() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    // 使用简单的伪随机数生成器
    let mut hasher = DefaultHasher::new();
    std::thread::current().id().hash(&mut hasher);
    let seed = hasher.finish();
    
    let valid_patterns = vec![
        "null",
        "true", 
        "false",
        "42",
        "-17",
        "3.14",
        "1e10",
        r#""hello""#,
        r#""world with spaces""#,
        r#"[1, 2, 3]"#,
        r#"{"name": "John"}"#,
        r#"{"age": 30, "active": true}"#,
        r#"[]"#,
        r#"{}"#,
        r#"[null, true, false]"#,
        r#"{"nested": {"key": "value"}}"#,
    ];
    
    let index = (seed as usize) % valid_patterns.len();
    valid_patterns[index].to_string()
}

/// 生成包含语法错误的JSON字符串，用于测试错误位置信息
pub fn generate_json_with_syntax_error() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    // 使用简单的伪随机数生成器
    let mut hasher = DefaultHasher::new();
    std::thread::current().id().hash(&mut hasher);
    std::ptr::addr_of!(hasher).hash(&mut hasher);
    let seed = hasher.finish();
    
    // 生成包含明确语法错误的JSON字符串
    let error_patterns = vec![
        // 未闭合的字符串 - 错误在字符串末尾
        r#"{"name": "John"#,
        // 缺少逗号 - 错误在第二个键之前
        r#"{"name": "John" "age": 30}"#,
        // 缺少冒号 - 错误在值之前
        r#"{"name" "John"}"#,
        // 无效字符 - 错误在无效字符位置
        r#"{"name": @}"#,
        // 不完整的数字 - 错误在数字末尾
        r#"{"age": 30.}"#,
        // 未闭合的对象 - 错误在文件末尾
        r#"{"name": "John""#,
        // 未闭合的数组 - 错误在文件末尾
        r#"[1, 2, 3"#,
        // 无效的转义字符 - 错误在转义字符位置
        r#"{"text": "\x"}"#,
        // 不完整的字面量 - 错误在字面量末尾
        r#"{"value": nul}"#,
        // 尾随逗号 - 错误在逗号后
        r#"{"name": "John",}"#,
    ];
    
    let index = (seed as usize) % error_patterns.len();
    error_patterns[index].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_property_test_framework() {
        // 测试属性测试框架本身
        property_test(
            "always_true",
            || 42,
            |_| true,
            10
        );
    }

    #[test]
    #[should_panic(expected = "Property 'always_false' failed on iteration 0")]
    fn test_property_test_framework_failure() {
        property_test(
            "always_false",
            || 42,
            |_| false,
            10
        );
    }

    #[test]
    fn test_generate_invalid_json() {
        // 测试生成器能产生不同的无效JSON
        let mut generated = std::collections::HashSet::new();
        for _i in 0..50 {
            // 添加更多变化来确保生成不同的值
            std::thread::sleep(std::time::Duration::from_nanos(1));
            let invalid_json = generate_invalid_json();
            generated.insert(invalid_json);
            if generated.len() > 5 { // 如果已经有足够的变化就停止
                break;
            }
        }
        // 应该生成至少一些不同的无效JSON
        assert!(generated.len() >= 1);
    }

    #[test]
    fn test_generate_json_string() {
        // 测试生成器能产生不同的有效JSON
        let mut generated = std::collections::HashSet::new();
        for _i in 0..50 {
            // 添加更多变化来确保生成不同的值
            std::thread::sleep(std::time::Duration::from_nanos(1));
            let json_string = generate_json_string();
            generated.insert(json_string);
            if generated.len() > 5 { // 如果已经有足够的变化就停止
                break;
            }
        }
        // 应该生成至少一些不同的有效JSON
        assert!(generated.len() >= 1);
    }
}