use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::database::{DatabaseConnection, DatabaseResult};
use super::fhm_detection::{DetectedFile, FhmDetectionResult, FhmFileType};
use super::csv_reader::{ImportBatchData, ImportFileData};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportFileMappingData {
    pub id: String,
    pub import_batch_id: String,
    pub file_path: String,
    pub file_name: String,
    pub detected_type: String,
    pub user_confirmed_type: Option<String>,
    pub confidence_score: f32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FhmDetectionPersistResult {
    pub batch_id: String,
    pub total_files: usize,
    pub mappings_created: usize,
}

fn file_type_to_string(file_type: &FhmFileType) -> String {
    match file_type {
        FhmFileType::PlayersMaster => "players_master".to_string(),
        FhmFileType::Ratings => "ratings".to_string(),
        FhmFileType::Teams => "teams".to_string(),
        FhmFileType::Leagues => "leagues".to_string(),
        FhmFileType::PlayerStats => "player_stats".to_string(),
        FhmFileType::TeamStats => "team_stats".to_string(),
        FhmFileType::Draft => "draft".to_string(),
        FhmFileType::Contracts => "contracts".to_string(),
        FhmFileType::Awards => "awards".to_string(),
        FhmFileType::Unknown => "unknown".to_string(),
    }
}

fn create_import_batch(db: &DatabaseConnection, batch: &ImportBatchData) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO import_batches (id, name, description, import_type, status, source_path, created_at, updated_at, file_count, row_count, error_count) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &batch.id.to_string(),
            &batch.name,
            batch.description.as_deref().unwrap_or(""),
            "fhm_detection", // import_type
            "detected", // status
            &batch.source_path,
            &batch.created_at.to_rfc3339(),
            &batch.created_at.to_rfc3339(),
            "0", // file_count (will be updated)
            "0", // row_count
            "0", // error_count
        ],
    )?;
    Ok(())
}

fn create_import_file(db: &DatabaseConnection, file: &ImportFileData) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO import_files (id, import_batch_id, file_name, file_path, file_type, file_size, row_count, status, created_at, updated_at) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &file.id.to_string(),
            &file.import_batch_id.to_string(),
            &file.file_name,
            &file.file_path,
            "csv", // file_type
            &file.file_size.to_string(),
            "0", // row_count
            "detected", // status
            &file.created_at.to_rfc3339(),
            &file.created_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

fn create_import_file_mapping(db: &DatabaseConnection, mapping: &ImportFileMappingData) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO import_file_mappings (id, import_batch_id, file_path, file_name, detected_type, user_confirmed_type, confidence_score, created_at, updated_at) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &mapping.id,
            &mapping.import_batch_id,
            &mapping.file_path,
            &mapping.file_name,
            &mapping.detected_type,
            mapping.user_confirmed_type.as_deref().unwrap_or(""),
            &mapping.confidence_score.to_string(),
            &mapping.created_at,
            &mapping.updated_at,
        ],
    )?;
    Ok(())
}

