use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::io::Cursor;
use uuid::Uuid;
use encoding_rs::WINDOWS_1252;

use crate::database::{DatabaseConnection, DatabaseResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvRowData {
    pub row_id: String,
    pub file_id: String,
    pub row_number: i32,
    pub data: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportSummary {
    pub batch_id: String,
    pub file_id: String,
    pub filename: String,
    pub row_count: i32,
    pub error_count: i32,
    pub warnings: Vec<String>,
}

#[derive(Debug)]
struct EncodingDetectionResult {
    content: String,
    encoding_used: &'static str,
    had_errors: bool,
    confidence: f32,
}

#[derive(Debug)]
pub struct ImportBatchData {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub source_path: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct ImportFileData {
    pub id: Uuid,
    pub import_batch_id: Uuid,
    pub file_name: String,
    pub file_path: String,
    pub file_size: i64,
    pub created_at: DateTime<Utc>,
}

fn detect_and_decode_file(file_path: &str) -> DatabaseResult<EncodingDetectionResult> {
    // Read raw file bytes
    let bytes = std::fs::read(file_path)
        .map_err(|e| crate::database::DatabaseError::Io(e))?;
    
    // Check for UTF-8 BOM first
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let content = std::str::from_utf8(&bytes[3..]);
        match content {
            Ok(s) => {
                return Ok(EncodingDetectionResult {
                    content: s.to_string(),
                    encoding_used: "UTF-8 (with BOM)",
                    had_errors: false,
                    confidence: 1.0,
                });
            }
            Err(_) => {
                // BOM present but invalid UTF-8, fall through to other encodings
            }
        }
    }
    
    // Try UTF-8 (without BOM)
    if let Ok(content) = std::str::from_utf8(&bytes) {
        return Ok(EncodingDetectionResult {
            content: content.to_string(),
            encoding_used: "UTF-8",
            had_errors: false,
            confidence: 1.0,
        });
    }
    
    // Try Windows-1252
    let (content_1252, _encoding_1252, had_errors_1252) = WINDOWS_1252.decode(&bytes);
    if !had_errors_1252 {
        return Ok(EncodingDetectionResult {
            content: content_1252.to_string(),
            encoding_used: "Windows-1252",
            had_errors: false,
            confidence: 0.9,
        });
    }
    
    // Try Latin-1 (ISO-8859-1) as fallback - this should always work since it maps all byte values
    let latin1 = encoding_rs::Encoding::for_label(b"latin1").unwrap();
    let (content_latin1, _, had_errors_latin1) = latin1.decode(&bytes);
    
    Ok(EncodingDetectionResult {
        content: content_latin1.to_string(),
        encoding_used: if had_errors_latin1 { "Latin-1 (with errors)" } else { "Latin-1" },
        had_errors: had_errors_latin1,
        confidence: if had_errors_latin1 { 0.3 } else { 0.7 },
    })
}

pub async fn import_csv_file(
    db: &DatabaseConnection,
    file_path: &str,
    batch_name: &str,
    batch_description: Option<&str>,
) -> DatabaseResult<ImportSummary> {
    let path = Path::new(file_path);
    let filename = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    
    // Begin transaction for entire import operation
    db.begin_transaction()?;
    
    // Create import batch
    let batch_id = Uuid::new_v4();
    let batch = ImportBatchData {
        id: batch_id,
        name: batch_name.to_string(),
        description: batch_description.map(|s| s.to_string()),
        source_path: file_path.to_string(),
        created_at: Utc::now(),
    };
    
    if let Err(e) = create_import_batch(db, &batch) {
        db.rollback_transaction()?;
        return Err(e);
    }
    
    // Get file size
    let file_size = match std::fs::metadata(file_path) {
        Ok(metadata) => metadata.len() as i64,
        Err(e) => {
            db.rollback_transaction()?;
            return Err(crate::database::DatabaseError::Io(e));
        }
    };
    
    // Detect file encoding before processing
    let encoding_result = match detect_and_decode_file(file_path) {
        Ok(result) => result,
        Err(e) => {
            db.rollback_transaction()?;
            return Err(e);
        }
    };
    
    // Create import file record with encoding information
    let file_id = Uuid::new_v4();
    let import_file = ImportFileData {
        id: file_id,
        import_batch_id: batch_id,
        file_name: filename.clone(),
        file_path: file_path.to_string(),
        file_size,
        created_at: Utc::now(),
    };
    
    if let Err(e) = create_import_file(db, &import_file, &encoding_result) {
        db.rollback_transaction()?;
        return Err(e);
    }
    
    // Process CSV file with decoded content
    let (row_count, mut warnings) = match process_csv_rows_from_content(db, file_id, &encoding_result.content).await {
        Ok(result) => result,
        Err(e) => {
            db.rollback_transaction()?;
            return Err(e);
        }
    };
    
    // Update batch and file counts on success
    if let Err(e) = update_batch_completed(db, batch_id, 1, row_count, 0) {
        db.rollback_transaction()?;
        return Err(e);
    }
    
    if let Err(e) = update_file_completed(db, file_id, row_count) {
        db.rollback_transaction()?;
        return Err(e);
    }
    
    // Add encoding warnings to results
    if encoding_result.confidence < 1.0 {
        warnings.push(format!("File encoding detected as {} (confidence: {:.1}%)", 
                             encoding_result.encoding_used, 
                             encoding_result.confidence * 100.0));
    }
    
    if encoding_result.had_errors {
        warnings.push(format!("Encoding errors detected while processing with {}", 
                             encoding_result.encoding_used));
    }
    
    // Commit transaction
    db.commit_transaction()?;
    
    Ok(ImportSummary {
        batch_id: batch_id.to_string(),
        file_id: file_id.to_string(),
        filename,
        row_count,
        error_count: 0,
        warnings,
    })
}

fn create_import_batch(db: &DatabaseConnection, batch: &ImportBatchData) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO import_batches (id, name, description, import_type, status, source_path, created_at, updated_at, file_count, row_count, error_count) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &batch.id.to_string(),
            &batch.name,
            batch.description.as_deref().unwrap_or(""),
            "single_file", // import_type
            "pending", // status
            &batch.source_path,
            &batch.created_at.to_rfc3339(),
            &batch.created_at.to_rfc3339(),
            "0", // file_count
            "0", // row_count
            "0", // error_count
        ],
    )?;
    Ok(())
}

