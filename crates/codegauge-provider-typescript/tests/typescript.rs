use codegauge_application::MetricProvider;
use codegauge_provider_typescript::{
    callable::{Callable, CallableKind, collect_callables},
    complexity::calculate_complexity,
    correlation::{CorrelationError, SourceDocument, correlate_file, correlate_files},
    istanbul::{
        IstanbulEndPosition, IstanbulError, IstanbulFileCoverage, IstanbulLocation,
        IstanbulPosition, IstanbulStatement, parse_coverage,
    },
    ownership::{StatementCoverage, assign_statements},
    parser::parse_source,
    provider::TypescriptProvider,
};
use oxc_allocator::Allocator;
use oxc_span::SourceType;

const SOURCE: &str = r#"
const café = 1;

function outer(value: number) {
    const arrow = (next: number) => next + value;
    function nested() {
        return value;
    }
    return arrow(value);
}

const named = function named() {};
const anonymous = function () {};

class Example {
    constructor() {}
    method() {}
    get value() { return 1; }
    set value(next: number) { this._value = next; }
}

const object = {
    objectMethod() {},
    get objectValue() { return 1; },
    set objectValue(next: number) { void next; },
};
"#;

#[test]
fn property_key_callables_keep_baseline_names_and_spans() {
    let source = r#"const object = { plain() {}, "string-key"() {}, [computed]() {}, "lone\uD800"() {}, "mixed\uD800\uFFFD"() {}, "replacement\uFFFD"() {} };"#;
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "src/keys.ts");
    let identities = callables
        .iter()
        .map(|callable| (callable.name.clone(), callable.id()))
        .collect::<Vec<_>>();

    assert_eq!(
        identities,
        vec![
            (
                "plain".to_owned(),
                "typescript:src/keys.ts#plain@17-27".to_owned()
            ),
            (
                "string-key".to_owned(),
                "typescript:src/keys.ts#string-key@29-46".to_owned()
            ),
            (
                "<computed>".to_owned(),
                "typescript:src/keys.ts#<computed>@48-63".to_owned()
            ),
            (
                "lone\u{fffd}d800".to_owned(),
                "typescript:src/keys.ts#lone\u{fffd}d800@65-82".to_owned()
            ),
            (
                "mixed\u{fffd}d800\u{fffd}fffd".to_owned(),
                "typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}fffd@84-108".to_owned()
            ),
            (
                "replacement\u{fffd}".to_owned(),
                "typescript:src/keys.ts#replacement\u{fffd}@110-134".to_owned()
            )
        ]
    );
}

#[test]
fn static_property_keys_and_surrogate_pairs_keep_baseline_identities() {
    let source = r#"const object = { "string-key"() {}, 1() {}, 1n() {}, "fixed\uD83D\uDE00"() {}, "mixed-fixed-braced\uD83D\u{DE00}"() {}, "mixed-braced-fixed\u{D83D}\uDE00"() {}, "braced-pair\u{D83D}\u{DE00}"() {}, [computed]() {} };"#;
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "src/keys.ts");
    let identities = callables
        .iter()
        .map(|callable| (callable.name.clone(), callable.id()))
        .collect::<Vec<_>>();

    assert_eq!(
        identities,
        vec![
            (
                "string-key".to_owned(),
                "typescript:src/keys.ts#string-key@17-34".to_owned()
            ),
            (
                "<computed>".to_owned(),
                "typescript:src/keys.ts#<computed>@36-42".to_owned()
            ),
            (
                "<computed>".to_owned(),
                "typescript:src/keys.ts#<computed>@44-51".to_owned()
            ),
            (
                "fixed\u{1f600}".to_owned(),
                "typescript:src/keys.ts#fixed\u{1f600}@53-77".to_owned()
            ),
            (
                "mixed-fixed-braced\u{1f600}".to_owned(),
                "typescript:src/keys.ts#mixed-fixed-braced\u{1f600}@79-118".to_owned()
            ),
            (
                "mixed-braced-fixed\u{1f600}".to_owned(),
                "typescript:src/keys.ts#mixed-braced-fixed\u{1f600}@120-159".to_owned()
            ),
            (
                "braced-pair\u{1f600}".to_owned(),
                "typescript:src/keys.ts#braced-pair\u{1f600}@161-195".to_owned()
            ),
            (
                "<computed>".to_owned(),
                "typescript:src/keys.ts#<computed>@197-212".to_owned()
            )
        ]
    );
}

