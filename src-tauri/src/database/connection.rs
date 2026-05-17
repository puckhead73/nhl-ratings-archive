use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use super::DatabaseResult;

/// Wrapper around SQLite connection that provides thread-safe access
#[derive(Clone)]
pub struct DatabaseConnection {
    connection: Arc<Mutex<Connection>>,
}

impl DatabaseConnection {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    /// Execute a SQL statement with parameters
    pub fn execute<P>(&self, sql: &str, params: P) -> DatabaseResult<usize>
    where
        P: rusqlite::Params,
    {
        let conn = self.connection.lock().unwrap();
        Ok(conn.execute(sql, params)?)
    }

    /// Execute a query and return the first row if it exists
    pub fn query_row<T, F, P>(&self, sql: &str, params: P, f: F) -> DatabaseResult<T>
    where
        F: FnOnce(&rusqlite::Row) -> rusqlite::Result<T>,
        P: rusqlite::Params,
    {
        let conn = self.connection.lock().unwrap();
        Ok(conn.query_row(sql, params, f)?)
    }

    /// Count rows matching a query
    pub fn count<P>(&self, sql: &str, params: P) -> DatabaseResult<usize>
    where
        P: rusqlite::Params,
    {
        self.query_row(sql, params, |row| {
            let count: i64 = row.get(0)?;
            Ok(count as usize)
        })
    }

    /// Begin a transaction
    pub fn begin_transaction(&self) -> DatabaseResult<()> {
        let conn = self.connection.lock().unwrap();
        conn.execute("BEGIN TRANSACTION", [])?;
        Ok(())
    }

    /// Commit a transaction
    pub fn commit_transaction(&self) -> DatabaseResult<()> {
        let conn = self.connection.lock().unwrap();
        conn.execute("COMMIT", [])?;
        Ok(())
    }

    /// Rollback a transaction
    pub fn rollback_transaction(&self) -> DatabaseResult<()> {
        let conn = self.connection.lock().unwrap();
        conn.execute("ROLLBACK", [])?;
        Ok(())
    }

    /// Get the last inserted row ID
    pub fn last_insert_rowid(&self) -> DatabaseResult<i64> {
        let conn = self.connection.lock().unwrap();
        Ok(conn.last_insert_rowid())
    }
    
    /// Prepare a statement and execute a query with a row mapper function
    pub fn prepare_and_query<T, F, P>(&self, sql: &str, params: P, mut row_mapper: F) -> DatabaseResult<Vec<T>>
    where
        F: FnMut(&rusqlite::Row) -> rusqlite::Result<T>,
        P: rusqlite::Params,
    {
        let conn = self.connection.lock().unwrap();
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, |row| row_mapper(row))?;
        
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }
}