use ocl::{parse, Value};

#[test]
fn test_basic_elements() {
    let input = include_str!("fixtures/basic.ocl");
    let doc = parse(input).expect("should parse basic.ocl");

    assert_eq!(doc.elements.len(), 3);
    assert_eq!(doc.elements[0].name, "package");
    assert_eq!(doc.elements[1].name, "server");
    assert_eq!(doc.elements[2].name, "database");
}

#[test]
fn test_attributes() {
    let input = include_str!("fixtures/attributes.ocl");
    let doc = parse(input).expect("should parse attributes.ocl");

    // package "myapp"
    assert_eq!(doc.elements[0].name, "package");
    assert_eq!(doc.elements[0].attributes.len(), 1);
    assert_eq!(doc.elements[0].attributes[0].key, None);
    assert_eq!(
        doc.elements[0].attributes[0].value,
        Value::String("myapp".to_string())
    );

    // server "production" 8080
    assert_eq!(doc.elements[1].name, "server");
    assert_eq!(doc.elements[1].attributes.len(), 2);
    assert_eq!(
        doc.elements[1].attributes[0].value,
        Value::String("production".to_string())
    );
    assert_eq!(
        doc.elements[1].attributes[1].value,
        Value::Number("8080".to_string())
    );

    // config name="myapp" version="1.0.0"
    assert_eq!(doc.elements[2].name, "config");
    assert_eq!(doc.elements[2].attributes.len(), 2);
    assert_eq!(
        doc.elements[2].attributes[0].key,
        Some("name".to_string())
    );
    assert_eq!(
        doc.elements[2].attributes[1].key,
        Some("version".to_string())
    );

    // database with mixed types
    assert_eq!(doc.elements[3].name, "database");
    assert_eq!(doc.elements[3].attributes.len(), 3);

    // dependency with array
    assert_eq!(doc.elements[4].name, "dependency");
    assert!(matches!(
        &doc.elements[4].attributes[2].value,
        Value::Array(_)
    ));
}

#[test]
fn test_nested_children() {
    let input = include_str!("fixtures/nested.ocl");
    let doc = parse(input).expect("should parse nested.ocl");

    // package with children
    let pkg = &doc.elements[0];
    assert_eq!(pkg.name, "package");
    assert_eq!(pkg.children.len(), 3); // 2 dependencies + 1 build

    // Check first dependency
    assert_eq!(pkg.children[0].name, "dependency");
    assert_eq!(
        pkg.children[0].attributes[0].value,
        Value::String("tokio".to_string())
    );

    // Check nested build block
    let build = &pkg.children[2];
    assert_eq!(build.name, "build");
    assert_eq!(build.children.len(), 2);
    assert_eq!(build.children[0].name, "target");
    assert_eq!(build.children[1].name, "profile");

    // server with nested tls block
    let server = &doc.elements[1];
    assert_eq!(server.name, "server");
    assert_eq!(server.children.len(), 3); // port, host, tls

    let tls = &server.children[2];
    assert_eq!(tls.name, "tls");
    assert_eq!(tls.children.len(), 2);
}

#[test]
fn test_comments() {
    let input = include_str!("fixtures/comments.ocl");
    let doc = parse(input).expect("should parse comments.ocl");

    // Should only have visible elements (node comments remove elements)
    let names: Vec<&str> = doc.elements.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["package", "server", "visible_element", "another_visible"]
    );
}

#[test]
fn test_casts() {
    let input = include_str!("fixtures/casts.ocl");
    let doc = parse(input).expect("should parse casts.ocl");

    // event date`2025-12-25`
    let event = &doc.elements[0];
    assert_eq!(event.name, "event");
    assert_eq!(
        event.attributes[0].value,
        Value::Cast {
            tag: "date".to_string(),
            value: "2025-12-25".to_string()
        }
    );

    // schedule time`14:30:00`
    let schedule = &doc.elements[1];
    assert_eq!(
        schedule.attributes[0].value,
        Value::Cast {
            tag: "time".to_string(),
            value: "14:30:00".to_string()
        }
    );

    // timestamp datetime`2025-12-25T14:30:00Z`
    let timestamp = &doc.elements[2];
    assert_eq!(
        timestamp.attributes[0].value,
        Value::Cast {
            tag: "datetime".to_string(),
            value: "2025-12-25T14:30:00Z".to_string()
        }
    );

    // appointment with named cast attributes
    let appointment = &doc.elements[3];
    assert_eq!(appointment.attributes[0].key, Some("start".to_string()));
    assert_eq!(appointment.attributes[1].key, Some("end".to_string()));
}

