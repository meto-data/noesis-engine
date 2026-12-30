#![forbid(unsafe_code)]

use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct NoesisEngine;

impl NoesisEngine {
    pub fn parse_note_standalone(input: RawNoteInput, config: &VaultConfig) -> ParsedNote {
        let mut note = parser::parse(input, config);
        resolver::resolve(std::slice::from_mut(&mut note), vec![]);
        note.course_codes = CourseCodeResolver::new(config).resolve(&note);
        search::index(&mut note);
        note
    }
    pub fn build_vault(
        inputs: Vec<RawNoteInput>,
        media_paths: Vec<String>,
        config: &VaultConfig,
    ) -> VaultBuildOutput {
        let courses = CourseCodeResolver::new(config);
        #[cfg(feature = "parallel")]
        let mut notes: Vec<_> = {
            use rayon::prelude::*;
            inputs
                .into_par_iter()
                .map(|i| parser::parse(i, config))
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let mut notes: Vec<_> = inputs
            .into_iter()
            .map(|i| parser::parse(i, config))
            .collect();
        notes.sort_by(|a, b| a.vault_path.cmp(&b.vault_path));
        resolver::resolve(&mut notes, media_paths);
        let parsed_count = notes.len() as u32;
        notes.retain(|n| n.frontmatter.published());
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            notes.par_iter_mut().for_each(|n| {
                n.course_codes = courses.resolve(n);
                search::index(n);
            });
        }
        #[cfg(not(feature = "parallel"))]
        {
            for n in &mut notes {
                n.course_codes = courses.resolve(n);
                search::index(n);
            }
        }
        let mut warnings = vec![];
        for n in &notes {
            warnings.extend(n.warnings.iter().cloned());
        }
        let graph = graph::build(&mut notes);
        VaultBuildOutput {
            parsed_count,
            draft_count: parsed_count - notes.len() as u32,
            notes,
            graph,
            warnings,
        }
    }
    pub fn slice_section(note: &ParsedNote, fragment: &LinkFragment) -> Option<SectionSlice> {
        extract_section(note, fragment)
    }
    pub fn search(vault: &VaultBuildOutput, query: &str, limit: u32) -> Vec<SearchHit> {
        search::search(vault, query, limit)
    }
}
