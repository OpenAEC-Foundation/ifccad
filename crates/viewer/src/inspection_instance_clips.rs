//! Inspect authored instance values without resolving external files.
use ifccad::{IfccadDocument, IfccadEntity, IfccadEntityKind};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(crate) fn authored(d: &IfccadDocument, graph: &Value) -> Value {
    let nodes: BTreeMap<_, _> = graph["data"]
        .as_array()
        .expect("validated graph")
        .iter()
        .filter_map(|node| node["path"].as_str().map(|path| (path, node)))
        .collect();
    let root = format!("/cad/d{}", d.drawing_id);
    let scopes = std::iter::once((
        "model",
        format!("{root}/layout/{}", d.model.id),
        d.model.entities.as_slice(),
    ))
    .chain(d.paper_layouts.iter().map(|p| {
        (
            "paper",
            format!("{root}/layout/{}", p.id),
            p.entities.as_slice(),
        )
    }))
    .chain(d.blocks.iter().map(|b| {
        (
            "block",
            format!("{root}/block/{}", b.id),
            b.entities.as_slice(),
        )
    }));
    let mut rows = Vec::new();
    for (owner_kind, owner_path, entities) in scopes {
        for entity in entities.iter().filter_map(IfccadEntity::as_native) {
            let kind = match &entity.kind {
                IfccadEntityKind::Xref(x) if x.clip.is_some() => "xref",
                IfccadEntityKind::BlockInstance { clip: Some(_), .. } => "blockInstance",
                _ => continue,
            };
            let path = format!("{root}/e{}", entity.id);
            let value = &nodes[path.as_str()]["attributes"]["ifccad::instanceClip"];
            rows.push(json!({"entityId":entity.id.to_string(),"entityPath":path,"ownerPath":owner_path,"ownerKind":owner_kind,"kind":kind,"clip":value}));
        }
    }
    json!({"frameMode":d.instance_clip_frame,"instances":rows})
}
