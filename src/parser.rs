use winnow::prelude::*;
use winnow::combinator::{alt, opt, repeat, separated};
use winnow::token::{any, one_of, take_till, take_while};
use winnow::ascii::space0;

use crate::model::{Document, Element, Attribute, Value, SpecialFloat};
use crate::error::ParseError;

/// Parse a complete OCL document
pub fn parse(input: &str) -> Result<Document, ParseError> {
    document
        .parse(input)
        .map_err(|e| ParseError::generic(format!("{}", e), input, 0))
}

/// Document = ws (Element ws)*
fn document(input: &mut &str) -> ModalResult<Document> {
    ws_and_comments(input)?;
    let elements = repeat(0.., element).parse_next(input)?;
    ws_and_comments(input)?;
    Ok(Document { elements })
}

/// Element = Ident Attribute* Children?
fn element(input: &mut &str) -> ModalResult<Element> {
    let name = ident(input)?;
    space0(input)?;

    let mut attributes = Vec::new();
    loop {
        space0(input)?;
        // Check if we're at end of line, end of input, start of children, or start of comment
        if input.is_empty()
            || input.starts_with('{')
            || input.starts_with('}')
            || input.starts_with('\n')
            || input.starts_with('\r')
            || input.starts_with("//")
            || input.starts_with("/-")
        {
            break;
        }
        let attr = attribute(input)?;
        attributes.push(attr);
    }

    space0(input)?;
    let children = opt(children_block).parse_next(input)?;
    ws_and_comments(input)?;

    Ok(Element {
        name,
        attributes,
        children: children.unwrap_or_default(),
    })
}

/// Attribute = (Ident "=")? Value
fn attribute(input: &mut &str) -> ModalResult<Attribute> {
    // Try named attribute first: key=value
    if let Some(attr) = opt(named_attribute).parse_next(input)? {
        return Ok(attr);
    }
    // Otherwise positional
    positional_attribute(input)
}

fn named_attribute(input: &mut &str) -> ModalResult<Attribute> {
    let key = ident(input)?;
    '='.parse_next(input)?;
    let value = value(input)?;
    Ok(Attribute {
        key: Some(key),
        value,
    })
}

fn positional_attribute(input: &mut &str) -> ModalResult<Attribute> {
    let value = value(input)?;
    Ok(Attribute { key: None, value })
}

/// Value = Cast | String | Number | Bool | Special | Array | Ident
fn value(input: &mut &str) -> ModalResult<Value> {
    alt((
        cast_value,              // ident`content`
        raw_multiline_string,    // #"""..."""# (must be before special_value)
        special_value,           // #null, #inf, #-inf, #nan
        multiline_string,        // """..."""
        prefixed_string,         // 0x"...", 0b"...", 0o"..."
        string_value,            // "..."
        number_value,            // 123, 0xFF, etc.
        bool_value,              // true, false
        array_value,             // [...]
        ident_value,             // bare_ident (must be last)
    ))
    .parse_next(input)
}

/// Cast = Ident "`" Content "`"
fn cast_value(input: &mut &str) -> ModalResult<Value> {
    let tag = ident(input)?;
    '`'.parse_next(input)?;
    let content: &str = take_till(0.., '`').parse_next(input)?;
    '`'.parse_next(input)?;
    Ok(Value::Cast {
        tag,
        value: content.to_string(),
    })
}

/// Special values: #null, #inf, #-inf, #nan
fn special_value(input: &mut &str) -> ModalResult<Value> {
    '#'.parse_next(input)?;
    alt((
        "null".map(|_| Value::Null),
        "-inf".map(|_| Value::SpecialFloat(SpecialFloat::NegInf)),
        "inf".map(|_| Value::SpecialFloat(SpecialFloat::Inf)),
        "nan".map(|_| Value::SpecialFloat(SpecialFloat::NaN)),
    ))
    .parse_next(input)
}

