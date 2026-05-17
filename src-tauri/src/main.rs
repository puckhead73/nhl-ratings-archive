// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod export;
mod import;
mod ratings;

use std::sync::Mutex;
use tauri::{State, Manager};
use tauri_plugin_dialog::DialogExt;
use database::{DatabaseConnection, initialize_database};
use import::{ImportSummary, FhmDetector, FhmDetectionResult, FhmDetectionPersistResult, ImportFileMappingData, save_fhm_detection_results, update_user_confirmed_type, get_detection_results_for_batch, NormalizationResult, normalize_batch, NormalizedRatingsBatch, normalize_fhm_ratings_for_batch, IdentityMatch, IdentityMatchingResult, run_identity_matching, get_identity_matches_for_batch, IdentityGroupWithMembers, IdentityMatchDecision};
use ratings::{CreateRatingModelRequest, RatingModelSummary, RatingModelDetails, BatchExecutionRequest, RatingModelExecution};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ImportBatchInfo {
    pub batch_id: String,
    pub name: String,
    pub source_path: String,
    pub import_type: String,
    pub status: String,
    pub created_at: String,
    pub file_count: i32,
    pub row_count: i32,
    pub mapping_count: i32,
}

// Application state
pub struct AppState {
    pub db: Mutex<Option<DatabaseConnection>>,
}

#[tauri::command]
async fn initialize_app_database(app_state: State<'_, AppState>, app_handle: tauri::AppHandle) -> Result<String, String> {
    let app_data_dir = app_handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;
    
    // Create app directory if it doesn't exist
    std::fs::create_dir_all(&app_data_dir).map_err(|e| e.to_string())?;
    
    let db_path = app_data_dir.join("nhl_ratings_archive.db");
    
    match initialize_database(&db_path).await {
        Ok(db_conn) => {
            let mut db_state = app_state.db.lock().unwrap();
            *db_state = Some(db_conn);
            Ok(format!("Database initialized at: {}", db_path.display()))
        }
        Err(e) => Err(format!("Failed to initialize database: {}", e))
    }
}

#[tauri::command]
async fn database_health_check(app_state: State<'_, AppState>) -> Result<String, String> {
    let db_state = app_state.db.lock().unwrap();
    
    match &*db_state {
        Some(db) => {
            match db.count("SELECT COUNT(*) FROM schema_migrations", []) {
                Ok(migration_count) => Ok(format!("Database healthy. {} migrations applied.", migration_count)),
                Err(e) => Err(format!("Database health check failed: {}", e))
            }
        }
        None => Err("Database not initialized".to_string())
    }
}

#[tauri::command]
async fn select_csv_file(app_handle: tauri::AppHandle) -> Result<Option<String>, String> {
    let file_path = app_handle.dialog()
        .file()
        .add_filter("CSV files", &["csv"])
        .blocking_pick_file();
    
    Ok(file_path.map(|p| p.to_string()))
}

#[tauri::command]
async fn import_csv_file(
    app_state: State<'_, AppState>, 
    file_path: String,
    batch_name: String,
    batch_description: Option<String>
) -> Result<ImportSummary, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;
    
    match import::import_csv_file(
        &db, 
        &file_path, 
        &batch_name, 
        batch_description.as_deref()
    ).await {
        Ok(summary) => Ok(summary),
        Err(e) => Err(format!("Import failed: {}", e))
    }
}

#[tauri::command]
async fn select_folder_path(app_handle: tauri::AppHandle) -> Result<Option<String>, String> {
    let folder_path = app_handle.dialog()
        .file()
        .blocking_pick_folder();
    
    Ok(folder_path.map(|p| p.to_string()))
}

#[tauri::command]
async fn detect_fhm_files(folder_path: String) -> Result<FhmDetectionResult, String> {
    let detector = FhmDetector::new();
    
    match detector.detect_folder(std::path::Path::new(&folder_path)) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("FHM detection failed: {}", e))
    }
}

#[tauri::command]
fn detect_and_save_fhm_files(
    app_state: State<'_, AppState>,
    folder_path: String,
    batch_name: String,
) -> Result<FhmDetectionPersistResult, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    let detector = FhmDetector::new();
    
    let detection_result = match detector.detect_folder(std::path::Path::new(&folder_path)) {
        Ok(result) => result,
        Err(e) => return Err(format!("FHM detection failed: {}", e))
    };

    match save_fhm_detection_results(&db, &folder_path, &batch_name, &detection_result) {
        Ok(persist_result) => Ok(persist_result),
        Err(e) => Err(format!("Failed to save detection results: {}", e))
    }
}

