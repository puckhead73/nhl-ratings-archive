use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::database::{DatabaseConnection, DatabaseResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityGroup {
    pub id: String,
    pub canonical_player_id: Option<String>,
    pub group_status: String, // "active", "inactive", "merged"
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerIdentityGroupMember {
    pub id: String,
    pub group_id: String,
    pub player_id: String,
    pub member_role: String, // "canonical", "member", "alias"
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityMatchDecision {
    pub id: String,
    pub identity_match_id: String,
    pub decision: String, // "accepted", "rejected", "pending"
    pub decision_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityGroupWithMembers {
    pub group: IdentityGroup,
    pub members: Vec<PlayerIdentityGroupMember>,
}

// Accept an identity match and create/link identity groups
pub fn accept_identity_match(
    db: &DatabaseConnection,
    match_id: &str,
) -> DatabaseResult<()> {
    db.begin_transaction()?;

    let now = Utc::now().to_rfc3339();
    let decision_id = Uuid::new_v4().to_string();

    // Record the decision
    db.execute(
        "INSERT INTO identity_match_decisions (id, identity_match_id, decision, created_at, updated_at)
         VALUES (?, ?, 'accepted', ?, ?)",
        [&decision_id, match_id, &now, &now],
    )?;

    // Get the identity match details
    let identity_match = db.query_row(
        "SELECT player_id_1, player_id_2, match_type FROM identity_matches WHERE id = ?",
        [match_id],
        |row| {
            Ok((
                row.get::<usize, String>(0)?,
                row.get::<usize, String>(1)?,
                row.get::<usize, String>(2)?,
            ))
        },
    )?;

    let (player_id_1, player_id_2, _match_type) = identity_match;

    // Check if either player is already in a group
    let existing_group_id = db.query_row(
        "SELECT group_id FROM player_identity_group_members WHERE player_id IN (?, ?)",
        [&player_id_1, &player_id_2],
        |row| Ok(row.get::<usize, String>(0)?),
    ).ok();

    let group_id = if let Some(existing_id) = existing_group_id {
        // Add both players to existing group if not already members
        add_player_to_group_if_not_exists(db, &existing_id, &player_id_1)?;
        add_player_to_group_if_not_exists(db, &existing_id, &player_id_2)?;
        existing_id
    } else {
        // Create new group
        let new_group_id = Uuid::new_v4().to_string();
        
        db.execute(
            "INSERT INTO identity_groups (id, group_status, created_at, updated_at)
             VALUES (?, 'active', ?, ?)",
            [&new_group_id, &now, &now],
        )?;

        // Add both players to the new group
        add_player_to_group_if_not_exists(db, &new_group_id, &player_id_1)?;
        add_player_to_group_if_not_exists(db, &new_group_id, &player_id_2)?;
        
        new_group_id
    };

    // Set canonical player if group doesn't have one
    update_canonical_player_if_needed(db, &group_id)?;

    db.commit_transaction()?;
    Ok(())
}

// Reject an identity match
pub fn reject_identity_match(
    db: &DatabaseConnection,
    match_id: &str,
    reason: Option<&str>,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let decision_id = Uuid::new_v4().to_string();

    db.execute(
        "INSERT INTO identity_match_decisions (id, identity_match_id, decision, decision_reason, created_at, updated_at)
         VALUES (?, ?, 'rejected', ?, ?, ?)",
        [&decision_id, match_id, reason.unwrap_or(""), &now, &now],
    )?;

    Ok(())
}

// Create identity group directly from a match (alternative to accept)
pub fn create_identity_group_from_match(
    db: &DatabaseConnection,
    match_id: &str,
) -> DatabaseResult<String> {
    db.begin_transaction()?;

    let now = Utc::now().to_rfc3339();
    let group_id = Uuid::new_v4().to_string();
    let decision_id = Uuid::new_v4().to_string();

    // Get the identity match details
    let identity_match = db.query_row(
        "SELECT player_id_1, player_id_2 FROM identity_matches WHERE id = ?",
        [match_id],
        |row| {
            Ok((
                row.get::<usize, String>(0)?,
                row.get::<usize, String>(1)?,
            ))
        },
    )?;

    let (player_id_1, player_id_2) = identity_match;

    // Create the group
    db.execute(
        "INSERT INTO identity_groups (id, group_status, created_at, updated_at)
         VALUES (?, 'active', ?, ?)",
        [&group_id, &now, &now],
    )?;

    // Add both players to the group
    add_player_to_group_if_not_exists(db, &group_id, &player_id_1)?;
    add_player_to_group_if_not_exists(db, &group_id, &player_id_2)?;

    // Set canonical player
    update_canonical_player_if_needed(db, &group_id)?;

    // Record the decision
    db.execute(
        "INSERT INTO identity_match_decisions (id, identity_match_id, decision, created_at, updated_at)
         VALUES (?, ?, 'accepted', ?, ?)",
        [&decision_id, match_id, &now, &now],
    )?;

    db.commit_transaction()?;
    Ok(group_id)
}

// Get identity group with all members
pub fn get_identity_group_details(
    db: &DatabaseConnection,
    group_id: &str,
) -> DatabaseResult<IdentityGroupWithMembers> {
    // Get the group
    let group = db.query_row(
        "SELECT id, canonical_player_id, group_status, created_at, updated_at 
         FROM identity_groups WHERE id = ?",
        [group_id],
        |row| {
            Ok(IdentityGroup {
                id: row.get(0)?,
                canonical_player_id: row.get(1)?,
                group_status: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        },
    )?;

    // Get the members
    let members = db.prepare_and_query(
        "SELECT id, group_id, player_id, member_role, created_at, updated_at
         FROM player_identity_group_members WHERE group_id = ? ORDER BY member_role DESC",
        [group_id],
        |row| {
            Ok(PlayerIdentityGroupMember {
                id: row.get(0)?,
                group_id: row.get(1)?,
                player_id: row.get(2)?,
                member_role: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )?;

    Ok(IdentityGroupWithMembers { group, members })
}

// Helper: Add player to group if not already a member
fn add_player_to_group_if_not_exists(
    db: &DatabaseConnection,
    group_id: &str,
    player_id: &str,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let member_id = Uuid::new_v4().to_string();

    // Check if player is already in the group
    let exists = db.query_row(
        "SELECT COUNT(*) FROM player_identity_group_members WHERE group_id = ? AND player_id = ?",
        [group_id, player_id],
        |row| Ok(row.get::<usize, i32>(0)? > 0),
    ).unwrap_or(false);

    if !exists {
        db.execute(
            "INSERT INTO player_identity_group_members (id, group_id, player_id, member_role, created_at, updated_at)
             VALUES (?, ?, ?, 'member', ?, ?)",
            [&member_id, group_id, player_id, &now, &now],
        )?;
    }

    Ok(())
}

// Helper: Update canonical player if group doesn't have one
fn update_canonical_player_if_needed(
    db: &DatabaseConnection,
    group_id: &str,
) -> DatabaseResult<()> {
    // Check if group already has a canonical player
    let has_canonical = db.query_row(
        "SELECT canonical_player_id FROM identity_groups WHERE id = ?",
        [group_id],
        |row| {
            let canonical_id: Option<String> = row.get(0)?;
            Ok(canonical_id.is_some())
        },
    ).unwrap_or(false);

    if !has_canonical {
        // Get the first player in the group to be canonical
        let first_player_id = db.query_row(
            "SELECT player_id FROM player_identity_group_members WHERE group_id = ? LIMIT 1",
            [group_id],
            |row| Ok(row.get::<usize, String>(0)?),
        ).ok();

        if let Some(player_id) = first_player_id {
            let now = Utc::now().to_rfc3339();
            
            // Update group to set canonical player
            db.execute(
                "UPDATE identity_groups SET canonical_player_id = ?, updated_at = ? WHERE id = ?",
                [&player_id, &now, group_id],
            )?;

            // Update the member role to canonical
            db.execute(
                "UPDATE player_identity_group_members SET member_role = 'canonical', updated_at = ? 
                 WHERE group_id = ? AND player_id = ?",
                [&now, group_id, &player_id],
            )?;
        }
    }

    Ok(())
}

// Get all identity matches with their decisions
pub fn get_identity_matches_with_decisions_for_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<Vec<(crate::import::identity_matching::IdentityMatch, Option<IdentityMatchDecision>)>> {
    let matches = crate::import::identity_matching::get_identity_matches_for_batch(db, batch_id)?;
    
    let mut results = Vec::new();
    for identity_match in matches {
        let decision = db.query_row(
            "SELECT id, identity_match_id, decision, decision_reason, created_at, updated_at
             FROM identity_match_decisions WHERE identity_match_id = ?",
            [&identity_match.id],
            |row| {
                Ok(IdentityMatchDecision {
                    id: row.get(0)?,
                    identity_match_id: row.get(1)?,
                    decision: row.get(2)?,
                    decision_reason: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        ).ok();
        
        results.push((identity_match, decision));
    }
    
    Ok(results)
}