/// Prefixed string: 0x"...", 0b"...", 0o"..."
fn prefixed_string(input: &mut &str) -> ModalResult<Value> {
    let prefix = alt(("0x", "0b", "0o")).parse_next(input)?;
    '"'.parse_next(input)?;
    let mut value = String::new();

    loop {
        let c: char = any.parse_next(input)?;
        match c {
            '"' => break,
            '\\' => {
                let escaped: char = any.parse_next(input)?;
                match escaped {
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    _ => {
                        value.push('\\');
                        value.push(escaped);
                    }
                }
            }
            _ => value.push(c),
        }
    }

    Ok(Value::PrefixedString {
        prefix: prefix.to_string(),
        value,
    })
}

/// Raw multiline string = #"""..."""#
/// No escape processing, dedented based on closing delimiter
fn raw_multiline_string(input: &mut &str) -> ModalResult<Value> {
    // Count opening hashes
    let hashes: &str = take_while(1.., |c| c == '#').parse_next(input)?;
    let hash_count = hashes.len();

    "\"\"\"".parse_next(input)?;

    // Build the closing delimiter
    let closing = format!("\"\"\"{}", "#".repeat(hash_count));

    // Find the closing delimiter
    let content_start = *input;
    let mut found = false;
    while !input.is_empty() {
        if input.starts_with(&closing) {
            found = true;
            break;
        }
        // Advance by one character
        let c: char = any.parse_next(input)?;
        let _ = c;
    }

    if !found {
        return Err(winnow::error::ErrMode::Backtrack(Default::default()));
    }

    // Calculate content length
    let content_len = content_start.len() - input.len();
    let content = &content_start[..content_len];

    // Consume the closing delimiter
    for _ in 0..closing.len() {
        any.parse_next(input)?;
    }

    // Dedent the content
    let result = dedent_multiline(content);
    Ok(Value::String(result))
}

/// Multiline string = """..."""
/// Escape processing, dedented based on closing delimiter
fn multiline_string(input: &mut &str) -> ModalResult<Value> {
    "\"\"\"".parse_next(input)?;

    // Find the closing delimiter
    let content_start = *input;
    let mut found = false;
    while !input.is_empty() {
        if input.starts_with("\"\"\"") {
            found = true;
            break;
        }
        // Handle escape sequences - skip escaped quotes
        if input.starts_with('\\') {
            any.parse_next(input)?; // consume backslash
            if !input.is_empty() {
                any.parse_next(input)?; // consume escaped char
            }
        } else {
            any.parse_next(input)?;
        }
    }

    if !found {
        return Err(winnow::error::ErrMode::Backtrack(Default::default()));
    }

    // Calculate content length
    let content_len = content_start.len() - input.len();
    let content = &content_start[..content_len];

    // Consume the closing """
    "\"\"\"".parse_next(input)?;

    // Dedent the content
    let dedented = dedent_multiline(content);

    // Process escape sequences
    let result = process_escapes(&dedented);
    Ok(Value::String(result))
}

/// Dedent a multiline string based on the indentation of the closing delimiter
fn dedent_multiline(content: &str) -> String {
    // Split into lines, keeping track of line endings
    let lines: Vec<&str> = content.lines().collect();

    if lines.is_empty() {
        return String::new();
    }

    // Find the indentation of the last line (which should be the line with closing """)
    // The closing """ indentation determines the base indentation to remove
    let last_line = lines.last().unwrap_or(&"");
    let base_indent = last_line.len() - last_line.trim_start().len();

    // If the last line is just whitespace, use that as the indent to strip
    // Otherwise, find the minimum indentation of non-empty lines
    let indent_to_strip = if last_line.trim().is_empty() {
        base_indent
    } else {
        // Find minimum indentation of non-empty lines (excluding first line)
        lines.iter()
            .skip(1) // Skip first line (usually empty after """)
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.len() - line.trim_start().len())
            .min()
            .unwrap_or(0)
    };

    // Build result, stripping the indent from each line
    let mut result = String::new();
    let mut first = true;

    for line in &lines {
        // Skip the first line if it's empty (newline right after opening """)
        if first {
            first = false;
            if line.trim().is_empty() {
                continue;
            }
        }

        // Skip the last line if it's just whitespace (indent before closing """)
        if *line == *lines.last().unwrap() && line.trim().is_empty() {
            continue;
        }

        if !result.is_empty() {
            result.push('\n');
        }

        // Strip the base indentation
        if line.len() >= indent_to_strip {
            let stripped = &line[indent_to_strip.min(line.len() - line.trim_start().len())..];
            result.push_str(stripped);
        } else {
            result.push_str(line.trim_start());
        }
    }

    result
}

