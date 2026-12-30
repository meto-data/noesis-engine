#![forbid(unsafe_code)]

use crate::*;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

pub(crate) fn build(notes: &mut [ParsedNote]) -> VaultGraph {
    let mut graph = VaultGraph::default();
    let mut tags = BTreeSet::new();
    for n in notes.iter() {
        graph.nodes.push(GraphNode {
            id: n.note_id.clone(),
            slug: n.slug.clone(),
            title: n.title.clone(),
            is_tag: false,
        });
        for tag in &n.tags {
            let key = tr_lower(tag);
            if tags.insert(key.clone()) {
                graph.nodes.push(GraphNode {
                    id: format!("tag:{key}"),
                    slug: format!("tags/{}", slug_tag(tag)),
                    title: tag.clone(),
                    is_tag: true,
                })
            }
            graph.edges.push(GraphEdge {
                source: n.note_id.clone(),
                target: format!("tag:{key}"),
                is_embed: false,
            });
        }
        let mut edges = HashMap::new();
        let mut backlinks = HashSet::new();
        let mut block_plain: HashMap<u32, String> = HashMap::new();
        for link in &n.outgoing_links {
            if !matches!(
                link.status,
                LinkStatus::Resolved | LinkStatus::AmbiguousTieBroken | LinkStatus::HeadingMissing
            ) {
                continue;
            }
            let Some(target) = &link.target_note_id else {
                continue;
            };
            let next = graph.edges.len();
            let index = *edges.entry(target).or_insert(next);
            if index < next {
                graph.edges[index].is_embed |= link.is_embed
            } else {
                graph.edges.push(GraphEdge {
                    source: n.note_id.clone(),
                    target: target.clone(),
                    is_embed: link.is_embed,
                });
            }
            if !backlinks.insert((target, &link.target_heading_slug)) {
                continue;
            }
            let text = block_plain.entry(link.block_index).or_insert_with(|| {
                let mut t = String::new();
                if let Some(b) = n.blocks.get(link.block_index as usize) {
                    b.write_plain(&mut t, &n.outgoing_links)
                }
                t
            });
            let label = link.display_alias.as_ref().unwrap_or(&link.target_path);
            let at = text.find(label).unwrap_or_default();
            let start = text[..at]
                .char_indices()
                .rev()
                .nth(79)
                .map_or(0, |(i, _)| i);
            let end = text[start..]
                .char_indices()
                .nth(200)
                .map_or(text.len(), |(i, _)| start + i);
            let context_snippet = text[start..end].trim().into();
            graph
                .backlinks
                .entry(target.clone())
                .or_default()
                .push(BacklinkRef {
                    source_note_id: n.note_id.clone(),
                    source_title: n.title.clone(),
                    source_slug: n.slug.clone(),
                    target_heading_slug: link.target_heading_slug.clone(),
                    context_snippet,
                });
        }
        graph.diagnostics.extend(
            n.warnings
                .iter()
                .filter(|w| {
                    matches!(
                        w,
                        BuildWarning::BrokenLink { .. }
                            | BuildWarning::HeadingMissing { .. }
                            | BuildWarning::AmbiguousTieBroken { .. }
                    )
                })
                .cloned(),
        )
    }
    for n in notes.iter_mut() {
        if let Some(v) = graph.backlinks.get(&n.note_id) {
            n.backlinks = v.clone()
        }
    }
    graph
}
impl VaultGraph {
    fn view(&self, ids: &HashSet<&str>) -> GraphView {
        GraphView {
            nodes: self
                .nodes
                .iter()
                .filter(|n| ids.contains(n.id.as_str()))
                .cloned()
                .collect(),
            edges: self
                .edges
                .iter()
                .filter(|e| ids.contains(e.source.as_str()) && ids.contains(e.target.as_str()))
                .cloned()
                .collect(),
        }
    }
    pub fn global_graph(&self, include_tags: bool) -> GraphView {
        if include_tags {
            return GraphView {
                nodes: self.nodes.clone(),
                edges: self.edges.clone(),
            };
        }
        GraphView {
            nodes: self.nodes.iter().filter(|n| !n.is_tag).cloned().collect(),
            edges: self
                .edges
                .iter()
                .filter(|e| !e.source.starts_with("tag:") && !e.target.starts_with("tag:"))
                .cloned()
                .collect(),
        }
    }
    pub fn local_graph(&self, slug: &str, depth: u32, include_tags: bool) -> GraphView {
        let Some(node) = self
            .nodes
            .iter()
            .find(|n| n.slug == slug && (include_tags || !n.is_tag))
        else {
            return GraphView::default();
        };
        if depth == 0 {
            return GraphView {
                nodes: vec![node.clone()],
                edges: vec![],
            };
        }
        if depth == 1 {
            let root_id = node.id.as_str();
            let mut ids = HashSet::new();
            ids.insert(root_id);
            for e in &self.edges {
                if !include_tags && (e.source.starts_with("tag:") || e.target.starts_with("tag:")) {
                    continue;
                }
                if e.source == root_id {
                    ids.insert(e.target.as_str());
                } else if e.target == root_id {
                    ids.insert(e.source.as_str());
                }
            }
            return self.view(&ids);
        }
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for e in &self.edges {
            if !include_tags && (e.source.starts_with("tag:") || e.target.starts_with("tag:")) {
                continue;
            }
            adj.entry(&e.source).or_default().push(&e.target);
            adj.entry(&e.target).or_default().push(&e.source)
        }
        let mut queue = VecDeque::from([(node.id.as_str(), 0)]);
        let mut ids = HashSet::from([node.id.as_str()]);
        while let Some((id, d)) = queue.pop_front() {
            if d >= depth {
                continue;
            }
            if let Some(v) = adj.get(id) {
                for &other in v {
                    if ids.insert(other) {
                        queue.push_back((other, d + 1))
                    }
                }
            }
        }
        self.view(&ids)
    }
}