#[test]
fn class_method_keys_encode_replacement_characters_only_with_lone_surrogates() {
    let cases = [
        (
            r#""\uFFFD\uD800x\uDFFF�""#,
            "\u{fffd}fffd\u{fffd}d800x\u{fffd}dfff\u{fffd}fffd",
        ),
        (
            r#""\uD83D\uDE00\uFFFD\uDC00""#,
            "\u{1f600}\u{fffd}fffd\u{fffd}dc00",
        ),
        (r#""\uD83D\uDE00\uFFFD""#, "\u{1f600}\u{fffd}"),
    ];

    for (key, expected_name) in cases {
        let source = format!("class Example {{ {key}() {{}} }}");
        let allocator = Allocator::default();
        let parsed = parse_source(&allocator, &source, SourceType::ts()).expect("valid TypeScript");
        let callables = collect_callables(&parsed, "src/keys.ts");

        assert_eq!(callables.len(), 1, "class method with key {key}");
        assert_eq!(
            callables[0].name, expected_name,
            "class method with key {key}"
        );
    }
}

#[test]
fn parse_source_rejects_syntax_errors_with_diagnostics() {
    let allocator = Allocator::default();
    let error = parse_source(&allocator, "function {", SourceType::ts())
        .err()
        .expect("invalid source must be rejected");

    assert!(!error.diagnostics().is_empty());
    assert!(
        error
            .to_string()
            .starts_with("TypeScript source parsing failed")
    );
}

#[test]
fn discovers_callable_kinds_with_normalized_paths_and_unique_span_ids() {
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, SOURCE, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, r"src\sample.ts");

    assert_eq!(callables.len(), 12);
    assert!(
        callables
            .iter()
            .all(|callable| callable.path == "src/sample.ts")
    );

    let outer = callables
        .iter()
        .find(|callable| callable.name == "outer")
        .expect("named function");
    assert_eq!(outer.kind, CallableKind::Function);
    assert_eq!(
        outer.id(),
        format!(
            "typescript:src/sample.ts#outer@{}-{}",
            outer.span.start, outer.span.end
        )
    );

    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Function)
            .count(),
        4
    );
    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Arrow)
            .count(),
        1
    );
    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Constructor)
            .count(),
        1
    );
    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Method)
            .count(),
        2
    );
    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Getter)
            .count(),
        2
    );
    assert_eq!(
        callables
            .iter()
            .filter(|callable| callable.kind == CallableKind::Setter)
            .count(),
        2
    );

    let ids: std::collections::BTreeSet<_> =
        callables.iter().map(|callable| callable.id()).collect();
    assert_eq!(ids.len(), callables.len());
}

#[test]
fn discovers_object_literal_methods_and_accessors() {
    let source = r#"const object = { method() {}, get value() { return 1; }, set value(next: number) { void next; } };"#;
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "src/object.ts");
    let identities = callables
        .iter()
        .map(|callable| (callable.name.as_str(), callable.kind))
        .collect::<Vec<_>>();

    assert_eq!(
        identities,
        vec![
            ("method", CallableKind::Method),
            ("value", CallableKind::Getter),
            ("value", CallableKind::Setter),
        ]
    );
}

#[test]
fn callable_spans_are_utf8_byte_ranges() {
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, SOURCE, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "sample.ts");
    let outer = callables
        .iter()
        .find(|callable| callable.name == "outer")
        .expect("named function");
    let start = SOURCE.find("function outer").expect("outer source span");

    assert_eq!(outer.span.start as usize, start);
    assert_eq!(
        &SOURCE[outer.span.start as usize..outer.span.start as usize + 14],
        "function outer"
    );
    assert!(outer.body_span.start > outer.span.start);
    assert!(outer.body_span.end <= outer.span.end);
}

