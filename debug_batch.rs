use std::env;
use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <database_path> <batch_id>", args[0]);
        std::process::exit(1);
    }
    
    let db_path = &args[1];
    let batch_id = &args[2];
    
    let conn = Connection::open(db_path)?;
    
    println!("=== BATCH DEBUG REPORT FOR: {} ===\n", batch_id);
    
    // 1. Import batch row
    println!("1. IMPORT_BATCH ROW:");
    let mut stmt = conn.prepare("SELECT id, name, description, import_type, status, source_path, created_at, file_count, row_count FROM import_batches WHERE id = ?")?;
    let batch_rows: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
        Ok((
            row.get::<_, String>(0)?,  // id
            row.get::<_, String>(1)?,  // name
            row.get::<_, String>(2)?,  // description
            row.get::<_, String>(3)?,  // import_type
            row.get::<_, String>(4)?,  // status
            row.get::<_, String>(5)?,  // source_path
            row.get::<_, String>(6)?,  // created_at
            row.get::<_, i32>(7)?,     // file_count
            row.get::<_, i32>(8)?,     // row_count
        ))
    })?.collect();
    
    match batch_rows {
        Ok(rows) => {
            if rows.is_empty() {
                println!("  ❌ NO BATCH FOUND");
            } else {
                for (id, name, desc, import_type, status, source_path, created_at, file_count, row_count) in rows {
                    println!("  ID: {}", id);
                    println!("  Name: {}", name);
                    println!("  Description: {}", desc);
                    println!("  Import Type: {}", import_type);
                    println!("  Status: {}", status);
                    println!("  Source Path: {}", source_path);
                    println!("  Created At: {}", created_at);
                    println!("  File Count: {}", file_count);
                    println!("  Row Count: {}", row_count);
                }
            }
        }
        Err(e) => println!("  ❌ Error: {}", e)
    }
    
    // 2. Import files rows
    println!("\n2. IMPORT_FILES ROWS:");
    let mut stmt = conn.prepare("SELECT id, file_name, file_path, file_type, status FROM import_files WHERE import_batch_id = ? ORDER BY file_name")?;
    let file_rows: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
        Ok((
            row.get::<_, String>(0)?,  // id
            row.get::<_, String>(1)?,  // file_name
            row.get::<_, String>(2)?,  // file_path
            row.get::<_, String>(3)?,  // file_type
            row.get::<_, String>(4)?,  // status
        ))
    })?.collect();
    
    match file_rows {
        Ok(rows) => {
            if rows.is_empty() {
                println!("  ❌ NO FILES FOUND");
            } else {
                for (id, file_name, file_path, file_type, status) in rows {
                    println!("  File ID: {}", id);
                    println!("  File Name: {}", file_name);
                    println!("  File Path: {}", file_path);
                    println!("  File Type: {}", file_type);
                    println!("  Status: {}", status);
                    println!("  ---");
                }
            }
        }
        Err(e) => println!("  ❌ Error: {}", e)
    }
    
    // 3. Import file mappings rows
    println!("\n3. IMPORT_FILE_MAPPINGS ROWS:");
    let mut stmt = conn.prepare("SELECT id, file_path, file_name, detected_type, user_confirmed_type, confidence_score FROM import_file_mappings WHERE import_batch_id = ? ORDER BY file_name")?;
    let mapping_rows: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
        Ok((
            row.get::<_, String>(0)?,                     // id
            row.get::<_, String>(1)?,                     // file_path
            row.get::<_, String>(2)?,                     // file_name
            row.get::<_, String>(3)?,                     // detected_type
            row.get::<_, Option<String>>(4)?,             // user_confirmed_type
            row.get::<_, f64>(5)?,                        // confidence_score
        ))
    })?.collect();
    
    match mapping_rows {
        Ok(rows) => {
            if rows.is_empty() {
                println!("  ❌ NO MAPPINGS FOUND");
            } else {
                for (id, file_path, file_name, detected_type, user_confirmed_type, confidence_score) in rows {
                    println!("  Mapping ID: {}", id);
                    println!("  File Path: {}", file_path);
                    println!("  File Name: {}", file_name);
                    println!("  Detected Type: {}", detected_type);
                    println!("  User Confirmed Type: {:?}", user_confirmed_type);
                    println!("  Confidence Score: {}", confidence_score);
                    println!("  ---");
                }
            }
        }
        Err(e) => println!("  ❌ Error: {}", e)
    }
    
    // 4. Raw import rows count by file_id
    println!("\n4. RAW_IMPORT_ROWS COUNT BY FILE:");
    let mut stmt = conn.prepare("SELECT import_file_id, COUNT(*) as row_count FROM raw_import_rows WHERE import_file_id IN (SELECT id FROM import_files WHERE import_batch_id = ?) GROUP BY import_file_id")?;
    let raw_rows: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
        Ok((
            row.get::<_, String>(0)?,  // import_file_id
            row.get::<_, i32>(1)?,     // row_count
        ))
    })?.collect();
    
    match raw_rows {
        Ok(rows) => {
            if rows.is_empty() {
                println!("  ❌ NO RAW ROWS FOUND");
            } else {
                for (file_id, count) in rows {
                    println!("  File ID: {} -> {} rows", file_id, count);
                }
            }
        }
        Err(e) => println!("  ❌ Error: {}", e)
    }
    
    // 5. Show the exact SQL used by import command
    println!("\n5. EXACT SQL FILTER USED BY IMPORT COMMAND:");
    println!("  SELECT id, file_path, file_name, file_size");
    println!("  FROM import_files");
    println!("  WHERE import_batch_id = '{}' AND status = 'detected'", batch_id);
    println!("  ORDER BY file_name");
    
    // 6. Execute that exact query to see results
    println!("\n6. RESULTS OF IMPORT COMMAND FILTER:");
    let mut stmt = conn.prepare("SELECT id, file_path, file_name, file_size, status FROM import_files WHERE import_batch_id = ? AND status = 'detected' ORDER BY file_name")?;
    let eligible_files: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
        Ok((
            row.get::<_, String>(0)?,  // id
            row.get::<_, String>(1)?,  // file_path
            row.get::<_, String>(2)?,  // file_name
            row.get::<_, i64>(3)?,     // file_size
            row.get::<_, String>(4)?,  // status
        ))
    })?.collect();
    
    match eligible_files {
        Ok(rows) => {
            if rows.is_empty() {
                println!("  ❌ NO FILES MATCH FILTER (status = 'detected')");
                
                // Show what statuses we actually have
                println!("\n  ACTUAL FILE STATUSES:");
                let mut stmt = conn.prepare("SELECT file_name, status FROM import_files WHERE import_batch_id = ?")?;
                let status_rows: Result<Vec<_>> = stmt.query_map([batch_id], |row| {
                    Ok((
                        row.get::<_, String>(0)?,  // file_name
                        row.get::<_, String>(1)?,  // status
                    ))
                })?.collect();
                
                if let Ok(status_rows) = status_rows {
                    for (file_name, status) in status_rows {
                        println!("    {} -> status: '{}'", file_name, status);
                    }
                }
            } else {
                println!("  ✅ {} FILES MATCH FILTER:", rows.len());
                for (id, file_path, file_name, file_size, status) in rows {
                    println!("    {} -> {} (status: '{}', size: {})", id, file_name, status, file_size);
                }
            }
        }
        Err(e) => println!("  ❌ Error: {}", e)
    }
    
    println!("\n=== END REPORT ===");
    
    Ok(())
}