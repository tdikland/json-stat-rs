use json_stat_rs;
use std::fs::File;

/// Demonstrates type-safe link handling for Collections
#[test]
fn collection_link_items() {
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();

    // Type-safe access to collection
    let collection = stats.as_collection().unwrap();

    // Type-safe access to link structure
    let link = collection.link.as_ref().unwrap();

    // Pattern match on the Link enum
    match link {
        json_stat_rs::model::Link::Items { item: items } => {
            assert_eq!(items.len(), 8);

            // Check first item
            let first_item = &items[0];
            assert_eq!(first_item.class.as_deref(), Some("dataset"));
            assert_eq!(
                first_item.href.as_deref(),
                Some("https://json-stat.org/samples/oecd.json")
            );
            assert_eq!(
                first_item.label.as_deref(),
                Some("Unemployment rate in the OECD countries 2003-2014")
            );
        }
        _ => panic!("Expected Items variant"),
    }
}

/// Demonstrates type-safe link handling for embedded datasets in collections
#[test]
fn collection_with_embedded_datasets() {
    let file = File::open("tests/data/oecd-canada-col.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();

    let collection = stats.as_collection().unwrap();
    let link = collection.link.as_ref().unwrap();

    match link {
        json_stat_rs::model::Link::Items { item: items } => {
            // First item is an embedded dataset with all fields
            let embedded_dataset = &items[0];
            assert_eq!(embedded_dataset.class.as_deref(), Some("dataset"));

            // Has embedded dataset fields
            assert!(embedded_dataset.id.is_some());
            assert!(embedded_dataset.size.is_some());
            assert!(embedded_dataset.dimension.is_some());
            assert!(embedded_dataset.value.is_some());

            // Can access dataset metadata
            let id = embedded_dataset.id.as_ref().unwrap();
            let size = embedded_dataset.size.as_ref().unwrap();
            assert_eq!(id.len(), size.len(), "ID and size should match");
        }
        _ => panic!("Expected Items variant"),
    }
}

/// Demonstrates type-safe alternate link handling
#[test]
fn dimension_alternate_links() {
    let file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();

    let dataset = stats.as_dataset().unwrap();

    // Access the sex dimension which has an alternate link
    let sex_dimension = dataset.dimension.get("sex").unwrap();

    // Type-safe access to link
    let link = sex_dimension.link.as_ref().unwrap();

    // Pattern match on Link enum
    match link {
        json_stat_rs::model::Link::Alternate {
            alternate: alternates,
        } => {
            assert_eq!(alternates.len(), 1);

            // Type-safe access to alternate properties
            let alt = &alternates[0];
            assert_eq!(alt.link_type, "text/html");
            assert_eq!(
                alt.href,
                "http://www.statcan.gc.ca/concepts/definitions/class-sex-eng.htm"
            );
        }
        _ => panic!("Expected Alternate variant"),
    }
}

/// Demonstrates type-safe alternate link in dataset-level link
#[test]
fn dataset_alternate_links() {
    let file = File::open("tests/data/galicia.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();

    let dataset = stats.as_dataset().unwrap();

    // Dataset has a link with alternate representations
    let link = dataset.link.as_ref().unwrap();

    match link {
        json_stat_rs::model::Link::Alternate {
            alternate: alternates,
        } => {
            assert_eq!(alternates.len(), 1);
            let csv_link = &alternates[0];
            assert_eq!(csv_link.link_type, "text/csv");
            assert_eq!(csv_link.href, "https://json-stat.org/samples/galicia.csv");
        }
        _ => panic!("Expected Alternate variant"),
    }
}

/// Shows that link enum variants are mutually exclusive
#[test]
fn link_variants() {
    // Collection has Items links
    let file = File::open("tests/data/collection.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let collection = stats.as_collection().unwrap();
    let link = collection.link.as_ref().unwrap();
    assert!(matches!(link, json_stat_rs::model::Link::Items { .. }));

    // Dimension can have Alternate links
    let file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(file).unwrap();
    let dataset = stats.as_dataset().unwrap();
    let sex_dim = dataset.dimension.get("sex").unwrap();
    let dim_link = sex_dim.link.as_ref().unwrap();
    assert!(matches!(
        dim_link,
        json_stat_rs::model::Link::Alternate { .. }
    ));
}