pub fn save_fhm_detection_results(
    db: &DatabaseConnection,
    folder_path: &str,
    batch_name: &str,
    detection_result: &FhmDetectionResult,
) -> DatabaseResult<FhmDetectionPersistResult> {
    // Begin transaction
    db.begin_transaction()?;

    let batch_id = Uuid::new_v4();
    let now = Utc::now();
    
    // Create import batch
    let batch = ImportBatchData {
        id: batch_id,
        name: batch_name.to_string(),
        description: Some(format!("FHM detection for folder: {}", folder_path)),
        source_path: folder_path.to_string(),
        created_at: now,
    };

    if let Err(e) = create_import_batch(db, &batch) {
        db.rollback_transaction()?;
        return Err(e);
    }

    let mut total_files = 0;
    let mut mappings_created = 0;

    // Helper function to save files from a category
    let save_files_from_category = |db: &DatabaseConnection, files: &Vec<DetectedFile>| -> DatabaseResult<usize> {
        let mut count = 0;
        for detected_file in files {
            let file_id = Uuid::new_v4();
            
            // Create import_file record
            let import_file = ImportFileData {
                id: file_id,
                import_batch_id: batch_id,
                file_name: detected_file.file_name.clone(),
                file_path: detected_file.file_path.to_string_lossy().to_string(),
                file_size: detected_file.file_size as i64,
                created_at: now,
            };
            
            create_import_file(db, &import_file)?;

            // Create import_file_mapping record
            let mapping = ImportFileMappingData {
                id: Uuid::new_v4().to_string(),
                import_batch_id: batch_id.to_string(),
                file_path: detected_file.file_path.to_string_lossy().to_string(),
                file_name: detected_file.file_name.clone(),
                detected_type: file_type_to_string(&detected_file.detected_type),
                user_confirmed_type: None,
                confidence_score: detected_file.confidence_score,
                created_at: now.to_rfc3339(),
                updated_at: now.to_rfc3339(),
            };

            create_import_file_mapping(db, &mapping)?;
            count += 1;
        }
        Ok(count)
    };

    // Save all detected files
    total_files += save_files_from_category(db, &detection_result.players_master)?;
    mappings_created += detection_result.players_master.len();
    
    total_files += save_files_from_category(db, &detection_result.ratings)?;
    mappings_created += detection_result.ratings.len();
    
    total_files += save_files_from_category(db, &detection_result.teams)?;
    mappings_created += detection_result.teams.len();
    
    total_files += save_files_from_category(db, &detection_result.leagues)?;
    mappings_created += detection_result.leagues.len();
    
    total_files += save_files_from_category(db, &detection_result.player_stats)?;
    mappings_created += detection_result.player_stats.len();
    
    total_files += save_files_from_category(db, &detection_result.team_stats)?;
    mappings_created += detection_result.team_stats.len();
    
    total_files += save_files_from_category(db, &detection_result.draft)?;
    mappings_created += detection_result.draft.len();
    
    total_files += save_files_from_category(db, &detection_result.contracts)?;
    mappings_created += detection_result.contracts.len();
    
    total_files += save_files_from_category(db, &detection_result.awards)?;
    mappings_created += detection_result.awards.len();
    
    total_files += save_files_from_category(db, &detection_result.unknown)?;
    mappings_created += detection_result.unknown.len();

    // Update batch file_count
    db.execute(
        "UPDATE import_batches SET file_count = ?, updated_at = ? WHERE id = ?",
        [
            &total_files.to_string(),
            &now.to_rfc3339(),
            &batch_id.to_string(),
        ],
    )?;

    // Commit transaction
    db.commit_transaction()?;

    Ok(FhmDetectionPersistResult {
        batch_id: batch_id.to_string(),
        total_files,
        mappings_created,
    })
}

pub fn update_user_confirmed_type(
    db: &DatabaseConnection,
    mapping_id: &str,
    user_confirmed_type: &str,
) -> DatabaseResult<()> {
    let now = Utc::now();
    
    db.execute(
        "UPDATE import_file_mappings SET user_confirmed_type = ?, updated_at = ? WHERE id = ?",
        [
            user_confirmed_type,
            &now.to_rfc3339(),
            mapping_id,
        ],
    )?;
    Ok(())
}

pub fn get_detection_results_for_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<Vec<ImportFileMappingData>> {
    db.prepare_and_query(
        "SELECT id, import_batch_id, file_path, file_name, detected_type, user_confirmed_type, confidence_score, created_at, updated_at 
         FROM import_file_mappings WHERE import_batch_id = ? ORDER BY file_name",
        [batch_id],
        |row| {
            Ok(ImportFileMappingData {
                id: row.get(0)?,
                import_batch_id: row.get(1)?,
                file_path: row.get(2)?,
                file_name: row.get(3)?,
                detected_type: row.get(4)?,
                user_confirmed_type: row.get(5)?,
                confidence_score: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        }
    )
}