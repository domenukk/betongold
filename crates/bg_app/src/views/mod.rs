//! Typed `views.json` canonical camera manifest loader.

use std::{fs, path::Path};

use glam::Vec3;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Supported `views.json` schema version.
pub const VIEWS_SCHEMA_VERSION: u32 = 1;

/// Top-level `views.json` manifest describing canonical headless capture shots.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewsManifest {
    /// Manifest format version (must equal [`VIEWS_SCHEMA_VERSION`]).
    pub schema_version: u32,
    /// Game slug (`"betongold"`).
    pub game: String,
    /// Target output resolution `[width, height]` in pixels.
    pub resolution: [u32; 2],
    /// Ordered list of named camera views.
    pub views: Vec<ViewSpec>,
}

/// Single canonical camera view entry from `views.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewSpec {
    /// Unique view slug (used for `<name>.png`).
    pub name: String,
    /// Preset gamestate slug passed to the simulation kernel.
    pub gamestate: String,
    /// Human-readable description of what the shot verifies.
    pub description: String,
    /// World-space camera eye coordinates `[x, y, z]`.
    pub camera_pos: [f32; 3],
    /// World-space camera look-at target `[x, y, z]`.
    pub camera_target: [f32; 3],
    /// Vertical field of view in degrees.
    pub fov_deg: f32,
    /// Lighting mood slug (`"midday"`, `"golden"`, `"night"`, or `"rain"`).
    pub mood: String,
    /// Whether HUD overlays should be hidden during capture.
    pub clean_hud: bool,
}

impl ViewSpec {
    /// Returns the camera eye position as a [`Vec3`].
    #[must_use]
    pub const fn eye(&self) -> Vec3 {
        Vec3::new(self.camera_pos[0], self.camera_pos[1], self.camera_pos[2])
    }

    /// Returns the camera look-at target as a [`Vec3`].
    #[must_use]
    pub const fn target(&self) -> Vec3 {
        Vec3::new(
            self.camera_target[0],
            self.camera_target[1],
            self.camera_target[2],
        )
    }
}

/// Error returned while loading or validating `views.json`.
#[derive(Debug, Error)]
pub enum ViewsError {
    /// Failed to read the manifest file from disk.
    #[error("failed to read views manifest `{path}`: {source}")]
    Io {
        /// Path that failed to read.
        path: String,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// Failed to parse the manifest JSON.
    #[error("failed to parse views manifest `{path}`: {source}")]
    Parse {
        /// Path that failed to parse.
        path: String,
        /// Underlying `serde_json` error.
        #[source]
        source: serde_json::Error,
    },
    /// Manifest failed structural validation.
    #[error("invalid views manifest `{path}`: {reason}")]
    Validation {
        /// Path that failed validation.
        path: String,
        /// Human-readable validation failure reason.
        reason: String,
    },
}

impl ViewsManifest {
    /// Reads and validates a `views.json` file from `path`.
    ///
    /// # Errors
    /// Returns [`ViewsError`] if the file cannot be read, parsed as JSON, or has invalid fields.
    pub fn load(path: &Path) -> Result<Self, ViewsError> {
        let display = path.display().to_string();
        let raw = fs::read_to_string(path).map_err(|source| ViewsError::Io {
            path: display.clone(),
            source,
        })?;
        Self::parse_str(&raw, &display)
    }

    /// Parses and validates a `views.json` string.
    ///
    /// # Errors
    /// Returns [`ViewsError`] if JSON deserialization or validation fails.
    pub fn parse_str(raw: &str, source_label: &str) -> Result<Self, ViewsError> {
        let manifest: Self = serde_json::from_str(raw).map_err(|source| ViewsError::Parse {
            path: source_label.to_owned(),
            source,
        })?;
        manifest.validate(source_label)?;
        Ok(manifest)
    }

    /// Finds a view specification by exact `name`.
    #[must_use]
    pub fn find_view(&self, name: &str) -> Option<&ViewSpec> {
        self.views.iter().find(|view| view.name == name)
    }

    /// Returns the target framebuffer width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.resolution[0]
    }

    /// Returns the target framebuffer height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.resolution[1]
    }

    fn validate(&self, source_label: &str) -> Result<(), ViewsError> {
        let invalid = |reason: String| ViewsError::Validation {
            path: source_label.to_owned(),
            reason,
        };
        if self.schema_version != VIEWS_SCHEMA_VERSION {
            return Err(invalid(format!(
                "unsupported schema_version {} (expected {VIEWS_SCHEMA_VERSION})",
                self.schema_version
            )));
        }
        if self.width() == 0 || self.height() == 0 {
            return Err(invalid(format!(
                "resolution must be non-zero, got {}x{}",
                self.width(),
                self.height()
            )));
        }
        if self.views.is_empty() {
            return Err(invalid("views list must not be empty".to_owned()));
        }
        for view in &self.views {
            if view.name.trim().is_empty() {
                return Err(invalid("view name must not be empty".to_owned()));
            }
            if !view.fov_deg.is_finite() || !(10.0..=140.0).contains(&view.fov_deg) {
                return Err(invalid(format!(
                    "view `{}` has invalid fov_deg {}",
                    view.name, view.fov_deg
                )));
            }
            if !view.eye().is_finite() || !view.target().is_finite() {
                return Err(invalid(format!(
                    "view `{}` has non-finite camera coordinates",
                    view.name
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_workspace_views_manifest() {
        let raw = include_str!("../../../../views.json");
        let manifest = ViewsManifest::parse_str(raw, "views.json").expect("valid views.json");
        assert_eq!(manifest.schema_version, VIEWS_SCHEMA_VERSION);
        assert_eq!(manifest.width(), 1_280);
        assert_eq!(manifest.height(), 720);
        assert_eq!(manifest.views.len(), 7);
        assert!(manifest.find_view("hero_kreuzkiez_day").is_some());
        assert!(manifest.find_view("behind_curtain_reverse").is_some());
    }

    #[test]
    fn rejects_invalid_fov_and_empty_views() {
        let bad = r#"{"schema_version":1,"game":"betongold","resolution":[1280,720],"views":[]}"#;
        assert!(ViewsManifest::parse_str(bad, "bad").is_err());

        let bad_fov = r#"{"schema_version":1,"game":"betongold","resolution":[1280,720],"views":[{"name":"x","gamestate":"hero_kreuzkiez","description":"d","camera_pos":[0,0,0],"camera_target":[1,0,0],"fov_deg":200.0,"mood":"midday","clean_hud":true}]}"#;
        assert!(ViewsManifest::parse_str(bad_fov, "bad_fov").is_err());
    }
}
