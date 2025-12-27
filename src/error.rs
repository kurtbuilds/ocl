use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

#[derive(Error, Debug, Diagnostic)]
pub enum ParseError {
    #[error("Unexpected token")]
    #[diagnostic(code(ocl::unexpected_token))]
    UnexpectedToken {
        #[source_code]
        src: NamedSource<String>,
        #[label("unexpected token here")]
        span: SourceSpan,
    },

    #[error("Unclosed brace")]
    #[diagnostic(code(ocl::unclosed_brace), help("add a closing '}}' to match"))]
    UnclosedBrace {
        #[source_code]
        src: NamedSource<String>,
        #[label("opening brace here")]
        span: SourceSpan,
    },

    #[error("Unclosed string")]
    #[diagnostic(code(ocl::unclosed_string), help("add a closing '\"' to match"))]
    UnclosedString {
        #[source_code]
        src: NamedSource<String>,
        #[label("string starts here")]
        span: SourceSpan,
    },

    #[error("Invalid escape sequence")]
    #[diagnostic(code(ocl::invalid_escape))]
    InvalidEscape {
        #[source_code]
        src: NamedSource<String>,
        #[label("invalid escape")]
        span: SourceSpan,
    },

    #[error("Parse error: {message}")]
    #[diagnostic(code(ocl::parse_error))]
    Generic {
        message: String,
        #[source_code]
        src: NamedSource<String>,
        #[label("error here")]
        span: SourceSpan,
    },
}

impl ParseError {
    pub fn generic(message: impl Into<String>, source: &str, offset: usize) -> Self {
        ParseError::Generic {
            message: message.into(),
            src: NamedSource::new("<input>", source.to_string()),
            span: SourceSpan::from(offset..offset + 1),
        }
    }
}
