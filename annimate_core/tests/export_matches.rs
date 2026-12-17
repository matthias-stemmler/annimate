use std::cell::Cell;
use std::path::Path;
use std::{assert_matches, fs};

use annimate_core::{
    AnnimateError, AnnoKey, AnnoKeyOrDefault, CsvExportConfig, EdgeType, ExportConfig, ExportData,
    ExportDataText, ExportDataValue, ExportFormat, ExportStatusEvent, ExportableEdgeComponentType,
    QueryLanguage, QueryNodePropertyKey, Storage, TableExportColumn, XlsxExportConfig,
};
use itertools::Itertools;
use serde::Serialize;

const DATA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
const DB_DIR: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/tests/export_matches/db");
const OUTPUT_DIR: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/tests/export_matches/output");

macro_rules! export_matches_test {
    ($(
        $name:ident: {
            corpus_paths: $corpus_paths:expr,
            corpus_names: $corpus_names:expr,
            aql_query: $aql_query:expr,
            query_language: $query_language:expr,
            export_columns: [$($export_columns:expr,)*],
        }
    )*) => {
        $(
            #[test]
            fn $name() {
                let test_data = TestData {
                    corpus_paths: &$corpus_paths,
                    corpus_names: &$corpus_names,
                    aql_query: $aql_query,
                    query_language: {
                        use QueryLanguage::*;
                        $query_language
                    },
                    export_columns: {
                        #[allow(unused_imports)]
                        use ExportableEdgeComponentType::*;
                        #[allow(unused_imports)]
                        use TestAnnoKeyOrDefault::*;
                        #[allow(unused_imports)]
                        use TestExportData::*;
                        #[allow(unused_imports)]
                        use TestQueryNodePropertyKey::*;
                        #[allow(unused_imports)]
                        use TestTableExportColumn::*;

                        vec![$($export_columns,)*]
                    },
                };

                let db_dir = Path::new(DB_DIR).join(stringify!($name));

                let _ = fs::remove_dir_all(&db_dir);
                let storage = Storage::from_db_dir(db_dir).unwrap();

                fs::create_dir_all(Path::new(OUTPUT_DIR)).unwrap();
                let csv_output_file = Path::new(OUTPUT_DIR).join(concat!(stringify!($name), ".csv"));
                let _ = fs::remove_file(&csv_output_file);

                let xlsx_output_file = Path::new(OUTPUT_DIR).join(concat!(stringify!($name), ".xlsx"));
                let _ = fs::remove_file(&xlsx_output_file);

                storage
                    .import_corpora(
                        test_data
                            .corpus_paths
                            .into_iter()
                            .map(|p| Path::new(DATA_DIR).join(p))
                            .collect(),
                        |_| (),
                        || false,
                    )
                    .unwrap();

                let export = |format, output_file: &Path| {
                    storage
                        .export_matches(
                            ExportConfig {
                                corpus_names: test_data.corpus_names.into_iter().cloned().map_into().collect_vec(),
                                aql_query: test_data.aql_query.into(),
                                query_language: test_data.query_language,
                                format,
                            },
                            output_file,
                            |_| (),
                            || false,
                        )
                        .unwrap()
                };

                let columns = || test_data.export_columns.clone().into_iter().map_into().collect();

                export(ExportFormat::Csv(CsvExportConfig { columns: columns() }), &csv_output_file);

                // Only check that the XLSX export succeeds, without snapshotting its content.
                export(ExportFormat::Xlsx(XlsxExportConfig { columns: columns() }), &xlsx_output_file);

                let output = fs::read_to_string(csv_output_file).unwrap();

                insta::with_settings!(
                    {
                         info => &test_data,
                         omit_expression => true,
                    },
                    { insta::assert_snapshot!(output) }
                );
            }
        )*
    };
}

