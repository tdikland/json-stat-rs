use std::fs::File;
use json_stat_rs;

/// Demonstrates the type-safe enum-based JSON-Stat model
#[test]
fn demonstrate_type_safety() {
    // Parse a dataset
    let file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    
    // Pattern matching on the enum ensures we handle all cases
    match stats.is_dataset() {
        true => {
            // Type-safe access to dataset-specific fields
            let dataset = stats.as_dataset().unwrap();
            assert!(!dataset.id.is_empty());
            assert!(!dataset.size.is_empty());
            
            // Can convert to rows
            let rows = stats.to_json_rows();
            assert!(rows.len() > 0);
        }
        false => {
            panic!("Expected a dataset");
        }
    }
}

#[test]
fn demonstrate_collection_handling() {
    // Parse a collection
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    
    // Type-safe check
    assert!(stats.is_collection());
    
    // Type-safe access to collection-specific fields
    let collection = stats.as_collection().unwrap();
    assert!(collection.label.is_some());
    
    // Collections don't have rows - returns empty vec
    let rows = stats.to_json_rows();
    assert_eq!(rows.len(), 0);
}

#[test]
fn demonstrate_safe_conversions() {
    // Dataset file
    let dataset_file = File::open("tests/data/canada.json").unwrap();
    let dataset_stats = json_stat_rs::from_reader(dataset_file).unwrap();
    
    // Collection file
    let collection_file = File::open("tests/data/collection.json").unwrap();
    let collection_stats = json_stat_rs::from_reader(collection_file).unwrap();
    
    // Type-safe access - collections can't be accessed as datasets
    assert!(dataset_stats.as_dataset().is_some());
    assert!(dataset_stats.as_collection().is_none());
    
    assert!(collection_stats.as_collection().is_some());
    assert!(collection_stats.as_dataset().is_none());
    
    // into_dataset returns None for non-datasets
    assert!(collection_stats.into_dataset().is_none());
}

#[test]
fn all_classes_have_common_fields() {
    let files = vec![
        ("tests/data/canada.json", true, false, false),
        ("tests/data/collection.json", false, true, false),
    ];
    
    for (file_path, is_dataset, is_collection, is_dimension) in files {
        let file = File::open(file_path).unwrap();
        let stats = json_stat_rs::from_reader(file).unwrap();
        
        // All classes have version and label
        assert!(stats.version() == &json_stat_rs::model::Version::V2_0);
        assert!(stats.label().is_some());
        
        // Type checks work
        assert_eq!(stats.is_dataset(), is_dataset);
        assert_eq!(stats.is_collection(), is_collection);
        assert_eq!(stats.is_dimension(), is_dimension);
    }
}