#[tauri::command]
fn update_file_mapping_type(
    app_state: State<'_, AppState>,
    mapping_id: String,
    user_confirmed_type: String,
) -> Result<(), String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match update_user_confirmed_type(&db, &mapping_id, &user_confirmed_type) {
        Ok(()) => Ok(()),
        Err(e) => Err(format!("Failed to update mapping: {}", e))
    }
}

#[tauri::command]
fn get_batch_file_mappings(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<Vec<ImportFileMappingData>, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match get_detection_results_for_batch(&db, &batch_id) {
        Ok(mappings) => Ok(mappings),
        Err(e) => Err(format!("Failed to get batch mappings: {}", e))
    }
}

#[tauri::command]
fn normalize_batch_files(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<NormalizationResult, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match normalize_batch(&db, &batch_id) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Normalization failed: {}", e))
    }
}

#[tauri::command]
fn run_identity_matching_for_batch(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<IdentityMatchingResult, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match run_identity_matching(&db, &batch_id) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Identity matching failed: {}", e))
    }
}

#[tauri::command]
fn get_identity_matches(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<Vec<IdentityMatch>, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match get_identity_matches_for_batch(&db, &batch_id) {
        Ok(matches) => Ok(matches),
        Err(e) => Err(format!("Failed to get identity matches: {}", e))
    }
}

#[tauri::command]
fn accept_identity_match(
    app_state: State<'_, AppState>,
    match_id: String,
) -> Result<(), String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::accept_identity_match(&db, &match_id) {
        Ok(()) => Ok(()),
        Err(e) => Err(format!("Failed to accept identity match: {}", e))
    }
}

#[tauri::command]
fn reject_identity_match(
    app_state: State<'_, AppState>,
    match_id: String,
    reason: Option<String>,
) -> Result<(), String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::reject_identity_match(&db, &match_id, reason.as_deref()) {
        Ok(()) => Ok(()),
        Err(e) => Err(format!("Failed to reject identity match: {}", e))
    }
}

#[tauri::command]
fn create_identity_group_from_match(
    app_state: State<'_, AppState>,
    match_id: String,
) -> Result<String, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::create_identity_group_from_match(&db, &match_id) {
        Ok(group_id) => Ok(group_id),
        Err(e) => Err(format!("Failed to create identity group: {}", e))
    }
}

#[tauri::command]
fn get_identity_group(
    app_state: State<'_, AppState>,
    group_id: String,
) -> Result<IdentityGroupWithMembers, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::get_identity_group_details(&db, &group_id) {
        Ok(group_details) => Ok(group_details),
        Err(e) => Err(format!("Failed to get identity group: {}", e))
    }
}

#[tauri::command]
fn get_identity_matches_with_decisions(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<Vec<(IdentityMatch, Option<IdentityMatchDecision>)>, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::get_identity_matches_with_decisions_for_batch(&db, &batch_id) {
        Ok(results) => Ok(results),
        Err(e) => Err(format!("Failed to get matches with decisions: {}", e))
    }
}

#[tauri::command]
fn create_rating_model(
    app_state: State<'_, AppState>,
    request: CreateRatingModelRequest,
) -> Result<String, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match ratings::create_rating_model(&db, &request) {
        Ok(model_id) => Ok(model_id),
        Err(e) => Err(format!("Failed to create rating model: {}", e))
    }
}

#[tauri::command]
fn get_rating_models(
    app_state: State<'_, AppState>,
) -> Result<Vec<RatingModelSummary>, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match ratings::get_rating_models(&db) {
        Ok(models) => Ok(models),
        Err(e) => Err(format!("Failed to get rating models: {}", e))
    }
}

#[tauri::command]
fn get_rating_model_details(
    app_state: State<'_, AppState>,
    model_id: String,
) -> Result<RatingModelDetails, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match ratings::get_rating_model_details(&db, &model_id) {
        Ok(details) => Ok(details),
        Err(e) => Err(format!("Failed to get rating model details: {}", e))
    }
}

#[tauri::command]
fn normalize_fhm_ratings(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<NormalizedRatingsBatch, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match normalize_fhm_ratings_for_batch(&db, &batch_id) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Failed to normalize FHM ratings: {}", e))
    }
}

#[tauri::command]
fn run_rating_model_for_batch(
    app_state: State<'_, AppState>,
    request: BatchExecutionRequest,
) -> Result<RatingModelExecution, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match ratings::run_rating_model_for_batch(&db, &request) {
        Ok(execution) => Ok(execution),
        Err(e) => Err(format!("Failed to run rating model: {}", e))
    }
}

