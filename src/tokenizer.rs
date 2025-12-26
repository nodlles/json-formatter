use crate::error::TokenizeError;

/// JSON token类型
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LeftBrace,      // {
    RightBrace,     // }
    LeftBracket,    // [
    RightBracket,   // ]
    Comma,          // ,
    Colon,          // :
    Null,           // null
    True,           // true
    False,          // false
    Number(f64),    // 数字字面量
    String(String), // 字符串字面量
}

impl Token {
    /// 获取token的字符串表示（用于调试和错误消息）
    pub fn name(&self) -> &'static str {
        match self {
            Token::LeftBrace => "LeftBrace",
            Token::RightBrace => "RightBrace",
            Token::LeftBracket => "LeftBracket",
            Token::RightBracket => "RightBracket",
            Token::Comma => "Comma",
            Token::Colon => "Colon",
            Token::Null => "Null",
            Token::True => "True",
            Token::False => "False",
            Token::Number(_) => "Number",
            Token::String(_) => "String",
        }
    }
}

/// 将JSON文本转换为token流
pub fn tokenize(input: &str) -> Result<Vec<Token>, TokenizeError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            // 跳过空白字符
            ' ' | '\t' | '\n' | '\r' => {
                chars.next();
            }
            // 标点符号
            '{' => {
                tokens.push(Token::LeftBrace);
                chars.next();
            }
            '}' => {
                tokens.push(Token::RightBrace);
                chars.next();
            }
            '[' => {
                tokens.push(Token::LeftBracket);
                chars.next();
            }
            ']' => {
                tokens.push(Token::RightBracket);
                chars.next();
            }
            ',' => {
                tokens.push(Token::Comma);
                chars.next();
            }
            ':' => {
                tokens.push(Token::Colon);
                chars.next();
            }
            // 字符串字面量
            '"' => {
                chars.next(); // 跳过开始的引号
                let string_value = parse_string(&mut chars)?;
                tokens.push(Token::String(string_value));
            }
            // 数字字面量
            '0'..='9' | '-' => {
                let number_value = parse_number(&mut chars)?;
                tokens.push(Token::Number(number_value));
            }
            // 字面量值 (null, true, false)
            'n' => {
                parse_literal(&mut chars, "null")?;
                tokens.push(Token::Null);
            }
            't' => {
                parse_literal(&mut chars, "true")?;
                tokens.push(Token::True);
            }
            'f' => {
                parse_literal(&mut chars, "false")?;
                tokens.push(Token::False);
            }
            // 未识别的字符
            _ => {
                return Err(TokenizeError::CharNotRecognized(ch));
            }
        }
    }

    Ok(tokens)
}

/// 解析字符串字面量
fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<String, TokenizeError> {
    let mut string_value = String::new();
    
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                // 字符串结束
                return Ok(string_value);
            }
            '\\' => {
                // 转义字符
                match chars.next() {
                    Some('"') => string_value.push('"'),
                    Some('\\') => string_value.push('\\'),
                    Some('/') => string_value.push('/'),
                    Some('b') => string_value.push('\u{0008}'), // backspace
                    Some('f') => string_value.push('\u{000C}'), // form feed
                    Some('n') => string_value.push('\n'),
                    Some('r') => string_value.push('\r'),
                    Some('t') => string_value.push('\t'),
                    Some('u') => {
                        // Unicode转义序列 \uXXXX
                        let mut hex_digits = String::new();
                        for _ in 0..4 {
                            match chars.next() {
                                Some(hex_char) if hex_char.is_ascii_hexdigit() => {
                                    hex_digits.push(hex_char);
                                }
                                _ => return Err(TokenizeError::UnfinishedLiteralValue),
                            }
                        }
                        let code_point = u32::from_str_radix(&hex_digits, 16)
                            .map_err(|_| TokenizeError::UnfinishedLiteralValue)?;
                        if let Some(unicode_char) = char::from_u32(code_point) {
                            string_value.push(unicode_char);
                        } else {
                            return Err(TokenizeError::UnfinishedLiteralValue);
                        }
                    }
                    Some(other) => {
                        // 无效的转义字符
                        return Err(TokenizeError::CharNotRecognized(other));
                    }
                    None => {
                        return Err(TokenizeError::UnexpectedEof);
                    }
                }
            }
            _ => {
                string_value.push(ch);
            }
        }
    }
    
    // 如果到达这里，说明字符串没有正确结束
    Err(TokenizeError::UnclosedQuotes)
}

