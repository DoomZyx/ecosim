use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use crate::ids::{BuildingId, DistrictId, ParcelId, WorldElementKind};
use crate::world::{
    GridPos, WorldDefinition, WorldIoOrJsonError, WorldSummary, MAX_WORLD_DIMENSION,
    SUPPORTED_SCHEMA_VERSION,
};

/// Wrapper guaranteeing that a [`WorldDefinition`] has passed all v1 validation rules.
///
/// The inner field is private so external crates can only construct a `ValidatedWorld`
/// via [`validate_world`] (or the `load_and_validate_*` helpers).
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedWorld {
    definition: WorldDefinition,
    total_building_capacity: u128,
}

impl ValidatedWorld {
    /// Returns an immutable reference to the validated [`WorldDefinition`].
    #[must_use]
    pub const fn definition(&self) -> &WorldDefinition {
        &self.definition
    }

    /// Consumes this wrapper and returns the underlying [`WorldDefinition`].
    #[must_use]
    pub fn into_definition(self) -> WorldDefinition {
        self.definition
    }

    /// Returns a concise summary of the validated world's dimensions and elements.
    #[must_use]
    pub fn summary(&self) -> WorldSummary {
        let def = &self.definition;
        let parcel_cell_count = def.parcels.iter().map(|p| p.cells.len()).sum();
        let road_cell_count = def.roads.iter().map(|r| r.cells.len()).sum();

        WorldSummary {
            world_id: def.world_id.clone(),
            schema_version: def.schema_version,
            seed: def.seed,
            profile: def.settings.profile.clone(),
            width: def.settings.width,
            height: def.settings.height,
            tile_width: def.settings.tile_width,
            tile_height: def.settings.tile_height,
            district_count: def.districts.len(),
            parcel_count: def.parcels.len(),
            parcel_cell_count,
            building_count: def.buildings.len(),
            total_building_capacity: self.total_building_capacity,
            road_count: def.roads.len(),
            road_cell_count,
        }
    }
}

/// Specific semantic or contract error discovered while validating a [`WorldDefinition`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    UnsupportedSchemaVersion {
        expected: u32,
        found: u32,
    },
    EmptyWorldId,
    InvalidWorldDimensions {
        width: u32,
        height: u32,
        max: u32,
    },
    InvalidTileDimensions {
        tile_width: u32,
        tile_height: u32,
    },
    CapacityOverflow,
    ZeroId {
        kind: WorldElementKind,
        index: usize,
    },
    DuplicateId {
        id: u64,
        first_kind: WorldElementKind,
        first_index: usize,
        duplicate_kind: WorldElementKind,
        duplicate_index: usize,
    },
    EmptyCells {
        kind: WorldElementKind,
        id: u64,
    },
    DuplicateCell {
        kind: WorldElementKind,
        id: u64,
        cell: GridPos,
    },
    OutOfBounds {
        kind: WorldElementKind,
        id: u64,
        field: &'static str,
        cell: GridPos,
        width: u32,
        height: u32,
    },
    EmptyBuildingFootprint {
        building_id: BuildingId,
    },
    BuildingPositionNotInFootprint {
        building_id: BuildingId,
        position: GridPos,
    },
    UnknownDistrictReference {
        kind: WorldElementKind,
        owner_id: u64,
        district_id: DistrictId,
    },
    UnknownParcelReference {
        building_id: BuildingId,
        parcel_id: ParcelId,
    },
    BuildingDistrictParcelMismatch {
        building_id: BuildingId,
        building_district_id: DistrictId,
        parcel_id: ParcelId,
        parcel_district_id: DistrictId,
    },
    BuildingFootprintOutsideParcel {
        building_id: BuildingId,
        parcel_id: ParcelId,
        cell: GridPos,
    },
    OverlappingBuildings {
        first_building_id: BuildingId,
        second_building_id: BuildingId,
        cell: GridPos,
    },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion { expected, found } => {
                write!(
                    f,
                    "unsupported schema_version: expected {expected}, found {found}"
                )
            }
            Self::EmptyWorldId => f.write_str("world_id must not be empty"),
            Self::InvalidWorldDimensions { width, height, max } => write!(
                f,
                "invalid world dimensions {width}x{height}: width and height must be in 1..={max}"
            ),
            Self::InvalidTileDimensions {
                tile_width,
                tile_height,
            } => write!(
                f,
                "invalid tile dimensions {tile_width}x{tile_height}: tile_width and tile_height must be >= 1"
            ),
            Self::CapacityOverflow => {
                f.write_str("total building capacity exceeds representable u128 range")
            }
            Self::ZeroId { kind, index } => {
                write!(f, "{kind} at index {index} has invalid id 0 (must be >= 1)")
            }
            Self::DuplicateId {
                id,
                first_kind,
                first_index,
                duplicate_kind,
                duplicate_index,
            } => write!(
                f,
                "duplicate global id {id}: first used by {first_kind}#{first_index}, reused by {duplicate_kind}#{duplicate_index}"
            ),
            Self::EmptyCells { kind, id } => {
                write!(f, "{kind} {id} must contain at least one cell")
            }
            Self::DuplicateCell { kind, id, cell } => {
                write!(f, "{kind} {id} contains duplicate cell {cell}")
            }
            Self::OutOfBounds {
                kind,
                id,
                field,
                cell,
                width,
                height,
            } => write!(
                f,
                "{kind} {id} {field} cell {cell} is out of bounds for {width}x{height} grid"
            ),
            Self::EmptyBuildingFootprint { building_id } => write!(
                f,
                "building {} has an empty footprint array (omit footprint or provide at least 1 cell)",
                building_id.get()
            ),
            Self::BuildingPositionNotInFootprint {
                building_id,
                position,
            } => write!(
                f,
                "building {} position {position} must be included in its footprint",
                building_id.get()
            ),
            Self::UnknownDistrictReference {
                kind,
                owner_id,
                district_id,
            } => write!(
                f,
                "{kind} {owner_id} references unknown district_id {}",
                district_id.get()
            ),
            Self::UnknownParcelReference {
                building_id,
                parcel_id,
            } => write!(
                f,
                "building {} references unknown parcel_id {}",
                building_id.get(),
                parcel_id.get()
            ),
            Self::BuildingDistrictParcelMismatch {
                building_id,
                building_district_id,
                parcel_id,
                parcel_district_id,
            } => write!(
                f,
                "building {} specifies district_id {}, which conflicts with parcel {} district_id {}",
                building_id.get(),
                building_district_id.get(),
                parcel_id.get(),
                parcel_district_id.get()
            ),
            Self::BuildingFootprintOutsideParcel {
                building_id,
                parcel_id,
                cell,
            } => write!(
                f,
                "building {} cell {cell} lies outside referenced parcel {}",
                building_id.get(),
                parcel_id.get()
            ),
            Self::OverlappingBuildings {
                first_building_id,
                second_building_id,
                cell,
            } => write!(
                f,
                "building {} overlaps building {} at cell {cell}",
                second_building_id.get(),
                first_building_id.get()
            ),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Non-empty collection of [`ValidationError`] items returned when validation fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationErrors {
    errors: Vec<ValidationError>,
}