fn create_import_file(db: &DatabaseConnection, file: &ImportFileData, encoding_result: &EncodingDetectionResult) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO import_files (id, import_batch_id, file_name, file_path, file_type, file_size, row_count, status, created_at, updated_at, file_encoding, encoding_confidence, encoding_had_errors) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &file.id.to_string(),
            &file.import_batch_id.to_string(),
            &file.file_name,
            &file.file_path,
            "csv", // file_type
            &file.file_size.to_string(),
            "0", // row_count (will be updated later)
            "pending", // status
            &file.created_at.to_rfc3339(),
            &file.created_at.to_rfc3339(),
            encoding_result.encoding_used,
            &encoding_result.confidence.to_string(),
            &encoding_result.had_errors.to_string(),
        ],
    )?;
    Ok(())
}

async fn process_csv_rows_from_content(
    db: &DatabaseConnection,
    file_id: Uuid,
    content: &str,
) -> DatabaseResult<(i32, Vec<String>)> {
    let mut warnings = Vec::new();
    let mut row_count = 0i32;
    let mut malformed_count = 0i32;
    
    let cursor = Cursor::new(content.as_bytes());
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true) // Allow variable number of fields per row
        .from_reader(cursor);
    
    let headers = reader.headers()
        .map_err(|e| crate::database::DatabaseError::Validation(format!("CSV error: {}", e)))?
        .clone();
    
    let expected_field_count = headers.len();
    
    // Store headers as first "row"
    let header_data = serde_json::to_string(&headers.iter().collect::<Vec<&str>>())
        .map_err(|e| crate::database::DatabaseError::Validation(format!("JSON error: {}", e)))?;
    
    store_raw_row(db, file_id, 0, &header_data)?;
    
    // Process data rows
    for (index, result) in reader.records().enumerate() {
        let row_number = (index + 1) as i32; // Start from 1 for data rows
        
        match result {
            Ok(record) => {
                let row_data: Vec<&str> = record.iter().collect();
                let actual_field_count = row_data.len();
                
                // Check if field count matches header count
                let is_malformed = actual_field_count != expected_field_count;
                let malformed_reason = if is_malformed {
                    Some(format!("Field count mismatch: found {} fields, expected {} fields", 
                               actual_field_count, expected_field_count))
                } else {
                    None
                };
                
                // Convert record to JSON for storage
                let json_data = serde_json::to_string(&row_data)
                    .map_err(|e| crate::database::DatabaseError::Validation(format!("JSON error: {}", e)))?;
                
                // Store the row with malformed information
                store_raw_row_with_malformed_info(
                    db, 
                    file_id, 
                    row_number, 
                    &json_data, 
                    is_malformed,
                    malformed_reason.as_deref()
                )?;
                
                if is_malformed {
                    malformed_count += 1;
                    warnings.push(format!("Row {}: {}", row_number, malformed_reason.unwrap()));
                }
                
                row_count += 1;
            }
            Err(e) => {
                // Store even completely malformed rows
                let error_reason = format!("CSV parsing error: {}", e);
                let error_data = serde_json::to_string(&vec![format!("PARSE_ERROR: {}", e)])
                    .unwrap_or_else(|_| format!("{{\"error\": \"{}\"}}", e));
                
                store_raw_row_with_malformed_info(
                    db,
                    file_id,
                    row_number,
                    &error_data,
                    true,
                    Some(&error_reason)
                )?;
                
                malformed_count += 1;
                warnings.push(format!("Row {}: {}", row_number, error_reason));
                row_count += 1; // Count malformed rows too
            }
        }
    }
    
    // Add summary warning if there were malformed rows
    if malformed_count > 0 {
        warnings.insert(0, format!("CSV parsing completed with {} malformed rows out of {} total rows", 
                                 malformed_count, row_count));
    }
    
    Ok((row_count, warnings))
}