/// 解析数字字面量
fn parse_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, TokenizeError> {
    let mut number_str = String::new();
    
    // 处理负号
    if let Some(&'-') = chars.peek() {
        number_str.push(chars.next().unwrap());
    }
    
    // 处理整数部分
    if let Some(&'0') = chars.peek() {
        // 如果以0开头，只能是0或0.xxx
        number_str.push(chars.next().unwrap());
    } else {
        // 处理非零开头的数字
        let mut has_digits = false;
        while let Some(&ch) = chars.peek() {
            if ch.is_ascii_digit() {
                number_str.push(chars.next().unwrap());
                has_digits = true;
            } else {
                break;
            }
        }
        if !has_digits {
            return Err(TokenizeError::ParseNumberError("Expected digit".to_string()));
        }
    }
    
    // 处理小数部分
    if let Some(&'.') = chars.peek() {
        number_str.push(chars.next().unwrap());
        let mut has_fraction_digits = false;
        while let Some(&ch) = chars.peek() {
            if ch.is_ascii_digit() {
                number_str.push(chars.next().unwrap());
                has_fraction_digits = true;
            } else {
                break;
            }
        }
        if !has_fraction_digits {
            return Err(TokenizeError::ParseNumberError("Expected digit after decimal point".to_string()));
        }
    }
    
    // 处理指数部分
    if let Some(&ch) = chars.peek() {
        if ch == 'e' || ch == 'E' {
            number_str.push(chars.next().unwrap());
            
            // 处理指数符号
            if let Some(&sign) = chars.peek() {
                if sign == '+' || sign == '-' {
                    number_str.push(chars.next().unwrap());
                }
            }
            
            // 处理指数数字
            let mut has_exp_digits = false;
            while let Some(&ch) = chars.peek() {
                if ch.is_ascii_digit() {
                    number_str.push(chars.next().unwrap());
                    has_exp_digits = true;
                } else {
                    break;
                }
            }
            if !has_exp_digits {
                return Err(TokenizeError::ParseNumberError("Expected digit in exponent".to_string()));
            }
        }
    }
    
    // 解析为f64
    number_str.parse::<f64>()
        .map_err(|e| TokenizeError::ParseNumberError(e.to_string()))
}