#[test]
fn calculates_classic_mccabe_and_excludes_nested_callable_bodies() {
    let source = r#"
function outer(value: boolean, values: number[]) {
    if ((value && value) || (value ?? false)) {
        const choice = value ? 1 : 2;
        for (const item of values) { console.log(item); }
        for (const item in values) { console.log(item); }
        for (;;) { break; }
        while (value) { break; }
        do { break; } while (value);
        switch (choice) {
            case 1: break;
            case 2: break;
            default: break;
        }
        try { console.log(choice); } catch (error) { console.error(error); }
    }
    function inner() {
        if (value) { return 1; }
        return 0;
    }
    return inner();
}

function typeOnly<T>(value: T): number {
    const cast = value as unknown as number;
    const optional = (value as { count?: number } | undefined)?.count ?? 0;
    return cast + optional;
}
"#;
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "complexity.ts");

    let complexity = |name: &str| {
        let callable = callables
            .iter()
            .find(|callable| callable.name == name)
            .expect("callable fixture entry");
        calculate_complexity(&parsed, callable)
    };

    assert_eq!(complexity("outer"), 13);
    assert_eq!(complexity("inner"), 2);
    assert_eq!(complexity("typeOnly"), 1);
}

#[test]
fn parses_istanbul_statement_counts_without_using_function_or_branch_hits() {
    let json = br#"
    {
      "path": "src/sample.ts",
      "statementMap": {
        "0": {"start": {"line": 3, "column": 4}, "end": {"line": 3, "column": 19}},
        "1": {"start": {"line": 4, "column": 4}, "end": {"line": 4, "column": 20}}
      },
      "fnMap": {"0": {"name": "ignored", "loc": {"start": {"line": 3, "column": 0}, "end": {"line": 4, "column": 1}}}},
      "branchMap": {"0": {"type": "if", "locations": []}},
      "s": {"0": 2, "1": 0},
      "f": {"0": 0},
      "b": {"0": [0, 1]}
    }
    "#;

    let files = parse_coverage(json).expect("valid Istanbul coverage");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "src/sample.ts");
    assert_eq!(files[0].statements.len(), 2);
    assert_eq!(files[0].statements[0].id, "0");
    assert_eq!(files[0].statements[0].count, 2);
    assert_eq!(files[0].statements[1].count, 0);
}

#[test]
fn parses_istanbul_statement_with_unknown_end_column() {
    let input = br#"{"path":"src/sample.ts","statementMap":{"0":{"start":{"line":1,"column":17},"end":{"line":1,"column":null}}},"s":{"0":1}}"#;
    let files = parse_coverage(input).expect("unknown end column is valid");
    assert_eq!(files[0].statements[0].location.start.column, 17);
    assert_eq!(files[0].statements[0].location.end.column, None);

    let numeric = br#"{"path":"src/sample.ts","statementMap":{"0":{"start":{"line":1,"column":2},"end":{"line":1,"column":7}}},"s":{"0":1}}"#;
    let files = parse_coverage(numeric).expect("numeric end column remains valid");
    assert_eq!(files[0].statements[0].location.end.column, Some(7));

    let unknown_start = br#"{"path":"src/sample.ts","statementMap":{"0":{"start":{"line":1,"column":null},"end":{"line":1,"column":7}}},"s":{"0":1}}"#;
    assert!(matches!(
        parse_coverage(unknown_start),
        Err(IstanbulError::InvalidPosition { field, .. }) if field == "start.column"
    ));
}

#[test]
fn rejects_duplicate_istanbul_statement_count_keys() {
    let input = br#"{"path":"src/a.ts","statementMap":{"0":{"start":{"line":1,"column":0},"end":{"line":1,"column":1}}},"s":{"0":0,"0":1}}"#;
    assert!(parse_coverage(input).is_err());
}

#[test]
fn rejects_duplicate_keys_in_ignored_istanbul_objects() {
    let input = br#"{"path":"src/a.ts","statementMap":{"0":{"start":{"line":1,"column":0},"end":{"line":1,"column":1}}},"fnMap":{"0":{"name":"first","name":"second"}},"s":{"0":1}}"#;
    assert!(matches!(
        parse_coverage(input),
        Err(IstanbulError::InvalidJson(_))
    ));
}

#[test]
fn rejects_raw_v8_and_malformed_istanbul_coverage() {
    let raw_v8 = br#"{
        "scriptId": "1",
        "url": "file:///sample.js",
        "functions": [{"functionName": "sample", "ranges": [], "isBlockCoverage": true}]
    }"#;
    let raw_v8_error = parse_coverage(raw_v8).expect_err("raw V8 must be rejected");
    assert!(matches!(raw_v8_error, IstanbulError::UnsupportedFormat));

    let malformed = br#"{
        "path": "sample.ts",
        "statementMap": {"0": {"start": {"line": 1, "column": 0}, "end": {"line": 1, "column": 1}}}
    }"#;
    let malformed_error = parse_coverage(malformed).expect_err("missing counts must be rejected");
    assert!(malformed_error.to_string().contains("s"));
}