export_matches_test! {
    empty: {
        corpus_paths: ["empty_graphml.zip"],
        corpus_names: ["empty"],
        aql_query: "doc",
        query_language: AQL,
        export_columns: [
            Number,
        ],
    }
    subtok_annos: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "tok=\"tokenized\" | norm=\"subtokenized\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("annis", "tok"),
                index: 0,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "norm"),
                index: 0,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("structure", "line"),
                index: 0,
            })),
        ],
    }
    subtok_query_node_properties: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "var#norm=\"example\" | norm=\"subtokenized\" . norm=\"corpus\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "norm"),
                index: 0,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "norm"),
                index: 1,
            })),
            Data(Value(TestExportDataValue::QueryNodeProperty {
                query_node_property_key: Fragment,
                match_node_index: 0,
            })),
            Data(Value(TestExportDataValue::QueryNodeProperty {
                query_node_property_key: Variable,
                match_node_index: 0,
            })),
            Data(Value(TestExportDataValue::QueryNodeProperty {
                query_node_property_key: Fragment,
                match_node_index: 1,
            })),
            Data(Value(TestExportDataValue::QueryNodeProperty {
                query_node_property_key: Variable,
                match_node_index: 1,
            })),
        ],
    }
    subtok_segmentation_tokens: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 4,
                right_context: 4,
                primary_node_indices: None,
            })),
        ],
    }
     subtok_segmentation_tokens_anno: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: AnnoKey(("annis", "node_name")),
                left_context: 4,
                right_context: 4,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_segmentation_diplomatic: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("diplomatic"),
                anno_key: Default,
                left_context: 4,
                right_context: 4,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_segmentation_diplomatic_anno: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("diplomatic"),
                anno_key: AnnoKey(("annis", "node_name")),
                left_context: 4,
                right_context: 4,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_segmentation_norm: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("norm"),
                anno_key: Default,
                left_context: 4,
                right_context: 4,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_gap: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\" .5,5 pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 1,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_varying_number_of_match_nodes: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "(pos=\"DT\" .5,5 pos=\"DT\") | pos=\"NN\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "pos"),
                index: 0,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "pos"),
                index: 1,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_varying_number_of_match_nodes_with_explicit_primary_node_indices: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "(pos=\"DT\" .5,5 pos=\"DT\") | pos=\"NN\"",
        query_language: AQL,
        export_columns: [
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: Some(&[0, 1]),
            })),
        ],
    }
    subtok_optional_nodes: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "norm? !.norm,3 norm",
        query_language: AQL,
        export_columns: [
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("grammar", "lemma"),
                index: 0,
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("norm"),
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_multiple_corpora: {
        corpus_paths: ["subtok.demo_relANNIS.zip", "subtok.demo2_relANNIS.zip"],
        corpus_names: ["subtok.demo", "subtok.demo2"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("diplomatic"),
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_renamed: {
        corpus_paths: ["subtok.demo_renamed_graphml.zip"],
        corpus_names: ["subtok.demo_renamed"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Text(TestExportDataText {
                segmentation: Some("diplomatic"),
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
        ],
    }
    subtok_clashing_columns: {
        corpus_paths: ["subtok.demo_relANNIS.zip"],
        corpus_names: ["subtok.demo"],
        aql_query: "pos=\"DT\"",
        query_language: AQL,
        export_columns: [
            Number,
            Number,
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 1,
                right_context: 1,
                primary_node_indices: None,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 0,
                right_context: 0,
                primary_node_indices: None,
            })),
        ],
    }
    pcc2_edge_anno_dominance: {
        corpus_paths: ["pcc2_v7_relANNIS.zip"],
        corpus_names: ["pcc2"],
        aql_query: "cat=\"S\" > cat=\"NP\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::EdgeAnno {
                edge_type: (Dominance, ""),
                anno_key: ("tiger", "func"),
                source_node_index: 0,
                target_node_index: 1,
            })),
            Data(Value(TestExportDataValue::EdgeAnno {
                edge_type: (Dominance, "edge"),
                anno_key: ("tiger", "func"),
                source_node_index: 0,
                target_node_index: 1,
            })),
        ],
    }
    pcc2_edge_anno_pointing: {
        corpus_paths: ["pcc2_v7_relANNIS.zip"],
        corpus_names: ["pcc2"],
        aql_query: "NP _i_ tok & NP _i_ tok & #1 ^* #3 & #2 ->dep #4",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("annis", "tok"),
                index: 1,
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("annis", "tok"),
                index: 3,
            })),
            Data(Value(TestExportDataValue::EdgeAnno {
                edge_type: (Pointing, "dep"),
                anno_key: ("dep", "func"),
                source_node_index: 1,
                target_node_index: 3,
            })),
        ],
    }
    pcc2_primary_node: {
        corpus_paths: ["pcc2_v7_relANNIS.zip"],
        corpus_names: ["pcc2"],
        aql_query: "Sent _i_ NP",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("exmaralda", "Inf-Stat"),
                index: 1,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 10,
                right_context: 10,
                primary_node_indices: Some(&[1]),
            })),
        ],
    }
    pcc2_primary_nodes_priority: {
        corpus_paths: ["pcc2_v7_relANNIS.zip"],
        corpus_names: ["pcc2"],
        aql_query: "Sent _i_ NP",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Value(TestExportDataValue::CorpusAnno {
                anno_key: ("", "language"),
            })),
            Data(Value(TestExportDataValue::DocumentAnno {
                anno_key: ("annis", "doc"),
            })),
            Data(Value(TestExportDataValue::MatchNodeAnno {
                anno_key: ("exmaralda", "Inf-Stat"),
                index: 1,
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 10,
                right_context: 10,
                primary_node_indices: Some(&[1, 0]),
            })),
        ],
    }
    pcc2_no_context: {
        corpus_paths: ["pcc2_v7_relANNIS.zip"],
        corpus_names: ["pcc2"],
        aql_query: "Sent _i_ NP",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 0,
                right_context: 0,
                primary_node_indices: Some(&[]),
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 0,
                right_context: 0,
                primary_node_indices: Some(&[1]),
            })),
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 0,
                right_context: 0,
                primary_node_indices: Some(&[0, 1]),
            })),
        ],
    }
    nocoverage: {
        corpus_paths: ["nocoverage.demo_graphml.zip"],
        corpus_names: ["nocoverage.demo"],
        aql_query: "tok=\"no\"",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Text(TestExportDataText {
                segmentation: None,
                anno_key: Default,
                left_context: 2,
                right_context: 2,
                primary_node_indices: None,
            })),
        ],
    }
    nondefaultsegmentation: {
        corpus_paths: ["nondefaultsegmentation.demo_graphml.zip"],
        corpus_names: ["nondefaultsegmentation.demo"],
        aql_query: "norm",
        query_language: AQL,
        export_columns: [
            Number,
            Data(Text(TestExportDataText {
                segmentation: Some("norm"),
                anno_key: Default,
                left_context: 2,
                right_context: 2,
                primary_node_indices: None,
            })),
        ],
    }
}

