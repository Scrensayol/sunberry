// How someone wants their scripts decompiled. Everyone has their own (see accounts.rs), and
// `sunberry decompile --options` reads the same from a file.

use std::{io::Error, path::Path};

use serde::{Deserialize, Serialize};
use sunberry_core::{Casing, Style};

use super::Core;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    /// name variables after how they're used, when the bytecode doesn't have their names
    pub guess_names: bool,
    pub casing: Case,
    pub underscore_unused: bool,
    pub compound: bool,
    pub interpolation: bool,
    pub methods: bool,
    pub types: bool,
    /// tables and functions too, as `{ [any]: any }` and `(...any) -> ...any`
    pub loose_types: bool,
    /// types for parameters from how they're used
    pub proven_types: bool,
    pub unicode: bool,
    pub single_quotes: bool,
    /// spaces per level, 0 for tabs
    pub indent: u8,
    pub blank_lines: bool,
    pub function_comments: bool,
    /// the line each statement was on in the source
    pub line_comments: bool,
    /// how long a line may get, 0 for the usual
    pub width: u16,
    pub short_tables: bool,
    /// big whole numbers as 0xFFFFFFFF
    pub hex: bool,
    /// a line at the top with the script's name, the result and the time it took
    pub header: bool,
    /// the server's when left out
    pub core: Option<Which>,
    /// show the old core's output when the new one refuses a script
    pub fallback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Case {
    Found,
    Camel,
    Pascal,
    Snake,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Which {
    Old,
    Next,
}

impl Default for Options {
    fn default() -> Options {
        let style = Style::default();
        Options {
            guess_names: style.guess_names,
            casing: Case::Found,
            underscore_unused: style.underscore_unused,
            compound: style.compound,
            interpolation: style.interpolation,
            methods: style.methods,
            types: style.types,
            loose_types: style.loose_types,
            proven_types: style.proven_types,
            unicode: style.unicode,
            single_quotes: style.single_quotes,
            indent: style.indent,
            blank_lines: style.blank_lines,
            function_comments: style.function_comments,
            line_comments: style.line_comments,
            width: style.width,
            short_tables: style.short_tables,
            hex: style.hex,
            header: false,
            core: None,
            fallback: true,
        }
    }
}

impl Options {
    pub fn style(&self) -> Style {
        Style {
            guess_names: self.guess_names,
            casing: match self.casing {
                Case::Found => Casing::AsFound,
                Case::Camel => Casing::Camel,
                Case::Pascal => Casing::Pascal,
                Case::Snake => Casing::Snake,
            },
            underscore_unused: self.underscore_unused,
            compound: self.compound,
            interpolation: self.interpolation,
            methods: self.methods,
            types: self.types,
            loose_types: self.loose_types,
            proven_types: self.proven_types,
            unicode: self.unicode,
            single_quotes: self.single_quotes,
            indent: self.indent.min(8),
            blank_lines: self.blank_lines,
            function_comments: self.function_comments,
            line_comments: self.line_comments,
            width: if self.width == 0 { 0 } else { self.width.clamp(40, 1000) },
            short_tables: self.short_tables,
            hex: self.hex,
        }
    }

    pub fn core(&self) -> Option<Core> {
        self.core.map(|c| match c {
            Which::Old => Core::Old,
            Which::Next => Core::Next,
        })
    }

    pub fn read(path: &Path) -> Result<Options, Error> {
        let failed = |e: String| Error::other(format!("{}: {e}", path.display()));
        let text = std::fs::read_to_string(path).map_err(|e| failed(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| failed(e.to_string()))
    }
}
