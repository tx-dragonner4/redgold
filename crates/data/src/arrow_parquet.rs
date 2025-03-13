use std::path::PathBuf;
use std::sync::Arc;

use arrow_array::{Array, RecordBatch};
use arrow::datatypes::{FieldRef, Schema};
use serde::{Serialize, Deserialize};

use redgold_schema::{ErrorInfoContext, RgResult};
use redgold_schema::arrow_ser::{ArrowSerHelper, ArrowColSerHelper, ArrowDeserHelper};

// Traits for Parquet operations
pub trait ArrowParquetHelper {
    fn to_parquet(&self, path: PathBuf) -> RgResult<()>;
}

pub trait PathBufParquetHelper {
    fn read_parquet_to_record_batch(&self) -> RgResult<RecordBatch>;
    fn read_parquet<T: for<'de> Deserialize<'de>>(&self) -> RgResult<Vec<T>>;
}

// Implementation for ArrowParquetHelper
impl<T: Serialize + ArrowSerHelper> ArrowParquetHelper for Vec<T> {
    fn to_parquet(&self, path: PathBuf) -> RgResult<()> {
        // Use the ArrowColSerHelper trait to convert to a record batch
        let batch = ArrowColSerHelper::to_record_batch(self)?;
        write_record_batch_to_parquet(&batch, path)
    }
}

// Implementation for PathBufParquetHelper
impl PathBufParquetHelper for PathBuf {
    fn read_parquet_to_record_batch(&self) -> RgResult<RecordBatch> {
        read_record_batch_from_parquet(self.clone())
    }

    fn read_parquet<T: for<'de> Deserialize<'de>>(&self) -> RgResult<Vec<T>> {
        // Read the batch and then convert it to the desired type
        let batch = self.read_parquet_to_record_batch()?;
        
        // Use the ArrowDeserHelper trait to convert from a record batch
        Vec::<T>::from_record_batch(&batch)
    }
}

// Standalone functions for Parquet operations
pub fn write_record_batch_to_parquet(batch: &RecordBatch, path: PathBuf) -> RgResult<()> {
    use std::fs::File;
    use parquet::arrow::ArrowWriter;
    use parquet::file::properties::WriterProperties;

    let schema = batch.schema();
    let file = File::create(path).error_info("Failed to create parquet file")?;
    let props = WriterProperties::builder().build();
    let mut writer = ArrowWriter::try_new(file, schema.clone(), Some(props))
        .error_info("Failed to create arrow writer")?;

    writer.write(batch).error_info("Failed to write batch to parquet")?;
    writer.close().error_info("Failed to close parquet writer")?;
    
    Ok(())
}

pub fn read_record_batch_from_parquet(path: PathBuf) -> RgResult<RecordBatch> {
    use std::fs::File;
    use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;

    let file = File::open(path).error_info("Failed to open parquet file")?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)
        .error_info("Failed to create parquet reader builder")?;
    
    let mut reader = builder.build().error_info("Failed to build parquet reader")?;
    let batch = reader.next()
        .ok_or_else(|| redgold_schema::error_info("No record batch in parquet file"))?
        .error_info("Failed to read record batch from parquet")?;
    
    Ok(batch)
}

pub fn write_arrays_to_parquet(arrays: &[Arc<dyn Array>], fields: &[FieldRef], path: PathBuf) -> RgResult<()> {
    let schema = Schema::new(fields.to_vec());
    let batch = RecordBatch::try_new(Arc::new(schema), arrays.to_vec())
        .error_info("Failed to create record batch from arrays")?;
    
    write_record_batch_to_parquet(&batch, path)
}

pub fn read_arrays_from_parquet(path: PathBuf) -> RgResult<(Vec<Arc<dyn Array>>, Vec<FieldRef>)> {
    let batch = read_record_batch_from_parquet(path)?;
    let schema = batch.schema();
    let fields = schema.fields().to_vec();
    let arrays = batch.columns().to_vec();
    
    Ok((arrays, fields))
}

#[cfg(test)]
mod tests {
    use super::*;
    use redgold_schema::structs::Transaction;
    use std::env::temp_dir;
    use redgold_schema::arrow_ser::ArrowColSerHelper;
    use redgold_schema::arrow_ser::ArrowDeserHelper;
    use redgold_schema::arrow_ser::ArrowSerHelper;

    #[test]
    fn test_parquet_operations() {
        // Test with a Transaction
        let tx = Transaction::sample();
        let txs = vec![tx.clone()];
        
        // Test Parquet write/read
        let temp_path = temp_dir().join("test_transaction.parquet");
        
        // Test writing to Parquet
        txs.to_parquet(temp_path.clone()).unwrap();
        
        // Test reading from Parquet
        let txs_from_parquet: Vec<Transaction> = temp_path.read_parquet().unwrap();
        assert_eq!(txs, txs_from_parquet);
        
        // Test standalone functions
        let batch = txs.to_record_batch().unwrap();
        let temp_path2 = temp_dir().join("test_transaction2.parquet");
        write_record_batch_to_parquet(&batch, temp_path2.clone()).unwrap();
        
        let batch_from_parquet = read_record_batch_from_parquet(temp_path2.clone()).unwrap();
        let txs_from_parquet2: Vec<Transaction> = Vec::from_record_batch(&batch_from_parquet).unwrap();
        assert_eq!(txs, txs_from_parquet2);
        
        // Test arrays to/from Parquet
        let txs_arrow = txs.to_arrow().unwrap();
        let temp_path3 = temp_dir().join("test_transaction3.parquet");
        write_arrays_to_parquet(&txs_arrow, &Transaction::arrow_fields().unwrap(), temp_path3.clone()).unwrap();
        
        let (arrays_from_parquet, fields_from_parquet) = read_arrays_from_parquet(temp_path3).unwrap();
        let txs_from_arrays: Vec<Transaction> = Vec::from_arrow(&arrays_from_parquet, &fields_from_parquet).unwrap();
        assert_eq!(txs, txs_from_arrays);
    }
}
