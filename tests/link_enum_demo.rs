use std::fs::File;
use json_stat_rs;

/// Demonstrates the type-safe Link enum for different use cases
#[test]
fn link_enum_exhaustive_matching() {
    // Parse different file types
    let collection_file = File::open("tests/data/collection.json").unwrap();
    let collection_stats = json_stat_rs::from_reader(collection_file).unwrap();
    
    let dataset_file = File::open("tests/data/galicia.json").unwrap();
    let dataset_stats = json_stat_rs::from_reader(dataset_file).unwrap();
    
    // Type-safe exhaustive matching on Link enum
    let collection = collection_stats.as_collection().unwrap();
    if let Some(link) = &collection.link {
        match link {
            json_stat_rs::model::Link::Items { item } => {
                println!("Collection with {} items", item.len());
                // Compiler ensures we handle Items variant
            }
            json_stat_rs::model::Link::Alternate { alternate } => {
                println!("Has {} alternate representations", alternate.len());
                // Compiler ensures we handle Alternate variant
            }
        }
    }
    
    // Same pattern for dataset
    let dataset = dataset_stats.as_dataset().unwrap();
    if let Some(link) = &dataset.link {
        match link {
            json_stat_rs::model::Link::Items { item } => {
                println!("Dataset with {} linked items", item.len());
            }
            json_stat_rs::model::Link::Alternate { alternate } => {
                println!("Dataset available in {} formats", alternate.len());
            }
        }
    }
}

/// Demonstrates that Items and Alternate are mutually exclusive
#[test]
fn link_variants_are_exclusive() {
    // Collections use Items variant
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let collection = stats.as_collection().unwrap();
    
    if let Some(link) = &collection.link {
        // Pattern matching ensures only one variant is active
        match link {
            json_stat_rs::model::Link::Items { item } => {
                assert!(item.len() > 0);
                // Cannot access 'alternate' here - it doesn't exist!
            }
            json_stat_rs::model::Link::Alternate { .. } => {
                panic!("Collections should have Items, not Alternate");
            }
        }
    }
}

/// Demonstrates type-safe access to collection items
#[test]
fn type_safe_collection_items() {
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let collection = stats.as_collection().unwrap();
    
    if let Some(json_stat_rs::model::Link::Items { item }) = &collection.link {
        // Direct destructuring in if-let pattern
        for link_item in item {
            println!("Item: {:?} at {:?}", 
                link_item.class, 
                link_item.href
            );
            
            // Type-safe check for embedded vs reference
            if link_item.value.is_some() {
                println!("  This is an embedded dataset");
            } else {
                println!("  This is a reference");
            }
        }
    }
}

/// Demonstrates type-safe access to alternate links
#[test]
fn type_safe_alternate_links() {
    let file = File::open("tests/data/galicia.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let dataset = stats.as_dataset().unwrap();
    
    if let Some(json_stat_rs::model::Link::Alternate { alternate }) = &dataset.link {
        // Direct destructuring gives us the Vec<AlternateLink>
        for alt in alternate {
            println!("Available as {} at {}", alt.link_type, alt.href);
            
            // Type-safe field access
            match alt.link_type.as_str() {
                "text/csv" => println!("  CSV format available"),
                "text/html" => println!("  HTML documentation available"),
                _ => println!("  Other format: {}", alt.link_type),
            }
        }
    }
}

/// Demonstrates using helper functions with Link enum
#[test]
fn link_helper_functions() {
    fn count_collection_items(link: &json_stat_rs::model::Link) -> usize {
        match link {
            json_stat_rs::model::Link::Items { item } => item.len(),
            _ => 0,
        }
    }
    
    fn has_csv_alternate(link: &json_stat_rs::model::Link) -> bool {
        match link {
            json_stat_rs::model::Link::Alternate { alternate } => {
                alternate.iter().any(|alt| alt.link_type == "text/csv")
            }
            _ => false,
        }
    }
    
    // Test with collection
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let collection = stats.as_collection().unwrap();
    
    if let Some(link) = &collection.link {
        assert_eq!(count_collection_items(link), 8);
        assert!(!has_csv_alternate(link));
    }
    
    // Test with dataset
    let file = File::open("tests/data/galicia.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let dataset = stats.as_dataset().unwrap();
    
    if let Some(link) = &dataset.link {
        assert_eq!(count_collection_items(link), 0);
        assert!(has_csv_alternate(link));
    }
}

/// Demonstrates impossible states are prevented at compile time
#[test]
fn compile_time_safety() {
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let collection = stats.as_collection().unwrap();
    
    if let Some(link) = &collection.link {
        // With the old struct design, you could have:
        // - Both item and alternate set (ambiguous)
        // - Neither set (empty link)
        // - One set with Some and other with None (confusing)
        
        // With enum, you can ONLY have:
        match link {
            json_stat_rs::model::Link::Items { item } => {
                // item is ALWAYS present, NEVER empty enum variant
                assert!(item.len() > 0);
            }
            json_stat_rs::model::Link::Alternate { alternate } => {
                // alternate is ALWAYS present, NEVER empty enum variant
                assert!(alternate.len() > 0);
            }
        }
        // No other possibilities exist!
    }
}

