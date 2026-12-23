use super::{IfccadDocument, IfccadEntity, IfccadEntityKind, PROFILE_URI};
use crate::ifccad::{
    profile::PROFILE_VERSION, IfccadClipFrameMode, IfccadPlotStyleMode, IfccadXrefReferenceType,
    IfccadXrefTarget, IfcxContent,
};
use serde::Serialize;
use serde_json::{json, Map, Value};

// Struct field order is the presentation order in the example and writer output.
#[derive(Serialize)]
pub(super) struct NodeOut {
    pub(super) path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) children: Option<Map<String, Value>>,
    pub(super) attributes: Map<String, Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeaderOut<'a> {
    id: &'a str,
    ifcx_version: &'static str,
    data_version: &'a str,
    author: &'a str,
    timestamp: &'a str,
    #[serde(flatten)]
    content: &'a Map<String, Value>,
}

#[derive(Serialize)]
struct FileOut<'a> {
    header: HeaderOut<'a>,
    imports: Vec<Value>,
    schemas: &'a Map<String, Value>,
    data: Vec<super::content::ComposedNode<'a>>,
}

fn with_bounds(
    mut value: Value,
    bounds: Option<super::IfccadBounds3d>,
    quality: Option<super::IfccadBoundsQuality>,
) -> Value {
    if let Some(bounds) = bounds {
        value["bounds"] = json!(bounds);
        if let Some(quality) = quality {
            value["boundsQuality"] = json!(quality);
        }
    }
    value
}
fn attrs(value: Value) -> Map<String, Value> {
    value.as_object().expect("attribute object").clone()
}

fn entity_node(entity: &IfccadEntity, prefix: &str) -> NodeOut {
    let mut attrs = Map::new();
    if let IfccadEntity::Opaque(e) = entity {
        let mut value = json!({"preservationRecord":format!("{prefix}/preservation/r{}",e.preservation_record_id.0), "visible":e.visible});
        if let Some(id) = e.layer_id {
            value["nativeLayer"] = json!(format!("{prefix}/layer/{id}"));
        }
        if let Some(a) = &e.appearance {
            value["nativeAppearance"] = json!({"appearance":super::wire::entity(&a.appearance,prefix),"linePatternScale":a.line_pattern_scale});
        }
        attrs.insert("ifccad::opaqueEntity".into(), value);
        return NodeOut {
            path: format!("{prefix}/e{}", e.id),
            children: None,
            attributes: attrs,
        };
    }
    let entity = entity.as_native().expect("native branch");
    let mut common = json!({"layer":format!("{prefix}/layer/{}",entity.layer_id)});
    if let Some(appearance) = super::wire::native_entity(&entity.appearance, prefix) {
        common["appearance"] = appearance;
    }
    if !super::defaults::is_one(entity.line_pattern_scale) {
        common["linePatternScale"] = json!(entity.line_pattern_scale);
    }
    attrs.insert("ifccad::entity".into(), common);
    if !entity.visible {
        attrs["ifccad::entity"]["visible"] = json!(false);
    }
    encode_payload(&entity.kind, prefix, &mut attrs);
    NodeOut {
        path: format!("{prefix}/e{}", entity.id),
        children: None,
        attributes: attrs,
    }
}

fn numbered_children(entities: &[IfccadEntity], prefix: &str) -> Map<String, Value> {
    entities
        .iter()
        .enumerate()
        .map(|(i, e)| (i.to_string(), json!(format!("{prefix}/e{}", e.id()))))
        .collect()
}

/// Encode a fresh CAD-profile file. Other IFCX content joins the CAD nodes by
/// path. Original fragment history is not part of the document.
pub(crate) fn encode_bytes(document: &IfccadDocument) -> Result<Vec<u8>, serde_json::Error> {
    encode_with(document, &document.ifcx)
}

