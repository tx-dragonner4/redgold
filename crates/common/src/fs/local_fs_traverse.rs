use redgold_schema::{ErrorInfoContext, RgResult};
use redgold_schema::observability::errors::EnhanceErrorInfo;
use std::path::{Path, PathBuf};

pub trait ListDir {
    fn list(&self) -> RgResult<Vec<PathBuf>>;
}

impl<T: AsRef<Path>> ListDir for T {
    fn list(&self) -> RgResult<Vec<PathBuf>> {
        let path = self.as_ref();
        let entries = std::fs::read_dir(path)
            .error_info("Failed to read directory")
            .with_detail("path", path.display().to_string())?;
        
        let paths = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .collect();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_list_dir() {
        // Create a temporary test directory
        let test_dir = PathBuf::from("target").join("list_dir_test");
        fs::create_dir_all(&test_dir).unwrap();
        
        // Create some test files and directories
        fs::write(test_dir.join("file1.txt"), "").unwrap();
        fs::write(test_dir.join("file2.txt"), "").unwrap();
        fs::create_dir(test_dir.join("subdir")).unwrap();
        
        // Test listing
        let paths = test_dir.list().unwrap();
        assert_eq!(paths.len(), 3);
        
        // Clean up
        fs::remove_dir_all(&test_dir).unwrap();
    }
}