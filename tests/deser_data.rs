use std::{fs::File, path::Path};

use json_stat_rs::model::JsonStatModel;

#[test]
fn debug() {
    let file = File::open("tests/data/collection.json").unwrap();
    let res = serde_json::from_reader::<_, JsonStatModel>(file);
    println!("{:?}", res.unwrap());
}

#[test]
fn deser_canada() {
    assert_deser_json_stat("tests/data/canada.json");
}

#[test]
fn deser_collection() {
    assert_deser_json_stat("tests/data/collection.json");
}

#[test]
fn deser_galicia() {
    assert_deser_json_stat("tests/data/galicia.json");
}

#[test]
fn deser_hierarchy() {
    assert_deser_json_stat("tests/data/hierarchy.json");
}

#[test]
fn deser_oecd_canada_col() {
    assert_deser_json_stat("tests/data/oecd-canada-col.json");
}

#[test]
fn deser_oecd() {
    assert_deser_json_stat("tests/data/oecd.json");
}

#[test]
fn deser_order() {
    assert_deser_json_stat("tests/data/order.json");
}

#[test]
fn deser_us_gsp() {
    assert_deser_json_stat("tests/data/us-gsp.json");
}

#[test]
fn deser_us_labor() {
    assert_deser_json_stat("tests/data/us-labor.json");
}

#[test]
fn deser_us_unr() {
    assert_deser_json_stat("tests/data/us-unr.json");
}

fn assert_deser_json_stat<P: AsRef<Path>>(path: P) {
    let file = File::open(path).unwrap();
    let res = serde_json::from_reader::<_, JsonStatModel>(file);
    assert!(res.is_ok());
}
