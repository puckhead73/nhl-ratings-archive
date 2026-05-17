use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::database::{DatabaseConnection, DatabaseResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityMatch {
    pub id: String,
    pub player_id_1: String,
    pub player_id_2: String,
    pub match_type: String, // "canonical", "alias", "manual", "low_confidence"
    pub confidence_score: f32,
    pub match_reason: String,
    pub matched_value: String,
    pub import_batch_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityMatchingResult {
    pub batch_id: String,
    pub total_players: usize,
    pub canonical_matches: usize,
    pub alias_matches: usize,
    pub low_confidence_matches: usize,
    pub discarded_low_confidence: usize,
    pub total_matches: usize,
    pub processing_time_ms: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
struct PlayerRecord {
    pub id: String,
    pub canonical_key: String,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: Option<String>,
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone)]
struct MatchCandidate {
    pub player1: String,
    pub player2: String,
    pub match_type: String,
    pub confidence_score: f32,
    pub match_reason: String,
    pub matched_value: String,
}

// Main function to run identity matching for a batch
pub fn run_identity_matching(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<IdentityMatchingResult> {
    let start_time = std::time::Instant::now();
    
    db.begin_transaction()?;

    let mut result = IdentityMatchingResult {
        batch_id: batch_id.to_string(),
        total_players: 0,
        canonical_matches: 0,
        alias_matches: 0,
        low_confidence_matches: 0,
        discarded_low_confidence: 0,
        total_matches: 0,
        processing_time_ms: 0,
        errors: Vec::new(),
    };

    // Get all players from this batch
    let players = match get_players_from_batch(db, batch_id) {
        Ok(players) => players,
        Err(e) => {
            db.rollback_transaction()?;
            return Err(e);
        }
    };

    result.total_players = players.len();

    if players.len() < 2 {
        db.commit_transaction()?;
        result.processing_time_ms = start_time.elapsed().as_millis() as u64;
        return Ok(result);
    }

    // Find match candidates
    let candidates = find_match_candidates(&players);

    // Store matches in database and track low-confidence candidates
    let (high_confidence, low_confidence): (Vec<_>, Vec<_>) = candidates.into_iter()
        .partition(|c| c.confidence_score >= 70.0 || c.match_type == "canonical");

    // Store high-confidence matches
    for candidate in high_confidence {
        match store_identity_match(db, &candidate, batch_id) {
            Ok(_) => {
                match candidate.match_type.as_str() {
                    "canonical" => result.canonical_matches += 1,
                    "alias" => result.alias_matches += 1,
                    "low_confidence" => result.low_confidence_matches += 1,
                    _ => {}
                }
                result.total_matches += 1;
            }
            Err(e) => {
                result.errors.push(format!(
                    "Failed to store match between {} and {}: {}",
                    candidate.player1, candidate.player2, e
                ));
            }
        }
    }

    // Store low-confidence matches as separate type
    for mut candidate in low_confidence {
        candidate.match_type = "low_confidence".to_string();
        match store_identity_match(db, &candidate, batch_id) {
            Ok(_) => {
                result.low_confidence_matches += 1;
                result.total_matches += 1;
            }
            Err(e) => {
                result.errors.push(format!(
                    "Failed to store low-confidence match between {} and {}: {}",
                    candidate.player1, candidate.player2, e
                ));
            }
        }
    }

    if result.errors.is_empty() {
        db.commit_transaction()?;
    } else {
        db.rollback_transaction()?;
    }

    result.processing_time_ms = start_time.elapsed().as_millis() as u64;
    Ok(result)
}

// Get all players from a specific import batch
fn get_players_from_batch(db: &DatabaseConnection, batch_id: &str) -> DatabaseResult<Vec<PlayerRecord>> {
    let players = db.prepare_and_query(
        "SELECT id, canonical_key, first_name, last_name, date_of_birth 
         FROM players WHERE import_batch_id = ?",
        [batch_id],
        |row| {
            Ok(PlayerRecord {
                id: row.get(0)?,
                canonical_key: row.get(1)?,
                first_name: row.get(2)?,
                last_name: row.get(3)?,
                date_of_birth: row.get(4)?,
                aliases: Vec::new(), // Will be filled separately
            })
        }
    )?;

    // Get aliases for each player
    let mut players_with_aliases = Vec::new();
    for mut player in players {
        let aliases = db.prepare_and_query(
            "SELECT alias_name FROM player_aliases WHERE player_id = ?",
            [&player.id],
            |row| Ok(row.get::<usize, String>(0)?)
        )?;
        
        player.aliases = aliases;
        players_with_aliases.push(player);
    }

    Ok(players_with_aliases)
}

// Find potential matches between players
fn find_match_candidates(players: &[PlayerRecord]) -> Vec<MatchCandidate> {
    let mut candidates = Vec::new();

    // Build canonical key index for fast lookup
    let mut canonical_index: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, player) in players.iter().enumerate() {
        canonical_index
            .entry(player.canonical_key.clone())
            .or_insert_with(Vec::new)
            .push(i);
    }

    // Build alias index for fast lookup - ONLY full names
    let mut alias_index: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, player) in players.iter().enumerate() {
        // Index full name variations
        let full_name = format!("{} {}", player.first_name, player.last_name);
        alias_index
            .entry(full_name)
            .or_insert_with(Vec::new)
            .push(i);
        
        // ONLY index full-name aliases (not first-name-only, last-name-only, or nicknames)
        for alias in &player.aliases {
            // Only consider aliases that appear to be full names (contain a space)
            if alias.contains(' ') && alias.len() > 3 {
                alias_index
                    .entry(alias.clone())
                    .or_insert_with(Vec::new)
                    .push(i);
            }
        }
    }

    // Find canonical key matches
    for (_canonical_key, player_indices) in &canonical_index {
        if player_indices.len() > 1 {
            // Multiple players with same canonical key
            for i in 0..player_indices.len() {
                for j in (i + 1)..player_indices.len() {
                    let player1 = &players[player_indices[i]];
                    let player2 = &players[player_indices[j]];
                    
                    // Ensure consistent player ID ordering for duplicate protection
                    let (ordered_player1, ordered_player2) = if player1.id < player2.id {
                        (player1, player2)
                    } else {
                        (player2, player1)
                    };
                    
                    candidates.push(MatchCandidate {
                        player1: ordered_player1.id.clone(),
                        player2: ordered_player2.id.clone(),
                        match_type: "canonical".to_string(),
                        confidence_score: 100.0, // Always 100.0 for canonical matches
                        match_reason: "canonical_key_match".to_string(),
                        matched_value: player1.canonical_key.clone(),
                    });
                }
            }
        }
    }

    // Find alias matches (excluding already found canonical matches)
    let canonical_pairs: std::collections::HashSet<(String, String)> = candidates
        .iter()
        .map(|c| {
            let mut pair = vec![c.player1.clone(), c.player2.clone()];
            pair.sort();
            (pair[0].clone(), pair[1].clone())
        })
        .collect();

    for (alias, player_indices) in &alias_index {
        if player_indices.len() > 1 {
            for i in 0..player_indices.len() {
                for j in (i + 1)..player_indices.len() {
                    let player1 = &players[player_indices[i]];
                    let player2 = &players[player_indices[j]];
                    
                    // Skip if already matched by canonical key
                    let mut pair = vec![player1.id.clone(), player2.id.clone()];
                    pair.sort();
                    let pair_key = (pair[0].clone(), pair[1].clone());
                    
                    if canonical_pairs.contains(&pair_key) {
                        continue;
                    }
                    
                    let confidence = calculate_alias_confidence(player1, player2, alias);
                    
                    // Ensure consistent player ID ordering for duplicate protection
                    let (ordered_player1, ordered_player2) = if player1.id < player2.id {
                        (player1, player2)
                    } else {
                        (player2, player1)
                    };
                    
                    // Include all alias matches - low confidence will be handled separately
                    candidates.push(MatchCandidate {
                        player1: ordered_player1.id.clone(),
                        player2: ordered_player2.id.clone(),
                        match_type: "alias".to_string(),
                        confidence_score: confidence,
                        match_reason: "full_name_alias_match".to_string(),
                        matched_value: alias.clone(),
                    });
                }
            }
        }
    }

    candidates
}

// Canonical key matches are now always 100.0 confidence
// No separate calculation needed

// Calculate confidence score for alias matches
fn calculate_alias_confidence(player1: &PlayerRecord, player2: &PlayerRecord, matching_alias: &str) -> f32 {
    let mut confidence: f32 = 50.0; // Base confidence for alias match

    // Check if it's a full name match
    let full_name1 = format!("{} {}", player1.first_name, player1.last_name);
    let full_name2 = format!("{} {}", player2.first_name, player2.last_name);
    
    if matching_alias == full_name1 || matching_alias == full_name2 {
        confidence += 20.0;
    }

    // Boost confidence if names are similar
    if player1.first_name.eq_ignore_ascii_case(&player2.first_name) {
        confidence += 15.0;
    }
    if player1.last_name.eq_ignore_ascii_case(&player2.last_name) {
        confidence += 15.0;
    }

    // DOB match is very strong signal
    if let (Some(dob1), Some(dob2)) = (&player1.date_of_birth, &player2.date_of_birth) {
        if dob1 == dob2 {
            confidence += 30.0;
        }
    }

    confidence.min(100.0)
}

// Store an identity match in the database
fn store_identity_match(
    db: &DatabaseConnection,
    candidate: &MatchCandidate,
    batch_id: &str,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let match_id = Uuid::new_v4().to_string();

    db.execute(
        "INSERT INTO identity_matches (id, player_id_1, player_id_2, match_type, confidence_score, match_reason, matched_value, import_batch_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &match_id,
            &candidate.player1,
            &candidate.player2,
            &candidate.match_type,
            &candidate.confidence_score.to_string(),
            &candidate.match_reason,
            &candidate.matched_value,
            batch_id,
            &now,
            &now,
        ],
    )?;

    Ok(())
}

// Get identity matches for a batch
pub fn get_identity_matches_for_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<Vec<IdentityMatch>> {
    db.prepare_and_query(
        "SELECT id, player_id_1, player_id_2, match_type, confidence_score, match_reason, matched_value, import_batch_id, created_at, updated_at
         FROM identity_matches WHERE import_batch_id = ? ORDER BY confidence_score DESC",
        [batch_id],
        |row| {
            Ok(IdentityMatch {
                id: row.get(0)?,
                player_id_1: row.get(1)?,
                player_id_2: row.get(2)?,
                match_type: row.get(3)?,
                confidence_score: row.get::<usize, String>(4)?.parse().unwrap_or(0.0),
                match_reason: row.get(5)?,
                matched_value: row.get(6)?,
                import_batch_id: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        }
    )
}