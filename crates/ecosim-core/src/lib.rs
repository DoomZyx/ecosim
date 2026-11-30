pub mod ids;
pub mod validate;
pub mod world;

pub use ids::{BuildingId, DistrictId, EntityId, ParcelId, RoadId, SimTime, WorldElementKind};
pub use validate::{
    load_and_validate_file, load_and_validate_str, validate_world, ValidatedWorld, ValidationError,
    ValidationErrors, WorldLoadError,
};
pub use world::{
    Building, BuildingType, District, DistrictType, GridPos, LandUse, Parcel, Road, RoadKind,
    WorldDefinition, WorldIoOrJsonError, WorldSettings, WorldSummary, DEFAULT_PROFILE,
    MAX_WORLD_DIMENSION, SUPPORTED_SCHEMA_VERSION,
};

#[cfg(test)]
mod tests {
    use super::*;

    const MODERN_TOWN_JSON: &str = include_str!("../../../scenarios/modern-town/world.json");

    fn parse_modern_town() -> WorldDefinition {
        WorldDefinition::from_json_str(MODERN_TOWN_JSON).expect("fixture JSON should parse")
    }

    #[test]
    fn validates_modern_town_fixture() {
        let validated =
            load_and_validate_str(MODERN_TOWN_JSON).expect("modern-town fixture should be valid");
        let summary = validated.summary();

        assert_eq!(summary.world_id, "modern-town-prototype");
        assert_eq!(summary.schema_version, 1);
        assert_eq!(summary.seed, 42);
        assert_eq!(summary.profile, "modern_balanced");
        assert_eq!(summary.width, 64);
        assert_eq!(summary.height, 64);
        assert_eq!(summary.tile_width, 64);
        assert_eq!(summary.tile_height, 32);
        assert_eq!(summary.district_count, 3);
        assert_eq!(summary.parcel_count, 3);
        assert_eq!(summary.parcel_cell_count, 12);
        assert_eq!(summary.building_count, 2);
        assert_eq!(summary.total_building_capacity, 12);
        assert_eq!(summary.road_count, 1);
        assert_eq!(summary.road_cell_count, 13);
    }

    #[test]
    fn rejects_unknown_fields_like_terrain() {
        let json = r#"{
            "schema_version": 1,
            "world_id": "test",
            "seed": 1,
            "settings": { "width": 8, "height": 8, "tile_width": 64, "tile_height": 32 },
            "districts": [],
            "parcels": [],
            "buildings": [],
            "roads": [],
            "terrain": []
        }"#;

