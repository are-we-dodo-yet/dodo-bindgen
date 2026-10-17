use std::path::PathBuf;

use dprint_plugin_typescript::configuration::ConfigurationBuilder;
use dprint_plugin_typescript::parsing::{parse_program, ParseOptions};
use dprint_plugin_typescript::{format_parsed_source, FormatParsedSourceOptions};
pub use quote::{format_ident, quote, ToTokens};
pub use syn::parse::Parse;
pub use syn::{braced, bracketed, LitStr, Token};

pub struct TsFormat;

impl TsFormat {
    pub fn format(source: String) -> String {
        let parsed_source = parse_program(ParseOptions {
            path: &PathBuf::from("generated.ts"),
            extension: Some("ts"),
            text: source.into(),
        })
        .map_err(|err| {
            eprintln!("failed to parse TypeScript code: {:#?}", err);
            panic!()
        })
        .unwrap();

        let config = &ConfigurationBuilder::new()
            .indent_width(4)
            .line_width(100)
            .build();

        format_parsed_source(
            FormatParsedSourceOptions {
                source: &parsed_source,
                syntax: parsed_source.syntax(),
                config,
                external_formatter: None,
            }, // &module,
        )
        .expect("failed to format TypeScript output")
        .unwrap_or(String::new())
    }
}