// Legacy function for backwards compatibility (now redirects to encoding-aware version)
async fn process_csv_rows(
    db: &DatabaseConnection,
    file_id: Uuid,
    file_path: &str,
) -> DatabaseResult<(i32, Vec<String>)> {
    let encoding_result = detect_and_decode_file(file_path)?;
    process_csv_rows_from_content(db, file_id, &encoding_result.content).await
}

fn store_raw_row(
    db: &DatabaseConnection,
    file_id: Uuid,
    row_number: i32,
    raw_data: &str,
) -> DatabaseResult<()> {
    store_raw_row_with_malformed_info(db, file_id, row_number, raw_data, false, None)
}

fn store_raw_row_with_malformed_info(
    db: &DatabaseConnection,
    file_id: Uuid,
    row_number: i32,
    raw_data: &str,
    is_malformed: bool,
    malformed_reason: Option<&str>,
) -> DatabaseResult<()> {
    let row_id = Uuid::new_v4();
    let created_at = Utc::now();
    
    db.execute(
        "INSERT INTO raw_import_rows (id, import_file_id, row_number, raw_data, processed, created_at, is_malformed_row, malformed_reason) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &row_id.to_string(),
            &file_id.to_string(),
            &row_number.to_string(),
            raw_data,
            "0", // processed = false
            &created_at.to_rfc3339(),
            &is_malformed.to_string(),
            malformed_reason.unwrap_or(""),
        ],
    )?;
    Ok(())
}

fn update_batch_completed(
    db: &DatabaseConnection,
    batch_id: Uuid,
    file_count: i32,
    row_count: i32,
    error_count: i32,
) -> DatabaseResult<()> {
    db.execute(
        "UPDATE import_batches SET file_count = ?, row_count = ?, error_count = ?, status = ?, updated_at = ?
         WHERE id = ?",
        [
            &file_count.to_string(),
            &row_count.to_string(),
            &error_count.to_string(),
            "completed",
            &Utc::now().to_rfc3339(),
            &batch_id.to_string(),
        ],
    )?;
    Ok(())
}

fn update_file_completed(
    db: &DatabaseConnection,
    file_id: Uuid,
    row_count: i32,
) -> DatabaseResult<()> {
    db.execute(
        "UPDATE import_files SET row_count = ?, status = ?, updated_at = ?
         WHERE id = ?",
        [
            &row_count.to_string(),
            "completed",
            &Utc::now().to_rfc3339(),
            &file_id.to_string(),
        ],
    )?;
    Ok(())
}

