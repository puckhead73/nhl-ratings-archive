pub mod connection;
pub mod migrations;
pub mod models;
pub mod errors;

pub use connection::DatabaseConnection;
pub use errors::{DatabaseError, DatabaseResult};

use std::path::Path;
use rusqlite::Connection;

/// Initialize the database at the given path, creating it if it doesn't exist
/// and running any pending migrations.
pub async fn initialize_database(db_path: &Path) -> DatabaseResult<DatabaseConnection> {
    let conn = Connection::open(db_path)?;
    
    // Enable foreign key constraints
    conn.execute("PRAGMA foreign_keys = ON", [])?;
    
    let db_conn = DatabaseConnection::new(conn);
    
    // Run migrations
    migrations::run_migrations(&db_conn).await?;
    
    // Validate foundation schema and repair if needed
    let missing_tables = migrations::validate_foundation_schema(&db_conn)?;
    if !missing_tables.is_empty() {
        println!("⚠️  Missing foundation tables detected: {:?}", missing_tables);
        println!("🔧 Attempting to repair foundation schema...");
        migrations::repair_foundation_schema(&db_conn)?;
        
        // Re-validate after repair
        let still_missing = migrations::validate_foundation_schema(&db_conn)?;
        if !still_missing.is_empty() {
            return Err(DatabaseError::Migration(format!(
                "Foundation schema repair failed. Still missing tables: {:?}",
                still_missing
            )));
        }
        println!("✅ Foundation schema repair completed successfully");
    }
    
    Ok(db_conn)
}