#[test]
fn test_arrays() {
    let input = include_str!("fixtures/arrays.ocl");
    let doc = parse(input).expect("should parse arrays.ocl");

    // ports [8080, 8081, 8082]
    let ports = &doc.elements[0];
    match &ports.attributes[0].value {
        Value::Array(arr) => {
            assert_eq!(arr.len(), 3);
            assert_eq!(arr[0], Value::Number("8080".to_string()));
            assert_eq!(arr[1], Value::Number("8081".to_string()));
            assert_eq!(arr[2], Value::Number("8082".to_string()));
        }
        _ => panic!("Expected array"),
    }

    // tags ["web", "api", "rust"]
    let tags = &doc.elements[1];
    match &tags.attributes[0].value {
        Value::Array(arr) => {
            assert_eq!(arr.len(), 3);
            assert_eq!(arr[0], Value::String("web".to_string()));
        }
        _ => panic!("Expected array"),
    }

    // enabled [true, false, true]
    let enabled = &doc.elements[2];
    match &enabled.attributes[0].value {
        Value::Array(arr) => {
            assert_eq!(arr.len(), 3);
            assert_eq!(arr[0], Value::Bool(true));
            assert_eq!(arr[1], Value::Bool(false));
        }
        _ => panic!("Expected array"),
    }

    // items with trailing comma
    let items = &doc.elements[5];
    match &items.attributes[0].value {
        Value::Array(arr) => {
            assert_eq!(arr.len(), 3);
        }
        _ => panic!("Expected array"),
    }
}

#[test]
fn test_numbers() {
    let input = include_str!("fixtures/numbers.ocl");
    let doc = parse(input).expect("should parse numbers.ocl");

    // port 8080
    assert_eq!(
        doc.elements[0].attributes[0].value,
        Value::Number("8080".to_string())
    );

    // negative -100
    assert_eq!(
        doc.elements[2].attributes[0].value,
        Value::Number("-100".to_string())
    );

    // float 3.14159
    assert_eq!(
        doc.elements[3].attributes[0].value,
        Value::Number("3.14159".to_string())
    );

    // color 0xFF5500
    assert_eq!(
        doc.elements[4].attributes[0].value,
        Value::Number("0xFF5500".to_string())
    );

    // permissions 0o755
    assert_eq!(
        doc.elements[6].attributes[0].value,
        Value::Number("0o755".to_string())
    );

    // flags 0b1010_1100
    assert_eq!(
        doc.elements[8].attributes[0].value,
        Value::Number("0b1010_1100".to_string())
    );

    // large 1_000_000
    assert_eq!(
        doc.elements[10].attributes[0].value,
        Value::Number("1_000_000".to_string())
    );
}

#[test]
fn test_multiline_strings() {
    let input = include_str!("fixtures/multiline.ocl");
    let doc = parse(input).expect("should parse multiline.ocl");

    // scripts block
    let scripts = &doc.elements[0];
    assert_eq!(scripts.name, "scripts");
    assert_eq!(scripts.children.len(), 3);

    // message with regular multiline string
    let message = &scripts.children[0];
    assert_eq!(message.name, "message");
    assert_eq!(
        message.attributes[0].value,
        Value::String("hello\nworld".to_string())
    );

    // build with raw multiline string (preserves quotes)
    let build = &scripts.children[1];
    assert_eq!(build.name, "build");
    if let Value::String(s) = &build.attributes[0].value {
        assert!(s.contains("echo \"foo\""));
        assert!(s.contains("console.log"));
    } else {
        panic!("Expected string");
    }

    // escaped with escape sequences processed
    let escaped = &scripts.children[2];
    assert_eq!(escaped.name, "escaped");
    if let Value::String(s) = &escaped.attributes[0].value {
        // \n in the source becomes actual newline
        assert!(s.contains('\n'));
        assert!(s.contains('\t'));
    } else {
        panic!("Expected string");
    }
}

