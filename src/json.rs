mod lexer;
mod parser;

use anyhow::{Context, Result};
pub use lexer::BufferedJsonLexer;
pub use parser::JsonParser;
use crate::json::parser::Value;

pub fn parse_from_file(file_path: &str) -> Result<Value> {
    let lexer = BufferedJsonLexer::from_file(file_path)?;
    let mut parser = JsonParser::new();

    for tokens in lexer {
        parser
            .consume_tokens(tokens)
            .with_context(|| "failed consuming tokens in JsonParser")?;
    }

    Ok(parser.value()?)
}