impl ValidationErrors {
    /// Returns all validation errors in deterministic discovery order.
    #[must_use]
    pub fn errors(&self) -> &[ValidationError] {
        &self.errors
    }
}

impl fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "world validation failed with {} error(s):",
            self.errors.len()
        )?;
        for (idx, err) in self.errors.iter().enumerate() {
            writeln!(f, "  {}. {err}", idx + 1)?;
        }
        Ok(())
    }
}

impl std::error::Error for ValidationErrors {}

/// Error returned when loading or validating a world JSON input.
#[derive(Debug)]
pub enum WorldLoadError {
    IoOrJson(WorldIoOrJsonError),
    Validation(ValidationErrors),
}

impl From<WorldIoOrJsonError> for WorldLoadError {
    fn from(err: WorldIoOrJsonError) -> Self {
        Self::IoOrJson(err)
    }
}

impl From<ValidationErrors> for WorldLoadError {
    fn from(err: ValidationErrors) -> Self {
        Self::Validation(err)
    }
}

impl fmt::Display for WorldLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoOrJson(err) => err.fmt(f),
            Self::Validation(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for WorldLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoOrJson(err) => Some(err),
            Self::Validation(err) => Some(err),
        }
    }
}

/// Parses and validates a world definition from a JSON string.
pub fn load_and_validate_str(json: &str) -> Result<ValidatedWorld, WorldLoadError> {
    let definition = WorldDefinition::from_json_str(json).map_err(WorldIoOrJsonError::Json)?;
    Ok(validate_world(definition)?)
}

/// Reads, parses, and validates a world definition from a JSON file path.
pub fn load_and_validate_file(path: impl AsRef<Path>) -> Result<ValidatedWorld, WorldLoadError> {
    let definition = WorldDefinition::from_json_file(path)?;
    Ok(validate_world(definition)?)
}