#[test]
fn parses_coverage_final_bundles_with_normalized_path_keys() {
    let bundle = br#"{
        "src\\sample.ts": {
            "path": "src/sample.ts",
            "statementMap": {},
            "s": {}
        }
    }"#;
    let files = parse_coverage(bundle).expect("valid coverage-final bundle");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "src/sample.ts");
    assert!(files[0].statements.is_empty());

    let mismatched = br#"{
        "src/sample.ts": {
            "path": "other.ts",
            "statementMap": {},
            "s": {}
        }
    }"#;
    assert!(matches!(
        parse_coverage(mismatched),
        Err(IstanbulError::PathKeyMismatch { .. })
    ));
}

#[test]
fn assigns_nested_statements_to_the_deepest_callable_only() {
    let source = r#"
function outer() {
    const before = 1;
    function inner() {
        return before;
    }
    return inner();
}
"#;
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let callables = collect_callables(&parsed, "sample.ts");
    let outer = callables
        .iter()
        .find(|callable| callable.name == "outer")
        .unwrap();
    let inner = callables
        .iter()
        .find(|callable| callable.name == "inner")
        .unwrap();

    let before_start = source.find("const before").unwrap() as u32;
    let before_end = before_start + "const before = 1;".len() as u32;
    let nested_start = source.find("return before").unwrap() as u32;
    let nested_end = nested_start + "return before;".len() as u32;
    let statements = vec![
        StatementCoverage {
            id: "before".into(),
            start: before_start,
            end: Some(before_end),
            count: 0,
        },
        StatementCoverage {
            id: "nested".into(),
            start: nested_start,
            end: Some(nested_end),
            count: 1,
        },
    ];

    let owned = assign_statements(&callables, &statements).expect("unambiguous ownership");
    assert_eq!(owned.len(), 2);
    assert_eq!(owned[0].callable_id, outer.id());
    assert_eq!(owned[1].callable_id, inner.id());
}

#[test]
fn correlates_istanbul_statement_with_unknown_end_to_deepest_callable() {
    assert_eq!(
        owner_for_unknown_end("function one() { return 1; }\n", "return 1;", 1),
        "one"
    );
    assert_eq!(
        owner_for_unknown_end("function multi() {\n  return 1;\n}\n", "return 1;", 2),
        "multi"
    );
    assert_eq!(
        owner_for_unknown_end(
            "function outer() { function inner() { return 1; } return inner(); }\n",
            "return 1;",
            1
        ),
        "inner"
    );
    assert_eq!(
        owner_for_unknown_end(
            "function outer() { const callback = () => 1; function inner() { return 2; } }\n",
            "const callback",
            1
        ),
        "outer"
    );
    assert_eq!(
        owner_for_unknown_end(
            "function read() { const emoji = \"😀\"; return 1; }\n",
            "return 1;",
            1
        ),
        "read"
    );
}

#[test]
fn maps_unknown_end_after_astral_character_to_exact_utf8_offset() {
    let source = "function read() { const emoji = \"😀\"; return 1; }\n";
    let expected_start = source.find("return 1;").expect("statement source") as u32;
    let (owner, actual_start) = correlate_unknown_end(source, "return 1;", 1);

    assert_eq!(owner, "read");
    assert_eq!(actual_start, expected_start);
}

#[test]
fn rejects_unknown_end_lines_outside_source_or_before_start() {
    let source = "function sample() {\n  return 1;\n}\n";
    let start = source.find("return 1;").expect("statement source");
    let start = position_for(source, start);
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");

    for (end_line, expected_field) in [(99, "end.line"), (1, "end.line")] {
        let coverage = IstanbulFileCoverage {
            path: "sample.ts".into(),
            statements: vec![IstanbulStatement {
                id: "unknown-end".into(),
                location: IstanbulLocation {
                    start,
                    end: IstanbulEndPosition {
                        line: end_line,
                        column: None,
                    },
                },
                count: 1,
            }],
        };

        assert!(matches!(
            correlate_file(&coverage, "sample.ts", &parsed),
            Err(CorrelationError::InvalidLocation { field, .. }) if field == expected_field
        ));
    }
}

