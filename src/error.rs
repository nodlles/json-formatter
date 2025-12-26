use std::fmt;

/// 主要的JSON错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum JsonError {
    Tokenize(TokenizeError),
    Parse(ParseError),
    Query(QueryError),
    Io(String), // 简化的IO错误，存储错误消息
}

/// 词法分析错误
#[derive(Debug, Clone, PartialEq)]
pub enum TokenizeError {
    UnfinishedLiteralValue,
    UnclosedQuotes,
    UnexpectedEof,
    CharNotRecognized(char),
    ParseNumberError(String), // 简化的数字解析错误
}

/// 语法分析错误
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedToken(String), // 简化为字符串表示
    UnexpectedEof,
    InvalidStructure,
}

/// 字段查询错误
#[derive(Debug, Clone, PartialEq)]
pub enum QueryError {
    PathNotFound(String),
    InvalidPath(String),
    TypeMismatch,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::Tokenize(e) => write!(f, "Tokenize error: {}", e),
            JsonError::Parse(e) => write!(f, "Parse error: {}", e),
            JsonError::Query(e) => write!(f, "Query error: {}", e),
            JsonError::Io(msg) => write!(f, "IO error: {}", msg),
        }
    }
}

impl fmt::Display for TokenizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenizeError::UnfinishedLiteralValue => write!(f, "Unfinished literal value"),
            TokenizeError::UnclosedQuotes => write!(f, "Unclosed quotes"),
            TokenizeError::UnexpectedEof => write!(f, "Unexpected end of file"),
            TokenizeError::CharNotRecognized(c) => write!(f, "Character not recognized: '{}'", c),
            TokenizeError::ParseNumberError(msg) => write!(f, "Parse number error: {}", msg),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken(token) => write!(f, "Unexpected token: {}", token),
            ParseError::UnexpectedEof => write!(f, "Unexpected end of file"),
            ParseError::InvalidStructure => write!(f, "Invalid structure"),
        }
    }
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::PathNotFound(path) => write!(f, "Path not found: {}", path),
            QueryError::InvalidPath(path) => write!(f, "Invalid path: {}", path),
            QueryError::TypeMismatch => write!(f, "Type mismatch"),
        }
    }
}

impl std::error::Error for JsonError {}
impl std::error::Error for TokenizeError {}
impl std::error::Error for ParseError {}
impl std::error::Error for QueryError {}

// 错误转换实现
impl From<TokenizeError> for JsonError {
    fn from(err: TokenizeError) -> Self {
        JsonError::Tokenize(err)
    }
}

impl From<ParseError> for JsonError {
    fn from(err: ParseError) -> Self {
        JsonError::Parse(err)
    }
}

impl From<QueryError> for JsonError {
    fn from(err: QueryError) -> Self {
        JsonError::Query(err)
    }
}