#[test]
fn export_cancelled_before_matches_found() {
    let db_dir = Path::new(DB_DIR).join("export_cancelled_before_matches_found");

    let _ = fs::remove_dir_all(&db_dir);
    let storage = Storage::from_db_dir(db_dir).unwrap();

    fs::create_dir_all(Path::new(OUTPUT_DIR)).unwrap();
    let output_file = Path::new(OUTPUT_DIR).join("export_cancelled_before_matches_found.csv");
    let _ = fs::remove_file(&output_file);

    storage
        .import_corpora(
            vec![Path::new(DATA_DIR).join("subtok.demo_relANNIS.zip")],
            |_| (),
            || false,
        )
        .unwrap();

    let result = storage.export_matches(
        ExportConfig {
            corpus_names: vec!["subtok.demo".into()],
            aql_query: "tok".into(),
            query_language: QueryLanguage::AQL,
            format: ExportFormat::Csv(CsvExportConfig {
                columns: vec![TableExportColumn::Number],
            }),
        },
        &output_file,
        |_| (),
        || true,
    );

    assert_matches!(result, Err(AnnimateError::Cancelled));
    assert!(!output_file.try_exists().unwrap());
}

#[test]
fn export_cancelled_after_matches_found() {
    let db_dir = Path::new(DB_DIR).join("export_cancelled_after_matches_found");

    let _ = fs::remove_dir_all(&db_dir);
    let storage = Storage::from_db_dir(db_dir).unwrap();

    fs::create_dir_all(Path::new(OUTPUT_DIR)).unwrap();
    let output_file = Path::new(OUTPUT_DIR).join("export_cancelled_after_matches_found.csv");
    let _ = fs::remove_file(&output_file);

    storage
        .import_corpora(
            vec![Path::new(DATA_DIR).join("subtok.demo_relANNIS.zip")],
            |_| (),
            || false,
        )
        .unwrap();

    let cancel_requested = Cell::new(false);

    let result = storage.export_matches(
        ExportConfig {
            corpus_names: vec!["subtok.demo".into()],
            aql_query: "tok".into(),
            query_language: QueryLanguage::AQL,
            format: ExportFormat::Csv(CsvExportConfig {
                columns: vec![TableExportColumn::Number],
            }),
        },
        &output_file,
        |event| {
            if let ExportStatusEvent::MatchesExported { count, .. } = event
                && count == 0
            {
                cancel_requested.set(true);
            }
        },
        || cancel_requested.get(),
    );

    assert_matches!(result, Err(AnnimateError::Cancelled));
    assert!(!output_file.try_exists().unwrap());
}

#[derive(Serialize)]
struct TestData {
    corpus_paths: &'static [&'static str],
    corpus_names: &'static [&'static str],
    aql_query: &'static str,
    query_language: QueryLanguage,
    export_columns: Vec<TestTableExportColumn>,
}

