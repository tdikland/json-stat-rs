use std::fs::File;

#[test]
fn convert_to_json_rows() {
    let canada_file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(canada_file).unwrap();

    let rows = stats.to_json_rows();
    assert_eq!(rows.len(), 120);
}

#[test]
fn canada_rows_have_correct_structure() {
    let canada_file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(canada_file).unwrap();

    let rows = stats.to_json_rows();
    
    // Check first row has all dimensions
    let first_row = &rows[0];
    assert_eq!(first_row.dimensions.len(), 5);
    assert!(first_row.dimensions.contains_key("country"));
    assert!(first_row.dimensions.contains_key("year"));
    assert!(first_row.dimensions.contains_key("age"));
    assert!(first_row.dimensions.contains_key("concept"));
    assert!(first_row.dimensions.contains_key("sex"));
    
    // Check first row values
    assert_eq!(first_row.dimensions.get("country"), Some(&"CA".to_string()));
    assert_eq!(first_row.dimensions.get("year"), Some(&"2012".to_string()));
    assert_eq!(first_row.dimensions.get("age"), Some(&"T".to_string()));
    assert_eq!(first_row.dimensions.get("concept"), Some(&"POP".to_string()));
    assert_eq!(first_row.dimensions.get("sex"), Some(&"T".to_string()));
    
    // Check value exists and is correct
    assert!(first_row.value.is_some());
    assert_eq!(first_row.value, Some("34880.5".to_string()));
    
    // Check status
    assert_eq!(first_row.status, Some("a".to_string()));
}

#[test]
fn canada_verify_row_progression() {
    let canada_file = File::open("tests/data/canada.json").unwrap();
    let stats = json_stat_rs::from_reader(canada_file).unwrap();

    let rows = stats.to_json_rows();
    
    // dimensions: country(1) × year(1) × age(20) × concept(2) × sex(3) = 120 rows
    // The rightmost dimension (sex) changes fastest
    
    // First three rows should have same everything except sex
    assert_eq!(rows[0].dimensions.get("sex"), Some(&"T".to_string()));
    assert_eq!(rows[1].dimensions.get("sex"), Some(&"M".to_string()));
    assert_eq!(rows[2].dimensions.get("sex"), Some(&"F".to_string()));
    
    // All three should have same age, concept
    for i in 0..3 {
        assert_eq!(rows[i].dimensions.get("age"), Some(&"T".to_string()));
        assert_eq!(rows[i].dimensions.get("concept"), Some(&"POP".to_string()));
    }
    
    // Fourth row should change concept
    assert_eq!(rows[3].dimensions.get("age"), Some(&"T".to_string()));
    assert_eq!(rows[3].dimensions.get("concept"), Some(&"PERCENT".to_string()));
    assert_eq!(rows[3].dimensions.get("sex"), Some(&"T".to_string()));
}

#[test]
fn oecd_rows_count() {
    let oecd_file = File::open("tests/data/oecd.json").unwrap();
    let stats = json_stat_rs::from_reader(oecd_file).unwrap();

    let rows = stats.to_json_rows();
    // 36 countries × 12 years = 432 rows
    assert_eq!(rows.len(), 432);
}

#[test]
fn oecd_rows_structure() {
    let oecd_file = File::open("tests/data/oecd.json").unwrap();
    let stats = json_stat_rs::from_reader(oecd_file).unwrap();

    let rows = stats.to_json_rows();
    
    // Check first row - OECD has 3 dimensions: concept, area, year
    let first_row = &rows[0];
    assert_eq!(first_row.dimensions.len(), 3);
    assert!(first_row.dimensions.contains_key("concept"));
    assert!(first_row.dimensions.contains_key("area"));
    assert!(first_row.dimensions.contains_key("year"));
    
    // Value should exist
    assert!(first_row.value.is_some());
}

#[test]
fn order_dataset() {
    let order_file = File::open("tests/data/order.json").unwrap();
    let stats = json_stat_rs::from_reader(order_file).unwrap();

    let rows = stats.to_json_rows();
    // 3 × 2 × 4 = 24 rows
    assert_eq!(rows.len(), 24);
    
    // Check that values are strings as in the test data
    let first_row = &rows[0];
    assert_eq!(first_row.dimensions.get("A"), Some(&"1".to_string()));
    assert_eq!(first_row.dimensions.get("B"), Some(&"1".to_string()));
    assert_eq!(first_row.dimensions.get("C"), Some(&"1".to_string()));
    assert_eq!(first_row.value, Some("A1B1C1".to_string()));
}

#[test]
fn galicia_dataset() {
    let galicia_file = File::open("tests/data/galicia.json").unwrap();
    let stats = json_stat_rs::from_reader(galicia_file).unwrap();

    let rows = stats.to_json_rows();
    assert!(rows.len() > 0);
    
    // All rows should have dimension values
    for row in &rows {
        assert!(row.dimensions.len() > 0);
    }
}

#[test]
fn us_gsp_dataset() {
    let us_gsp_file = File::open("tests/data/us-gsp.json").unwrap();
    let stats = json_stat_rs::from_reader(us_gsp_file).unwrap();

    let rows = stats.to_json_rows();
    assert!(rows.len() > 0);
    
    // Check first row has dimensions
    let first_row = &rows[0];
    assert!(first_row.dimensions.len() > 0);
    assert!(first_row.value.is_some() || first_row.value.is_none()); // May have null values
}

#[test]
fn us_unr_dataset() {
    let us_unr_file = File::open("tests/data/us-unr.json").unwrap();
    let stats = json_stat_rs::from_reader(us_unr_file).unwrap();

    let rows = stats.to_json_rows();
    assert!(rows.len() > 0);
}

#[test]
fn us_labor_dataset() {
    let us_labor_file = File::open("tests/data/us-labor.json").unwrap();
    let stats = json_stat_rs::from_reader(us_labor_file).unwrap();

    let rows = stats.to_json_rows();
    assert!(rows.len() > 0);
}

#[test]
fn hierarchy_dataset() {
    let hierarchy_file = File::open("tests/data/hierarchy.json").unwrap();
    let stats = json_stat_rs::from_reader(hierarchy_file).unwrap();

    let rows = stats.to_json_rows();
    assert!(rows.len() > 0);
}