        let err = WorldDefinition::from_json_str(json).expect_err("unknown field should fail");
        assert!(err.to_string().contains("unknown field `terrain`"));
    }

    #[test]
    fn defaults_profile_when_omitted() {
        let json = r#"{
            "schema_version": 1,
            "world_id": "default-profile",
            "seed": 7,
            "settings": { "width": 8, "height": 8, "tile_width": 64, "tile_height": 32 },
            "districts": [],
            "parcels": [],
            "buildings": [],
            "roads": []
        }"#;

        let validated = load_and_validate_str(json).expect("minimal world should be valid");
        assert_eq!(validated.definition().settings.profile, DEFAULT_PROFILE);
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let mut world = parse_modern_town();
        world.schema_version = 2;

        let err = validate_world(world).expect_err("schema_version 2 should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::UnsupportedSchemaVersion {
                expected: 1,
                found: 2,
            }));
    }

    #[test]
    fn rejects_invalid_dimensions() {
        let mut world = parse_modern_town();
        world.settings.width = 0;
        world.settings.height = 1025;
        world.settings.tile_width = 0;

        let err = validate_world(world).expect_err("invalid dimensions should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::InvalidWorldDimensions {
                width: 0,
                height: 1025,
                max: MAX_WORLD_DIMENSION,
            }));
        assert!(err
            .errors()
            .contains(&ValidationError::InvalidTileDimensions {
                tile_width: 0,
                tile_height: 32,
            }));
    }

    #[test]
    fn rejects_duplicate_ids_within_and_across_element_kinds() {
        let mut world = parse_modern_town();
        // Intra-collection duplicate: second district reuses id 1.
        world.districts[1].id = DistrictId(1);
        // Cross-collection duplicate: road reuses building id 1001.
        world.roads[0].id = RoadId(1001);

        let err = validate_world(world).expect_err("duplicate IDs should fail");
        assert!(err.errors().contains(&ValidationError::DuplicateId {
            id: 1,
            first_kind: WorldElementKind::District,
            first_index: 0,
            duplicate_kind: WorldElementKind::District,
            duplicate_index: 1,
        }));
        assert!(err.errors().contains(&ValidationError::DuplicateId {
            id: 1001,
            first_kind: WorldElementKind::Building,
            first_index: 0,
            duplicate_kind: WorldElementKind::Road,
            duplicate_index: 0,
        }));
    }

    #[test]
    fn rejects_zero_ids() {
        let mut world = parse_modern_town();
        world.roads[0].id = RoadId(0);

        let err = validate_world(world).expect_err("zero id should fail");
        assert!(err.errors().contains(&ValidationError::ZeroId {
            kind: WorldElementKind::Road,
            index: 0,
        }));
    }

    #[test]
    fn rejects_out_of_bounds_coordinates() {
        let mut world = parse_modern_town();
        world.roads[0].cells.push(GridPos::new(64, 12));
        world.parcels[0].cells.push(GridPos::new(8, 64));

        let err = validate_world(world).expect_err("out-of-bounds cells should fail");
        assert!(err.errors().contains(&ValidationError::OutOfBounds {
            kind: WorldElementKind::Road,
            id: 2001,
            field: "cells",
            cell: GridPos::new(64, 12),
            width: 64,
            height: 64,
        }));
        assert!(err.errors().contains(&ValidationError::OutOfBounds {
            kind: WorldElementKind::Parcel,
            id: 101,
            field: "cells",
            cell: GridPos::new(8, 64),
            width: 64,
            height: 64,
        }));
    }

    #[test]
    fn rejects_duplicate_cells_in_parcel_road_and_footprint() {
        let mut world = parse_modern_town();
        world.parcels[0].cells.push(GridPos::new(8, 8));
        world.roads[0].cells.push(GridPos::new(8, 12));
        if let Some(footprint) = &mut world.buildings[0].footprint {
            footprint.push(GridPos::new(9, 8));
        }

        let err = validate_world(world).expect_err("duplicate cells should fail");
        assert!(err.errors().contains(&ValidationError::DuplicateCell {
            kind: WorldElementKind::Parcel,
            id: 101,
            cell: GridPos::new(8, 8),
        }));
        assert!(err.errors().contains(&ValidationError::DuplicateCell {
            kind: WorldElementKind::Road,
            id: 2001,
            cell: GridPos::new(8, 12),
        }));
        assert!(err.errors().contains(&ValidationError::DuplicateCell {
            kind: WorldElementKind::Building,
            id: 1001,
            cell: GridPos::new(9, 8),
        }));
    }

    #[test]
    fn rejects_unknown_district_and_parcel_references() {
        let mut world = parse_modern_town();
        world.parcels[2].district_id = DistrictId(999);
        world.buildings[0].district_id = Some(DistrictId(888));
        world.buildings[1].parcel_id = Some(ParcelId(777));

        let err = validate_world(world).expect_err("unknown references should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::UnknownDistrictReference {
                kind: WorldElementKind::Parcel,
                owner_id: 103,
                district_id: DistrictId(999),
            }));
        assert!(err
            .errors()
            .contains(&ValidationError::UnknownDistrictReference {
                kind: WorldElementKind::Building,
                owner_id: 1001,
                district_id: DistrictId(888),
            }));
        assert!(err
            .errors()
            .contains(&ValidationError::UnknownParcelReference {
                building_id: BuildingId(1002),
                parcel_id: ParcelId(777),
            }));
    }

    #[test]
    fn rejects_district_parcel_mismatch_and_does_not_infer_missing_district() {
        let mut mismatch_world = parse_modern_town();
        mismatch_world.buildings[0].district_id = Some(DistrictId(2));

        let err = validate_world(mismatch_world).expect_err("district mismatch should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::BuildingDistrictParcelMismatch {
                building_id: BuildingId(1001),
                building_district_id: DistrictId(2),
                parcel_id: ParcelId(101),
                parcel_district_id: DistrictId(1),
            }));

        let mut no_district_world = parse_modern_town();
        no_district_world.buildings[0].district_id = None;
        let validated = validate_world(no_district_world)
            .expect("omitted building.district_id should be valid");
        assert_eq!(validated.definition().buildings[0].district_id, None);
    }

    #[test]
    fn enforces_building_footprint_and_overlap_rules() {
        // 1. Empty footprint is invalid.
        let mut empty_fp = parse_modern_town();
        empty_fp.buildings[0].footprint = Some(Vec::new());
        let err = validate_world(empty_fp).expect_err("empty footprint should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::EmptyBuildingFootprint {
                building_id: BuildingId(1001),
            }));

        // 2. Position not inside footprint is invalid.
        let mut pos_outside_fp = parse_modern_town();
        pos_outside_fp.buildings[0].footprint = Some(vec![GridPos::new(9, 8), GridPos::new(9, 9)]);
        let err =
            validate_world(pos_outside_fp).expect_err("position absent from footprint should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::BuildingPositionNotInFootprint {
                building_id: BuildingId(1001),
                position: GridPos::new(8, 8),
            }));

        // 3. Footprint extending outside parcel is invalid.
        let mut outside_parcel = parse_modern_town();
        if let Some(fp) = &mut outside_parcel.buildings[0].footprint {
            fp.push(GridPos::new(10, 8));
        }
        let err =
            validate_world(outside_parcel).expect_err("footprint cell outside parcel should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::BuildingFootprintOutsideParcel {
                building_id: BuildingId(1001),
                parcel_id: ParcelId(101),
                cell: GridPos::new(10, 8),
            }));

        // 4. Overlapping buildings (including default single-cell footprint from position).
        let mut overlap = parse_modern_town();
        overlap.buildings.push(Building {
            id: BuildingId(1003),
            kind: BuildingType::Cafe,
            district_id: Some(DistrictId(1)),
            parcel_id: Some(ParcelId(101)),
            position: GridPos::new(9, 9),
            footprint: None,
            capacity: 2,
        });
        let err = validate_world(overlap).expect_err("overlapping buildings should fail");
        assert!(err
            .errors()
            .contains(&ValidationError::OverlappingBuildings {
                first_building_id: BuildingId(1001),
                second_building_id: BuildingId(1003),
                cell: GridPos::new(9, 9),
            }));
    }

    #[test]
    fn allows_building_without_footprint_when_position_is_inside_parcel_and_unoccupied() {
        let mut world = parse_modern_town();
        world.buildings.push(Building {
            id: BuildingId(1003),
            kind: BuildingType::Cafe,
            district_id: None,
            parcel_id: Some(ParcelId(103)),
            position: GridPos::new(28, 25),
            footprint: None,
            capacity: 6,
        });

        let validated = validate_world(world).expect("building without footprint should be valid");
        assert_eq!(validated.summary().building_count, 3);
        assert_eq!(validated.summary().total_building_capacity, 18);
    }

    #[test]
    fn computes_total_capacity_without_overflow_for_max_u64_buildings() {
        let mut world = parse_modern_town();
        world.buildings[0].capacity = u64::MAX;
        world.buildings[1].capacity = u64::MAX;

        let validated =
            validate_world(world).expect("large u64 capacities should sum cleanly into u128");
        let expected = u128::from(u64::MAX) * 2;
        assert_eq!(validated.summary().total_building_capacity, expected);
    }
}
