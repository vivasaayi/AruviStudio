use super::*;

#[test]
fn definitions_include_first_class_tools_after_legacy_tools() {
    let definitions = definitions();
    let legacy_index = definitions
        .iter()
        .position(|tool| tool.name == "aruvi_catalog")
        .expect("legacy aruvi_catalog tool");
    let first_class_index = definitions
        .iter()
        .position(|tool| tool.name == "catalog.products.get_tree")
        .expect("catalog.products.get_tree");
    let first_class_tool = &definitions[first_class_index];

    assert!(legacy_index < first_class_index);
    assert_eq!(first_class_tool.title.as_deref(), Some("Get Product Tree"));
    assert_eq!(
        first_class_tool
            .input_schema
            .get("additionalProperties")
            .and_then(Value::as_bool),
        Some(false)
    );
}

#[test]
fn discovery_exposes_node_kind_constraints_in_catalog_tool_schemas() {
    let definitions = definitions();
    let product_area_create_tool = definitions
        .iter()
        .find(|tool| tool.name == "catalog.product_areas.create")
        .expect("catalog.product_areas.create");
    let capability_create_tool = definitions
        .iter()
        .find(|tool| tool.name == "catalog.capabilities.create")
        .expect("catalog.capabilities.create");

    let root_kind_enum = product_area_create_tool
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|properties| properties.get("nodeKind"))
        .and_then(Value::as_object)
        .and_then(|node_kind| node_kind.get("enum"))
        .and_then(Value::as_array)
        .expect("product area nodeKind enum");

    assert_eq!(root_kind_enum, &vec![json!("product_area")]);
    assert!(product_area_create_tool
        .description
        .contains("aruvi://catalog/node-kind-constraints"));
    assert!(capability_create_tool
        .description
        .contains("Feature is the product-management leaf"));
    let conversion = definitions
        .iter()
        .find(|tool| tool.name == "catalog.capabilities.convert_kind")
        .unwrap();
    assert!(conversion
        .description
        .contains("cannot switch kinds in place"));
    assert!(conversion
        .description
        .contains("aruvi://catalog/node-kind-constraints"));
    let legacy = definitions
        .iter()
        .find(|tool| tool.name == "aruvi_catalog")
        .unwrap();
    assert!(legacy.description.contains("cannot change kind in place"));
}

#[test]
fn discovery_exposes_catalog_reference_tools() {
    let definitions = definitions();
    let reference_create_tool = definitions
        .iter()
        .find(|tool| tool.name == "catalog.references.create")
        .expect("catalog.references.create");

    let scope_type_enum = reference_create_tool
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|properties| properties.get("scopeType"))
        .and_then(Value::as_object)
        .and_then(|scope_type| scope_type.get("enum"))
        .and_then(Value::as_array)
        .expect("reference scopeType enum");

    assert!(scope_type_enum.contains(&json!("product_area")));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.references.list"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.references.delete"));
}

#[test]
fn discovery_exposes_catalog_read_parity_tools() {
    let definitions = definitions();
    for (name, argument) in [
        ("catalog.capabilities.get", "id"),
        ("catalog.capabilities.list_for_product", "productId"),
        ("catalog.products.summarize_tree", "productId"),
    ] {
        let tool = definitions
            .iter()
            .find(|tool| tool.name == name)
            .expect(name);
        assert!(tool.input_schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!(argument)));
    }
}

#[test]
fn discovery_exposes_scope_and_attachment_read_tools() {
    let definitions = definitions();
    let scope = definitions
        .iter()
        .find(|tool| tool.name == "work_items.summarize_by_scope")
        .unwrap();
    assert!(scope.input_schema["properties"]["productId"].is_object());
    assert!(!scope.input_schema["required"]
        .as_array()
        .is_some_and(|required| required.contains(&json!("productId"))));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "repositories.attachments.list_all"));
}

#[test]
fn discovery_requires_workspace_root_for_reviewed_patch_tools() {
    let definitions = definitions();
    for name in [
        "repositories.files.preview_patch",
        "repositories.files.apply_reviewed_patch",
    ] {
        let tool = definitions.iter().find(|tool| tool.name == name).unwrap();
        assert!(tool.input_schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("expectedRoot")));
    }
    let digest = definitions
        .iter()
        .find(|tool| tool.name == "repositories.files.get_sha256")
        .unwrap();
    assert!(digest.input_schema["properties"]["expectedRoot"].is_object());
    assert!(!digest.input_schema["required"]
        .as_array()
        .unwrap()
        .contains(&json!("expectedRoot")));
}

#[test]
fn discovery_exposes_bulk_import_tools() {
    let definitions = definitions();
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.bulk_import.schema"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.bulk_import.submit"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.bulk_import.get_status"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "catalog.bulk_import.list_jobs"));
}

#[test]
fn discovery_exposes_agent_work_coordination_tools() {
    let definitions = definitions();
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "aruvi_agent_work"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.items.claim_next"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.items.heartbeat"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.items.requeue_expired"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.dependencies.upsert"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.evidence.append"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.commits.link"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.materialize_catalog"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.link_catalog_work_items"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.runs.summary"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.runs.health"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.context.get_feature"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "agent_work.context.export_feature"));
    assert!(definitions
        .iter()
        .any(|tool| tool.name == "repositories.git.status"));
}

#[test]
fn discovery_exposes_work_item_pagination_metadata_option() {
    let definitions = definitions();
    let list_tool = definitions
        .iter()
        .find(|tool| tool.name == "work_items.list")
        .expect("work_items.list tool");

    assert!(list_tool.description.contains("includePagination=true"));
    assert!(list_tool.description.contains("topLevelOnly=true"));
    let properties = list_tool
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .expect("properties object");
    assert!(properties.contains_key("includePagination"));
    assert_eq!(properties["topLevelOnly"]["type"], "boolean");
}

#[test]
fn workspace_creation_discloses_optional_conflict_snapshot() {
    let tools = definitions();
    let tool = tools
        .iter()
        .find(|tool| tool.name == "repositories.workspaces.create_for_scope")
        .unwrap();
    let expected = &tool.input_schema["properties"]["expected"];
    for field in [
        "product_id",
        "product_area_id",
        "resolved_repository_id",
        "repo_override_id",
        "active_repo_id",
        "branch_name",
    ] {
        assert!(expected["required"]
            .as_array()
            .unwrap()
            .contains(&json!(field)));
        assert_eq!(
            expected["properties"][field]["type"],
            json!(["string", "null"])
        );
    }
    assert_eq!(expected["additionalProperties"], false);
}

#[test]
fn discovery_exposes_guarded_adjacent_hierarchy_move() {
    let definitions = definitions();
    let tool = definitions
        .iter()
        .find(|tool| tool.name == "catalog.hierarchy.move_adjacent")
        .expect("catalog.hierarchy.move_adjacent");
    let required = tool.input_schema["required"].as_array().unwrap();
    for name in ["productId", "itemId", "neighborId", "direction"] {
        assert!(required.iter().any(|value| value == name), "missing {name}");
    }
    assert_eq!(
        tool.input_schema["properties"]["direction"]["enum"],
        json!(["up", "down"])
    );
}
