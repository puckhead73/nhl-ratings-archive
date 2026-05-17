
# RATINGS_ENGINE.md

## Purpose

Convert FHM ratings into EA NHL-style ratings using configurable models.

The ratings engine must also generate OVR values while supporting manual OVR overrides and seamless integration with the NHLViewNG export system.

## Required Modes

1. Simple visual builder
2. Advanced expression builder
3. Saved model configurations
4. Cached calculation output
5. Manual overrides
6. Hybrid generated/override OVR system
7. Global OVR formula with optional model-specific OVR overrides
8. Export compatibility validation
9. Target game rating range validation

## Position Group and Archetype Support

Rating models must support separate configurations for:

- Forwards
- Defensemen
- Goalies

Skater OVR can be calculated by either:

- Broad position group: Forward / Defense
- Archetype

Forward archetypes:

- Playmaker
- Sniper
- Power Forward
- Two Way Forward
- Grinder
- Enforcer

Defenseman archetypes:

- Offensive Defenseman
- Two Way Defenseman
- Defensive Defenseman

Goalie models must be separate from skater models.

Archetype assignment must be auto-detected from ratings/profile data but editable by the user. Generated archetype and manual archetype override must be stored separately.

## Simple Builder Requirements

For each EA output attribute, user can:

- Drag FHM attributes into the formula
- Set weights
- Normalize weights
- Set minimum output
- Set maximum output
- Set rounding behavior
- Set scaling method
- Add position modifiers

## Advanced Formula Requirements

Advanced mode supports formula expressions.

Expressions must be:

- Validated before save
- Safe to evaluate
- Deterministic
- Versioned
- Recalculation-aware

## Cache Requirements

Rating output cache key should include:

- Player season ID
- Rating model version ID
- Source data hash
- Override hash
- Position context if relevant

Cache invalidates when any dependency changes.

## OVR Handling

OVR must be stored and displayed as both a generated value and a final value.

Required OVR fields/concepts:

- Generated OVR
- OVR formula source
- Global OVR formula version
- Model-specific OVR formula version when applicable
- Manual OVR override
- Final displayed OVR

OVR calculation behavior:

- Default behavior uses the global OVR formula.
- Individual rating models may define their own OVR formula.
- Model-specific OVR formula overrides global OVR formula for that model.
- Manual OVR override overrides generated OVR for final display/export.
- Generated OVR must remain recoverable after manual override.

Built-in OVR calculation modes:

1. Weighted average OVR
2. Threshold/contribution OVR
3. Custom expression OVR
4. Manual override final OVR

Threshold/contribution OVR requirements:

- Define a base OVR.
- Define per-attribute threshold breakpoints.
- Define contribution values per threshold.
- Support position-specific threshold sets.
- Support archetype-specific threshold sets for skaters.
- Support model-specific threshold sets.
- Show attribute contribution breakdown in the UI.
- Allow testing a player against the threshold table.

## Manual Overrides

Manual overrides should allow editing:

- Individual EA attributes
- Overall rating
- Position/archetype metadata if needed
- Notes explaining override reason

Overrides should be stored separately from generated ratings.

Generated rating should remain recoverable.

## Export Integration

The ratings engine must integrate with the NHLViewNG export system:

### Export Compatibility
- Rating models can specify compatible export profiles
- Export validation checks rating ranges against target game limits
- Export warnings for ratings outside target game ranges
- Export preview shows how ratings will appear in target game

### Target Game Validation
- NHL 14 Legacy: Validate against NHL 14 rating ranges and constraints
- NHL 15 Legacy: Validate against NHL 15 rating ranges and constraints  
- NHL Legacy: Validate against generic NHL rating ranges

### Export Optimization
- Rating models can include export-specific adjustments
- Optional "export mode" variants that optimize for specific target games
- Bulk export validation for entire roster configurations
- Export compatibility reporting for rating models