/// Validates a [`WorldDefinition`] against the v1 data contract.
///
/// Returns a [`ValidatedWorld`] on success, or all deterministic [`ValidationErrors`] on failure.
pub fn validate_world(world: WorldDefinition) -> Result<ValidatedWorld, ValidationErrors> {
    let mut errors = Vec::new();

    validate_header(&world, &mut errors);
    let (district_ids, parcel_index) = validate_global_ids_and_build_indexes(&world, &mut errors);
    validate_parcels(&world, &district_ids, &mut errors);
    validate_buildings(&world, &district_ids, &parcel_index, &mut errors);
    validate_roads(&world, &mut errors);
    let total_building_capacity = compute_total_capacity(&world, &mut errors);

    if errors.is_empty() {
        Ok(ValidatedWorld {
            definition: world,
            total_building_capacity,
        })
    } else {
        Err(ValidationErrors { errors })
    }
}

fn validate_header(world: &WorldDefinition, errors: &mut Vec<ValidationError>) {
    if world.schema_version != SUPPORTED_SCHEMA_VERSION {
        errors.push(ValidationError::UnsupportedSchemaVersion {
            expected: SUPPORTED_SCHEMA_VERSION,
            found: world.schema_version,
        });
    }

    if world.world_id.trim().is_empty() {
        errors.push(ValidationError::EmptyWorldId);
    }

    let w = world.settings.width;
    let h = world.settings.height;
    if w == 0 || h == 0 || w > MAX_WORLD_DIMENSION || h > MAX_WORLD_DIMENSION {
        errors.push(ValidationError::InvalidWorldDimensions {
            width: w,
            height: h,
            max: MAX_WORLD_DIMENSION,
        });
    }

    if world.settings.tile_width == 0 || world.settings.tile_height == 0 {
        errors.push(ValidationError::InvalidTileDimensions {
            tile_width: world.settings.tile_width,
            tile_height: world.settings.tile_height,
        });
    }
}

fn register_global_id(
    used_ids: &mut BTreeMap<u64, (WorldElementKind, usize)>,
    errors: &mut Vec<ValidationError>,
    id: u64,
    kind: WorldElementKind,
    index: usize,
) -> bool {
    if id == 0 {
        errors.push(ValidationError::ZeroId { kind, index });
        return false;
    }

    if let Some(&(first_kind, first_index)) = used_ids.get(&id) {
        errors.push(ValidationError::DuplicateId {
            id,
            first_kind,
            first_index,
            duplicate_kind: kind,
            duplicate_index: index,
        });
        return false;
    }

    used_ids.insert(id, (kind, index));
    true
}

struct ParcelEntry {
    district_id: DistrictId,
    cells: BTreeSet<GridPos>,
}

fn validate_global_ids_and_build_indexes(
    world: &WorldDefinition,
    errors: &mut Vec<ValidationError>,
) -> (BTreeSet<DistrictId>, BTreeMap<ParcelId, ParcelEntry>) {
    let mut used_ids = BTreeMap::new();
    let mut district_ids = BTreeSet::new();
    let mut parcel_index = BTreeMap::new();

    for (index, district) in world.districts.iter().enumerate() {
        if register_global_id(
            &mut used_ids,
            errors,
            district.id.get(),
            WorldElementKind::District,
            index,
        ) {
            district_ids.insert(district.id);
        }
    }

    for (index, parcel) in world.parcels.iter().enumerate() {
        if register_global_id(
            &mut used_ids,
            errors,
            parcel.id.get(),
            WorldElementKind::Parcel,
            index,
        ) {
            parcel_index.insert(
                parcel.id,
                ParcelEntry {
                    district_id: parcel.district_id,
                    cells: parcel.cells.iter().copied().collect(),
                },
            );
        }
    }

    for (index, building) in world.buildings.iter().enumerate() {
        register_global_id(
            &mut used_ids,
            errors,
            building.id.get(),
            WorldElementKind::Building,
            index,
        );
    }

    for (index, road) in world.roads.iter().enumerate() {
        register_global_id(
            &mut used_ids,
            errors,
            road.id.get(),
            WorldElementKind::Road,
            index,
        );
    }

    (district_ids, parcel_index)
}

fn validate_cell_sequence(
    cells: &[GridPos],
    kind: WorldElementKind,
    id: u64,
    field: &'static str,
    width: u32,
    height: u32,
    errors: &mut Vec<ValidationError>,
) {
    let mut seen = BTreeSet::new();
    for &cell in cells {
        if !in_bounds(cell, width, height) {
            errors.push(ValidationError::OutOfBounds {
                kind,
                id,
                field,
                cell,
                width,
                height,
            });
        }
        if !seen.insert(cell) {
            errors.push(ValidationError::DuplicateCell { kind, id, cell });
        }
    }
}