/// 解析字面量值 (null, true, false)
fn parse_literal(chars: &mut std::iter::Peekable<std::str::Chars>, expected: &str) -> Result<(), TokenizeError> {
    for expected_char in expected.chars() {
        match chars.next() {
            Some(ch) if ch == expected_char => continue,
            Some(_) => return Err(TokenizeError::UnfinishedLiteralValue),
            None => return Err(TokenizeError::UnexpectedEof),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::property_test::{property_test, generate_invalid_json};

    // **Feature: json-formatter, Property 3: 无效JSON错误处理**
    // **Validates: Requirements 1.4**
    #[test]
    fn test_property_invalid_json_error_handling() {
        property_test(
            "invalid_json_error_handling",
            generate_invalid_json,
            |invalid_json| {
                // 对于任何语法无效的JSON输入，解析器应该返回描述性错误而不是崩溃
                match tokenize(&invalid_json) {
                    Ok(_) => false, // 无效JSON不应该成功解析
                    Err(_) => true, // 应该返回错误
                }
            },
            100
        );
    }

    #[test]
    fn test_tokenize_empty_string() {
        let result = tokenize("");
        assert_eq!(result, Ok(vec![]));
    }

    #[test]
    fn test_tokenize_whitespace_only() {
        let result = tokenize("   \t\n\r  ");
        assert_eq!(result, Ok(vec![]));
    }

    #[test]
    fn test_tokenize_punctuation() {
        let result = tokenize("{}[],:").unwrap();
        assert_eq!(result, vec![
            Token::LeftBrace,
            Token::RightBrace,
            Token::LeftBracket,
            Token::RightBracket,
            Token::Comma,
            Token::Colon,
        ]);
    }

    #[test]
    fn test_tokenize_literals() {
        let result = tokenize("null true false").unwrap();
        assert_eq!(result, vec![
            Token::Null,
            Token::True,
            Token::False,
        ]);
    }

    #[test]
    fn test_tokenize_numbers() {
        let result = tokenize("42 -17 3.14 -0.5 1e10 2E-5").unwrap();
        assert_eq!(result, vec![
            Token::Number(42.0),
            Token::Number(-17.0),
            Token::Number(3.14),
            Token::Number(-0.5),
            Token::Number(1e10),
            Token::Number(2E-5),
        ]);
    }

    #[test]
    fn test_tokenize_strings() {
        let result = tokenize(r#""hello" "world" "with spaces""#).unwrap();
        assert_eq!(result, vec![
            Token::String("hello".to_string()),
            Token::String("world".to_string()),
            Token::String("with spaces".to_string()),
        ]);
    }

    #[test]
    fn test_tokenize_string_escapes() {
        let result = tokenize(r#""\"quoted\"" "line\nbreak" "tab\there""#).unwrap();
        assert_eq!(result, vec![
            Token::String("\"quoted\"".to_string()),
            Token::String("line\nbreak".to_string()),
            Token::String("tab\there".to_string()),
        ]);
    }

    #[test]
    fn test_tokenize_unicode_escape() {
        let result = tokenize(r#""\u0041\u0042""#).unwrap();
        assert_eq!(result, vec![
            Token::String("AB".to_string()),
        ]);
    }

    #[test]
    fn test_tokenize_simple_object() {
        let result = tokenize(r#"{"name": "John", "age": 30}"#).unwrap();
        assert_eq!(result, vec![
            Token::LeftBrace,
            Token::String("name".to_string()),
            Token::Colon,
            Token::String("John".to_string()),
            Token::Comma,
            Token::String("age".to_string()),
            Token::Colon,
            Token::Number(30.0),
            Token::RightBrace,
        ]);
    }

    #[test]
    fn test_tokenize_simple_array() {
        let result = tokenize("[1, 2, 3]").unwrap();
        assert_eq!(result, vec![
            Token::LeftBracket,
            Token::Number(1.0),
            Token::Comma,
            Token::Number(2.0),
            Token::Comma,
            Token::Number(3.0),
            Token::RightBracket,
        ]);
    }

    #[test]
    fn test_tokenize_error_unrecognized_char() {
        let result = tokenize("@");
        assert_eq!(result, Err(TokenizeError::CharNotRecognized('@')));
    }

    #[test]
    fn test_tokenize_error_unclosed_string() {
        let result = tokenize(r#""unclosed string"#);
        assert_eq!(result, Err(TokenizeError::UnclosedQuotes));
    }

    #[test]
    fn test_tokenize_error_invalid_escape() {
        let result = tokenize(r#""\x""#);
        assert_eq!(result, Err(TokenizeError::CharNotRecognized('x')));
    }

    #[test]
    fn test_tokenize_error_incomplete_literal() {
        let result = tokenize("nul");
        assert_eq!(result, Err(TokenizeError::UnexpectedEof));
        
        let result = tokenize("tru");
        assert_eq!(result, Err(TokenizeError::UnexpectedEof));
        
        let result = tokenize("fals");
        assert_eq!(result, Err(TokenizeError::UnexpectedEof));
    }

    #[test]
    fn test_tokenize_error_invalid_literal() {
        let result = tokenize("nulll");
        assert_eq!(result, Err(TokenizeError::CharNotRecognized('l')));
        
        let result = tokenize("truee");
        assert_eq!(result, Err(TokenizeError::CharNotRecognized('e')));
        
        let result = tokenize("falsee");
        assert_eq!(result, Err(TokenizeError::CharNotRecognized('e')));
    }

    #[test]
    fn test_tokenize_error_invalid_number() {
        let result = tokenize("1."); // 小数点后没有数字
        assert!(matches!(result, Err(TokenizeError::ParseNumberError(_))));
        
        let result = tokenize("1e"); // 指数后没有数字
        assert!(matches!(result, Err(TokenizeError::ParseNumberError(_))));
        
        let result = tokenize("-"); // 只有负号
        assert!(matches!(result, Err(TokenizeError::ParseNumberError(_))));
    }

    #[test]
    fn test_token_name() {
        assert_eq!(Token::LeftBrace.name(), "LeftBrace");
        assert_eq!(Token::RightBrace.name(), "RightBrace");
        assert_eq!(Token::LeftBracket.name(), "LeftBracket");
        assert_eq!(Token::RightBracket.name(), "RightBracket");
        assert_eq!(Token::Comma.name(), "Comma");
        assert_eq!(Token::Colon.name(), "Colon");
        assert_eq!(Token::Null.name(), "Null");
        assert_eq!(Token::True.name(), "True");
        assert_eq!(Token::False.name(), "False");
        assert_eq!(Token::Number(42.0).name(), "Number");
        assert_eq!(Token::String("test".to_string()).name(), "String");
    }

    #[test]
    fn test_token_equality() {
        assert_eq!(Token::LeftBrace, Token::LeftBrace);
        assert_eq!(Token::Number(42.0), Token::Number(42.0));
        assert_eq!(Token::String("test".to_string()), Token::String("test".to_string()));
        
        assert_ne!(Token::LeftBrace, Token::RightBrace);
        assert_ne!(Token::Number(1.0), Token::Number(2.0));
        assert_ne!(Token::String("a".to_string()), Token::String("b".to_string()));
    }

    #[test]
    fn test_token_clone() {
        let original = Token::String("test".to_string());
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }
}