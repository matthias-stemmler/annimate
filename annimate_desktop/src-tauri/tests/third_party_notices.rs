use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Notices {
    annimate_version: String,
}

/// Makes sure that the release workflow has updated the file
#[test]
fn notices_are_from_current_version() {
    let notices: Notices =
        serde_json::from_str(include_str!("../../third-party-notices/notices.json")).unwrap();

    assert_eq!(notices.annimate_version, env!("CARGO_PKG_VERSION"));
}