/// The drawing by itself, for a writer that places the other content itself.
pub(crate) fn encode_cad_bytes(document: &IfccadDocument) -> Result<Vec<u8>, serde_json::Error> {
    encode_with(document, &IfcxContent::default())
}

fn encode_with(
    document: &IfccadDocument,
    ifcx: &IfcxContent,
) -> Result<Vec<u8>, serde_json::Error> {
    let mut paper_layouts: Vec<_> = document.paper_layouts.iter().collect();
    paper_layouts.sort_by_key(|layout| layout.tab_index);
    let prefix = format!("/cad/d{}", document.drawing_id);
    let mut drawing_children = Map::new();
    drawing_children.insert(
        "model".into(),
        json!(format!("{prefix}/layout/{}", document.model.id)),
    );
    let mut data = Vec::new();
    for source in &document.external_sources {
        let path = format!("{prefix}/externalSource/{}", source.id.0);
        drawing_children.insert(format!("externalSource{}", source.id.0), json!(path));
    }
    for view in &document.ifc_views {
        drawing_children.insert(
            format!("ifcView{}", view.id.0),
            json!(format!("{prefix}/ifcView/{}", view.id.0)),
        );
    }
    for definition in &document.ifc_xref_definitions {
        drawing_children.insert(
            format!("ifcXrefDefinition{}", definition.id.0),
            json!(format!("{prefix}/ifcXrefDefinition/{}", definition.id.0)),
        );
    }
    for layout in &paper_layouts {
        drawing_children.insert(
            format!("paper{}", layout.id),
            json!(format!("{prefix}/layout/{}", layout.id)),
        );
    }
    for layer in &document.layers {
        drawing_children.insert(
            format!("layer{}", layer.id),
            json!(format!("{prefix}/layer/{}", layer.id)),
        );
    }
    for p in &document.line_patterns {
        drawing_children.insert(
            format!("linePattern{}", p.id.0),
            json!(format!("{prefix}/linePattern/{}", p.id.0)),
        );
    }
    for style in &document.text_styles {
        drawing_children.insert(
            format!("textStyle{}", style.id.0),
            json!(format!("{prefix}/textStyle/{}", style.id.0)),
        );
    }
    for style in &document.dimension_styles {
        drawing_children.insert(
            format!("dimensionStyle{}", style.id.0),
            json!(format!("{prefix}/dimensionStyle/{}", style.id.0)),
        );
    }
    for block in &document.blocks {
        drawing_children.insert(
            format!("block{}", block.id),
            json!(format!("{prefix}/block/{}", block.id)),
        );
    }
    for style in &document.multi_leader_styles {
        drawing_children.insert(
            format!("multiLeaderStyle{}", style.id.0),
            json!(format!("{prefix}/multiLeaderStyle/{}", style.id.0)),
        );
    }
    for style in &document.table_styles {
        drawing_children.insert(
            format!("tableStyle{}", style.id.0),
            json!(format!("{prefix}/tableStyle/{}", style.id.0)),
        );
    }
    for resource in &document.table_data_links {
        drawing_children.insert(
            format!("tableDataLink{}", resource.id.0),
            json!(format!("{prefix}/tableDataLink/{}", resource.id.0)),
        );
    }
    for resource in &document.data_tables {
        drawing_children.insert(
            format!("dataTable{}", resource.id.0),
            json!(format!("{prefix}/dataTable/{}", resource.id.0)),
        );
    }
    for ucs in &document.ucs_definitions {
        drawing_children.insert(
            format!("ucs{}", ucs.id.0),
            json!(format!("{prefix}/ucs/{}", ucs.id.0)),
        );
    }
    for window in &document.model_windows {
        drawing_children.insert(
            format!("window{}", window.id.0),
            json!(format!("{prefix}/modelWindow/{}", window.id.0)),
        );
    }
    for view in &document.annotation_views {
        drawing_children.insert(
            format!("annotationView{}", view.id.0),
            json!(format!("{prefix}/annotationView/{}", view.id.0)),
        );
    }
    for scale in &document.annotation_scales {
        drawing_children.insert(
            format!("annotationScale{}", scale.id.0),
            json!(format!("{prefix}/annotationScale/{}", scale.id.0)),
        );
    }
    data.push(NodeOut {
        path: prefix.clone(),
        children: Some(drawing_children),
        attributes: attrs(json!({"ifccad::drawing":{
            "profileVersion":PROFILE_VERSION,"lengthUnit":document.length_unit,"attributeVisibility":document.attribute_visibility,
            "linePatternScale":document.line_pattern_scale,

            "nextEntityId":document.id_counters.next_entity_id,
            "nextLayerId":document.id_counters.next_layer_id,
            "nextLayoutId":document.id_counters.next_layout_id,
            "nextBlockId":document.id_counters.next_block_id,
            "nextLinePatternId":document.id_counters.next_line_pattern_id,
            "nextExternalSourceId":document.id_counters.next_external_source_id,
            "nextIfcViewId":document.id_counters.next_ifc_view_id,
            "nextIfcXrefDefinitionId":document.id_counters.next_ifc_xref_definition_id,
            "nextUcsId":document.id_counters.next_ucs_id,
            "nextModelWindowId":document.id_counters.next_model_window_id,
            "nextAnnotationScaleId":document.id_counters.next_annotation_scale_id,
            "nextMultiLeaderStyleId":document.id_counters.next_multi_leader_style_id,
        }})),
    });
    if document.preservation.is_some() || document.id_counters.next_preservation_record_id != 1 {
        data.last_mut().unwrap().attributes["ifccad::drawing"]["nextPreservationRecordId"] =
            json!(document.id_counters.next_preservation_record_id);
    }
    if document.id_counters.next_annotation_view_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextAnnotationViewId"] =
            json!(document.id_counters.next_annotation_view_id);
    }

    for view in &document.annotation_views {
        data.push(NodeOut {
            path: format!("{prefix}/annotationView/{}", view.id.0),
            children: None,
            attributes: attrs(
                json!({"ifccad::annotationView":super::annotation::view_value(view,&prefix)}),
            ),
        });
    }
    for scale in &document.annotation_scales {
        data.push(NodeOut {
            path: format!("{prefix}/annotationScale/{}", scale.id.0),
            children: None,
            attributes: attrs(
                json!({"ifccad::annotationScale":super::annotation::scale_value(scale)}),
            ),
        });
    }
    if super::defaults::is_one(document.line_pattern_scale) {
        data[0].attributes["ifccad::drawing"]
            .as_object_mut()
            .expect("drawing")
            .remove("linePatternScale");
    }
    if !document.text_styles.is_empty() || document.id_counters.next_text_style_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextTextStyleId"] =
            json!(document.id_counters.next_text_style_id);
    }
    for style in &document.text_styles {
        data.push(NodeOut {
            path: format!("{prefix}/textStyle/{}", style.id.0),
            children: None,
            attributes: attrs(
                json!({"ifccad::textStyle": super::text::encode_style(style, &prefix)}),
            ),
        });
    }
    if !document.dimension_styles.is_empty() || document.id_counters.next_dimension_style_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextDimensionStyleId"] =
            json!(document.id_counters.next_dimension_style_id);
    }
    for style in &document.dimension_styles {
        data.push(NodeOut{path:format!("{prefix}/dimensionStyle/{}",style.id.0),children:None,attributes:attrs(json!({"ifccad::dimensionStyle":super::dimension_style::encode_style(style,&prefix)}))});
    }
    for style in &document.multi_leader_styles {
        data.push(NodeOut {
            path: format!("{prefix}/multiLeaderStyle/{}", style.id.0),
            children: None,
            attributes: attrs(
                json!({"ifccad::multiLeaderStyle":super::leader_graph::style_value(style,&prefix)}),
            ),
        });
    }
    if document.id_counters.next_table_style_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextTableStyleId"] =
            json!(document.id_counters.next_table_style_id);
    }
    for style in &document.table_styles {
        data.push(NodeOut {
            path: format!("{prefix}/tableStyle/{}", style.id.0),
            children: None,
            attributes: attrs(json!({"ifccad::tableStyle": style.settings})),
        });
    }
    if document.id_counters.next_table_data_link_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextTableDataLinkId"] =
            json!(document.id_counters.next_table_data_link_id);
    }
    for resource in &document.table_data_links {
        data.push(NodeOut {
            path: format!("{prefix}/tableDataLink/{}", resource.id.0),
            children: None,
            attributes: attrs(json!({"ifccad::tableDataLink": super::table_sources::encode_settings(&resource.settings, &prefix)})),
        });
    }
    if document.id_counters.next_data_table_id != 1 {
        data[0].attributes["ifccad::drawing"]["nextDataTableId"] =
            json!(document.id_counters.next_data_table_id);
    }
    for resource in &document.data_tables {
        data.push(NodeOut {
            path: format!("{prefix}/dataTable/{}", resource.id.0),
            children: None,
            attributes: attrs(json!({"ifccad::dataTable": resource.settings})),
        });
    }
    if document.plot_style_mode == IfccadPlotStyleMode::Named {
        data[0].attributes["ifccad::drawing"]["plotStyleMode"] = json!("named");
    }
    if document.instance_clip_frame != IfccadClipFrameMode::DisplayOnly {
        data[0].attributes["ifccad::drawing"]["instanceClipFrame"] =
            json!(document.instance_clip_frame);
    }
    if let Some(display) = document.point_display {
        data[0].attributes["ifccad::drawing"]["pointDisplay"] =
            super::presentation::encode_point_display(display);
    }
    if let Some(p) = &document.preservation {
        data[0].children.as_mut().unwrap().insert(
            "preservation".into(),
            json!(format!("{prefix}/preservation")),
        );
        let mut records: Vec<_> = p.records.iter().collect();
        records.sort_by_key(|r| r.id.0);
        data.push(NodeOut {
            path: format!("{prefix}/preservation"),
            children: Some(
                records
                    .iter()
                    .map(|r| {
                        (
                            format!("r{}", r.id.0),
                            json!(format!("{prefix}/preservation/r{}", r.id.0)),
                        )
                    })
                    .collect(),
            ),
            attributes: attrs(
                json!({"ifccad::preservation":{"version":p.version,"sources":p.sources}}),
            ),
        });
        for r in records {
            data.push(NodeOut {path:format!("{prefix}/preservation/r{}",r.id.0),children:None,attributes:attrs(json!({"ifccad::preservationRecord":super::preservation::encode_record(r,&prefix)}))});
        }
    }
    if !document.model_windows.is_empty() {
        data.iter_mut()
            .find(|n| n.path == prefix)
            .unwrap()
            .attributes["ifccad::drawing"]["modelWindows"] = json!(document
            .model_windows
            .iter()
            .map(|v| format!("{prefix}/modelWindow/{}", v.id.0))
            .collect::<Vec<_>>());
    }
    data.iter_mut()
        .find(|n| n.path == prefix)
        .unwrap()
        .attributes
        .extend(attrs(super::workspace::encode_selections(
            document, &prefix,
        )));
    for node in super::workspace::encode_definitions(document, &prefix) {
        data.push(NodeOut {
            path: node["path"].as_str().unwrap().to_owned(),
            children: None,
            attributes: attrs(node["attributes"].clone()),
        });
    }
    data.push(NodeOut {
        path: format!("{prefix}/layout/{}", document.model.id),
        children: Some(numbered_children(&document.model.entities, &prefix)),
        attributes: attrs(
            json!({"ifccad::layout":with_bounds(super::layout::with_output(json!({"kind":"Model","tabIndex":document.model.tab_index}),&document.model.settings),document.model.bounds,document.model.bounds_quality)}),
        ),
    });
    if let Some(source) = document.plot_styles.layout_sources.get(&document.model.id) {
        data.last_mut().unwrap().attributes["ifccad::layout"]["plotStyleSource"] =
            json!(format!("{prefix}/externalSource/{}", source.0));
    }
    for layout in &paper_layouts {
        let mut value = super::layout::with_output(
            json!({"kind":"Paper","name":layout.name,"tabIndex":layout.tab_index}),
            &layout.settings,
        );
        if let Some(source) = document.plot_styles.layout_sources.get(&layout.id) {
            value["plotStyleSource"] = json!(format!("{prefix}/externalSource/{}", source.0));
        }
        data.push(NodeOut {
            path: format!("{prefix}/layout/{}", layout.id),
            children: Some(numbered_children(&layout.entities, &prefix)),
            attributes: {
                let mut a = attrs(json!({"ifccad::layout":with_bounds(value,layout.bounds,layout.bounds_quality)}));
                if let Some(canvas) = &layout.canvas {
                    a.insert(
                        "ifccad::paperCanvas".into(),
                        super::workspace::encode_canvas(canvas, &prefix),
                    );
                }
                a
            },
        });
    }
    for p in &document.line_patterns {
        let mut value = json!({"name":p.name,"pattern":super::line_pattern_values::encode_pattern_elements(&p.pattern,&prefix)});
        if let Some(description) = &p.description {
            value["description"] = json!(description);
        }
        data.push(NodeOut {
            path: format!("{prefix}/linePattern/{}", p.id.0),
            children: None,
            attributes: attrs(json!({"ifccad::linePattern":value})),
        });
    }
    for source in &document.external_sources {
        let path = format!("{prefix}/externalSource/{}", source.id.0);
        data.push(NodeOut {
            path,
            children: None,
            attributes: attrs(
                json!({"ifccad::externalSource":super::external_sources::encode_source(source)}),
            ),
        });
    }
    for view in &document.ifc_views {
        data.push(NodeOut {
            path: format!("{prefix}/ifcView/{}", view.id.0),
            children: None,
            attributes: attrs(
                json!({"ifccad::ifcView":super::ifc_xref::encode_view(view, &prefix)}),
            ),
        });
    }
    for definition in &document.ifc_xref_definitions {
        data.push(NodeOut {
            path: format!("{prefix}/ifcXrefDefinition/{}", definition.id.0),
            children: None,
            attributes: attrs(json!({"ifccad::ifcXrefDefinition":
                super::ifc_xref::encode_definition(definition, &prefix)})),
        });
    }
    for layer in &document.layers {
        let mut value =
            json!({"name":layer.name,"appearance":super::wire::layer(&layer.appearance,&prefix)});
        if let Some(description) = &layer.description {
            value["description"] = json!(description);
        }
        if let Some(style) = document.plot_styles.layer_assignments.get(&layer.id) {
            value["plotStyle"] = json!(style);
        }
        for (field, actual, default) in [
            ("visible", layer.visible, true),
            ("frozen", layer.frozen, false),
            ("locked", layer.locked, false),
            ("plottable", layer.plottable, true),
            ("frozenInNewViewports", layer.frozen_in_new_viewports, false),
        ] {
            if actual != default {
                value[field] = json!(actual);
            }
        }
        data.push(NodeOut {
            path: format!("{prefix}/layer/{}", layer.id),
            children: None,
            attributes: attrs(json!({"ifccad::layer":value})),
        });
    }
    for block in &document.blocks {
        let mut value = json!({"name":block.name,"basePoint":block.base_point,"insertionUnit":block.insertion_unit});
        if !block.description.is_empty() {
            value["description"] = json!(block.description);
        }
        if block.anonymous {
            value["anonymous"] = json!(true);
        }
        if !block.explodable {
            value["explodable"] = json!(false);
        }
        if block.uniform_scaling {
            value["uniformScaling"] = json!(true);
        }
        if block.annotation != Default::default() {
            value["annotation"] = json!(block.annotation);
        }
        data.push(NodeOut {
            path: format!("{prefix}/block/{}",block.id),
            children: Some(numbered_children(&block.entities,&prefix)),
            attributes: attrs(json!({"ifccad::blockDefinition":with_bounds(value,block.bounds,block.bounds_quality)})),
        });
    }
    for entity in document
        .model
        .entities
        .iter()
        .chain(
            paper_layouts
                .iter()
                .flat_map(|layout| layout.entities.iter()),
        )
        .chain(document.blocks.iter().flat_map(|b| b.entities.iter()))
    {
        let mut node = entity_node(entity, &prefix);
        if let Some(style) = document.plot_styles.entity_assignments.get(&entity.id()) {
            node.attributes["ifccad::entity"]["plotStyle"] = json!(style);
        }
        let mut leader_nodes = match entity.as_native().map(|entity| &entity.kind) {
            Some(IfccadEntityKind::Leader(value)) => {
                super::leader_graph::write_leader(value, &node.path, &prefix)
            }
            Some(IfccadEntityKind::MultiLeader(value)) => {
                super::leader_graph::write_multi_leader(value, &node.path, &prefix)
            }
            Some(IfccadEntityKind::Tolerance(value)) => {
                super::leader_graph::write_tolerance(value, &node.path, &prefix)
            }
            _ => Vec::new(),
        };
        if !leader_nodes.is_empty() {
            let root = leader_nodes.remove(0);
            node.children = root.children;
            node.attributes.extend(root.attributes);
            data.extend(leader_nodes);
        }
        if let Some(IfccadEntityKind::Viewport(viewport)) = entity.as_native().map(|e| &e.kind) {
            if let Some(workspace) = &viewport.workspace {
                node.attributes.insert(
                    "ifccad::viewportWorkspace".into(),
                    super::workspace::encode_viewport(workspace, &prefix),
                );
            }
        }
        if let Some(IfccadEntityKind::Dimension(v)) = entity.as_native().map(|e| &e.kind) {
            if let Some(g) = &v.graphics {
                let path = format!("{}/graphics", node.path);
                node.children = Some(Map::from_iter([("graphics".into(), json!(path))]));
                data.extend(super::dimension_graphics::encode(g, &path, &prefix));
            }
        }
        if let Some(IfccadEntityKind::Table(table)) = entity.as_native().map(|e| &e.kind) {
            if let Some(graphics) = &table.graphics {
                let path = format!("{}/graphics", node.path);
                node.children = Some(Map::from_iter([("graphics".into(), json!(path))]));
                data.extend(super::dimension_graphics::encode_with_roles(
                    graphics,
                    &path,
                    &prefix,
                    super::dimension_graphics::TABLE_ROLES,
                ));
            }
        }
        if let Some(IfccadEntityKind::BlockInstance { attributes, .. }) =
            entity.as_native().map(|e| &e.kind)
        {
            node.children = Some(
                attributes
                    .iter()
                    .enumerate()
                    .map(|(i, a)| (i.to_string(), json!(format!("{prefix}/e{}", a.id))))
                    .collect(),
            );
            for a in attributes {
                let fake = IfccadEntity::Native(crate::IfccadNativeEntity {
                    id: a.id,
                    visible: a.visible,
                    layer_id: a.layer_id,
                    appearance: a.appearance.clone(),
                    line_pattern_scale: a.line_pattern_scale,
                    kind: IfccadEntityKind::Text(a.value.text.clone()),
                });
                let mut child = entity_node(&fake, &prefix);
                child.attributes.remove("ifccad::text");
                child.attributes.insert(
                    "ifccad::blockAttribute".into(),
                    super::attributes::encode_value(&a.value, &prefix),
                );
                data.push(child);
            }
        }
        data.push(node);
    }
    super::annotation_policy::encode_document(document, &prefix, &mut data);
    let result = FileOut {
        header: HeaderOut {
            id: &document.header.id,
            ifcx_version: "ifcx_alpha",
            data_version: &document.header.data_version,
            author: &document.header.author,
            timestamp: &document.header.timestamp,
            content: &ifcx.header,
        },
        imports: std::iter::once(json!({"uri":PROFILE_URI}))
            .chain(ifcx.imports.iter().cloned())
            .collect(),
        schemas: &ifcx.schemas,
        data: super::content::compose(data, ifcx),
    };
    serde_json::to_vec_pretty(&result)
}

