
# UI_UX_REQUIREMENTS.md

## Design Goals

The UI should be:

- Clean
- Fast
- Desktop-friendly
- Highly filterable
- Designed for large data sets
- Friendly for editing formulas and rosters
- Capable of advanced power-user workflows

## Core Screens

Required screens:

1. Dashboard
2. Import Wizard
3. League Browser
4. Team/Franchise Browser
5. Player Search
6. Player Profile
7. Ratings Model Builder
8. Advanced Formula Editor
9. Roster Configuration Builder
10. Identity Resolution Center
11. Snapshot/Version Manager
12. Settings

## Player Profile UX

Player Profile must use tabs:

1. EA Ratings
2. FHM Ratings
3. Career Stats
4. Player History / Jersey Numbers

Career Stats tab must be designed to support both FHM-imported stats and manual/alternate stat-source imports.

Player Profile must support editing most player fields through an override layer.

Required edit/reset actions:

- Edit individual bio fields
- Edit EA rating overrides
- Edit final OVR override
- Edit jersey number history
- Reset field to default
- Reset player to default
- Reset player ratings to generated values
- Reset OVR override to generated OVR
- Show whether a value is default, generated, imported, or manually overridden

The UI should make overridden values visually identifiable.

## Formula Builder UX

The formula builder should support:

- Drag FHM attributes into EA outputs
- Weight sliders/number inputs
- Auto-normalize weights option
- Live preview against sample players
- Warnings for missing inputs
- Duplicate model button
- Save as new version button