#[test]
fn test_special_values() {
    let input = include_str!("fixtures/special_values.ocl");
    let doc = parse(input).expect("should parse special_values.ocl");

    // empty #null
    assert_eq!(doc.elements[0].name, "empty");
    assert_eq!(doc.elements[0].attributes[0].value, Value::Null);

    // positive_inf #inf
    assert_eq!(doc.elements[1].name, "positive_inf");
    assert_eq!(
        doc.elements[1].attributes[0].value,
        Value::SpecialFloat(ocl::SpecialFloat::Inf)
    );

    // negative_inf #-inf
    assert_eq!(doc.elements[2].name, "negative_inf");
    assert_eq!(
        doc.elements[2].attributes[0].value,
        Value::SpecialFloat(ocl::SpecialFloat::NegInf)
    );

    // not_a_number #nan
    assert_eq!(doc.elements[3].name, "not_a_number");
    assert_eq!(
        doc.elements[3].attributes[0].value,
        Value::SpecialFloat(ocl::SpecialFloat::NaN)
    );

    // config enabled=true limit=#inf fallback=#null
    let config = &doc.elements[4];
    assert_eq!(config.name, "config");
    assert_eq!(config.attributes[0].key, Some("enabled".to_string()));
    assert_eq!(config.attributes[0].value, Value::Bool(true));
    assert_eq!(config.attributes[1].key, Some("limit".to_string()));
    assert_eq!(
        config.attributes[1].value,
        Value::SpecialFloat(ocl::SpecialFloat::Inf)
    );
    assert_eq!(config.attributes[2].key, Some("fallback".to_string()));
    assert_eq!(config.attributes[2].value, Value::Null);
}

#[test]
fn test_prefixed_strings() {
    let input = include_str!("fixtures/prefixed_strings.ocl");
    let doc = parse(input).expect("should parse prefixed_strings.ocl");

    // hash 0x"DEADBEEF"
    assert_eq!(doc.elements[0].name, "hash");
    assert_eq!(
        doc.elements[0].attributes[0].value,
        Value::PrefixedString {
            prefix: "0x".to_string(),
            value: "DEADBEEF".to_string()
        }
    );

    // flags 0b"10101010"
    assert_eq!(doc.elements[1].name, "flags");
    assert_eq!(
        doc.elements[1].attributes[0].value,
        Value::PrefixedString {
            prefix: "0b".to_string(),
            value: "10101010".to_string()
        }
    );

    // permissions 0o"755"
    assert_eq!(doc.elements[2].name, "permissions");
    assert_eq!(
        doc.elements[2].attributes[0].value,
        Value::PrefixedString {
            prefix: "0o".to_string(),
            value: "755".to_string()
        }
    );

    // data encoding=0x"48656C6C6F" raw=0b"11110000"
    let data = &doc.elements[3];
    assert_eq!(data.name, "data");
    assert_eq!(data.attributes[0].key, Some("encoding".to_string()));
    assert_eq!(
        data.attributes[0].value,
        Value::PrefixedString {
            prefix: "0x".to_string(),
            value: "48656C6C6F".to_string()
        }
    );
    assert_eq!(data.attributes[1].key, Some("raw".to_string()));
    assert_eq!(
        data.attributes[1].value,
        Value::PrefixedString {
            prefix: "0b".to_string(),
            value: "11110000".to_string()
        }
    );
}

#[test]
fn test_path_identifiers() {
    let input = include_str!("fixtures/path_idents.ocl");
    let doc = parse(input).expect("should parse path_idents.ocl");

    // path/to/file "exists"
    assert_eq!(doc.elements[0].name, "path/to/file");

    // ~/.config/app "user config"
    assert_eq!(doc.elements[1].name, "~/.config/app");

    // *.txt "all text files"
    assert_eq!(doc.elements[2].name, "*.txt");

    // src/**/*.rs "all rust files"
    assert_eq!(doc.elements[3].name, "src/**/*.rs");

    // ~/projects/*/src "glob in home"
    assert_eq!(doc.elements[4].name, "~/projects/*/src");

    // some/path "value" // this is a comment
    assert_eq!(doc.elements[5].name, "some/path");
    assert_eq!(
        doc.elements[5].attributes[0].value,
        Value::String("value".to_string())
    );

    // another/element "test" // another comment
    assert_eq!(doc.elements[6].name, "another/element");

    // my/path "test"// comment without space
    assert_eq!(doc.elements[7].name, "my/path");
    assert_eq!(
        doc.elements[7].attributes[0].value,
        Value::String("test".to_string())
    );
}
