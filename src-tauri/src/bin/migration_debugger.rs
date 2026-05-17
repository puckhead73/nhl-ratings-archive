use std::path::Path;
use nhl_ratings_archive::database::initialize_database;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔍 Migration System Debug Tool");
    
    let db_path = Path::new("validation_test_simple.db");
    
    if !db_path.exists() {
        println!("❌ Database file does not exist: {}", db_path.display());
        return Ok(());
    }
    
    let db = initialize_database(db_path).await?;
    println!("✅ Connected to database: {}", db_path.display());
    
    // 1. Inspect migration tracking table
    println!("\n📋 Migration Tracking Table Contents:");
    let migrations = db.prepare_and_query(
        "SELECT version, name, applied_at FROM schema_migrations ORDER BY version",
        [],
        |row| {
            let version: i32 = row.get(0)?;
            let name: String = row.get(1)?;
            let applied_at: String = row.get(2)?;
            Ok((version, name, applied_at))
        }
    )?;
    
    for (version, name, applied_at) in &migrations {
        println!("   Migration {}: {} (applied: {})", version, name, applied_at);
    }
    
    // 2. Check what tables actually exist
    println!("\n📊 Actual Database Tables:");
    let tables = db.prepare_and_query(
        "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name",
        [],
        |row| {
            let name: String = row.get(0)?;
            Ok(name)
        }
    )?;
    
    println!("   Found {} tables:", tables.len());
    for table in &tables {
        println!("   - {}", table);
    }
    
    // 3. Check for missing foundation tables
    let required_foundation_tables = vec![
        "app_meta",
        "import_batches", 
        "import_files",
        "raw_import_rows",
        "import_file_mappings",
        "leagues",
        "franchises", 
        "teams",
        "players",
        "player_aliases"
    ];
    
    println!("\n⚠️  Missing Foundation Tables:");
    let mut missing_tables = Vec::new();
    for required_table in &required_foundation_tables {
        if !tables.contains(&required_table.to_string()) {
            println!("   ❌ {}", required_table);
            missing_tables.push(*required_table);
        } else {
            println!("   ✅ {}", required_table);
        }
    }
    
    // 4. Check for migration 1 specific issue
    println!("\n🔍 Migration 1 Analysis:");
    let migration_1_recorded = migrations.iter().any(|(version, _, _)| *version == 1);
    let foundation_tables_exist = missing_tables.is_empty();
    
    if migration_1_recorded && !foundation_tables_exist {
        println!("   ❌ ISSUE CONFIRMED: Migration 1 marked as applied but foundation tables missing");
        println!("   📝 Missing tables: {:?}", missing_tables);
    } else if migration_1_recorded && foundation_tables_exist {
        println!("   ✅ Migration 1 appears to have worked correctly");
    } else if !migration_1_recorded {
        println!("   ⚠️  Migration 1 not recorded as applied");
    }
    
    // 5. Show app_meta contents if it exists
    if tables.contains(&"app_meta".to_string()) {
        println!("\n📄 App Metadata:");
        let app_meta = db.prepare_and_query(
            "SELECT key, value FROM app_meta",
            [],
            |row| {
                let key: String = row.get(0)?;
                let value: String = row.get(1)?;
                Ok((key, value))
            }
        )?;
        
        for (key, value) in &app_meta {
            println!("   {} = {}", key, value);
        }
    }
    
    println!("\n📋 Summary:");
    println!("   Migrations recorded: {}", migrations.len());
    println!("   Tables present: {}", tables.len());
    println!("   Missing foundation tables: {}", missing_tables.len());
    
    if !missing_tables.is_empty() {
        println!("\n🚨 ACTION REQUIRED: Database schema incomplete");
        println!("   Migration system needs repair");
    } else {
        println!("\n✅ Database schema appears complete");
    }
    
    Ok(())
}