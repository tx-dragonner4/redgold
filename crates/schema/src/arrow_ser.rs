use std::sync::Arc;

use crate::{helpers::easy_json::EasyJson, structs::{Hash, Input, Transaction, UtxoId}, tx_schema_validate, ErrorInfoContext, RgResult};
use arrow_array::{Array, RecordBatch};
use serde_arrow::schema::{Overwrites, SchemaLike, SerdeArrowSchema, TracingOptions};


use arrow::datatypes::{FieldRef, Schema};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct Record {
    a: Option<f32>,
    b: u64,
}


pub trait ArrowSerHelper {
    fn arrow_fields() -> RgResult<Vec<FieldRef>>;
}

pub trait ArrowColSerHelper {
    fn to_record_batch(&self) -> RgResult<RecordBatch>;
    fn to_arrow(&self) -> RgResult<Vec<Arc<dyn Array>>>;
}

pub trait ArrowDeserHelper<T: for<'de> Deserialize<'de>> {
    fn from_record_batch(batch: &RecordBatch) -> RgResult<Vec<T>>;
    fn from_arrow(arrays: &[Arc<dyn Array>], fields: &[FieldRef]) -> RgResult<Vec<T>>;
}

impl<T: for<'de> Deserialize<'de>> ArrowSerHelper for T {
    fn arrow_fields() -> RgResult<Vec<FieldRef>> {
        let fields = Vec::<FieldRef>::from_type::<T>(
            TracingOptions::default()
        ).error_info("arrow fields error")?;
        Ok(fields)
    }
}

fn check_for_empty_structs(fields: &[FieldRef], prefix: &str) {
    for field in fields {
        let full_name = if prefix.is_empty() {
            field.name().to_string()
        } else {
            format!("{}.{}", prefix, field.name())
        };
        
        match field.data_type() {
            arrow::datatypes::DataType::Struct(field_list) => {
                if field_list.is_empty() {
                    println!("Empty struct found: {}", full_name);
                } else {
                    // Recursively check nested structs
                    check_for_empty_structs(field_list, &full_name);
                }
            },
            // Check other complex types that might contain structs
            arrow::datatypes::DataType::List(inner) => {
                if let arrow::datatypes::DataType::Struct(field_list) = inner.data_type() {
                    if field_list.is_empty() {
                        println!("Empty struct found in list: {}", full_name);
                    } else {
                        check_for_empty_structs(field_list, &full_name);
                    }
                }
            },
            _ => {} // Other data types don't cause this issue
        }
    }
}

impl <T: Serialize + ArrowSerHelper> ArrowColSerHelper for Vec<T> {
    fn to_arrow(&self) -> RgResult<Vec<Arc<dyn Array>>> {
        let fields = T::arrow_fields()?;
        let arrays = serde_arrow::to_arrow(&fields, self)
        .error_info("to arrow ser error")?;
        Ok(arrays)
    }
    
    fn to_record_batch(&self) -> RgResult<RecordBatch> {
        let fields = T::arrow_fields()?;
        // Debug code to identify empty structs
        // println!("fields: {:?}", fields);
        // for field in &fields {
        //     if let arrow::datatypes::DataType::Struct(field_list) = field.data_type() {
        //         if field_list.is_empty() {
        //             println!("Empty struct found: {}", field.name());
        //             // You could return an error here with the field name
        //         }
        //     }
        // }
        check_for_empty_structs(&fields, "");
        let batch = serde_arrow::to_record_batch(&fields, &self)
        .error_info("to record batch error")?;

        Ok(batch)
    }
}

impl<T: for<'de> Deserialize<'de>> ArrowDeserHelper<T> for Vec<T> {
    fn from_record_batch(batch: &RecordBatch) -> RgResult<Vec<T>> {
        serde_arrow::from_record_batch(batch)
            .error_info("from record batch error")
    }

    fn from_arrow(arrays: &[Arc<dyn Array>], fields: &[FieldRef]) -> RgResult<Vec<T>> {
        serde_arrow::from_arrow(fields, arrays)
            .error_info("from arrow error")
    }
}


#[test]
pub fn test_arrow_ser() {
    // Test with a simple record
    let items = vec![
        Record { a: Some(1.0), b: 2},
        Record { a: Some(2.0), b: 3},
    ];

    let fields = Vec::<FieldRef>::from_type::<Record>(
        TracingOptions::default()).unwrap();
    let arrays = serde_arrow::to_arrow(&fields, &items).unwrap();

    // Test with a Transaction
    let tx = Transaction::sample();

    println!("tx: {}", tx.json_or());
    let txs = vec![tx.clone()];
    
    // Convert to Arrow
    let txs_arrow = txs.to_arrow().unwrap();
    let txs_batch = txs.to_record_batch().unwrap();

    
    // Test deserialization from Arrow arrays
    let txs_from_arrow: Vec<Transaction> = Vec::from_arrow(&txs_arrow, &Transaction::arrow_fields().unwrap()).unwrap();
    assert_eq!(txs, txs_from_arrow);
    
    // Test deserialization from RecordBatch
    let txs_from_batch: Vec<Transaction> = Vec::from_record_batch(&txs_batch).unwrap();
    assert_eq!(txs, txs_from_batch);
}