#[test]
fn preserves_unknown_end_and_zero_count_after_correlation() {
    let source = "function sample() { return 1; }\n";
    let start = source.find("return 1;").expect("statement source");
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let coverage = IstanbulFileCoverage {
        path: "sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "zero".into(),
            location: IstanbulLocation {
                start: position_for(source, start),
                end: IstanbulEndPosition {
                    line: 1,
                    column: None,
                },
            },
            count: 0,
        }],
    };

    let statement = correlate_file(&coverage, "sample.ts", &parsed)
        .expect("unknown end should correlate")
        .into_iter()
        .find(|observation| !observation.statements.is_empty())
        .expect("statement should have an owner")
        .statements
        .into_iter()
        .next()
        .expect("one statement should be owned");

    assert_eq!(statement.start as usize, start);
    assert_eq!(statement.end, None);
    assert_eq!(statement.count, 0);
}

#[test]
fn rejects_duplicate_unknown_end_starts() {
    let statements = vec![
        StatementCoverage {
            id: "first".into(),
            start: 10,
            end: None,
            count: 0,
        },
        StatementCoverage {
            id: "second".into(),
            start: 10,
            end: None,
            count: 1,
        },
    ];

    assert!(matches!(
        assign_statements(&[], &statements),
        Err(
            codegauge_provider_typescript::OwnershipError::DuplicateStatementSpan {
                start: 10,
                end: None,
            }
        )
    ));
}

#[test]
fn rejects_ambiguous_unknown_end_ownership() {
    let body_span = codegauge_provider_typescript::SourceSpan { start: 5, end: 15 };
    let callables = vec![
        Callable {
            path: "sample.ts".into(),
            name: "first".into(),
            kind: CallableKind::Function,
            span: codegauge_provider_typescript::SourceSpan { start: 0, end: 20 },
            body_span,
        },
        Callable {
            path: "sample.ts".into(),
            name: "second".into(),
            kind: CallableKind::Arrow,
            span: codegauge_provider_typescript::SourceSpan { start: 1, end: 19 },
            body_span,
        },
    ];
    let statements = [StatementCoverage {
        id: "ambiguous".into(),
        start: 10,
        end: None,
        count: 1,
    }];

    assert!(matches!(
        assign_statements(&callables, &statements),
        Err(codegauge_provider_typescript::OwnershipError::AmbiguousStatement { .. })
    ));
}

#[test]
fn declares_unknown_end_start_ownership_semantics() {
    let descriptor = <TypescriptProvider as MetricProvider>::descriptor(&TypescriptProvider::new());

    assert!(
        descriptor
            .semantics
            .iter()
            .any(|value| value == "istanbul-unknown-end-start-ownership-v1")
    );
    assert!(
        descriptor
            .semantics
            .iter()
            .any(|value| value == "istanbul-statement")
    );
}

#[test]
fn correlates_istanbul_utf16_columns_to_oxc_utf8_byte_spans() {
    let source = "function read() {\n    const emoji = \"😀\"; const after = emoji;\n}\nfunction unused() {}\n";
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let statement = "const after = emoji;";
    let start = source.find(statement).expect("statement in source");
    let end = start + statement.len();
    let coverage = IstanbulFileCoverage {
        path: "src/sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "0".into(),
            location: location_for(source, start, end),
            count: 1,
        }],
    };

    let observations = correlate_file(&coverage, r"src\sample.ts", &parsed)
        .expect("Istanbul location should correlate");
    assert_eq!(observations.len(), 2);
    assert_eq!(observations[0].statements[0].start as usize, start);
    assert_eq!(observations[0].statements[0].end, Some(end as u32));
    assert_eq!(observations[0].covered_statements(), 1);
    assert_eq!(observations[0].total_statements(), 1);
    assert_eq!(observations[0].callable.name, "read");
    assert_eq!(observations[1].callable.name, "unused");
    assert!(observations[1].statements.is_empty());
}

#[test]
fn correlates_normalized_paths_and_requires_one_to_one_matches() {
    let source = "function sample() { return 1; }\n";
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let statement = "return 1;";
    let start = source.find(statement).unwrap();
    let coverage = IstanbulFileCoverage {
        path: "src/sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "0".into(),
            location: location_for(source, start, start + statement.len()),
            count: 1,
        }],
    };

    let sources = vec![SourceDocument::new(r"src\sample.ts", parsed)];
    let observations = correlate_files(std::slice::from_ref(&coverage), &sources)
        .expect("normalized source path should match");
    assert_eq!(observations.len(), 1);

    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let unmatched = vec![SourceDocument::new("other.ts", parsed)];
    let error = correlate_files(std::slice::from_ref(&coverage), &unmatched)
        .expect_err("unmatched coverage must fail");
    assert!(matches!(
        error,
        CorrelationError::UnmatchedCoveragePath { .. }
    ));
}

