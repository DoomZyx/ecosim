use std::fmt::Write as _;
use std::process::ExitCode;

use ecosim_core::{load_and_validate_file, WorldSummary};
use ecosim_simulation::WorldState;

const USAGE: &str = "Usage:\n  ecosim-cli validate <world.json>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match execute(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &[String]) -> Result<String, String> {
    match args {
        [] => Err(format!("missing subcommand\n\n{USAGE}")),
        [flag] if flag == "--help" || flag == "-h" || flag == "help" => Ok(USAGE.to_owned()),
        [cmd, path] if cmd == "validate" => {
            let validated = load_and_validate_file(path).map_err(|err| err.to_string())?;
            let summary = validated.summary();
            let _state = WorldState::from_definition(validated);
            Ok(format_summary(&summary))
        }
        [cmd, ..] if cmd == "validate" => Err(format!(
            "validate requires exactly one <world.json> argument\n\n{USAGE}"
        )),
        [unknown, ..] => Err(format!("unknown subcommand '{unknown}'\n\n{USAGE}")),
    }
}

fn format_summary(summary: &WorldSummary) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "World valid: {}", summary.world_id);
    let _ = writeln!(out, "  schema_version: {}", summary.schema_version);
    let _ = writeln!(out, "  seed: {}", summary.seed);
    let _ = writeln!(out, "  profile: {}", summary.profile);
    let _ = writeln!(
        out,
        "  dimensions: {}x{} (tile: {}x{})",
        summary.width, summary.height, summary.tile_width, summary.tile_height
    );
    let _ = writeln!(out, "  districts: {}", summary.district_count);
    let _ = writeln!(
        out,
        "  parcels: {} ({} cells)",
        summary.parcel_count, summary.parcel_cell_count
    );
    let _ = writeln!(
        out,
        "  buildings: {} (total capacity: {})",
        summary.building_count, summary.total_building_capacity
    );
    let _ = write!(
        out,
        "  roads: {} ({} cells)",
        summary.road_count, summary.road_cell_count
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_world_summary_cleanly() {
        let summary = WorldSummary {
            world_id: "modern-town-prototype".to_owned(),
            schema_version: 1,
            seed: 42,
            profile: "modern_balanced".to_owned(),
            width: 64,
            height: 64,
            tile_width: 64,
            tile_height: 32,
            district_count: 3,
            parcel_count: 3,
            parcel_cell_count: 12,
            building_count: 2,
            total_building_capacity: 12,
            road_count: 1,
            road_cell_count: 13,
        };

        let rendered = format_summary(&summary);
        assert!(rendered.contains("World valid: modern-town-prototype"));
        assert!(rendered.contains("dimensions: 64x64 (tile: 64x32)"));
        assert!(rendered.contains("buildings: 2 (total capacity: 12)"));
        assert!(rendered.contains("roads: 1 (13 cells)"));
    }

    #[test]
    fn rejects_invalid_cli_arguments() {
        let err = execute(&[]).expect_err("empty args should fail");
        assert!(err.contains("missing subcommand"));

        let err = execute(&["validate".to_owned()]).expect_err("missing path should fail");
        assert!(err.contains("validate requires exactly one"));

        let err = execute(&["simulate".to_owned()]).expect_err("unknown cmd should fail");
        assert!(err.contains("unknown subcommand 'simulate'"));
    }

    #[test]
    fn validates_modern_town_file_via_cli_execute() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scenarios/modern-town/world.json"
        );
        let output = execute(&["validate".to_owned(), path.to_owned()])
            .expect("modern-town fixture should validate via CLI");
        assert!(output.contains("World valid: modern-town-prototype"));
        assert!(output.contains("districts: 3"));
    }
}
