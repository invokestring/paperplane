use xtask::codegen::graph::TypeGraph;
use xtask::spec::ir::{Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr) -> Field {
    Field {
        name: name.into(),
        ty,
        required: false,
        description: String::new(),
        constraints: vec![],
    }
}

fn object(name: &str, fields: Vec<Field>) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Object { fields },
    }
}

fn spec(types: Vec<TypeDef>) -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types,
        methods: vec![],
    }
}

fn named(name: &str) -> TypeExpr {
    TypeExpr::Named(name.into())
}

#[test]
fn native_forms_participate_in_float_propagation_and_reference_validation() {
    let mut model = spec(vec![
        object("Leaf", vec![]),
        TypeDef {
            name: "Native".into(),
            section: "types".into(),
            description: String::new(),
            kind: TypeKind::Union {
                variants: vec!["Leaf".into()],
                native_forms: vec![TypeExpr::Array(Box::new(TypeExpr::Float))],
                discriminator: Some(xtask::spec::ir::Discriminator::Untagged),
            },
        },
        object("Holder", vec![field("value", named("Native"))]),
    ]);
    let graph = TypeGraph::new(&model).unwrap();
    assert!(graph.contains_float("Native"));
    assert!(graph.contains_float("Holder"));
    assert!(!graph.contains_float("Leaf"));
    let TypeKind::Union { native_forms, .. } = &mut model.types[1].kind else {
        panic!("expected union")
    };
    *native_forms = vec![TypeExpr::Array(Box::new(named("Missing")))];
    let error = TypeGraph::new(&model).unwrap_err().to_string();
    assert!(error.contains("Native") && error.contains("Missing"));
}

#[test]
fn identifies_direct_and_union_recursion_without_boxing_unrelated_edges() {
    let mut spec = spec(vec![
        object(
            "Node",
            vec![
                field("child", named("Node")),
                field("value", named("Value")),
            ],
        ),
        object("Value", vec![field("text", TypeExpr::String)]),
    ]);
    spec.types.push(TypeDef {
        name: "Union".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: vec!["Branch".into()],
            discriminator: None,
        },
    });
    spec.types
        .push(object("Branch", vec![field("parent", named("Union"))]));
    let graph = TypeGraph::new(&spec).unwrap();
    assert!(graph.recursive_edge("Node", "Node"));
    assert!(graph.recursive_edge("Union", "Branch"));
    assert!(graph.recursive_edge("Branch", "Union"));
    assert!(!graph.recursive_edge("Node", "Value"));
    assert!(graph.recursive_field("Node", &named("Node")));
    assert!(!graph.recursive_field("Node", &named("Value")));
}

#[test]
fn arrays_break_layout_cycles_but_preserve_transitive_float_properties() {
    let spec = spec(vec![
        object(
            "Parent",
            vec![field("children", TypeExpr::Array(Box::new(named("Child"))))],
        ),
        object(
            "Child",
            vec![
                field("parent", named("Parent")),
                field("value", TypeExpr::Float),
            ],
        ),
    ]);
    let graph = TypeGraph::new(&spec).unwrap();
    assert!(!graph.recursive_edge("Parent", "Child"));
    assert!(!graph.recursive_edge("Child", "Parent"));
    assert!(graph.recursive_field("Parent", &TypeExpr::Array(Box::new(named("Child")))));
    assert!(graph.recursive_field("Child", &named("Parent")));
    assert!(!graph.recursive_field("Child", &TypeExpr::Float));
    assert!(graph.contains_float("Parent"));
    assert!(graph.contains_float("Child"));
    assert!(graph.expression_contains_float(&TypeExpr::Array(Box::new(named("Parent")))));
    assert!(
        graph.expression_contains_float(&TypeExpr::OneOf(vec![TypeExpr::String, named("Child")]))
    );
    assert!(!graph.expression_contains_float(&TypeExpr::Array(Box::new(TypeExpr::Integer))));
}

#[test]
fn propagates_float_properties_through_unions_and_cycles() {
    let mut spec = spec(vec![
        object("Node", vec![field("value", named("Union"))]),
        object("Float", vec![field("value", TypeExpr::Float)]),
        object("Other", vec![field("node", named("Node"))]),
        object("Integer", vec![field("value", TypeExpr::Integer)]),
    ]);
    spec.types.push(TypeDef {
        name: "Union".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: vec!["Other".into(), "Float".into()],
            discriminator: None,
        },
    });
    let graph = TypeGraph::new(&spec).unwrap();
    for name in ["Node", "Union", "Other", "Float"] {
        assert!(graph.contains_float(name), "{name}");
    }
    assert!(!graph.contains_float("Integer"));
}

#[test]
fn outgoing_types_are_reachable_from_method_parameters_including_nested_arrays() {
    let mut spec = spec(vec![
        object(
            "Input",
            vec![field("values", TypeExpr::Array(Box::new(named("Child"))))],
        ),
        object("Child", vec![]),
        object("Incoming", vec![]),
    ]);
    spec.methods.push(MethodDef {
        name: "send".into(),
        section: "methods".into(),
        description: String::new(),
        params: vec![field("value", named("Input"))],
        returns: Some(named("Incoming")),
    });
    let graph = TypeGraph::new(&spec).unwrap();
    assert!(graph.outgoing("Input"));
    assert!(graph.outgoing("Child"));
    assert!(!graph.outgoing("Incoming"));
}

#[test]
fn validates_all_named_references_and_reports_each_unknown_location() {
    let mut spec = spec(vec![object(
        "Node",
        vec![field("child", named("MissingChild"))],
    )]);
    spec.methods.push(MethodDef {
        name: "send".into(),
        section: "methods".into(),
        description: String::new(),
        params: vec![field("value", named("MissingInput"))],
        returns: Some(named("MissingOutput")),
    });
    let error = TypeGraph::new(&spec).unwrap_err().to_string();
    for expected in [
        "Node.child",
        "MissingChild",
        "send.value",
        "MissingInput",
        "MissingOutput",
    ] {
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn snapshot_analysis_is_stable_and_identifies_real_message_recursion() {
    let mut spec: Spec = serde_json::from_str(include_str!("../../spec/bot-api.json")).unwrap();
    let graph = TypeGraph::new(&spec).unwrap();
    assert!(graph.recursive_edge("Message", "Message"));
    assert!(graph.contains_float("Location"));
    assert!(graph.contains_float("Message"));
    assert!(!graph.contains_float("User"));
    assert!(graph.outgoing("InlineKeyboardButton"));
    assert!(graph.outgoing("InputMediaPhoto"));
    assert!(!graph.outgoing("Message"));
    spec.types.reverse();
    spec.methods.reverse();
    assert_eq!(TypeGraph::new(&spec).unwrap(), graph);
}

#[test]
fn identifies_types_used_in_both_directions_from_method_results() {
    let mut spec = spec(vec![
        object("Input", vec![field("child", named("Child"))]),
        object("Child", vec![]),
    ]);
    spec.methods.push(MethodDef {
        name: "send".into(),
        section: "methods".into(),
        description: String::new(),
        params: vec![field("value", named("Input"))],
        returns: Some(named("Child")),
    });
    let graph = TypeGraph::new(&spec).unwrap();
    assert!(graph.outgoing("Child"));
    assert!(graph.incoming("Child"));
    assert!(!graph.incoming("Input"));
}
