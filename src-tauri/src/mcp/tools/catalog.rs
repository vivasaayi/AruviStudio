use crate::error::AppError;
use crate::persistence::{product_repo, settings_repo, strategy_repo};
use crate::services::product_service::{self, HIDE_EXAMPLE_PRODUCTS_KEY};
use crate::state::AppState;
use serde_json::Value;

use super::action_args::ToolAction;
use super::catalog_bulk_import;
use super::{action_ok, action_result};

pub(super) async fn handle(state: &AppState, payload: Value) -> Result<Value, AppError> {
    let tool_action = ToolAction::parse(payload)?;
    let args = tool_action.args();

    match tool_action.action.as_str() {
        "list_strategy_nodes" => action_result(
            "list_strategy_nodes",
            strategy_repo::list_strategy_nodes(&state.db).await?,
        ),
        "create_strategy_node" => {
            let id = uuid::Uuid::new_v4().to_string();
            let parent = args.optional_string(&["parent_node_id", "parentNodeId"])?;
            let kind = args.required_string(&["node_kind", "nodeKind"], "node_kind")?;
            let name = args.required_string(&["name"], "name")?;
            let description = args.string_or_default(&["description"], "")?;
            let owner = args.string_or_default(&["owner_label", "ownerLabel"], "")?;
            action_result(
                "create_strategy_node",
                strategy_repo::create_strategy_node(
                    &state.db,
                    &id,
                    parent.as_deref(),
                    &kind,
                    &name,
                    &description,
                    &owner,
                )
                .await?,
            )
        }
        "update_strategy_node" => {
            let id = args.required_string(&["id"], "id")?;
            let parent = args.optional_string(&["parent_node_id", "parentNodeId"])?;
            let clear = args.bool_or_default(&["clear_parent", "clearParent"], false)?;
            if clear && parent.is_some() {
                return Err(AppError::Validation(
                    "Cannot set and clear the parent together".into(),
                ));
            }
            let next_parent = if clear {
                Some(None)
            } else {
                parent.as_deref().map(Some)
            };
            let kind = args.optional_string(&["node_kind", "nodeKind"])?;
            let name = args.optional_string(&["name"])?;
            let description = args.optional_string(&["description"])?;
            let owner = args.optional_string(&["owner_label", "ownerLabel"])?;
            let expected: Option<crate::domain::strategy::StrategyNode> =
                args.optional_deserialize(&["expected"], "expected")?;
            action_result(
                "update_strategy_node",
                strategy_repo::update_strategy_node_guarded(
                    &state.db,
                    &id,
                    strategy_repo::StrategyNodePatch {
                        parent_node_id: next_parent,
                        node_kind: kind.as_deref(),
                        name: name.as_deref(),
                        description: description.as_deref(),
                        owner_label: owner.as_deref(),
                    },
                    expected.as_ref(),
                )
                .await?,
            )
        }
        "delete_strategy_node" => {
            let id = args.required_string(&["id"], "id")?;
            let nodes: Option<Vec<crate::domain::strategy::StrategyNode>> =
                args.optional_deserialize(&["expected_nodes"], "expected_nodes")?;
            let links: Option<Vec<crate::domain::strategy::ProductStrategyLink>> =
                args.optional_deserialize(&["expected_links"], "expected_links")?;
            match (nodes, links) {
                (Some(nodes), Some(links)) => {
                    strategy_repo::delete_strategy_node_guarded(&state.db, &id, &nodes, &links)
                        .await?
                }
                (None, None) => strategy_repo::delete_strategy_node(&state.db, &id).await?,
                _ => {
                    return Err(AppError::Validation(
                        "Both expected nodes and links are required".into(),
                    ))
                }
            }
            Ok(action_ok("delete_strategy_node"))
        }
        "list_product_strategy_links" => action_result(
            "list_product_strategy_links",
            strategy_repo::list_product_strategy_links(&state.db).await?,
        ),
        "link_product_to_strategy" => {
            let id = uuid::Uuid::new_v4().to_string();
            let product = args.required_string(&["product_id", "productId"], "product_id")?;
            let node =
                args.required_string(&["strategy_node_id", "strategyNodeId"], "strategy_node_id")?;
            let primary = args.bool_or_default(&["is_primary", "isPrimary"], false)?;
            let expected: Option<Vec<crate::domain::strategy::ProductStrategyLink>> =
                args.optional_deserialize(&["expected_links"], "expected_links")?;
            action_result(
                "link_product_to_strategy",
                strategy_repo::link_product_to_strategy_guarded(
                    &state.db,
                    &id,
                    &product,
                    &node,
                    primary,
                    expected.as_deref(),
                )
                .await?,
            )
        }
        "unlink_product_from_strategy" => {
            let product = args.required_string(&["product_id", "productId"], "product_id")?;
            let node =
                args.required_string(&["strategy_node_id", "strategyNodeId"], "strategy_node_id")?;
            let expected: Option<Vec<crate::domain::strategy::ProductStrategyLink>> =
                args.optional_deserialize(&["expected_links"], "expected_links")?;
            strategy_repo::unlink_product_from_strategy_guarded(
                &state.db,
                &product,
                &node,
                expected.as_deref(),
            )
            .await?;
            Ok(action_ok("unlink_product_from_strategy"))
        }
        "list_product_dependencies" => action_result(
            "list_product_dependencies",
            strategy_repo::list_product_dependencies(&state.db).await?,
        ),
        "create_product_dependency" => {
            let id = uuid::Uuid::new_v4().to_string();
            let product = args.required_string(&["product_id", "productId"], "product_id")?;
            let target = args.required_string(
                &["depends_on_product_id", "dependsOnProductId"],
                "depends_on_product_id",
            )?;
            let capability = args.optional_string(&["capability_id", "capabilityId"])?;
            let target_capability =
                args.optional_string(&["depends_on_capability_id", "dependsOnCapabilityId"])?;
            let kind =
                args.string_or_default(&["dependency_kind", "dependencyKind"], "platform")?;
            let description = args.string_or_default(&["description"], "")?;
            let status = args.string_or_default(&["status"], "active")?;
            action_result(
                "create_product_dependency",
                strategy_repo::create_product_dependency(
                    &state.db,
                    strategy_repo::CreateProductDependencyInput {
                        id: &id,
                        product_id: &product,
                        capability_id: capability.as_deref(),
                        depends_on_product_id: &target,
                        depends_on_capability_id: target_capability.as_deref(),
                        dependency_kind: &kind,
                        description: &description,
                        status: &status,
                    },
                )
                .await?,
            )
        }
        "delete_product_dependency" => {
            strategy_repo::delete_product_dependency(
                &state.db,
                &args.required_string(&["id"], "id")?,
            )
            .await?;
            Ok(action_ok("delete_product_dependency"))
        }
        "create_product" => {
            let name = args.required_string(&["name"], "name")?;
            let description = args.string_or_default(&["description"], "")?;
            let vision = args.string_or_default(&["vision"], "")?;
            let goals = args.optional_string_list(&["goals"])?.unwrap_or_default();
            let tags = args.optional_string_list(&["tags"])?.unwrap_or_default();
            let lifecycle = args.optional_string(&["lifecycle"])?;
            let health = args.optional_string(&["health"])?;
            let owner_label = args.optional_string(&["ownerLabel", "owner_label"])?;
            let investment_status =
                args.optional_string(&["investmentStatus", "investment_status"])?;
            let roadmap = args.optional_string(&["roadmap"])?;
            let evidence = args.optional_string(&["evidence"])?;
            let id = uuid::Uuid::new_v4().to_string();
            let goals = serde_json::to_string(&goals)?;
            let tags = serde_json::to_string(&tags)?;
            let product = product_repo::create_product(
                &state.db,
                product_repo::CreateProductInput {
                    id: &id,
                    name: &name,
                    description: &description,
                    vision: &vision,
                    goals: &goals,
                    tags: &tags,
                    lifecycle: lifecycle.as_deref(),
                    health: health.as_deref(),
                    owner_label: owner_label.as_deref(),
                    investment_status: investment_status.as_deref(),
                    roadmap: roadmap.as_deref(),
                    evidence: evidence.as_deref(),
                },
            )
            .await?;
            action_result("create_product", product)
        }
        "get_product" => {
            let id = args.required_string(&["id"], "id")?;
            action_result(
                "get_product",
                product_repo::get_product(&state.db, &id).await?,
            )
        }
        "list_products" => {
            let hide_examples =
                settings_repo::get_bool_setting(&state.db, HIDE_EXAMPLE_PRODUCTS_KEY, true).await?;
            let mut products = product_repo::list_products(&state.db).await?;
            if hide_examples {
                products.retain(|product| !product.is_example_product());
            }
            action_result("list_products", products)
        }
        "seed_example_products" => {
            product_service::initialize_example_catalog(&state.db).await?;
            Ok(action_ok("seed_example_products"))
        }
        "update_product" => {
            let id = args.required_string(&["id"], "id")?;
            let goals = args.optional_json_array_string(&["goals"])?;
            let tags = args.optional_json_array_string(&["tags"])?;
            let name = args.optional_string(&["name"])?;
            let description = args.optional_string(&["description"])?;
            let vision = args.optional_string(&["vision"])?;
            let lifecycle = args.optional_string(&["lifecycle"])?;
            let health = args.optional_string(&["health"])?;
            let owner_label = args.optional_string(&["ownerLabel", "owner_label"])?;
            let investment_status =
                args.optional_string(&["investmentStatus", "investment_status"])?;
            let roadmap = args.optional_string(&["roadmap"])?;
            let evidence = args.optional_string(&["evidence"])?;
            let product = product_repo::update_product(
                &state.db,
                product_repo::UpdateProductPatch {
                    id: &id,
                    name: name.as_deref(),
                    description: description.as_deref(),
                    vision: vision.as_deref(),
                    goals: goals.as_deref(),
                    tags: tags.as_deref(),
                    lifecycle: lifecycle.as_deref(),
                    health: health.as_deref(),
                    owner_label: owner_label.as_deref(),
                    investment_status: investment_status.as_deref(),
                    roadmap: roadmap.as_deref(),
                    evidence: evidence.as_deref(),
                },
            )
            .await?;
            action_result("update_product", product)
        }
        "archive_product" => {
            let id = args.required_string(&["id"], "id")?;
            action_result(
                "archive_product",
                product_repo::archive_product(&state.db, &id).await?,
            )
        }
        "reset_product_plan" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let delete_delivery =
                args.bool_or_default(&["delete_delivery", "deleteDelivery"], false)?;
            let expected_name = args.optional_string(&["expected_name", "expectedName"])?;
            action_result(
                "reset_product_plan",
                product_repo::reset_product_plan_checked(
                    &state.db,
                    &product_id,
                    delete_delivery,
                    expected_name.as_deref(),
                )
                .await?,
            )
        }
        action @ "create_product_area" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let name = args.required_string(&["name"], "name")?;
            let id = uuid::Uuid::new_v4().to_string();
            let description = args.string_or_default(&["description"], "")?;
            let purpose = args.string_or_default(&["purpose"], "")?;
            let node_kind = args.optional_string(&["node_kind", "nodeKind"])?;
            let explanation = args.string_or_default(&["explanation"], "")?;
            let examples = args.string_or_default(&["examples"], "")?;
            let implementation_notes =
                args.string_or_default(&["implementation_notes", "implementationNotes"], "")?;
            let test_guidance = args.string_or_default(&["test_guidance", "testGuidance"], "")?;
            let product_area = product_repo::create_product_area(
                &state.db,
                product_repo::CreateProductAreaInput {
                    id: &id,
                    product_id: &product_id,
                    name: &name,
                    description: &description,
                    purpose: &purpose,
                    node_kind: node_kind.as_deref(),
                    explanation: &explanation,
                    examples: &examples,
                    implementation_notes: &implementation_notes,
                    test_guidance: &test_guidance,
                },
            )
            .await?;
            action_result(action, product_area)
        }
        action @ "list_product_areas" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            action_result(
                action,
                product_repo::list_product_areas(&state.db, &product_id).await?,
            )
        }
        action @ "update_product_area" => {
            let id = args.required_string(&["id"], "id")?;
            let name = args.optional_string(&["name"])?;
            let description = args.optional_string(&["description"])?;
            let purpose = args.optional_string(&["purpose"])?;
            let node_kind = args.optional_string(&["node_kind", "nodeKind"])?;
            let explanation = args.optional_string(&["explanation"])?;
            let examples = args.optional_string(&["examples"])?;
            let implementation_notes =
                args.optional_string(&["implementation_notes", "implementationNotes"])?;
            let test_guidance = args.optional_string(&["test_guidance", "testGuidance"])?;
            let product_area = product_repo::update_product_area(
                &state.db,
                product_repo::UpdateProductAreaPatch {
                    id: &id,
                    name: name.as_deref(),
                    description: description.as_deref(),
                    purpose: purpose.as_deref(),
                    node_kind: node_kind.as_deref(),
                    explanation: explanation.as_deref(),
                    examples: examples.as_deref(),
                    implementation_notes: implementation_notes.as_deref(),
                    test_guidance: test_guidance.as_deref(),
                },
            )
            .await?;
            action_result(action, product_area)
        }
        action @ "delete_product_area" => {
            let id = args.required_string(&["id"], "id")?;
            product_repo::delete_product_area(&state.db, &id).await?;
            Ok(action_ok(action))
        }
        "move_hierarchy_adjacent" => {
            use crate::persistence::product_tree_repo::{
                move_hierarchy_adjacent_checked, AdjacentHierarchyMove,
            };
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let area_id = args.optional_string(&["area_id", "areaId"])?;
            let parent_id = args.optional_string(&["parent_id", "parentId"])?;
            let item_id = args.required_string(&["item_id", "itemId"], "item_id")?;
            let neighbor_id =
                args.required_string(&["neighbor_id", "neighborId"], "neighbor_id")?;
            let direction = args.required_string(&["direction"], "direction")?;
            if !move_hierarchy_adjacent_checked(
                &state.db,
                AdjacentHierarchyMove {
                    product_id: &product_id,
                    area_id: area_id.as_deref(),
                    parent_id: parent_id.as_deref(),
                    item_id: &item_id,
                    neighbor_id: &neighbor_id,
                    direction: &direction,
                },
            )
            .await?
            {
                return Err(AppError::Validation(
                    "Hierarchy changed or belongs to another product. Refresh before reordering."
                        .into(),
                ));
            }
            Ok(action_ok("move_hierarchy_adjacent"))
        }
        "reorder_hierarchy_checked" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let area_id = args.optional_string(&["area_id", "areaId"])?;
            let parent_id = args.optional_string(&["parent_id", "parentId"])?;
            let expected =
                args.required_string_list(&["expected_order", "expectedOrder"], "expected_order")?;
            let ordered =
                args.required_string_list(&["ordered_ids", "orderedIds"], "ordered_ids")?;
            if !crate::persistence::product_tree_repo::reorder_hierarchy_checked(
                &state.db,
                &product_id,
                area_id.as_deref(),
                parent_id.as_deref(),
                &expected,
                &ordered,
            )
            .await?
            {
                return Err(AppError::Validation(
                    "Hierarchy changed or belongs to another product. Refresh before reordering."
                        .into(),
                ));
            }
            Ok(action_ok("reorder_hierarchy_checked"))
        }
        action @ "reorder_product_areas" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let ordered_ids =
                args.required_string_list(&["ordered_ids", "orderedIds"], "ordered_ids")?;
            product_repo::reorder_product_areas(&state.db, &product_id, &ordered_ids).await?;
            Ok(action_ok(action))
        }
        "create_capability" => {
            let product_area_id =
                args.required_string(&["product_area_id", "productAreaId"], "product_area_id")?;
            let name = args.required_string(&["name"], "name")?;
            let id = uuid::Uuid::new_v4().to_string();
            let parent_capability_id =
                args.optional_string(&["parent_capability_id", "parentCapabilityId"])?;
            let description = args.string_or_default(&["description"], "")?;
            let acceptance_criteria =
                args.string_or_default(&["acceptance_criteria", "acceptanceCriteria"], "")?;
            let priority = args.string_or_default(&["priority"], "medium")?;
            let risk = args.string_or_default(&["risk"], "medium")?;
            let technical_notes =
                args.string_or_default(&["technical_notes", "technicalNotes"], "")?;
            let node_kind = args.optional_string(&["node_kind", "nodeKind"])?;
            let explanation = args.string_or_default(&["explanation"], "")?;
            let examples = args.string_or_default(&["examples"], "")?;
            let implementation_notes =
                args.string_or_default(&["implementation_notes", "implementationNotes"], "")?;
            let test_guidance = args.string_or_default(&["test_guidance", "testGuidance"], "")?;
            let capability = product_repo::create_capability(
                &state.db,
                product_repo::CreateCapabilityInput {
                    id: &id,
                    product_area_id: &product_area_id,
                    parent_capability_id: parent_capability_id.as_deref(),
                    name: &name,
                    description: &description,
                    acceptance_criteria: &acceptance_criteria,
                    priority: &priority,
                    risk: &risk,
                    technical_notes: &technical_notes,
                    node_kind: node_kind.as_deref(),
                    explanation: &explanation,
                    examples: &examples,
                    implementation_notes: &implementation_notes,
                    test_guidance: &test_guidance,
                },
            )
            .await?;
            action_result("create_capability", capability)
        }
        "list_capabilities" => {
            let product_area_id =
                args.required_string(&["product_area_id", "productAreaId"], "product_area_id")?;
            action_result(
                "list_capabilities",
                product_repo::list_capabilities(&state.db, &product_area_id).await?,
            )
        }
        "list_product_capabilities" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            action_result(
                "list_product_capabilities",
                product_repo::list_product_capabilities(&state.db, &product_id).await?,
            )
        }
        "get_capability" => {
            let id = args.required_string(&["id"], "id")?;
            action_result(
                "get_capability",
                product_repo::get_capability(&state.db, &id).await?,
            )
        }
        "update_capability" => {
            let id = args.required_string(&["id"], "id")?;
            let name = args.optional_string(&["name"])?;
            let description = args.optional_string(&["description"])?;
            let acceptance_criteria =
                args.optional_string(&["acceptance_criteria", "acceptanceCriteria"])?;
            let priority = args.optional_string(&["priority"])?;
            let risk = args.optional_string(&["risk"])?;
            let technical_notes = args.optional_string(&["technical_notes", "technicalNotes"])?;
            let node_kind = args.optional_string(&["node_kind", "nodeKind"])?;
            let explanation = args.optional_string(&["explanation"])?;
            let examples = args.optional_string(&["examples"])?;
            let implementation_notes =
                args.optional_string(&["implementation_notes", "implementationNotes"])?;
            let test_guidance = args.optional_string(&["test_guidance", "testGuidance"])?;
            let capability = product_repo::update_capability(
                &state.db,
                product_repo::UpdateCapabilityPatch {
                    id: &id,
                    name: name.as_deref(),
                    description: description.as_deref(),
                    acceptance_criteria: acceptance_criteria.as_deref(),
                    priority: priority.as_deref(),
                    risk: risk.as_deref(),
                    technical_notes: technical_notes.as_deref(),
                    node_kind: node_kind.as_deref(),
                    explanation: explanation.as_deref(),
                    examples: examples.as_deref(),
                    implementation_notes: implementation_notes.as_deref(),
                    test_guidance: test_guidance.as_deref(),
                },
            )
            .await?;
            action_result("update_capability", capability)
        }
        "delete_capability" => {
            let id = args.required_string(&["id"], "id")?;
            product_repo::delete_capability(&state.db, &id).await?;
            Ok(action_ok("delete_capability"))
        }
        "reorder_capabilities" => {
            let product_area_id =
                args.required_string(&["product_area_id", "productAreaId"], "product_area_id")?;
            let parent_capability_id =
                args.optional_string(&["parent_capability_id", "parentCapabilityId"])?;
            let ordered_ids =
                args.required_string_list(&["ordered_ids", "orderedIds"], "ordered_ids")?;
            product_repo::reorder_capabilities(
                &state.db,
                &product_area_id,
                parent_capability_id.as_deref(),
                &ordered_ids,
            )
            .await?;
            Ok(action_ok("reorder_capabilities"))
        }
        "apply_capability_template" => {
            let product_area_id =
                args.required_string(&["product_area_id", "productAreaId"], "product_area_id")?;
            let parent_capability_id =
                args.optional_string(&["parent_capability_id", "parentCapabilityId"])?;
            let template_kind =
                args.required_string(&["template_kind", "templateKind"], "template_kind")?;
            let name = args.required_string(&["name"], "name")?;
            let description = args.string_or_default(&["description"], "")?;
            let priority = args.optional_string(&["priority"])?;
            let risk = args.optional_string(&["risk"])?;
            let explanation = args.string_or_default(&["explanation"], "")?;
            let examples = args.string_or_default(&["examples"], "")?;
            let implementation_notes =
                args.string_or_default(&["implementation_notes", "implementationNotes"], "")?;
            let test_guidance = args.string_or_default(&["test_guidance", "testGuidance"], "")?;
            let result = product_service::apply_semantic_template(
                &state.db,
                product_service::ApplySemanticTemplateInput {
                    product_area_id: &product_area_id,
                    parent_capability_id: parent_capability_id.as_deref(),
                    template_kind: &template_kind,
                    name: &name,
                    description: &description,
                    priority: priority.as_deref(),
                    risk: risk.as_deref(),
                    explanation: &explanation,
                    examples: &examples,
                    implementation_notes: &implementation_notes,
                    test_guidance: &test_guidance,
                },
            )
            .await?;
            action_result("apply_capability_template", result)
        }
        "convert_capability_kind" => {
            let result = product_service::convert_capability_kind(
                &state.db,
                &args.required_string(&["id"], "id")?,
                &args.required_string(&["node_kind", "nodeKind"], "node_kind")?,
                args.optional_string(&["child_strategy", "childStrategy"])?
                    .as_deref(),
            )
            .await?;
            action_result("convert_capability_kind", result)
        }
        "get_product_book_source" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            action_result(
                "get_product_book_source",
                crate::persistence::product_book_repo::get_product_book_source(
                    &state.db,
                    &product_id,
                )
                .await?,
            )
        }
        "render_product_book" => {
            use crate::services::product_book_renderer::{
                render_product_book_for_product_with_locale, ProductBookFormat,
                ProductBookRenderMode, ProductBookTrim,
            };
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let format = match args.string_or_default(&["format"], "book")?.as_str() {
                "docs" => ProductBookFormat::Docs,
                "book" => ProductBookFormat::Book,
                _ => return Err(AppError::Validation("format must be docs or book".into())),
            };
            let render_mode = match args
                .string_or_default(&["render_mode", "renderMode"], "web")?
                .as_str()
            {
                "web" => ProductBookRenderMode::Web,
                "print" => ProductBookRenderMode::Print,
                "epub" => ProductBookRenderMode::Epub,
                _ => {
                    return Err(AppError::Validation(
                        "render_mode must be web, print or epub".into(),
                    ))
                }
            };
            let trim = match args
                .string_or_default(&["trim_preset", "trimPreset"], "trade-6x9")?
                .as_str()
            {
                "trade-6x9" => ProductBookTrim::Trade,
                "a5" => ProductBookTrim::A5,
                "us-letter" => ProductBookTrim::UsLetter,
                _ => {
                    return Err(AppError::Validation(
                        "trim_preset must be trade-6x9, a5 or us-letter".into(),
                    ))
                }
            };
            let locale = args.optional_string(&["locale"])?;
            let result = render_product_book_for_product_with_locale(
                &state.db,
                &product_id,
                format,
                render_mode,
                trim,
                locale,
            )
            .await?;
            action_result("render_product_book", result)
        }
        "export_product_book" => {
            use crate::services::product_book_artifact::{
                build_product_book_artifact_with_locale, parse_trim, ProductBookArtifactFormat,
            };
            use base64::{engine::general_purpose::STANDARD, Engine as _};
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let format =
                ProductBookArtifactFormat::parse(&args.string_or_default(&["format"], "epub")?)?;
            let trim =
                parse_trim(&args.string_or_default(&["trim_preset", "trimPreset"], "trade-6x9")?)?;
            let locale = args.optional_string(&["locale"])?;
            let artifact = build_product_book_artifact_with_locale(
                &state.db,
                &product_id,
                format,
                trim,
                locale,
            )
            .await?;
            action_result(
                "export_product_book",
                serde_json::json!({
                    "filename": artifact.filename,
                    "media_type": artifact.content_type,
                    "data_base64": STANDARD.encode(artifact.bytes),
                }),
            )
        }
        "get_product_tree" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            let tree = product_repo::get_product_tree(&state.db, &product_id).await?;
            let mut tree_value = serde_json::to_value(tree)?;
            if let Some(product_areas) = tree_value.get("product_areas").cloned() {
                tree_value["productAreas"] = product_areas;
            }
            action_result("get_product_tree", tree_value)
        }
        "summarize_product_tree" => {
            let product_id = args.required_string(&["product_id", "productId"], "product_id")?;
            action_result(
                "summarize_product_tree",
                product_repo::summarize_product_tree(&state.db, &product_id).await?,
            )
        }
        action @ ("list_references" | "list_product_references") => {
            let scope_type = args.optional_string(&["scope_type", "scopeType"])?;
            let scope_id = args.optional_string(&["scope_id", "scopeId"])?;
            action_result(
                action,
                product_repo::list_product_references(
                    &state.db,
                    scope_type.as_deref(),
                    scope_id.as_deref(),
                )
                .await?,
            )
        }
        action @ ("create_reference" | "create_product_reference") => {
            let id = uuid::Uuid::new_v4().to_string();
            let scope_type = args.required_string(&["scope_type", "scopeType"], "scope_type")?;
            let scope_id = args.required_string(&["scope_id", "scopeId"], "scope_id")?;
            let title = args.required_string(&["title"], "title")?;
            let reference_kind =
                args.string_or_default(&["reference_kind", "referenceKind"], "note")?;
            let uri = args.string_or_default(&["uri"], "")?;
            let content = args.string_or_default(&["content"], "")?;
            let reference = product_repo::create_product_reference(
                &state.db,
                product_repo::CreateProductReferenceInput {
                    id: &id,
                    scope_type: &scope_type,
                    scope_id: &scope_id,
                    title: &title,
                    reference_kind: &reference_kind,
                    uri: &uri,
                    content: &content,
                },
            )
            .await?;
            action_result(action, reference)
        }
        action @ ("delete_reference" | "delete_product_reference") => {
            let id = args.required_string(&["id"], "id")?;
            product_repo::delete_product_reference(&state.db, &id).await?;
            Ok(action_ok(action))
        }
        action @ ("get_bulk_import_schema"
        | "submit_bulk_import"
        | "submit_inline_bulk_import"
        | "get_bulk_import_status"
        | "list_bulk_import_jobs") => catalog_bulk_import::handle(state, action, &args).await,
        other => Err(AppError::Validation(format!(
            "unsupported aruvi_catalog action: {other}"
        ))),
    }
}