pub async fn import_raw_rows_for_detected_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<ImportSummary> {
    // Start transaction - if this fails, we won't have a transaction to rollback
    let transaction_started = match db.begin_transaction() {
        Ok(()) => true,
        Err(e) => {
            return Err(crate::database::DatabaseError::Validation(
                format!("Failed to start transaction: {}", e)
            ));
        }
    };

    // Helper macro to safely rollback only if transaction was started
    macro_rules! safe_rollback_and_return {
        ($error:expr) => {
            if transaction_started {
                if let Err(rollback_err) = db.rollback_transaction() {
                    return Err(crate::database::DatabaseError::Validation(
                        format!("Error during rollback: {}. Original error: {}", rollback_err, $error)
                    ));
                }
            }
            return Err($error);
        };
    }
    
    // Get all import files for this batch that haven't been processed yet
    let import_files = match db.prepare_and_query(
        "SELECT id, file_path, file_name, file_size 
         FROM import_files 
         WHERE import_batch_id = ? AND status = 'detected'
         ORDER BY file_name",
        [batch_id],
        |row| {
            Ok((
                row.get::<_, String>(0)?, // id
                row.get::<_, String>(1)?, // file_path
                row.get::<_, String>(2)?, // file_name
                row.get::<_, i64>(3)?,    // file_size
            ))
        }
    ) {
        Ok(files) => files,
        Err(e) => {
            safe_rollback_and_return!(e);
        }
    };

    if import_files.is_empty() {
        safe_rollback_and_return!(crate::database::DatabaseError::Validation(
            "No files found to import for this batch or files already processed".to_string()
        ));
    }

    let mut total_rows = 0i32;
    let total_errors = 0i32;
    let mut all_warnings = Vec::new();
    let files_count = import_files.len() as i32;
    
    // Process each file in the batch
    for (file_id_str, file_path, file_name, _file_size) in import_files {
        let file_id = match Uuid::parse_str(&file_id_str) {
            Ok(id) => id,
            Err(e) => {
                safe_rollback_and_return!(crate::database::DatabaseError::Validation(
                    format!("Invalid file ID: {}", e)
                ));
            }
        };
        
        // Detect file encoding and process
        let encoding_result = match detect_and_decode_file(&file_path) {
            Ok(result) => result,
            Err(e) => {
                safe_rollback_and_return!(e);
            }
        };

        // Update the import_file record with encoding information
        let now = Utc::now();
        if let Err(e) = db.execute(
            "UPDATE import_files SET file_encoding = ?, encoding_confidence = ?, encoding_had_errors = ?, updated_at = ? 
             WHERE id = ?",
            [
                encoding_result.encoding_used,
                &encoding_result.confidence.to_string(),
                &encoding_result.had_errors.to_string(),
                &now.to_rfc3339(),
                &file_id_str,
            ],
        ) {
            safe_rollback_and_return!(e);
        }
        
        // Process CSV rows for this file
        let (file_row_count, mut file_warnings) = match process_csv_rows_from_content(db, file_id, &encoding_result.content).await {
            Ok(result) => result,
            Err(e) => {
                safe_rollback_and_return!(e);
            }
        };
        
        // Update file status and row count
        if let Err(e) = update_file_completed(db, file_id, file_row_count) {
            safe_rollback_and_return!(e);
        }
        
        total_rows += file_row_count;
        
        // Add encoding warnings
        if encoding_result.confidence < 1.0 {
            file_warnings.push(format!("{}: Encoding detected as {} (confidence: {:.1}%)", 
                                     file_name,
                                     encoding_result.encoding_used, 
                                     encoding_result.confidence * 100.0));
        }
        
        if encoding_result.had_errors {
            file_warnings.push(format!("{}: Encoding errors detected while processing with {}", 
                                     file_name,
                                     encoding_result.encoding_used));
        }
        
        all_warnings.extend(file_warnings);
    }
    
    // Update the batch status and counts
    let batch_uuid = match Uuid::parse_str(batch_id) {
        Ok(id) => id,
        Err(e) => {
            safe_rollback_and_return!(crate::database::DatabaseError::Validation(
                format!("Invalid batch ID: {}", e)
            ));
        }
    };
    
    if let Err(e) = update_batch_completed(db, batch_uuid, files_count, total_rows, total_errors) {
        safe_rollback_and_return!(e);
    }
    
    // Update batch status to indicate raw rows have been imported
    if let Err(e) = db.execute(
        "UPDATE import_batches SET status = ?, updated_at = ? WHERE id = ?",
        [
            "imported_raw_rows",
            &Utc::now().to_rfc3339(),
            batch_id,
        ],
    ) {
        safe_rollback_and_return!(e);
    }
    
    // Commit transaction
    if let Err(e) = db.commit_transaction() {
        // When commit fails, SQLite automatically rolls back the transaction
        // Do NOT attempt manual rollback as it will cause "no transaction is active" error
        return Err(crate::database::DatabaseError::Validation(
            format!("Failed to commit transaction: {}", e)
        ));
    }
    
    Ok(ImportSummary {
        batch_id: batch_id.to_string(),
        file_id: "multiple".to_string(),
        filename: format!("{} files", files_count),
        row_count: total_rows,
        error_count: total_errors,
        warnings: all_warnings,
    })
}