#[tauri::command]
async fn import_raw_rows_for_detected_batch(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<ImportSummary, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    match import::import_raw_rows_for_detected_batch(&db, &batch_id).await {
        Ok(summary) => Ok(summary),
        Err(e) => Err(format!("Failed to import raw rows for batch: {}", e))
    }
}

#[tauri::command]
fn debug_batch_state(
    app_state: State<'_, AppState>,
    batch_id: String,
) -> Result<String, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    let mut report = format!("=== BATCH DEBUG REPORT FOR: {} ===\n\n", batch_id);
    
    // 1. Import batch row
    report.push_str("1. IMPORT_BATCH ROW:\n");
    match db.prepare_and_query(
        "SELECT id, name, description, import_type, status, source_path, created_at, file_count, row_count FROM import_batches WHERE id = ?",
        [&batch_id],
        |row| {
            Ok(format!(
                "  ID: {}\n  Name: {}\n  Description: {}\n  Import Type: {}\n  Status: {}\n  Source Path: {}\n  Created At: {}\n  File Count: {}\n  Row Count: {}\n",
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
        }
    ) {
        Ok(rows) => {
            if rows.is_empty() {
                report.push_str("  ❌ NO BATCH FOUND\n");
            } else {
                for row in rows {
                    report.push_str(&row);
                }
            }
        },
        Err(e) => report.push_str(&format!("  ❌ Error: {}\n", e))
    }
    
    // 2. Import files rows
    report.push_str("\n2. IMPORT_FILES ROWS:\n");
    match db.prepare_and_query(
        "SELECT id, file_name, file_path, file_type, status FROM import_files WHERE import_batch_id = ? ORDER BY file_name",
        [&batch_id],
        |row| {
            Ok(format!(
                "  File ID: {}\n  File Name: {}\n  File Path: {}\n  File Type: {}\n  Status: {}\n  ---\n",
                row.get::<_, String>(0)?,  // id
                row.get::<_, String>(1)?,  // file_name
                row.get::<_, String>(2)?,  // file_path
                row.get::<_, String>(3)?,  // file_type
                row.get::<_, String>(4)?,  // status
            ))
        }
    ) {
        Ok(rows) => {
            if rows.is_empty() {
                report.push_str("  ❌ NO FILES FOUND\n");
            } else {
                for row in rows {
                    report.push_str(&row);
                }
            }
        },
        Err(e) => report.push_str(&format!("  ❌ Error: {}\n", e))
    }
    
    // 3. Import file mappings rows
    report.push_str("\n3. IMPORT_FILE_MAPPINGS ROWS:\n");
    match db.prepare_and_query(
        "SELECT id, file_path, file_name, detected_type, user_confirmed_type, confidence_score FROM import_file_mappings WHERE import_batch_id = ? ORDER BY file_name",
        [&batch_id],
        |row| {
            let user_confirmed: Option<String> = row.get(4)?;
            Ok(format!(
                "  Mapping ID: {}\n  File Path: {}\n  File Name: {}\n  Detected Type: {}\n  User Confirmed Type: {:?}\n  Confidence Score: {}\n  ---\n",
                row.get::<_, String>(0)?,  // id
                row.get::<_, String>(1)?,  // file_path
                row.get::<_, String>(2)?,  // file_name
                row.get::<_, String>(3)?,  // detected_type
                user_confirmed,             // user_confirmed_type
                row.get::<_, f64>(5)?,     // confidence_score
            ))
        }
    ) {
        Ok(rows) => {
            if rows.is_empty() {
                report.push_str("  ❌ NO MAPPINGS FOUND\n");
            } else {
                for row in rows {
                    report.push_str(&row);
                }
            }
        },
        Err(e) => report.push_str(&format!("  ❌ Error: {}\n", e))
    }
    
    // 4. Raw import rows count by file_id
    report.push_str("\n4. RAW_IMPORT_ROWS COUNT BY FILE:\n");
    match db.prepare_and_query(
        "SELECT import_file_id, COUNT(*) as row_count FROM raw_import_rows WHERE import_file_id IN (SELECT id FROM import_files WHERE import_batch_id = ?) GROUP BY import_file_id",
        [&batch_id],
        |row| {
            Ok(format!(
                "  File ID: {} -> {} rows\n",
                row.get::<_, String>(0)?,  // import_file_id
                row.get::<_, i32>(1)?,     // row_count
            ))
        }
    ) {
        Ok(rows) => {
            if rows.is_empty() {
                report.push_str("  ❌ NO RAW ROWS FOUND\n");
            } else {
                for row in rows {
                    report.push_str(&row);
                }
            }
        },
        Err(e) => report.push_str(&format!("  ❌ Error: {}\n", e))
    }
    
    // 5. Show the exact SQL used by import command
    report.push_str("\n5. EXACT SQL FILTER USED BY IMPORT COMMAND:\n");
    report.push_str("  SELECT id, file_path, file_name, file_size\n");
    report.push_str("  FROM import_files\n");
    report.push_str(&format!("  WHERE import_batch_id = '{}' AND status = 'detected'\n", batch_id));
    report.push_str("  ORDER BY file_name\n");
    
    // 6. Execute that exact query to see results
    report.push_str("\n6. RESULTS OF IMPORT COMMAND FILTER:\n");
    match db.prepare_and_query(
        "SELECT id, file_path, file_name, file_size, status FROM import_files WHERE import_batch_id = ? AND status = 'detected' ORDER BY file_name",
        [&batch_id],
        |row| {
            Ok(format!(
                "    {} -> {} (status: '{}', size: {})\n",
                row.get::<_, String>(0)?,  // id
                row.get::<_, String>(2)?,  // file_name
                row.get::<_, String>(4)?,  // status
                row.get::<_, i64>(3)?,     // file_size
            ))
        }
    ) {
        Ok(rows) => {
            if rows.is_empty() {
                report.push_str("  ❌ NO FILES MATCH FILTER (status = 'detected')\n\n");
                
                // Show what statuses we actually have
                report.push_str("  ACTUAL FILE STATUSES:\n");
                match db.prepare_and_query(
                    "SELECT file_name, status FROM import_files WHERE import_batch_id = ?",
                    [&batch_id],
                    |row| {
                        Ok(format!(
                            "    {} -> status: '{}'\n",
                            row.get::<_, String>(0)?,  // file_name
                            row.get::<_, String>(1)?,  // status
                        ))
                    }
                ) {
                    Ok(status_rows) => {
                        for row in status_rows {
                            report.push_str(&row);
                        }
                    },
                    Err(e) => report.push_str(&format!("    ❌ Error: {}\n", e))
                }
            } else {
                report.push_str(&format!("  ✅ {} FILES MATCH FILTER:\n", rows.len()));
                for row in rows {
                    report.push_str(&row);
                }
            }
        },
        Err(e) => report.push_str(&format!("  ❌ Error: {}\n", e))
    }
    
    report.push_str("\n=== END REPORT ===");
    
    Ok(report)
}

#[tauri::command]
fn get_recent_import_batches(app_state: State<'_, AppState>) -> Result<Vec<ImportBatchInfo>, String> {
    let db = {
        let db_state = app_state.db.lock().unwrap();
        match &*db_state {
            Some(db) => Ok(db.clone()),
            None => Err("Database not initialized".to_string())
        }
    }?;

    // Get recent import batches with additional stats
    let batches_result = db.prepare_and_query(
        "SELECT 
            ib.id, ib.name, ib.source_path, ib.import_type, ib.status, 
            ib.created_at, ib.file_count, ib.row_count,
            COALESCE(mapping_counts.mapping_count, 0) as mapping_count
         FROM import_batches ib
         LEFT JOIN (
             SELECT import_batch_id, COUNT(*) as mapping_count
             FROM import_file_mappings 
             GROUP BY import_batch_id
         ) mapping_counts ON ib.id = mapping_counts.import_batch_id
         ORDER BY ib.created_at DESC
         LIMIT 10",
        [],
        |row| {
            Ok(ImportBatchInfo {
                batch_id: row.get(0)?,
                name: row.get(1)?,
                source_path: row.get(2)?,
                import_type: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
                file_count: row.get(6)?,
                row_count: row.get(7)?,
                mapping_count: row.get(8)?,
            })
        }
    );

    match batches_result {
        Ok(batches) => Ok(batches),
        Err(e) => Err(format!("Failed to get recent import batches: {}", e))
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            db: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            initialize_app_database,
            database_health_check,
            select_csv_file,
            import_csv_file,
            select_folder_path,
            detect_fhm_files,
            detect_and_save_fhm_files,
            update_file_mapping_type,
            get_batch_file_mappings,
            normalize_batch_files,
            normalize_fhm_ratings,
            run_identity_matching_for_batch,
            get_identity_matches,
            accept_identity_match,
            reject_identity_match,
            create_identity_group_from_match,
            get_identity_group,
            get_identity_matches_with_decisions,
            create_rating_model,
            get_rating_models,
            get_rating_model_details,
            run_rating_model_for_batch,
            import_raw_rows_for_detected_batch,
            debug_batch_state,
            get_recent_import_batches
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}