#[derive(Clone, Serialize)]
enum TestTableExportColumn {
    Number,
    Data(TestExportData),
}

#[derive(Clone, Serialize)]
enum TestExportData {
    Value(TestExportDataValue),
    Text(TestExportDataText),
}

#[derive(Clone, Serialize)]
enum TestExportDataValue {
    CorpusAnno {
        anno_key: (&'static str, &'static str),
    },
    DocumentAnno {
        anno_key: (&'static str, &'static str),
    },
    MatchNodeAnno {
        anno_key: (&'static str, &'static str),
        index: usize,
    },
    EdgeAnno {
        edge_type: (ExportableEdgeComponentType, &'static str),
        anno_key: (&'static str, &'static str),
        source_node_index: usize,
        target_node_index: usize,
    },
    QueryNodeProperty {
        query_node_property_key: TestQueryNodePropertyKey,
        match_node_index: usize,
    },
}

#[derive(Clone, Serialize)]
enum TestQueryNodePropertyKey {
    Fragment,
    Variable,
}

#[derive(Clone, Serialize)]
struct TestExportDataText {
    segmentation: Option<&'static str>,
    anno_key: TestAnnoKeyOrDefault,
    left_context: usize,
    right_context: usize,
    primary_node_indices: Option<&'static [usize]>,
}

#[derive(Clone, Serialize)]
enum TestAnnoKeyOrDefault {
    AnnoKey((&'static str, &'static str)),
    Default,
}

impl From<TestTableExportColumn> for TableExportColumn {
    fn from(column: TestTableExportColumn) -> Self {
        match column {
            TestTableExportColumn::Number => TableExportColumn::Number,
            TestTableExportColumn::Data(data) => TableExportColumn::Data(match data {
                TestExportData::Value(TestExportDataValue::CorpusAnno {
                    anno_key: (ns, name),
                }) => ExportData::Value(ExportDataValue::CorpusAnno {
                    anno_key: AnnoKey {
                        ns: ns.into(),
                        name: name.into(),
                    },
                }),
                TestExportData::Value(TestExportDataValue::DocumentAnno {
                    anno_key: (ns, name),
                }) => ExportData::Value(ExportDataValue::DocumentAnno {
                    anno_key: AnnoKey {
                        ns: ns.into(),
                        name: name.into(),
                    },
                }),
                TestExportData::Value(TestExportDataValue::MatchNodeAnno {
                    anno_key: (ns, name),
                    index,
                }) => ExportData::Value(ExportDataValue::MatchNodeAnno {
                    anno_key: AnnoKey {
                        ns: ns.into(),
                        name: name.into(),
                    },
                    index,
                }),
                TestExportData::Value(TestExportDataValue::EdgeAnno {
                    edge_type: (ctype, component_name),
                    anno_key: (ns, anno_name),
                    source_node_index,
                    target_node_index,
                }) => ExportData::Value(ExportDataValue::EdgeAnno {
                    edge_type: EdgeType {
                        ctype,
                        name: component_name.into(),
                    },
                    anno_key: AnnoKey {
                        ns: ns.into(),
                        name: anno_name.into(),
                    },
                    source_node_index,
                    target_node_index,
                }),
                TestExportData::Value(TestExportDataValue::QueryNodeProperty {
                    query_node_property_key,
                    match_node_index,
                }) => ExportData::Value(ExportDataValue::QueryNodeProperty {
                    query_node_property_key: query_node_property_key.into(),
                    match_node_index,
                }),
                TestExportData::Text(TestExportDataText {
                    segmentation,
                    anno_key,
                    left_context,
                    right_context,
                    primary_node_indices,
                }) => ExportData::Text(ExportDataText {
                    segmentation: segmentation.map(|s| s.into()),
                    left_context,
                    right_context,
                    anno_key: match anno_key {
                        TestAnnoKeyOrDefault::AnnoKey((ns, name)) => {
                            AnnoKeyOrDefault::AnnoKey(AnnoKey {
                                ns: ns.into(),
                                name: name.into(),
                            })
                        }
                        TestAnnoKeyOrDefault::Default => AnnoKeyOrDefault::Default,
                    },
                    primary_node_indices: primary_node_indices.map(Into::into),
                }),
            }),
        }
    }
}

impl From<TestQueryNodePropertyKey> for QueryNodePropertyKey {
    fn from(test_query_node_property_key: TestQueryNodePropertyKey) -> Self {
        match test_query_node_property_key {
            TestQueryNodePropertyKey::Fragment => QueryNodePropertyKey::Fragment,
            TestQueryNodePropertyKey::Variable => QueryNodePropertyKey::Variable,
        }
    }
}