impl From<std::io::Error> for JsonError {
    fn from(err: std::io::Error) -> Self {
        JsonError::Io(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        // Test TokenizeError creation
        let tokenize_err = TokenizeError::UnfinishedLiteralValue;
        assert_eq!(tokenize_err, TokenizeError::UnfinishedLiteralValue);

        let char_err = TokenizeError::CharNotRecognized('x');
        assert_eq!(char_err, TokenizeError::CharNotRecognized('x'));

        let number_err = TokenizeError::ParseNumberError("invalid".to_string());
        assert_eq!(number_err, TokenizeError::ParseNumberError("invalid".to_string()));

        // Test ParseError creation
        let parse_err = ParseError::UnexpectedEof;
        assert_eq!(parse_err, ParseError::UnexpectedEof);

        let token_err = ParseError::UnexpectedToken("invalid".to_string());
        assert_eq!(token_err, ParseError::UnexpectedToken("invalid".to_string()));

        // Test QueryError creation
        let query_err = QueryError::PathNotFound("user.name".to_string());
        assert_eq!(query_err, QueryError::PathNotFound("user.name".to_string()));

        let invalid_path_err = QueryError::InvalidPath("..invalid".to_string());
        assert_eq!(invalid_path_err, QueryError::InvalidPath("..invalid".to_string()));

        let type_mismatch_err = QueryError::TypeMismatch;
        assert_eq!(type_mismatch_err, QueryError::TypeMismatch);
    }

    #[test]
    fn test_error_conversion() {
        // Test TokenizeError to JsonError conversion
        let tokenize_err = TokenizeError::UnclosedQuotes;
        let json_err: JsonError = tokenize_err.into();
        assert_eq!(json_err, JsonError::Tokenize(TokenizeError::UnclosedQuotes));

        // Test ParseError to JsonError conversion
        let parse_err = ParseError::InvalidStructure;
        let json_err: JsonError = parse_err.into();
        assert_eq!(json_err, JsonError::Parse(ParseError::InvalidStructure));

        // Test QueryError to JsonError conversion
        let query_err = QueryError::TypeMismatch;
        let json_err: JsonError = query_err.into();
        assert_eq!(json_err, JsonError::Query(QueryError::TypeMismatch));
    }

    #[test]
    fn test_error_display() {
        // Test TokenizeError display
        let tokenize_err = TokenizeError::CharNotRecognized('$');
        assert_eq!(format!("{}", tokenize_err), "Character not recognized: '$'");

        let unclosed_quotes = TokenizeError::UnclosedQuotes;
        assert_eq!(format!("{}", unclosed_quotes), "Unclosed quotes");

        let unfinished_literal = TokenizeError::UnfinishedLiteralValue;
        assert_eq!(format!("{}", unfinished_literal), "Unfinished literal value");

        let unexpected_eof = TokenizeError::UnexpectedEof;
        assert_eq!(format!("{}", unexpected_eof), "Unexpected end of file");

        let parse_number_err = TokenizeError::ParseNumberError("not a number".to_string());
        assert_eq!(format!("{}", parse_number_err), "Parse number error: not a number");

        // Test ParseError display
        let parse_err = ParseError::UnexpectedToken("invalid".to_string());
        assert_eq!(format!("{}", parse_err), "Unexpected token: invalid");

        let parse_eof = ParseError::UnexpectedEof;
        assert_eq!(format!("{}", parse_eof), "Unexpected end of file");

        let invalid_structure = ParseError::InvalidStructure;
        assert_eq!(format!("{}", invalid_structure), "Invalid structure");

        // Test QueryError display
        let path_not_found = QueryError::PathNotFound("user.age".to_string());
        assert_eq!(format!("{}", path_not_found), "Path not found: user.age");

        let invalid_path = QueryError::InvalidPath("..bad".to_string());
        assert_eq!(format!("{}", invalid_path), "Invalid path: ..bad");

        let type_mismatch = QueryError::TypeMismatch;
        assert_eq!(format!("{}", type_mismatch), "Type mismatch");

        // Test JsonError display
        let json_tokenize_err = JsonError::Tokenize(TokenizeError::UnclosedQuotes);
        assert_eq!(format!("{}", json_tokenize_err), "Tokenize error: Unclosed quotes");

        let json_parse_err = JsonError::Parse(ParseError::InvalidStructure);
        assert_eq!(format!("{}", json_parse_err), "Parse error: Invalid structure");

        let json_query_err = JsonError::Query(QueryError::TypeMismatch);
        assert_eq!(format!("{}", json_query_err), "Query error: Type mismatch");

        let json_io_err = JsonError::Io("File not found".to_string());
        assert_eq!(format!("{}", json_io_err), "IO error: File not found");
    }

    #[test]
    fn test_error_equality() {
        // Test that equal errors are equal
        assert_eq!(TokenizeError::UnclosedQuotes, TokenizeError::UnclosedQuotes);
        assert_eq!(ParseError::UnexpectedEof, ParseError::UnexpectedEof);
        assert_eq!(QueryError::TypeMismatch, QueryError::TypeMismatch);

        // Test that different errors are not equal
        assert_ne!(TokenizeError::UnclosedQuotes, TokenizeError::UnexpectedEof);
        assert_ne!(ParseError::UnexpectedEof, ParseError::InvalidStructure);
        assert_ne!(QueryError::TypeMismatch, QueryError::PathNotFound("test".to_string()));
    }

    #[test]
    fn test_error_clone() {
        let original = TokenizeError::CharNotRecognized('x');
        let cloned = original.clone();
        assert_eq!(original, cloned);

        let original_json = JsonError::Tokenize(TokenizeError::UnclosedQuotes);
        let cloned_json = original_json.clone();
        assert_eq!(original_json, cloned_json);
    }

    #[test]
    fn test_error_debug() {
        let tokenize_err = TokenizeError::CharNotRecognized('!');
        let debug_str = format!("{:?}", tokenize_err);
        assert!(debug_str.contains("CharNotRecognized"));
        assert!(debug_str.contains("'!'"));

        let json_err = JsonError::Parse(ParseError::InvalidStructure);
        let debug_str = format!("{:?}", json_err);
        assert!(debug_str.contains("Parse"));
        assert!(debug_str.contains("InvalidStructure"));
    }
}