use std::cell::RefCell;
use std::path::PathBuf;

use dprint_plugin_typescript::configuration::ConfigurationBuilder;
use dprint_plugin_typescript::parsing::{ParseOptions, parse_program};
use dprint_plugin_typescript::{FormatParsedSourceOptions, format_parsed_source};
use proc_macro2::Ident;
pub use quote::{ToTokens, format_ident, quote};

thread_local! {
    static RAW: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn raw(text: impl Into<String>) -> Ident {
    RAW.with_borrow_mut(|raw| {
        raw.push(text.into());
        format_ident!("__dodo_raw_{}__", raw.len() - 1)
    })
}

fn expand_raw(mut source: String) -> String {
    RAW.with_borrow(|raw| {
        for (i, text) in raw.iter().enumerate().rev() {
            let placeholder = format!("__dodo_raw_{i}__");
            if source.contains(&placeholder) {
                source = source.replace(&placeholder, text);
            }
        }
    });
    source
}

pub struct TsFormat;

impl TsFormat {
    pub fn format(source: String) -> String {
        let source = expand_raw(source);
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