/// Process escape sequences in a string
fn process_escapes(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&escaped) = chars.peek() {
                chars.next();
                match escaped {
                    'n' => result.push('\n'),
                    'r' => result.push('\r'),
                    't' => result.push('\t'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    _ => {
                        result.push('\\');
                        result.push(escaped);
                    }
                }
            } else {
                result.push('\\');
            }
        } else {
            result.push(c);
        }
    }

    result
}

/// String = '"' (escape | [^"\\])* '"'
fn string_value(input: &mut &str) -> ModalResult<Value> {
    '"'.parse_next(input)?;
    let mut result = String::new();

    loop {
        let c: char = any.parse_next(input)?;
        match c {
            '"' => break,
            '\\' => {
                let escaped: char = any.parse_next(input)?;
                match escaped {
                    'n' => result.push('\n'),
                    'r' => result.push('\r'),
                    't' => result.push('\t'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    _ => {
                        result.push('\\');
                        result.push(escaped);
                    }
                }
            }
            _ => result.push(c),
        }
    }

    Ok(Value::String(result))
}

/// Number = decimal | hex | octal | binary
fn number_value(input: &mut &str) -> ModalResult<Value> {
    alt((hex_number, octal_number, binary_number, decimal_number)).parse_next(input)
}

fn hex_number(input: &mut &str) -> ModalResult<Value> {
    "0x".parse_next(input)?;
    let digits: &str = take_while(1.., |c: char| c.is_ascii_hexdigit() || c == '_').parse_next(input)?;
    Ok(Value::Number(format!("0x{}", digits)))
}

fn octal_number(input: &mut &str) -> ModalResult<Value> {
    "0o".parse_next(input)?;
    let digits: &str = take_while(1.., |c: char| c.is_digit(8) || c == '_').parse_next(input)?;
    Ok(Value::Number(format!("0o{}", digits)))
}

fn binary_number(input: &mut &str) -> ModalResult<Value> {
    "0b".parse_next(input)?;
    let digits: &str = take_while(1.., |c: char| c == '0' || c == '1' || c == '_').parse_next(input)?;
    Ok(Value::Number(format!("0b{}", digits)))
}

fn decimal_number(input: &mut &str) -> ModalResult<Value> {
    let negative = opt('-').parse_next(input)?;
    let digits: &str = take_while(1.., |c: char| c.is_ascii_digit() || c == '_' || c == '.').parse_next(input)?;
    let num = if negative.is_some() {
        format!("-{}", digits)
    } else {
        digits.to_string()
    };
    Ok(Value::Number(num))
}

/// Bool = "true" | "false"
fn bool_value(input: &mut &str) -> ModalResult<Value> {
    alt((
        "true".map(|_| Value::Bool(true)),
        "false".map(|_| Value::Bool(false)),
    ))
    .parse_next(input)
}

/// Array = "[" (Value ("," Value)*)? "]"
fn array_value(input: &mut &str) -> ModalResult<Value> {
    '['.parse_next(input)?;
    ws_and_comments(input)?;

    let values = opt(separated(1.., value, (ws_and_comments, ',', ws_and_comments)))
        .parse_next(input)?
        .unwrap_or_default();

    ws_and_comments(input)?;
    opt(',').parse_next(input)?; // trailing comma
    ws_and_comments(input)?;
    ']'.parse_next(input)?;

    Ok(Value::Array(values))
}

/// Ident value (bare identifier as a value)
fn ident_value(input: &mut &str) -> ModalResult<Value> {
    let id = ident(input)?;
    Ok(Value::Ident(id))
}

/// Ident = path-like identifier supporting /, *, ~
/// Can start with alpha, _, ~, *, or .
/// Can contain alphanumeric, _, -, /, *, ~, .
/// Stops before // or /- to allow comments
fn ident(input: &mut &str) -> ModalResult<String> {
    let first: char = one_of(|c: char| {
        c.is_ascii_alphabetic() || c == '_' || c == '~' || c == '*' || c == '.'
    }).parse_next(input)?;

    let mut result = String::new();
    result.push(first);

    // Continue consuming valid ident chars, but stop before // or /-
    loop {
        // Check for comment starters - don't consume these
        if input.starts_with("//") || input.starts_with("/-") {
            break;
        }

        // Try to consume the next valid ident char
        if let Some(c) = input.chars().next() {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '/' || c == '*' || c == '~' || c == '.' {
                result.push(c);
                *input = &input[c.len_utf8()..];
            } else {
                break;
            }
        } else {
            break;
        }
    }

    Ok(result)
}

/// Children = "{" Element* "}"
fn children_block(input: &mut &str) -> ModalResult<Vec<Element>> {
    '{'.parse_next(input)?;
    ws_and_comments(input)?;
    let elements = repeat(0.., element).parse_next(input)?;
    ws_and_comments(input)?;
    '}'.parse_next(input)?;
    Ok(elements)
}

/// Whitespace and comments (including node comments)
fn ws_and_comments(input: &mut &str) -> ModalResult<()> {
    loop {
        take_while(0.., |c: char| c.is_whitespace()).parse_next(input)?;

        if input.starts_with("//") {
            line_comment(input)?;
        } else if input.starts_with("/-") {
            node_comment(input)?;
        } else {
            break;
        }
    }
    Ok(())
}

/// Line comment: // ... newline
fn line_comment(input: &mut &str) -> ModalResult<()> {
    "//".parse_next(input)?;
    take_till(0.., |c| c == '\n').parse_next(input)?;
    opt('\n').parse_next(input)?;
    Ok(())
}

/// Node comment: /- element (slurps the next element)
fn node_comment(input: &mut &str) -> ModalResult<()> {
    "/-".parse_next(input)?;
    space0(input)?;
    // Parse and discard the next element
    element(input)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_element() {
        let doc = parse("foo").unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].name, "foo");
    }

    #[test]
    fn test_parse_element_with_string_attr() {
        let doc = parse(r#"foo "bar""#).unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].attributes.len(), 1);
        assert_eq!(doc.elements[0].attributes[0].key, None);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("bar".to_string())
        );
    }

    #[test]
    fn test_parse_element_with_named_attr() {
        let doc = parse(r#"foo bar="baz""#).unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].attributes.len(), 1);
        assert_eq!(
            doc.elements[0].attributes[0].key,
            Some("bar".to_string())
        );
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("baz".to_string())
        );
    }

    #[test]
    fn test_parse_element_with_children() {
        let doc = parse("foo { bar }").unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].children.len(), 1);
        assert_eq!(doc.elements[0].children[0].name, "bar");
    }

    #[test]
    fn test_parse_bool() {
        let doc = parse("foo true false").unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 2);
        assert_eq!(doc.elements[0].attributes[0].value, Value::Bool(true));
        assert_eq!(doc.elements[0].attributes[1].value, Value::Bool(false));
    }

    #[test]
    fn test_parse_number() {
        let doc = parse("foo 123 0xFF 0o777 0b1010").unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 4);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::Number("123".to_string())
        );
        assert_eq!(
            doc.elements[0].attributes[1].value,
            Value::Number("0xFF".to_string())
        );
        assert_eq!(
            doc.elements[0].attributes[2].value,
            Value::Number("0o777".to_string())
        );
        assert_eq!(
            doc.elements[0].attributes[3].value,
            Value::Number("0b1010".to_string())
        );
    }

    #[test]
    fn test_parse_array() {
        let doc = parse("foo [1, 2, 3]").unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 1);
        match &doc.elements[0].attributes[0].value {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 3);
            }
            _ => panic!("Expected array"),
        }
    }

    #[test]
    fn test_parse_cast() {
        let doc = parse("foo date`2025-12-25`").unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 1);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::Cast {
                tag: "date".to_string(),
                value: "2025-12-25".to_string()
            }
        );
    }

    #[test]
    fn test_parse_line_comment() {
        let doc = parse("// comment\nfoo").unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].name, "foo");
    }

    #[test]
    fn test_parse_node_comment() {
        let doc = parse("/- ignored\nfoo").unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].name, "foo");
    }

    #[test]
    fn test_parse_multiline_string() {
        let doc = parse(r#"message """
      hello
      world
      """"#).unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 1);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("hello\nworld".to_string())
        );
    }

    #[test]
    fn test_parse_multiline_string_with_escapes() {
        let doc = parse(r#"message """
      hello\nworld
      """"#).unwrap();
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("hello\nworld".to_string())
        );
    }

    #[test]
    fn test_parse_raw_multiline_string() {
        let doc = parse(r##"build #"""
      echo "foo"
      node -c "console.log('hello');"
      """#"##).unwrap();
        assert_eq!(doc.elements[0].attributes.len(), 1);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("echo \"foo\"\nnode -c \"console.log('hello');\"".to_string())
        );
    }

    #[test]
    fn test_parse_raw_multiline_preserves_escapes() {
        let doc = parse(r##"message #"""
      hello\nworld
      """#"##).unwrap();
        // Raw strings preserve backslash-n literally
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::String("hello\\nworld".to_string())
        );
    }

    #[test]
    fn test_parse_special_values() {
        let doc = parse("a #null\nb #inf\nc #-inf\nd #nan").unwrap();
        assert_eq!(doc.elements.len(), 4);
        assert_eq!(doc.elements[0].attributes[0].value, Value::Null);
        assert_eq!(doc.elements[1].attributes[0].value, Value::SpecialFloat(SpecialFloat::Inf));
        assert_eq!(doc.elements[2].attributes[0].value, Value::SpecialFloat(SpecialFloat::NegInf));
        assert_eq!(doc.elements[3].attributes[0].value, Value::SpecialFloat(SpecialFloat::NaN));
    }

    #[test]
    fn test_parse_prefixed_string() {
        let doc = parse("a 0x\"FF\"\nb 0b\"1010\"\nc 0o\"755\"").unwrap();
        assert_eq!(doc.elements.len(), 3);
        assert_eq!(
            doc.elements[0].attributes[0].value,
            Value::PrefixedString { prefix: "0x".to_string(), value: "FF".to_string() }
        );
        assert_eq!(
            doc.elements[1].attributes[0].value,
            Value::PrefixedString { prefix: "0b".to_string(), value: "1010".to_string() }
        );
        assert_eq!(
            doc.elements[2].attributes[0].value,
            Value::PrefixedString { prefix: "0o".to_string(), value: "755".to_string() }
        );
    }

    #[test]
    fn test_parse_path_ident() {
        let doc = parse("path/to/file \"value\"").unwrap();
        assert_eq!(doc.elements[0].name, "path/to/file");
    }

    #[test]
    fn test_parse_path_ident_stops_at_comment() {
        // The identifier should stop before // and not consume the comment
        let doc = parse("some/path// comment").unwrap();
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].name, "some/path");
    }

    #[test]
    fn test_parse_path_ident_stops_at_node_comment() {
        // The identifier should stop before /- and not consume it
        let doc = parse("some/path /- removed\nother").unwrap();
        assert_eq!(doc.elements.len(), 2);
        assert_eq!(doc.elements[0].name, "some/path");
        assert_eq!(doc.elements[1].name, "other");
    }

    #[test]
    fn test_parse_glob_pattern() {
        let doc = parse("*.txt \"value\"").unwrap();
        assert_eq!(doc.elements[0].name, "*.txt");

        let doc = parse("src/**/*.rs \"value\"").unwrap();
        assert_eq!(doc.elements[0].name, "src/**/*.rs");
    }

    #[test]
    fn test_parse_home_path() {
        let doc = parse("~/.config/app \"value\"").unwrap();
        assert_eq!(doc.elements[0].name, "~/.config/app");
    }
}
