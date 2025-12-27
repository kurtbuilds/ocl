/// The root document containing top-level elements
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub elements: Vec<Element>,
}

/// An element in the OCL document tree
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Element>,
}

impl Element {
    /// Get positional attribute by index (0-based)
    pub fn positional_attr(&self, index: usize) -> Option<&Value> {
        self.attributes
            .iter()
            .filter(|a| a.key.is_none())
            .nth(index)
            .map(|a| &a.value)
    }

    /// Get named attribute by key
    pub fn named_attr(&self, key: &str) -> Option<&Value> {
        self.attributes
            .iter()
            .find(|a| a.key.as_deref() == Some(key))
            .map(|a| &a.value)
    }

    /// Get first child element by name
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|e| e.name == name)
    }

    /// Get all children with given name
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |e| e.name == name)
    }
}

/// An attribute can be positional (key=None) or named (key=Some(name))
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub key: Option<String>,
    pub value: Value,
}

/// Value types in OCL
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Bare identifier/path: `foo`, `my_ident`, `~/config`, `foo/bar`
    Ident(String),
    /// Quoted string: `"hello"`
    String(String),
    /// Number (stored as string to preserve formatting): `123`, `0xFF`
    Number(String),
    /// Boolean: `true`, `false`
    Bool(bool),
    /// Null: `#null`
    Null,
    /// Special float: `#inf`, `#-inf`, `#nan`
    SpecialFloat(SpecialFloat),
    /// Array: `[1, 2, 3]`
    Array(Vec<Value>),
    /// Cast/tagged value: `date\`2025-12-25\``
    Cast { tag: String, value: String },
    /// Prefixed string: `0x"DEADBEEF"`, `0b"1010"`, `0o"755"`
    PrefixedString { prefix: String, value: String },
}

/// Special floating point values
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpecialFloat {
    Inf,
    NegInf,
    NaN,
}
