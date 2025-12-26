use json_formatter::{tokenize, parse, format, query_field};
use std::fs;
use std::process::Command;
use std::io::Write;

/// 集成测试：测试完整的端到端流程
/// Requirements: 1.1, 1.2, 2.1, 2.2

#[test]
fn test_end_to_end_json_formatting() {
    // 创建测试JSON文件
    let test_json = r#"{"name":"John","age":30,"city":"New York","hobbies":["reading","swimming"],"address":{"street":"123 Main St","zip":"10001"}}"#;
    let test_file = "test_format.json";
    
    fs::write(test_file, test_json).expect("Failed to write test file");
    
    // 测试完整的格式化流程
    let output = Command::new("cargo")
        .args(&["run", "--", test_file])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    
    let formatted_output = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    
    // 验证输出是格式化的JSON
    assert!(formatted_output.contains("{\n"));
    assert!(formatted_output.contains("  \"name\": \"John\""));
    assert!(formatted_output.contains("  \"age\": 30"));
    assert!(formatted_output.contains("  \"hobbies\": ["));
    assert!(formatted_output.contains("    \"reading\""));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
}

#[test]
fn test_end_to_end_field_query() {
    // 创建测试JSON文件
    let test_json = r#"{"user":{"name":"Alice","profile":{"age":25,"location":"Boston"}},"items":[{"title":"Book1","price":15.99},{"title":"Book2","price":22.50}]}"#;
    let test_file = "test_query.json";
    
    fs::write(test_file, test_json).expect("Failed to write test file");
    
    // 测试简单字段查询
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "user.name"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("Alice"));
    
    // 测试嵌套字段查询
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "user.profile.age"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("25"));
    
    // 测试数组索引查询
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "items.0.title"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("Book1"));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
}

#[test]
fn test_stdin_processing() {
    let test_json = r#"{"message":"Hello from stdin","data":[1,2,3]}"#;
    
    // 测试从stdin读取并格式化
    let mut child = Command::new("cargo")
        .args(&["run", "--", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn command");
    
    {
        let stdin = child.stdin.as_mut().expect("Failed to open stdin");
        stdin.write_all(test_json.as_bytes()).expect("Failed to write to stdin");
    }
    
    let output = child.wait_with_output().expect("Failed to read stdout");
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    
    let formatted_output = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(formatted_output.contains("\"message\": \"Hello from stdin\""));
    assert!(formatted_output.contains("\"data\": ["));
}

#[test]
fn test_stdin_query() {
    let test_json = r#"{"config":{"database":{"host":"localhost","port":5432}}}"#;
    
    // 测试从stdin读取并查询字段
    let mut child = Command::new("cargo")
        .args(&["run", "--", "-", "config.database.port"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn command");
    
    {
        let stdin = child.stdin.as_mut().expect("Failed to open stdin");
        stdin.write_all(test_json.as_bytes()).expect("Failed to write to stdin");
    }
    
    let output = child.wait_with_output().expect("Failed to read stdout");
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("5432"));
}

#[test]
fn test_complex_json_document() {
    // 测试复杂的JSON文档处理
    let complex_json = r#"{
  "metadata": {
    "version": "1.0",
    "created": "2023-01-01T00:00:00Z",
    "authors": ["Alice", "Bob", "Charlie"]
  },
  "data": {
    "users": [
      {
        "id": 1,
        "name": "John Doe",
        "email": "john@example.com",
        "preferences": {
          "theme": "dark",
          "notifications": true,
          "languages": ["en", "es", "fr"]
        }
      },
      {
        "id": 2,
        "name": "Jane Smith",
        "email": "jane@example.com",
        "preferences": {
          "theme": "light",
          "notifications": false,
          "languages": ["en", "de"]
        }
      }
    ],
    "settings": {
      "max_users": 1000,
      "features": {
        "advanced_search": true,
        "real_time_updates": false,
        "analytics": {
          "enabled": true,
          "retention_days": 90
        }
      }
    }
  }
}"#;
    
    let test_file = "complex_test.json";
    fs::write(test_file, complex_json).expect("Failed to write test file");
    
    // 测试格式化复杂文档
    let output = Command::new("cargo")
        .args(&["run", "--", test_file])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    let formatted = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    
    // 验证结构保持完整
    assert!(formatted.contains("\"metadata\""));
    assert!(formatted.contains("\"data\""));
    assert!(formatted.contains("\"users\""));
    assert!(formatted.contains("\"settings\""));
    
    // 测试深层嵌套查询
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "data.users.0.preferences.languages.1"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("es"));
    
    // 测试另一个深层查询
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "data.settings.features.analytics.retention_days"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("90"));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
}