pub(super) fn encode_payload(
    kind: &IfccadEntityKind,
    prefix: &str,
    attrs: &mut Map<String, Value>,
) {
    super::instance_clip::encode_attrs(kind, attrs);
    match kind {
        IfccadEntityKind::Xref(x) => {
            let mut value = json!({"transform":super::wire::block_transform(&x.transform)});
            match x.target {
                IfccadXrefTarget::Drawing(id) => {
                    value["source"] = json!(format!("{prefix}/externalSource/{}", id.0));
                }
                IfccadXrefTarget::IfcView(id) => {
                    value["ifcDefinition"] = json!(format!("{prefix}/ifcXrefDefinition/{}", id.0));
                }
            }
            if x.reference_type != IfccadXrefReferenceType::Attach {
                value["referenceType"] = json!(x.reference_type);
            }
            attrs.insert("ifccad::xref".into(), value);
        }
        IfccadEntityKind::Image(image) => {
            attrs.insert("ifccad::image".into(), super::image::encode(image, prefix));
        }
        IfccadEntityKind::Table(table) => {
            attrs.insert("ifccad::geom::placement".into(), json!(table.placement));
            attrs.insert("ifccad::table".into(), json!(table.grid));
        }
        // Their root value and owned nodes are emitted together by leader_graph.
        IfccadEntityKind::Leader(_)
        | IfccadEntityKind::MultiLeader(_)
        | IfccadEntityKind::Tolerance(_) => {}
        IfccadEntityKind::Dimension(v) => {
            super::annotation::encode_entity(kind, prefix, attrs);
            attrs.insert("ifccad::geom::placement".into(), json!(v.placement));
            attrs.insert(
                "ifccad::dimension".into(),
                super::dimension::encode(v, prefix),
            );
        }
        IfccadEntityKind::Hatch(h) => {
            attrs.insert("ifccad::geom::placement".into(), json!(h.placement));
            attrs.insert(
                "ifccad::hatch".into(),
                super::hatch::encode_hatch(h, prefix),
            );
            super::annotation_hatch::encode_attrs(h, prefix, attrs);
        }
        IfccadEntityKind::AttributeDefinition(a) => {
            attrs.insert(
                "ifccad::attributeDefinition".into(),
                super::attributes::encode_definition(a, prefix),
            );
            attrs.insert("ifccad::geom::placement".into(), json!(a.text.placement));
        }
        IfccadEntityKind::Text(_) | IfccadEntityKind::MText(_) => {
            super::text::encode_entity(kind, prefix, attrs);
        }
        IfccadEntityKind::Viewport(viewport) => {
            attrs.insert(
                "ifccad::viewport".into(),
                super::viewports::encode_viewport(viewport, prefix),
            );
        }
        IfccadEntityKind::BlockInstance {
            definition_id,
            transform,
            ..
        } => {
            attrs.insert("ifccad::blockInstance".into(), json!({"definition":format!("{prefix}/block/{definition_id}"),"transform":super::wire::block_transform(transform)}));
            super::annotation::encode_entity(kind, prefix, attrs);
        }
        kind => {
            super::geometry::encode_kind(kind, attrs);
        }
    }
}
