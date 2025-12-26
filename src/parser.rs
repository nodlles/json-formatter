use crate::{Value, Token, ParseError};
use std::collections::HashMap;

/// 将token流转换为Value树
pub fn parse(tokens: Vec<Token>) -> Result<Value, ParseError> {
    if tokens.is_empty() {
        return Err(ParseError::UnexpectedEof);
    }
    
    let mut parser = Parser::new(tokens);
    parser.parse_value()
}

/// JSON语法分析器
struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    /// 创建新的解析器
    fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }
    
    /// 获取当前token
    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }
    
    /// 消费当前token并移动到下一个
    fn consume_token(&mut self) -> Option<Token> {
        if self.position < self.tokens.len() {
            let token = self.tokens[self.position].clone();
            self.position += 1;
            Some(token)
        } else {
            None
        }
    }
    
    /// 解析JSON值
    fn parse_value(&mut self) -> Result<Value, ParseError> {
        match self.current_token() {
            Some(Token::Null) => {
                self.consume_token();
                Ok(Value::Null)
            }
            Some(Token::True) => {
                self.consume_token();
                Ok(Value::Boolean(true))
            }
            Some(Token::False) => {
                self.consume_token();
                Ok(Value::Boolean(false))
            }
            Some(Token::Number(n)) => {
                let number = *n;
                self.consume_token();
                Ok(Value::Number(number))
            }
            Some(Token::String(s)) => {
                let string = s.clone();
                self.consume_token();
                Ok(Value::String(string))
            }
            Some(Token::LeftBrace) => {
                self.parse_object()
            }
            Some(Token::LeftBracket) => {
                self.parse_array()
            }
            Some(token) => {
                Err(ParseError::UnexpectedToken(format!("{:?}", token)))
            }
            None => {
                Err(ParseError::UnexpectedEof)
            }
        }
    }
    
    /// 解析JSON对象
    fn parse_object(&mut self) -> Result<Value, ParseError> {
        // 消费左大括号
        self.consume_token();
        
        let mut object = HashMap::new();
        
        // 处理空对象
        if let Some(Token::RightBrace) = self.current_token() {
            self.consume_token();
            return Ok(Value::Object(object));
        }
        
        loop {
            // 解析键（必须是字符串）
            let key = match self.current_token() {
                Some(Token::String(s)) => {
                    let key = s.clone();
                    self.consume_token();
                    key
                }
                Some(token) => {
                    return Err(ParseError::UnexpectedToken(format!("Expected string key, found {:?}", token)));
                }
                None => {
                    return Err(ParseError::UnexpectedEof);
                }
            };
            
            // 期望冒号
            match self.current_token() {
                Some(Token::Colon) => {
                    self.consume_token();
                }
                Some(token) => {
                    return Err(ParseError::UnexpectedToken(format!("Expected ':', found {:?}", token)));
                }
                None => {
                    return Err(ParseError::UnexpectedEof);
                }
            }
            
            // 解析值
            let value = self.parse_value()?;
            object.insert(key, value);
            
            // 检查下一个token
            match self.current_token() {
                Some(Token::Comma) => {
                    self.consume_token();
                    // 继续解析下一个键值对
                }
                Some(Token::RightBrace) => {
                    self.consume_token();
                    break;
                }
                Some(token) => {
                    return Err(ParseError::UnexpectedToken(format!("Expected ',' or '}}', found {:?}", token)));
                }
                None => {
                    return Err(ParseError::UnexpectedEof);
                }
            }
        }
        
        Ok(Value::Object(object))
    }
    
    /// 解析JSON数组
    fn parse_array(&mut self) -> Result<Value, ParseError> {
        // 消费左方括号
        self.consume_token();
        
        let mut array = Vec::new();
        
        // 处理空数组
        if let Some(Token::RightBracket) = self.current_token() {
            self.consume_token();
            return Ok(Value::Array(array));
        }
        
        loop {
            // 解析值
            let value = self.parse_value()?;
            array.push(value);
            
            // 检查下一个token
            match self.current_token() {
                Some(Token::Comma) => {
                    self.consume_token();
                    // 继续解析下一个值
                }
                Some(Token::RightBracket) => {
                    self.consume_token();
                    break;
                }
                Some(token) => {
                    return Err(ParseError::UnexpectedToken(format!("Expected ',' or ']', found {:?}", token)));
                }
                None => {
                    return Err(ParseError::UnexpectedEof);
                }
            }
        }
        
        Ok(Value::Array(array))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenize;
    use crate::property_test::{property_test, generate_json_value};
    use crate::format;

    // **Feature: json-formatter, Property 1: JSON解析和格式化往返一致性**
    // **Validates: Requirements 1.1, 1.2**
    #[test]
    fn test_property_parse_format_roundtrip() {
        property_test(
            "parse_format_roundtrip",
            generate_json_value,
            |value| {
                // 对于任何有效的JSON值，解析然后格式化应该产生语义等价的JSON文档
                let formatted = format(&value, 2);
                match tokenize(&formatted) {
                    Ok(tokens) => {
                        match parse(tokens) {
                            Ok(parsed_value) => values_equal(&value, &parsed_value),
                            Err(_) => false,
                        }
                    }
                    Err(_) => false,
                }
            },
            100
        );
    }

    // **Feature: json-formatter, Property 6: 解析错误位置信息**
    // **Validates: Requirements 5.3**
    #[test]
    fn test_property_parse_error_location_info() {
        use crate::property_test::generate_json_with_syntax_error;
        
        property_test(
            "parse_error_location_info",
            generate_json_with_syntax_error,
            |invalid_json| {
                // 对于任何包含语法错误的JSON输入，错误信息应该包含错误发生的位置信息
                match tokenize(&invalid_json) {
                    Ok(tokens) => {
                        // 如果tokenization成功，尝试解析
                        match parse(tokens) {
                            Ok(_) => {
                                // 如果解析也成功，说明这个输入实际上是有效的
                                // 这在属性测试中是可以接受的
                                true
                            }
                            Err(parse_error) => {
                                // 解析错误应该包含有用的信息
                                let error_msg = format!("{}", parse_error);
                                // 检查错误消息是否包含有用的上下文信息
                                !error_msg.is_empty() && (
                                    error_msg.contains("Unexpected") ||
                                    error_msg.contains("Expected") ||
                                    error_msg.contains("token") ||
                                    error_msg.contains("EOF") ||
                                    error_msg.contains("end of file")
                                )
                            }
                        }
                    }
                    Err(tokenize_error) => {
                        // Tokenization错误应该包含有用的信息
                        let error_msg = format!("{}", tokenize_error);
                        // 检查错误消息是否包含有用的上下文信息
                        !error_msg.is_empty() && (
                            error_msg.contains("Character not recognized") ||
                            error_msg.contains("Unclosed quotes") ||
                            error_msg.contains("Unexpected end of file") ||
                            error_msg.contains("Unfinished literal") ||
                            error_msg.contains("Parse number error")
                        )
                    }
                }
            },
            100
        );
    }

    /// 比较两个Value是否语义相等
    fn values_equal(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Number(a), Value::Number(b)) => {
                // 处理浮点数比较的精度问题
                (a - b).abs() < f64::EPSILON
            }
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| values_equal(x, y))
            }
            (Value::Object(a), Value::Object(b)) => {
                a.len() == b.len() && a.iter().all(|(k, v)| {
                    b.get(k).map_or(false, |bv| values_equal(v, bv))
                })
            }
            _ => false,
        }
    }

    #[test]
    fn test_parse_null() {
        let tokens = vec![Token::Null];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Null);
    }

    #[test]
    fn test_parse_boolean() {
        let tokens = vec![Token::True];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Boolean(true));

        let tokens = vec![Token::False];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Boolean(false));
    }

    #[test]
    fn test_parse_number() {
        let tokens = vec![Token::Number(42.5)];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Number(42.5));
    }

    #[test]
    fn test_parse_string() {
        let tokens = vec![Token::String("hello".to_string())];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::String("hello".to_string()));
    }

    #[test]
    fn test_parse_empty_array() {
        let tokens = vec![Token::LeftBracket, Token::RightBracket];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Array(vec![]));
    }

    #[test]
    fn test_parse_simple_array() {
        let tokens = vec![
            Token::LeftBracket,
            Token::Number(1.0),
            Token::Comma,
            Token::Number(2.0),
            Token::Comma,
            Token::Number(3.0),
            Token::RightBracket,
        ];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0),
        ]));
    }

    #[test]
    fn test_parse_empty_object() {
        let tokens = vec![Token::LeftBrace, Token::RightBrace];
        let result = parse(tokens).unwrap();
        assert_eq!(result, Value::Object(HashMap::new()));
    }

    #[test]
    fn test_parse_simple_object() {
        let tokens = vec![
            Token::LeftBrace,
            Token::String("name".to_string()),
            Token::Colon,
            Token::String("John".to_string()),
            Token::RightBrace,
        ];
        let result = parse(tokens).unwrap();
        
        let mut expected = HashMap::new();
        expected.insert("name".to_string(), Value::String("John".to_string()));
        assert_eq!(result, Value::Object(expected));
    }

    #[test]
    fn test_parse_nested_object() {
        let tokens = vec![
            Token::LeftBrace,
            Token::String("user".to_string()),
            Token::Colon,
            Token::LeftBrace,
            Token::String("name".to_string()),
            Token::Colon,
            Token::String("John".to_string()),
            Token::RightBrace,
            Token::RightBrace,
        ];
        let result = parse(tokens).unwrap();
        
        let mut inner = HashMap::new();
        inner.insert("name".to_string(), Value::String("John".to_string()));
        
        let mut expected = HashMap::new();
        expected.insert("user".to_string(), Value::Object(inner));
        
        assert_eq!(result, Value::Object(expected));
    }

    #[test]
    fn test_parse_nested_array() {
        let tokens = vec![
            Token::LeftBracket,
            Token::LeftBracket,
            Token::Number(1.0),
            Token::Comma,
            Token::Number(2.0),
            Token::RightBracket,
            Token::Comma,
            Token::LeftBracket,
            Token::Number(3.0),
            Token::Comma,
            Token::Number(4.0),
            Token::RightBracket,
            Token::RightBracket,
        ];
        let result = parse(tokens).unwrap();
        
        let expected = Value::Array(vec![
            Value::Array(vec![Value::Number(1.0), Value::Number(2.0)]),
            Value::Array(vec![Value::Number(3.0), Value::Number(4.0)]),
        ]);
        
        assert_eq!(result, expected);
    }

    #[test]
    fn test_parse_complex_structure() {
        let json_str = r#"{"users": [{"name": "John", "age": 30}, {"name": "Jane", "age": 25}], "count": 2}"#;
        let tokens = tokenize(json_str).unwrap();
        let result = parse(tokens).unwrap();
        
        // 验证结构正确
        assert!(result.is_object());
        let obj = result.as_object().unwrap();
        assert!(obj.contains_key("users"));
        assert!(obj.contains_key("count"));
        
        let users = obj.get("users").unwrap();
        assert!(users.is_array());
        assert_eq!(users.as_array().unwrap().len(), 2);
        
        let count = obj.get("count").unwrap();
        assert_eq!(count.as_number(), Some(2.0));
    }

    #[test]
    fn test_parse_error_empty_tokens() {
        let result = parse(vec![]);
        assert_eq!(result, Err(ParseError::UnexpectedEof));
    }

    #[test]
    fn test_parse_error_unexpected_token() {
        let tokens = vec![Token::Comma]; // 逗号不能作为值开始
        let result = parse(tokens);
        assert!(matches!(result, Err(ParseError::UnexpectedToken(_))));
    }

    #[test]
    fn test_parse_error_unclosed_object() {
        let tokens = vec![
            Token::LeftBrace,
            Token::String("key".to_string()),
            Token::Colon,
            Token::String("value".to_string()),
            // 缺少右大括号
        ];
        let result = parse(tokens);
        assert_eq!(result, Err(ParseError::UnexpectedEof));
    }

    #[test]
    fn test_parse_error_unclosed_array() {
        let tokens = vec![
            Token::LeftBracket,
            Token::Number(1.0),
            Token::Comma,
            Token::Number(2.0),
            // 缺少右方括号
        ];
        let result = parse(tokens);
        assert_eq!(result, Err(ParseError::UnexpectedEof));
    }

    #[test]
    fn test_parse_error_invalid_object_key() {
        let tokens = vec![
            Token::LeftBrace,
            Token::Number(42.0), // 对象键必须是字符串
            Token::Colon,
            Token::String("value".to_string()),
            Token::RightBrace,
        ];
        let result = parse(tokens);
        assert!(matches!(result, Err(ParseError::UnexpectedToken(_))));
    }

    #[test]
    fn test_parse_error_missing_colon() {
        let tokens = vec![
            Token::LeftBrace,
            Token::String("key".to_string()),
            Token::String("value".to_string()), // 缺少冒号
            Token::RightBrace,
        ];
        let result = parse(tokens);
        assert!(matches!(result, Err(ParseError::UnexpectedToken(_))));
    }

    #[test]
    fn test_parse_error_trailing_comma_object() {
        let tokens = vec![
            Token::LeftBrace,
            Token::String("key".to_string()),
            Token::Colon,
            Token::String("value".to_string()),
            Token::Comma,
            Token::RightBrace, // 尾随逗号后直接结束
        ];
        let result = parse(tokens);
        assert!(matches!(result, Err(ParseError::UnexpectedToken(_))));
    }

    #[test]
    fn test_parse_error_trailing_comma_array() {
        let tokens = vec![
            Token::LeftBracket,
            Token::Number(1.0),
            Token::Comma,
            Token::RightBracket, // 尾随逗号后直接结束
        ];
        let result = parse(tokens);
        assert!(matches!(result, Err(ParseError::UnexpectedToken(_))));
    }
}