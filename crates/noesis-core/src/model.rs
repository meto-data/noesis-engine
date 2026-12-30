#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type NoteId = String;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RawNoteInput {
    pub vault_path: String,
    pub markdown: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CoursePair {
    pub code: String,
    pub course_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Frontmatter {
    pub is_concept: bool,
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub permalink: Option<String>,
    pub draft: bool,
    pub publish: Option<bool>,
    pub ders: Option<String>,
    pub course_codes: Vec<String>,
    pub konu: Option<String>,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub cssclasses: Vec<String>,
    pub etkilesim: bool,
    pub audio: Option<String>,
    pub prerequisites: Vec<String>,
    pub recommended_order: Option<u32>,
    pub extra_json: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ParsedNote {
    pub note_id: NoteId,
    pub vault_path: String,
    pub slug: String,
    pub simple_slug: String,
    pub title: String,
    pub frontmatter: Frontmatter,
    pub headings: Vec<HeadingEntry>,
    pub blocks: Vec<NoteBlock>,
    pub outgoing_links: Vec<NoteLink>,
    pub backlinks: Vec<BacklinkRef>,
    pub tags: Vec<String>,
    pub math_blocks: Vec<String>,
    pub course_codes: Vec<String>,
    pub plain_text: PlainTextIndex,
    pub stats: NoteStats,
    pub warnings: Vec<BuildWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct NoteStats {
    pub word_count: u32,
    pub block_count: u32,
    pub link_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HeadingEntry {
    pub column_index: Option<u32>,
    pub item_index: Option<u32>,
    pub level: u8,
    pub text: String,
    pub slug: String,
    pub legacy_slug: String,
    pub block_index: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub strikethrough: bool,
    pub highlight: bool,
    #[serde(default)]
    pub code: bool,
    #[serde(default)]
    pub math: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ListItem {
    pub content_count: u32,
    pub depth: u8,
    pub ordered_start: Option<u64>,
    pub checked: Option<bool>,
    pub spans: Vec<InlineSpan>,
    pub block_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TableCell {
    pub spans: Vec<InlineSpan>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TableRow {
    pub is_header: bool,
    pub cells: Vec<TableCell>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TableData {
    pub alignments: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Column {
    pub id: Option<String>,
    pub flex_grow: Option<f64>,
    pub items: Vec<CalloutItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct NoteLink {
    pub raw_inner: String,
    pub is_embed: bool,
    pub target_path: String,
    pub fragment: LinkFragment,
    pub display_alias: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub block_index: u32,
    pub status: LinkStatus,
    pub target_note_id: Option<NoteId>,
    pub target_slug: Option<String>,
    pub target_heading_slug: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SectionSlice {
    pub note_id: NoteId,
    pub slug: String,
    pub title: String,
    pub heading_slug: Option<String>,
    pub block_id: Option<String>,
    pub start_block_index: u32,
    pub end_block_index: u32,
    pub blocks: Vec<NoteBlock>,
    pub plain_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BacklinkRef {
    pub source_note_id: NoteId,
    pub source_title: String,
    pub source_slug: String,
    pub target_heading_slug: Option<String>,
    pub context_snippet: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GraphNode {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub is_tag: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub is_embed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GraphView {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VaultGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub backlinks: BTreeMap<String, Vec<BacklinkRef>>,
    pub diagnostics: Vec<BuildWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VaultBuildOutput {
    pub parsed_count: u32,
    pub draft_count: u32,
    pub notes: Vec<ParsedNote>,
    pub graph: VaultGraph,
    pub warnings: Vec<BuildWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PlainTextIndex {
    pub title_tr: String,
    pub title_ascii: String,
    pub body_tr: String,
    pub body_ascii: String,
    pub raw_plain: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Fts5Query {
    pub tr_match: String,
    pub ascii_match: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HighlightRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchHit {
    pub note_id: String,
    pub slug: String,
    pub title: String,
    pub score: u32,
    pub title_ranges: Vec<HighlightRange>,
    pub body_ranges: Vec<HighlightRange>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VaultConfig {
    pub strip_link_prefixes: Vec<String>,
    pub course_aliases: BTreeMap<String, String>,
    pub runtime_courses: Vec<CoursePair>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BuildWarning {
    FrontmatterParseError {
        source_path: String,
        message: String,
    },
    InvalidFrontmatterDate {
        source_path: String,
        raw: String,
    },
    AmbiguousTieBroken {
        source_path: String,
        raw_link: String,
        chosen_path: String,
        alternatives: Vec<String>,
    },
    BrokenLink {
        source_path: String,
        raw_link: String,
    },
    HeadingMissing {
        source_path: String,
        raw_link: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum LinkFragment {
    #[default]
    None,
    PdfFragment(String),
    CssFragment(String),
    BlockId(String),
    HeadingPath(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum LinkStatus {
    Resolved,
    MediaResolved,
    AmbiguousTieBroken,
    HeadingMissing,
    #[default]
    Broken,
    Forbidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum CalloutFold {
    #[default]
    None,
    Expanded,
    Collapsed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InlineSpan {
    Text {
        text: String,
        style: InlineStyle,
    },
    Code {
        text: String,
        style: InlineStyle,
    },
    InlineMath {
        tex: String,
        style: InlineStyle,
    },
    Wikilink {
        link_index: u32,
        label: String,
        style: InlineStyle,
    },
    ExternalLink {
        url: String,
        label: String,
        style: InlineStyle,
        is_image: bool,
    },
    Tag {
        tag: String,
        style: InlineStyle,
    },
    FootnoteRef {
        label: String,
    },
    LineBreak {
        hard: bool,
    },
    RawInlineHtml {
        html: String,
    },
}

macro_rules! blocks {
 ($($variant:ident { $($field:ident:$ty:ty),* }),*) => {
 #[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
 pub enum NoteBlock {
 $($variant { $($field:$ty,)* block_id:Option<String> },)*
 List{items:Vec<ListItem>,content:Vec<CalloutItem>,block_id:Option<String>},
 BlockQuote{depth:u8,items:Vec<CalloutItem>,block_id:Option<String>},
 Callout{callout_type:String,metadata:String,title:Vec<InlineSpan>,fold:CalloutFold,depth:u8,items:Vec<CalloutItem>,block_id:Option<String>},
 Columns{columns:Vec<Column>,block_id:Option<String>},
 }
 #[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
 pub enum CalloutItem {
 $($variant { $($field:$ty,)* block_id:Option<String> },)*
 List{items:Vec<ListItem>,content_count:u32,block_id:Option<String>},
 BlockQuote{depth:u8,item_count:u32,block_id:Option<String>},
 Callout{callout_type:String,metadata:String,title:Vec<InlineSpan>,fold:CalloutFold,depth:u8,item_count:u32,block_id:Option<String>},
 Column{id:Option<String>,flex_grow:Option<f64>,item_count:u32,block_id:Option<String>},
 }
 impl NoteBlock {
 pub(crate) fn id_mut(&mut self)->&mut Option<String>{
 match self {$(Self::$variant{block_id,..}|)* Self::List{block_id,..}|Self::BlockQuote{block_id,..}|Self::Callout{block_id,..}|Self::Columns{block_id,..}=>block_id}
 }
 pub fn block_id(&self)->Option<&str>{
 match self {$(Self::$variant{block_id,..}|)* Self::List{block_id,..}|Self::BlockQuote{block_id,..}|Self::Callout{block_id,..}|Self::Columns{block_id,..}=>block_id.as_deref()}
 }
 pub(crate) fn flatten(self,out:&mut Vec<CalloutItem>){
 match self {
 $(Self::$variant{$($field,)*block_id}=>out.push(CalloutItem::$variant{$($field,)*block_id}),)*
 Self::List{items,content,block_id}=>{
 out.push(CalloutItem::List{items,content_count:content.len() as u32,block_id});
 out.extend(content);
 }
 Self::BlockQuote{depth,items,block_id}=>{out.push(CalloutItem::BlockQuote{depth,item_count:items.len() as u32,block_id});out.extend(items)}
 Self::Callout{callout_type,metadata,title,fold,depth,items,block_id}=>{out.push(CalloutItem::Callout{callout_type,metadata,title,fold,depth,item_count:items.len() as u32,block_id});out.extend(items)}
 Self::Columns{columns,block_id}=>for c in columns {out.push(CalloutItem::Column{id:c.id,flex_grow:c.flex_grow,item_count:c.items.len() as u32,block_id:block_id.clone()});out.extend(c.items)}
 }
 }
 }
 impl CalloutItem {
 pub fn block_id(&self)->Option<&str>{
 match self {$(Self::$variant{block_id,..}|)* Self::List{block_id,..}|Self::BlockQuote{block_id,..}|Self::Callout{block_id,..}|Self::Column{block_id,..}=>block_id.as_deref()}
 }
 }
 }
}

blocks! {
 Heading{level:u8,spans:Vec<InlineSpan>},
 Paragraph{spans:Vec<InlineSpan>},

 CodeBlock{language:String,raw:String},
 MathBlock{tex:String},
 MermaidBlock{diagram_type:String,raw:String},
 Table{table:TableData},
 Image{link_index:u32},
 Video{link_index:u32},
 Audio{link_index:u32},
 Embed{link_index:u32},
 FootnoteDef{label:String,spans:Vec<InlineSpan>},
 ThematicBreak{},
 RawHtml{html:String},
 CustomBlock{kind:String,raw:String}
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EmbedDecision {
    Expand,
    CycleDetected { chain_note_ids: Vec<String> },
    DepthExceeded { max_depth: u32 },
    BudgetExceeded { max_expansions: u32 },
}

impl Frontmatter {
    pub fn published(&self) -> bool {
        !self.draft && self.publish != Some(false)
    }
}
