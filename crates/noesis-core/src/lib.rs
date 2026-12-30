#![forbid(unsafe_code)]

pub mod course;
pub mod engine;
pub mod frontmatter;
pub mod graph;
pub mod model;
pub mod parser;
pub mod resolver;
pub mod search;
pub mod turkish;

pub use course::CourseCodeResolver;
pub use engine::NoesisEngine;
pub use model::*;
pub use parser::sanitize_mermaid_source;
pub use resolver::{extract_section, parse_link};
pub use search::{build_fts5_match_query, find_highlight_ranges};
pub use turkish::*;