fn validate_parcels(
    world: &WorldDefinition,
    district_ids: &BTreeSet<DistrictId>,
    errors: &mut Vec<ValidationError>,
) {
    let width = world.settings.width;
    let height = world.settings.height;

    for parcel in &world.parcels {
        if !district_ids.contains(&parcel.district_id) {
            errors.push(ValidationError::UnknownDistrictReference {
                kind: WorldElementKind::Parcel,
                owner_id: parcel.id.get(),
                district_id: parcel.district_id,
            });
        }

        if parcel.cells.is_empty() {
            errors.push(ValidationError::EmptyCells {
                kind: WorldElementKind::Parcel,
                id: parcel.id.get(),
            });
            continue;
        }

        validate_cell_sequence(
            &parcel.cells,
            WorldElementKind::Parcel,
            parcel.id.get(),
            "cells",
            width,
            height,
            errors,
        );
    }
}

fn validate_buildings(
    world: &WorldDefinition,
    district_ids: &BTreeSet<DistrictId>,
    parcel_index: &BTreeMap<ParcelId, ParcelEntry>,
    errors: &mut Vec<ValidationError>,
) {
    let width = world.settings.width;
    let height = world.settings.height;
    let mut occupied_cells: BTreeMap<GridPos, BuildingId> = BTreeMap::new();

    for building in &world.buildings {
        if !in_bounds(building.position, width, height) {
            errors.push(ValidationError::OutOfBounds {
                kind: WorldElementKind::Building,
                id: building.id.get(),
                field: "position",
                cell: building.position,
                width,
                height,
            });
        }

        if let Some(footprint) = &building.footprint {
            if footprint.is_empty() {
                errors.push(ValidationError::EmptyBuildingFootprint {
                    building_id: building.id,
                });
            } else {
                validate_cell_sequence(
                    footprint,
                    WorldElementKind::Building,
                    building.id.get(),
                    "footprint",
                    width,
                    height,
                    errors,
                );
                if !footprint.contains(&building.position) {
                    errors.push(ValidationError::BuildingPositionNotInFootprint {
                        building_id: building.id,
                        position: building.position,
                    });
                }
            }
        }

        if let Some(district_id) = building.district_id {
            if !district_ids.contains(&district_id) {
                errors.push(ValidationError::UnknownDistrictReference {
                    kind: WorldElementKind::Building,
                    owner_id: building.id.get(),
                    district_id,
                });
            }
        }

        let effective_cells: BTreeSet<GridPos> =
            building.effective_footprint().iter().copied().collect();

        if let Some(parcel_id) = building.parcel_id {
            match parcel_index.get(&parcel_id) {
                None => {
                    errors.push(ValidationError::UnknownParcelReference {
                        building_id: building.id,
                        parcel_id,
                    });
                }
                Some(parcel) => {
                    if let Some(building_district_id) = building.district_id {
                        if building_district_id != parcel.district_id {
                            errors.push(ValidationError::BuildingDistrictParcelMismatch {
                                building_id: building.id,
                                building_district_id,
                                parcel_id,
                                parcel_district_id: parcel.district_id,
                            });
                        }
                    }

                    for &cell in &effective_cells {
                        if !parcel.cells.contains(&cell) {
                            errors.push(ValidationError::BuildingFootprintOutsideParcel {
                                building_id: building.id,
                                parcel_id,
                                cell,
                            });
                        }
                    }
                }
            }
        }

        for &cell in &effective_cells {
            if let Some(&first_building_id) = occupied_cells.get(&cell) {
                errors.push(ValidationError::OverlappingBuildings {
                    first_building_id,
                    second_building_id: building.id,
                    cell,
                });
            } else {
                occupied_cells.insert(cell, building.id);
            }
        }
    }
}

fn validate_roads(world: &WorldDefinition, errors: &mut Vec<ValidationError>) {
    let width = world.settings.width;
    let height = world.settings.height;

    for road in &world.roads {
        if road.cells.is_empty() {
            errors.push(ValidationError::EmptyCells {
                kind: WorldElementKind::Road,
                id: road.id.get(),
            });
            continue;
        }

        validate_cell_sequence(
            &road.cells,
            WorldElementKind::Road,
            road.id.get(),
            "cells",
            width,
            height,
            errors,
        );
    }
}

fn compute_total_capacity(world: &WorldDefinition, errors: &mut Vec<ValidationError>) -> u128 {
    let mut total: u128 = 0;
    for building in &world.buildings {
        match total.checked_add(u128::from(building.capacity)) {
            Some(next) => total = next,
            None => {
                errors.push(ValidationError::CapacityOverflow);
                return u128::MAX;
            }
        }
    }
    total
}

const fn in_bounds(cell: GridPos, width: u32, height: u32) -> bool {
    cell.x < width && cell.y < height
}
