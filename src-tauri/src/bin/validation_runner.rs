use std::path::Path;
use nhl_ratings_archive::database::initialize_database;
use nhl_ratings_archive::import::{
    FhmDetector, save_fhm_detection_results, get_detection_results_for_batch,
    normalize_batch, normalize_fhm_ratings_for_batch, run_identity_matching,
    update_user_confirmed_type
};
use nhl_ratings_archive::ratings::{get_rating_models, run_rating_model_for_batch, BatchExecutionRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Starting FHM Dataset Validation Run");
    
    // Initialize database
    let db_path = Path::new("validation_test.db");
    if db_path.exists() {
        std::fs::remove_file(db_path)?;
        println!("🗑️  Removed existing test database");
    }
    
    let db = initialize_database(db_path).await?;
    println!("✅ Database initialized at: {}", db_path.display());
    
    // Debug: List all tables in the database
    let tables = db.prepare_and_query(
        "SELECT name FROM sqlite_master WHERE type='table'",
        [],
        |row| {
            let name: String = row.get(0)?;
            Ok(name)
        }
    )?;
    println!("🔍 Database tables: {:?}", tables);
    
    // Step 1: Detect files using exact filename manifest
    let test_folder = Path::new("../test_fhm_export");
    let detector = FhmDetector::new();
    let detection_result = detector.detect_folder(test_folder)?;
    
    println!("\n📁 FHM File Detection Results:");
    println!("   Total CSV files: {}", detection_result.total_csv_files);
    println!("   Players Master: {} files", detection_result.players_master.len());
    println!("   Ratings: {} files", detection_result.ratings.len());
    println!("   Teams: {} files", detection_result.teams.len());
    println!("   Leagues: {} files", detection_result.leagues.len());
    println!("   Player Stats: {} files", detection_result.player_stats.len());
    println!("   Team Stats: {} files", detection_result.team_stats.len());
    println!("   Draft: {} files", detection_result.draft.len());
    println!("   Contracts: {} files", detection_result.contracts.len());
    println!("   Awards: {} files", detection_result.awards.len());
    println!("   Unknown: {} files", detection_result.unknown.len());
    
    for file in &detection_result.unknown {
        println!("     - {} (confidence: {:.1})", file.file_name, file.confidence_score);
    }
    
    // Step 2: Persist file mappings
    println!("\n💾 Persisting File Mappings...");
    let persist_result = match save_fhm_detection_results(
        &db, 
        test_folder.to_str().unwrap(), 
        "Validation Test Batch",
        &detection_result
    ) {
        Ok(result) => result,
        Err(e) => {
            println!("❌ Failed to persist file mappings: {}", e);
            
            // Debug: Check if the table exists
            match db.query_row("SELECT COUNT(*) FROM import_batches", [], |row| {
                let count: i32 = row.get(0)?;
                Ok(count)
            }) {
                Ok(count) => println!("🔍 import_batches table exists with {} rows", count),
                Err(table_err) => println!("🔍 import_batches table issue: {}", table_err),
            }
            
            return Err(format!("Persistence failed: {}", e).into());
        }
    };
    
    println!("\n💾 File Mappings Persisted:");
    println!("   Batch ID: {}", persist_result.batch_id);
    println!("   Total files: {}", persist_result.total_files);
    println!("   Mappings created: {}", persist_result.mappings_created);
    
    // Step 3: Get and confirm core mappings
    let file_mappings = get_detection_results_for_batch(&db, &persist_result.batch_id)?;
    println!("\n🔍 Core File Mappings:");
    
    let mut core_files_found = 0;
    for mapping in &file_mappings {
        if matches!(mapping.detected_type.as_str(), "players_master" | "ratings" | "teams" | "leagues") {
            println!("   {} -> {} (confidence: {:.1})", 
                mapping.file_name, mapping.detected_type, mapping.confidence_score);
            core_files_found += 1;
        }
    }
    
    // Auto-confirm core mappings (since we know they're correct for test)
    for mapping in &file_mappings {
        if matches!(mapping.detected_type.as_str(), "players_master" | "ratings" | "teams" | "leagues") {
            update_user_confirmed_type(&db, &mapping.id, &mapping.detected_type)?;
        }
    }
    println!("   ✅ {} core mappings auto-confirmed", core_files_found);
    
    // Step 4: Import raw CSV rows and normalize entities
    println!("\n📊 Importing Raw CSV Rows and Normalizing Entities...");
    let normalization_result = normalize_batch(&db, &persist_result.batch_id)?;
    
    println!("   Normalized Entities:");
    println!("     Players: {}", normalization_result.players_created);
    println!("     Teams: {}", normalization_result.teams_created);
    println!("     Leagues: {}", normalization_result.leagues_created);
    println!("     Franchises: {}", normalization_result.franchises_created);
    println!("     Player Aliases: {}", normalization_result.player_aliases_created);
    
    if !normalization_result.errors.is_empty() {
        println!("   ⚠️  Errors encountered:");
        for error in &normalization_result.errors {
            println!("     - {}", error);
        }
    }
    
    // Step 5: Normalize FHM ratings with hardened pipeline
    println!("\n⭐ Normalizing FHM Ratings...");
    let ratings_result = normalize_fhm_ratings_for_batch(&db, &persist_result.batch_id)?;
    
    println!("   FHM Ratings Results:");
    println!("     Processed files: {}", ratings_result.processed_files);
    println!("     Total ratings: {}", ratings_result.total_ratings);
    println!("     Linked ratings: {}", ratings_result.linked_ratings_count);
    println!("     Unlinked ratings: {}", ratings_result.unlinked_ratings_count);
    println!("     Linkage success: {:.1}%", ratings_result.linkage_success_percentage);
    
    if !ratings_result.missing_attributes.is_empty() {
        println!("     Missing attributes detected: {}", ratings_result.missing_attributes.len());
        for attr in ratings_result.missing_attributes.iter().take(5) {
            println!("       - {}", attr);
        }
        if ratings_result.missing_attributes.len() > 5 {
            println!("       ... and {} more", ratings_result.missing_attributes.len() - 5);
        }
    }
    
    if !ratings_result.errors.is_empty() {
        println!("   ⚠️  Errors encountered:");
        for error in &ratings_result.errors {
            println!("     - {}", error);
        }
    }
    
    // Step 6: Run identity matching
    println!("\n👥 Running Identity Matching...");
    let identity_result = run_identity_matching(&db, &persist_result.batch_id)?;
    
    println!("   Identity Matching Results:");
    println!("     Total players: {}", identity_result.total_players);
    println!("     Canonical matches: {}", identity_result.canonical_matches);
    println!("     Alias matches: {}", identity_result.alias_matches);
    println!("     Low confidence matches: {}", identity_result.low_confidence_matches);
    println!("     Total matches: {}", identity_result.total_matches);
    println!("     Processing time: {} ms", identity_result.processing_time_ms);
    
    // Step 7: Check for test rating models and run execution if available
    println!("\n🎯 Checking for Rating Models...");
    let rating_models = get_rating_models(&db)?;
    
    if rating_models.is_empty() {
        println!("   ℹ️  No rating models found - skipping rating model execution");
    } else {
        println!("   📋 Found {} rating model(s)", rating_models.len());
        
        for model in &rating_models {
            if let Some(current_version) = &model.current_version {
                println!("     Running model: {} (version {})", model.model.name, current_version.version_number);
                
                let execution_request = BatchExecutionRequest {
                    import_batch_id: persist_result.batch_id.clone(),
                    model_version_id: current_version.id.clone(),
                    overwrite_existing: true,
                };
                
                match run_rating_model_for_batch(&db, &execution_request) {
                    Ok(execution_result) => {
                        println!("       ✅ Execution completed:");
                        println!("         Players processed: {}", execution_result.players_processed);
                        println!("         Total players: {}", execution_result.total_players);
                        println!("         Attributes calculated: {}", execution_result.attributes_calculated);
                        println!("         Execution time: {} ms", execution_result.execution_time_ms);
                        
                        if execution_result.errors_count > 0 {
                            println!("         ⚠️  Errors: {}", execution_result.errors_count);
                        }
                    }
                    Err(e) => {
                        println!("       ❌ Execution failed: {}", e);
                    }
                }
            }
        }
    }
    
    // Final Summary
    println!("\n📋 VALIDATION RUN SUMMARY");
    println!("========================");
    println!("Import Batch ID: {}", persist_result.batch_id);
    println!("Detected Files by Type:");
    println!("  - Players Master: {}", detection_result.players_master.len());
    println!("  - Ratings: {}", detection_result.ratings.len());
    println!("  - Teams: {}", detection_result.teams.len());
    println!("  - Leagues: {}", detection_result.leagues.len());
    println!("  - Unknown: {}", detection_result.unknown.len());
    println!("Entities Created:");
    println!("  - Players: {}", normalization_result.players_created);
    println!("  - Teams: {}", normalization_result.teams_created);
    println!("  - Leagues: {}", normalization_result.leagues_created);
    println!("  - Franchises: {}", normalization_result.franchises_created);
    println!("FHM Ratings:");
    println!("  - Total Processed: {}", ratings_result.total_ratings);
    println!("  - Linked: {} ({:.1}%)", 
        ratings_result.linked_ratings_count,
        ratings_result.linkage_success_percentage);
    println!("  - Unlinked: {}", ratings_result.unlinked_ratings_count);
    println!("Identity Matches: {}", identity_result.total_matches);
    println!("Rating Models Available: {}", rating_models.len());
    
    let total_errors = normalization_result.errors.len() + ratings_result.errors.len();
    if total_errors == 0 {
        println!("\n✅ Validation completed successfully with no errors!");
    } else {
        println!("\n⚠️  Validation completed with {} warnings/errors", total_errors);
    }
    
    Ok(())
}