mod model;
mod parser;
mod error;
mod de;
mod from_ocl;

pub use model::{Document, Element, Attribute, Value, SpecialFloat};
pub use parser::parse;
pub use error::ParseError;
pub use de::{from_element, from_document, from_document_all, DeError};
pub use from_ocl::{FromOcl, FromOclValue, FromOclError};

#[cfg(feature = "derive")]
pub use ocl_derive::FromOcl as DeriveFromOcl;