#[test]
fn rejects_duplicate_and_ambiguous_paths_and_invalid_boundaries() {
    let source = "function sample() { return 1; }\n";
    let statement = "return 1;";
    let start = source.find(statement).unwrap();
    let coverage = IstanbulFileCoverage {
        path: "sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "0".into(),
            location: location_for(source, start, start + statement.len()),
            count: 1,
        }],
    };
    let invalid = IstanbulFileCoverage {
        path: "sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "bad".into(),
            location: IstanbulLocation {
                start: IstanbulPosition {
                    line: 99,
                    column: 0,
                },
                end: IstanbulEndPosition {
                    line: 99,
                    column: Some(1),
                },
            },
            count: 1,
        }],
    };
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let invalid_error =
        correlate_file(&invalid, "sample.ts", &parsed).expect_err("out-of-range line must fail");
    assert!(matches!(
        invalid_error,
        CorrelationError::InvalidLocation { .. }
    ));

    let invalid_line = IstanbulFileCoverage {
        path: "sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "zero-line".into(),
            location: IstanbulLocation {
                start: IstanbulPosition { line: 0, column: 0 },
                end: IstanbulEndPosition {
                    line: 0,
                    column: Some(1),
                },
            },
            count: 1,
        }],
    };
    let zero_line_error = correlate_file(&invalid_line, "sample.ts", &parsed)
        .expect_err("zero-based Istanbul lines must fail");
    assert!(matches!(
        zero_line_error,
        CorrelationError::InvalidLocation { .. }
    ));

    let allocator = Allocator::default();
    let parsed_a = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let parsed_b = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let ambiguous_sources = vec![
        SourceDocument::new("sample.ts", parsed_a),
        SourceDocument::new("sample.ts", parsed_b),
    ];
    let ambiguous = correlate_files(std::slice::from_ref(&coverage), &ambiguous_sources)
        .expect_err("duplicate normalized source paths must fail");
    assert!(matches!(
        ambiguous,
        CorrelationError::AmbiguousSourcePath { .. }
    ));

    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let sources = vec![SourceDocument::new("sample.ts", parsed)];
    let duplicate = correlate_files(&[coverage.clone(), coverage], &sources)
        .expect_err("duplicate coverage paths must fail");
    assert!(matches!(
        duplicate,
        CorrelationError::DuplicateCoveragePath { .. }
    ));
}

fn location_for(source: &str, start: usize, end: usize) -> IstanbulLocation {
    IstanbulLocation {
        start: position_for(source, start),
        end: {
            let position = position_for(source, end);
            IstanbulEndPosition {
                line: position.line,
                column: Some(position.column),
            }
        },
    }
}

fn position_for(source: &str, offset: usize) -> IstanbulPosition {
    let line_start = source[..offset].rfind('\n').map_or(0, |index| index + 1);
    IstanbulPosition {
        line: source[..offset]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count() as u32
            + 1,
        column: source[line_start..offset].encode_utf16().count() as u32,
    }
}

fn owner_for_unknown_end(source: &str, text: &str, end_line: u32) -> String {
    correlate_unknown_end(source, text, end_line).0
}

fn correlate_unknown_end(source: &str, text: &str, end_line: u32) -> (String, u32) {
    let start = source.find(text).expect("statement source");
    let position = position_for(source, start);
    let allocator = Allocator::default();
    let parsed = parse_source(&allocator, source, SourceType::ts()).expect("valid TypeScript");
    let coverage = IstanbulFileCoverage {
        path: "sample.ts".into(),
        statements: vec![IstanbulStatement {
            id: "0".into(),
            location: IstanbulLocation {
                start: position,
                end: IstanbulEndPosition {
                    line: end_line,
                    column: None,
                },
            },
            count: 1,
        }],
    };

    let observation = correlate_file(&coverage, "sample.ts", &parsed)
        .expect("unknown end has one owner")
        .into_iter()
        .find(|observation| !observation.statements.is_empty())
        .expect("statement is owned");
    let statement_start = observation.statements[0].start;
    (observation.callable.name, statement_start)
}
