use std::fs::File;
use json_stat_rs;

#[test]
fn test_dataset_class() {
    let file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    
    // Verify it's a dataset
    assert!(stats.is_dataset());
    assert!(!stats.is_collection());
    assert!(!stats.is_dimension());
    
    // Verify label
    assert_eq!(
        stats.label(),
        Some("Population by sex and age group. Canada. 2012")
    );
    
    // Verify we can convert to rows
    let rows = stats.to_json_rows();
    assert_eq!(rows.len(), 120);
    assert!(rows[0].dimensions.len() > 0);
}

#[test]
fn test_collection_class() {
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    
    // Verify it's a collection
    assert!(stats.is_collection());
    assert!(!stats.is_dataset());
    assert!(!stats.is_dimension());
    
    // Verify label
    assert_eq!(
        stats.label(),
        Some("JSON-stat Dataset Sample Collection")
    );
    
    // Collections don't convert to rows (returns empty vec)
    let rows = stats.to_json_rows();
    assert_eq!(rows.len(), 0);
}

#[test]
fn test_all_files_parse() {
    let test_files = vec![
        "tests/data/canada.json",
        "tests/data/collection.json",
        "tests/data/galicia.json",
        "tests/data/hierarchy.json",
        "tests/data/oecd-canada-col.json",
        "tests/data/oecd.json",
        "tests/data/order.json",
        "tests/data/us-gsp.json",
        "tests/data/us-labor.json",
        "tests/data/us-unr.json",
    ];
    
    for file_path in test_files {
        let file = File::open(file_path).unwrap();
        let result = json_stat_rs::from_reader(file);
        assert!(
            result.is_ok(),
            "Failed to parse {}: {:?}",
            file_path,
            result.err()
        );
    }
}

#[test]
fn test_class_detection() {
    // Dataset
    let file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    assert!(stats.is_dataset());
    assert!(stats.as_dataset().is_some());
    
    // Collection
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    assert!(stats.is_collection());
    assert!(stats.as_collection().is_some());
}