#[test]
fn test_error_handling_integration() {
    // 测试文件不存在的错误处理
    let output = Command::new("cargo")
        .args(&["run", "--", "nonexistent.json"])
        .output()
        .expect("Failed to execute command");
    
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("Invalid UTF-8");
    assert!(stderr.contains("File not found") || stderr.contains("not found"));
    
    // 测试无效JSON的错误处理
    let invalid_json = r#"{"name": "John", "age": 30, "invalid": }"#;
    let test_file = "invalid_test.json";
    fs::write(test_file, invalid_json).expect("Failed to write test file");
    
    let output = Command::new("cargo")
        .args(&["run", "--", test_file])
        .output()
        .expect("Failed to execute command");
    
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("Invalid UTF-8");
    assert!(stderr.contains("Error"));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
    
    // 测试无效查询路径
    let valid_json = r#"{"name": "John"}"#;
    let test_file = "valid_test.json";
    fs::write(test_file, valid_json).expect("Failed to write test file");
    
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "nonexistent.field"])
        .output()
        .expect("Failed to execute command");
    
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("Invalid UTF-8");
    assert!(stderr.contains("Error"));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
}

#[test]
fn test_help_functionality() {
    // 测试帮助标志
    let output = Command::new("cargo")
        .args(&["run", "--", "--help"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(stdout.contains("JSON Formatter"));
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("EXAMPLES:"));
    
    // 测试短帮助标志
    let output = Command::new("cargo")
        .args(&["run", "--", "-h"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(stdout.contains("JSON Formatter"));
}

#[test]
fn test_library_api_integration() {
    // 测试库API的集成使用
    let json_text = r#"{"users":[{"name":"Alice","age":30},{"name":"Bob","age":25}],"total":2}"#;
    
    // 完整的处理流程
    let tokens = tokenize(json_text).expect("Tokenization failed");
    let value = parse(tokens).expect("Parsing failed");
    let formatted = format(&value, 2);
    
    // 验证格式化结果
    assert!(formatted.contains("{\n"));
    assert!(formatted.contains("  \"users\": ["));
    assert!(formatted.contains("    {\n"));
    assert!(formatted.contains("      \"name\": \"Alice\""));
    
    // 测试字段查询
    let user_name = query_field(&value, "users.0.name").expect("Query failed");
    let formatted_name = format(user_name, 0);
    assert!(formatted_name.contains("Alice"));
    
    let total = query_field(&value, "total").expect("Query failed");
    let formatted_total = format(total, 0);
    assert!(formatted_total.contains("2"));
    
    // 测试数组长度查询
    let users_array = query_field(&value, "users").expect("Query failed");
    if let json_formatter::Value::Array(arr) = users_array {
        assert_eq!(arr.len(), 2);
    } else {
        panic!("Expected array");
    }
}

#[test]
fn test_memory_efficiency() {
    // 测试内存效率 - 处理相对较大的JSON文档
    let mut large_json = String::from("{\"items\":[");
    for i in 0..1000 {
        if i > 0 {
            large_json.push(',');
        }
        large_json.push_str(&format!(
            "{{\"id\":{},\"name\":\"Item {}\",\"value\":{:.2}}}",
            i, i, i as f64 * 1.5
        ));
    }
    large_json.push_str("]}");
    
    let test_file = "large_test.json";
    fs::write(test_file, &large_json).expect("Failed to write test file");
    
    // 测试处理大文件
    let output = Command::new("cargo")
        .args(&["run", "--", test_file])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success(), "Command failed: {}", String::from_utf8_lossy(&output.stderr));
    
    // 测试查询大文件中的特定项
    let output = Command::new("cargo")
        .args(&["run", "--", test_file, "items.500.name"])
        .output()
        .expect("Failed to execute command");
    
    assert!(output.status.success());
    let result = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(result.trim().contains("Item 500"));
    
    // 清理
    fs::remove_file(test_file).expect("Failed to remove test file");
}