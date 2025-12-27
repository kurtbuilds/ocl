# ocl

A Rust parser and deserializer for the OCL (Object Configuration Language) format.

## Installation

```toml
[dependencies]
ocl = "0.1"
```

## Usage

### Parsing

```rust
use ocl::parse;

let input = r#"
package "myapp" {
    dependency "tokio" version="1.0"
    dependency "serde"
}
"#;

let doc = parse(input).expect("failed to parse");

for element in &doc.elements {
    println!("Element: {}", element.name);
}
```

### Deserialization

Implement `FromOcl` to deserialize elements into your types:

```rust
use ocl::{parse, FromOcl, FromOclValue, FromOclError, Element};

struct Package {
    name: String,
    version: Option<String>,
}

impl FromOcl for Package {
    fn from_element(element: &Element) -> Result<Self, FromOclError> {
        let name = element
            .positional_attr(0)
            .ok_or_else(|| FromOclError::missing_positional(0))
            .and_then(|v| String::from_value(v))?;

        let version = element
            .named_attr("version")
            .map(|v| String::from_value(v))
            .transpose()?;

        Ok(Package { name, version })
    }
}

let doc = parse(r#"package "myapp" version="1.0.0""#).unwrap();
let pkg = Package::from_element(&doc.elements[0]).unwrap();
```

## OCL Syntax

### Elements and Attributes

```ocl
// Simple element
package

// Element with positional attributes
server "production" 8080

// Element with named attributes
config name="myapp" version="1.0.0"

// Mixed positional and named
database "postgres" host="localhost" port=5432
```

### Nested Elements

```ocl
package "myapp" {
    dependency "tokio" version="1.0"

    build {
        target "x86_64-unknown-linux-gnu"
        profile "release"
    }
}
```

### Value Types

```ocl
// Strings
name "hello world"

// Numbers (decimal, hex, octal, binary, with underscores)
port 8080
color 0xFF5500
permissions 0o755
flags 0b1010_1100
large 1_000_000

// Booleans
enabled true
debug false

// Arrays
ports [8080, 8081, 8082]
tags ["web", "api", "rust"]

// Null and special floats
empty #null
limit #inf
min #-inf
invalid #nan

// Cast/tagged values
event date`2025-12-25`
schedule time`14:30:00`

// Prefixed strings
hash 0x"DEADBEEF"
binary 0b"10101010"
```

### Path Identifiers

Element names can be paths or globs:

```ocl
path/to/file "exists"
~/.config/app "user config"
*.txt "all text files"
src/**/*.rs "all rust files"
```

### Comments

```ocl
// Line comment
package "myapp"  // Trailing comment

/*
   Block comment
*/

/- commented_out "this element is ignored"
```

## License

MIT
