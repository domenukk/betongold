//! Canonical mesh IDs, semantic PBR material catalog, and runtime mesh buffer structs.

use crate::glb_kit::glb::{AlphaMode, PbrMaterialSpec};

/// Recommended world `Y` spawn offset (`m`) for [`AssetMeshId::SpreeBridge`].
///
/// The bridge mesh itself rests flush on local `y = 0.0` (pier bases) with its road deck ends at
/// local `y = 2.60 m` and arch waterline at `y = 1.75 m`. Spawning at `-2.60 m` seats the piers on
/// the riverbed (`-2.6 m`), places the water (`-0.85 m`) neatly beneath the brick arches, and aligns
/// both roadway ends flush with `GROUND_Y_M = 0.0`.
pub const SPREE_BRIDGE_EMBED_Y_M: f32 = -2.6;

/// Local elevation (`m`) of the [`AssetMeshId::SpreeBridge`] roadway ends above its pier base.
pub const SPREE_BRIDGE_DECK_Y_M: f64 = 2.6;

/// Recommended world `Y` spawn offset (`m`) for [`AssetMeshId::QuayPier`].
///
/// Pier pilings rest flush on local `y = 0.0` (matching the `-2.6 m` riverbed), the moored boat
/// sits at local `y = 1.75 m` (`WATER_Y_M = -0.85`), the timber deck sits at `y = 2.28 m`
/// (`-0.32 m` world), and the landing steps reach `y = 2.60 m` (`GROUND_Y_M = 0.0`).
pub const QUAY_PIER_EMBED_Y_M: f32 = -2.6;

/// Discrete footprint dimensions in `4.0 m` world grid tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FootprintTiles {
    /// Width along the `+X` axis in tiles.
    pub width: u8,
    /// Depth along the `+Z` axis in tiles.
    pub depth: u8,
}

/// Allowed horizontal mesh bounding footprint in meters (`X` width by `Z` depth).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootprintM {
    /// Total allowed span along `X` (`m`), centered at `0.0`.
    pub width: f32,
    /// Total allowed span along `Z` (`m`), centered at `0.0`.
    pub depth: f32,
}

/// All 37 procedural 3D asset identifiers shared between `bg_forge` and `bg_render`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetMeshId {
    /// Warm ochre-sand 5-floor Gründerzeit tenement (`1x1`).
    AltbauA,
    /// Dusty rose-terracotta 5-floor Gründerzeit tenement with bay window (`1x1`).
    AltbauB,
    /// Muted Berlin sage-mint 4-floor corner-chamfer Gründerzeit tenement (`1x1`).
    AltbauC,
    /// Renovated alabaster-cream and brass luxury tenement with glass penthouse (`1x1`).
    AltbauLux,
    /// Iconic East Berlin 6-floor prefabricated concrete slab block (`1x1`).
    Plattenbau,
    /// Renovated insulated modernist slab block with timber fins and green roof (`1x1`).
    PlattenbauLux,
    /// Merged `2x1` twin-wing luxury limestone and warm-brick courtyard block.
    Superblock2x1,
    /// Flagship `2x2` merged grand perimeter block enclosing a sunken courtyard.
    Superblock2x2,
    /// Cozy 2-story Berlin corner kiosk with striped awning and sidewalk umbrellas (`1x1`).
    Spaeti,
    /// Sage-and-oak minimalist neighborhood café with tall arched windows (`1x1`).
    MatchaBistro,
    /// Monumental industrial brick power-plant techno club (`1x1`).
    KlangwerkClub,
    /// Brick boiler hall with twin red-and-white striped chimneys (`1x1`).
    Heizwerk,
    /// Limestone-and-navy civic police precinct with roof beacon dome (`1x1`).
    Polizeiwache,
    /// Stepped Art-Deco modernist `Kaltmiete-Spitze` skyscraper landmark (`2x2`).
    MegaTower,
    /// Red-brick *Rotes Rathaus*-inspired civic hall with central clock tower (`2x2`).
    Rathaus,
    /// Horizon hero TV tower landmark with fluted shaft and faceted steel sphere.
    AlexTurm,
    /// *Oberbaumbrücke*-inspired twin-tower double-deck brick viaduct (`4.0 x 8.4 m`).
    SpreeBridge,
    /// Sculpted multi-lobe organic Berlin linden tree.
    LindenTree,
    /// Classic Schinkel-inspired dark cast-iron hexagonal streetlamp.
    StreetLamp,
    /// Yellow lattice-mast construction tower crane with boom and counterweight.
    TowerCrane,
    /// Wraparound tubular steel scaffolding frame for `1x1` building upgrades.
    Scaffold,
    /// Colorful draped cloth banners, pennant strings, and rooftop speakers for squatted blocks.
    SquatBanner,
    /// Iconic Berlin yellow articulated 2-car tram with pantograph.
    TramCar,
    /// Sleek silver-and-navy Berlin patrol van with blue rooftop lightbar.
    PoliceVan,
    /// Low-profile European river cargo/sightseeing barge.
    SpreeBarge,
    /// Stylized diorama pedestrian figurine.
    Citizen,
    /// Stylized diorama protester figurine carrying a raised blank picket sign.
    Protester,
    /// Multi-mass muted perimeter Berlin block silhouette for the 360-degree horizon ring.
    HorizonBlock,
    /// Stylized compact parked Berlin hatchback/sedan (`~1.56 m` long).
    ParkedCar,
    /// Timber waterfront quay dock with driven pilings and tiny moored rowboat.
    QuayPier,
    /// Classic circular limestone Berlin plaza fountain with tiered bowls and water jets.
    ParkFountain,
    /// Sidewalk café round table with striped angled umbrella and two bistro chairs.
    CafeSet,
    /// Tubular steel U-rack with three colorful parked Berlin bicycles.
    BikeRack,
    /// Iconic Berlin cylindrical Litfaßsäule advertising pillar with Bauhaus poster bands.
    Litfass,
    /// Sleek German dark-gray sidewalk traffic-light pole (`Ampel`) with signal box.
    Ampel,
    /// Sculpted Berlin pocket park with central planter, oak pergola, benches, and leaf-card trees.
    CityPark,
    /// Iconic Berlin *U-Bahn* street entrance pavilion with arched glass canopy and tall `U` pylon.
    UbahnStation,
}

impl AssetMeshId {
    /// Complete ordered list of all 37 procedural asset IDs.
    pub const ALL: [Self; 37] = [
        Self::AltbauA,
        Self::AltbauB,
        Self::AltbauC,
        Self::AltbauLux,
        Self::Plattenbau,
        Self::PlattenbauLux,
        Self::Superblock2x1,
        Self::Superblock2x2,
        Self::Spaeti,
        Self::MatchaBistro,
        Self::KlangwerkClub,
        Self::Heizwerk,
        Self::Polizeiwache,
        Self::MegaTower,
        Self::Rathaus,
        Self::AlexTurm,
        Self::SpreeBridge,
        Self::LindenTree,
        Self::StreetLamp,
        Self::TowerCrane,
        Self::Scaffold,
        Self::SquatBanner,
        Self::TramCar,
        Self::PoliceVan,
        Self::SpreeBarge,
        Self::Citizen,
        Self::Protester,
        Self::HorizonBlock,
        Self::ParkedCar,
        Self::QuayPier,
        Self::ParkFountain,
        Self::CafeSet,
        Self::BikeRack,
        Self::Litfass,
        Self::Ampel,
        Self::CityPark,
        Self::UbahnStation,
    ];

    /// Canonical `snake_case` identifier matching `docs/CONTRACTS.md`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AltbauA => "altbau_a",
            Self::AltbauB => "altbau_b",
            Self::AltbauC => "altbau_c",
            Self::AltbauLux => "altbau_lux",
            Self::Plattenbau => "plattenbau",
            Self::PlattenbauLux => "plattenbau_lux",
            Self::Superblock2x1 => "superblock_2x1",
            Self::Superblock2x2 => "superblock_2x2",
            Self::Spaeti => "spaeti",
            Self::MatchaBistro => "matcha_bistro",
            Self::KlangwerkClub => "klangwerk_club",
            Self::Heizwerk => "heizwerk",
            Self::Polizeiwache => "polizeiwache",
            Self::MegaTower => "mega_tower",
            Self::Rathaus => "rathaus",
            Self::AlexTurm => "alex_turm",
            Self::SpreeBridge => "spree_bridge",
            Self::LindenTree => "linden_tree",
            Self::StreetLamp => "street_lamp",
            Self::TowerCrane => "tower_crane",
            Self::Scaffold => "scaffold",
            Self::SquatBanner => "squat_banner",
            Self::TramCar => "tram_car",
            Self::PoliceVan => "police_van",
            Self::SpreeBarge => "spree_barge",
            Self::Citizen => "citizen",
            Self::Protester => "protester",
            Self::HorizonBlock => "horizon_block",
            Self::ParkedCar => "parked_car",
            Self::QuayPier => "quay_pier",
            Self::ParkFountain => "park_fountain",
            Self::CafeSet => "cafe_set",
            Self::BikeRack => "bike_rack",
            Self::Litfass => "litfass",
            Self::Ampel => "ampel",
            Self::CityPark => "city_park",
            Self::UbahnStation => "ubahn_station",
        }
    }

    /// Parses a canonical `snake_case` asset identifier.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.as_str() == name)
    }

    /// Canonical cooked `.glb` filename (e.g. `"altbau_a.glb"`).
    #[must_use]
    pub fn file_name(self) -> String {
        format!("{}.glb", self.as_str())
    }

    /// Returns `true` for placeable or landmark architectural buildings (excluding props/vehicles).
    #[must_use]
    pub const fn is_building(self) -> bool {
        matches!(
            self,
            Self::AltbauA
                | Self::AltbauB
                | Self::AltbauC
                | Self::AltbauLux
                | Self::Plattenbau
                | Self::PlattenbauLux
                | Self::Superblock2x1
                | Self::Superblock2x2
                | Self::Spaeti
                | Self::MatchaBistro
                | Self::KlangwerkClub
                | Self::Heizwerk
                | Self::Polizeiwache
                | Self::CityPark
                | Self::UbahnStation
                | Self::MegaTower
                | Self::Rathaus
                | Self::AlexTurm
                | Self::HorizonBlock
        )
    }

    /// Logical footprint in `4.0 m` grid tiles.
    #[must_use]
    pub const fn footprint_tiles(self) -> FootprintTiles {
        match self {
            Self::Superblock2x1 => FootprintTiles { width: 2, depth: 1 },
            Self::Superblock2x2 | Self::MegaTower | Self::Rathaus | Self::HorizonBlock => {
                FootprintTiles { width: 2, depth: 2 }
            }
            Self::SpreeBridge => FootprintTiles { width: 1, depth: 2 },
            _ => FootprintTiles { width: 1, depth: 1 },
        }
    }

    /// Maximum allowed horizontal footprint (`m`) centered at `(0, 0, 0)`.
    #[must_use]
    pub const fn footprint_m(self) -> FootprintM {
        match self {
            Self::AltbauA
            | Self::AltbauB
            | Self::AltbauC
            | Self::AltbauLux
            | Self::Plattenbau
            | Self::PlattenbauLux
            | Self::Spaeti
            | Self::MatchaBistro
            | Self::KlangwerkClub
            | Self::Heizwerk
            | Self::Polizeiwache
            | Self::CityPark
            | Self::UbahnStation => FootprintM {
                width: 3.75,
                depth: 3.75,
            },
            Self::Superblock2x1 => FootprintM {
                width: 7.75,
                depth: 3.75,
            },
            Self::Superblock2x2 | Self::MegaTower | Self::Rathaus | Self::HorizonBlock => {
                FootprintM {
                    width: 7.75,
                    depth: 7.75,
                }
            }
            Self::AlexTurm => FootprintM {
                width: 11.0,
                depth: 11.0,
            },
            Self::SpreeBridge => FootprintM {
                width: 4.0,
                depth: 8.4,
            },
            Self::Scaffold | Self::SquatBanner => FootprintM {
                width: 3.95,
                depth: 3.95,
            },
            Self::TowerCrane => FootprintM {
                width: 10.5,
                depth: 10.5,
            },
            Self::LindenTree => FootprintM {
                width: 3.15,
                depth: 3.15,
            },
            Self::StreetLamp | Self::Ampel => FootprintM {
                width: 0.9,
                depth: 0.9,
            },
            Self::TramCar => FootprintM {
                width: 1.4,
                depth: 3.8,
            },
            Self::PoliceVan => FootprintM {
                width: 1.2,
                depth: 2.2,
            },
            Self::SpreeBarge => FootprintM {
                width: 1.30,
                depth: 4.20,
            },
            Self::Citizen | Self::Protester => FootprintM {
                width: 0.7,
                depth: 0.7,
            },
            Self::ParkedCar => FootprintM {
                width: 1.0,
                depth: 1.8,
            },
            Self::QuayPier => FootprintM {
                width: 3.4,
                depth: 3.4,
            },
            Self::ParkFountain => FootprintM {
                width: 2.8,
                depth: 2.8,
            },
            Self::CafeSet => FootprintM {
                width: 1.8,
                depth: 1.8,
            },
            Self::BikeRack => FootprintM {
                width: 1.85,
                depth: 1.0,
            },
            Self::Litfass => FootprintM {
                width: 1.2,
                depth: 1.2,
            },
        }
    }

    /// Suggested world-space `Y` spawn elevation (`m`) relative to `GROUND_Y_M = 0.0`.
    #[must_use]
    pub const fn suggested_spawn_y(self) -> f32 {
        match self {
            Self::SpreeBridge => SPREE_BRIDGE_EMBED_Y_M,
            Self::QuayPier => QUAY_PIER_EMBED_Y_M,
            _ => 0.0,
        }
    }
}

/// Identifies which procedural PBR texture triad pairs best with a semantic material slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProceduralTextureKind {
    /// Fine tactile Berlin stucco/plaster grain.
    Plaster,
    /// Granite cobblestone and asphalt micro-variation.
    Cobble,
    /// Running-bond red/clinker brick courses with mortar grooves.
    Brick,
    /// Overlapping scalloped terracotta or slate roof tiles.
    RoofTile,
    /// Precast Plattenbau concrete panel seams and speckle.
    Concrete,
}

impl ProceduralTextureKind {
    /// All five procedural texture families.
    pub const ALL: [Self; 5] = [
        Self::Plaster,
        Self::Cobble,
        Self::Brick,
        Self::RoofTile,
        Self::Concrete,
    ];

    /// Canonical `snake_case` name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plaster => "plaster",
            Self::Cobble => "cobble",
            Self::Brick => "brick",
            Self::RoofTile => "roof_tile",
            Self::Concrete => "concrete",
        }
    }
}

/// Dynamic emissive behavior hint for `bg_render` lighting-mood upgrades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmissiveRole {
    /// Non-emissive opaque/metallic surface.
    None,
    /// Warm amber interior glazing (ramps up at dusk, night, and rain).
    WindowWarm,
    /// Moody warm-magenta club glazing for `KlangwerkClub`.
    WindowClub,
    /// Flashing blue police beacon / lightbar glass.
    PoliceBeacon,
}

/// Semantic material slots shared across all 28 procedural meshes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaterialSlot {
    /// Warm amber-lit interior apartment, lantern, and shopfront glass.
    WindowLit,
    /// Deep cool-slate recessed dark glass.
    WindowDark,
    /// Warm-magenta glowing industrial club glass.
    WindowClub,
    /// Blue flashing police beacon dome and lightbar glass.
    WindowBeacon,
    /// Smoked-teal reflective curtain-wall and penthouse glass.
    GlassCrown,
    /// Warm ochre-sand Gründerzeit plaster.
    PlasterOchre,
    /// Dusty rose-terracotta Gründerzeit plaster.
    PlasterRose,
    /// Muted Berlin sage-mint Gründerzeit plaster.
    PlasterMint,
    /// Warm alabaster-cream plaster.
    PlasterCream,
    /// Renovated clean warm-white plaster.
    PlasterWhite,
    /// Soft muted plaster for distant horizon silhouettes.
    PlasterMuted,
    /// Warm limestone for civic and luxury superblocks.
    PlasterLimestone,
    /// Classic Berlin red masonry brick.
    BrickRed,
    /// Dark industrial clinker brick.
    BrickDark,
    /// East Berlin prefabricated concrete slab.
    ConcretePanel,
    /// Darker dressed stone plinth and curb base.
    StonePlinth,
    /// Terracotta roof tiles.
    RoofClay,
    /// Charcoal-blue Berlin slate roof.
    RoofSlate,
    /// Flat tar-gravel modernist roof.
    RoofTar,
    /// Oxidized emerald-patina copper spire cladding.
    CopperPatina,
    /// Brushed architectural steel, steel sphere, scaffold, and van silver.
    MetalSteel,
    /// Dark cast-iron railings, mullions, and streetlamps.
    MetalIron,
    /// Brushed champagne brass accents.
    MetalBrass,
    /// Warm copper boiler manifold piping.
    MetalCopper,
    /// Crisp cream stucco trim, cornices, window frames, and clock faces.
    TrimCream,
    /// Warm oak timber slats, café trim, and barge deck.
    WoodOak,
    /// Warm-brown tree trunk bark.
    WoodBark,
    /// Alpha-tested cupped leaf-sprig card canopy tinted via linear-RGB `COLOR_0` vertex colors.
    FoliageCard,
    /// Sunlit warm-olive upper foliage crown highlight.
    FoliageLight,
    /// Mid-tone olive/emerald foliage body.
    FoliageLeaf,
    /// Shaded deeper foliage and courtyard lawn.
    FoliageDark,
    /// Shimmering teal-slate plaza fountain basin water.
    WaterBasin,
    /// Iconic Berlin U-Bahn and tram yellow.
    TramYellow,
    /// Berlin police patrol navy.
    PoliceNavy,
    /// Vibrant crimson Späti striped awning and warning stripe.
    AwningRed,
    /// Olive-sage café awning and protective netting.
    AwningSage,
    /// Vibrant coral squatter banner cloth.
    BannerCoral,
    /// Vibrant amber squatter banner cloth.
    BannerAmber,
    /// Vibrant teal squatter banner cloth.
    BannerTeal,
    /// Industrial yellow tower crane steel.
    CraneYellow,
    /// Stylized citizen coat fabric.
    ClothCoat,
    /// Stylized figurine warm clay skin.
    SkinWarm,
    /// Stylized figurine dark espresso hair.
    HairDark,
}

impl MaterialSlot {
    /// Complete ordered list of all semantic material slots.
    pub const ALL: [Self; 43] = [
        Self::WindowLit,
        Self::WindowDark,
        Self::WindowClub,
        Self::WindowBeacon,
        Self::GlassCrown,
        Self::PlasterOchre,
        Self::PlasterRose,
        Self::PlasterMint,
        Self::PlasterCream,
        Self::PlasterWhite,
        Self::PlasterMuted,
        Self::PlasterLimestone,
        Self::BrickRed,
        Self::BrickDark,
        Self::ConcretePanel,
        Self::StonePlinth,
        Self::RoofClay,
        Self::RoofSlate,
        Self::RoofTar,
        Self::CopperPatina,
        Self::MetalSteel,
        Self::MetalIron,
        Self::MetalBrass,
        Self::MetalCopper,
        Self::TrimCream,
        Self::WoodOak,
        Self::WoodBark,
        Self::FoliageCard,
        Self::FoliageLight,
        Self::FoliageLeaf,
        Self::FoliageDark,
        Self::WaterBasin,
        Self::TramYellow,
        Self::PoliceNavy,
        Self::AwningRed,
        Self::AwningSage,
        Self::BannerCoral,
        Self::BannerAmber,
        Self::BannerTeal,
        Self::CraneYellow,
        Self::ClothCoat,
        Self::SkinWarm,
        Self::HairDark,
    ];

    /// Exact semantic `PascalCase` name emitted into `glTF` and [`ForgeSubmesh`].
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WindowLit => "WindowLit",
            Self::WindowDark => "WindowDark",
            Self::WindowClub => "WindowClub",
            Self::WindowBeacon => "WindowBeacon",
            Self::GlassCrown => "GlassCrown",
            Self::PlasterOchre => "PlasterOchre",
            Self::PlasterRose => "PlasterRose",
            Self::PlasterMint => "PlasterMint",
            Self::PlasterCream => "PlasterCream",
            Self::PlasterWhite => "PlasterWhite",
            Self::PlasterMuted => "PlasterMuted",
            Self::PlasterLimestone => "PlasterLimestone",
            Self::BrickRed => "BrickRed",
            Self::BrickDark => "BrickDark",
            Self::ConcretePanel => "ConcretePanel",
            Self::StonePlinth => "StonePlinth",
            Self::RoofClay => "RoofClay",
            Self::RoofSlate => "RoofSlate",
            Self::RoofTar => "RoofTar",
            Self::CopperPatina => "CopperPatina",
            Self::MetalSteel => "MetalSteel",
            Self::MetalIron => "MetalIron",
            Self::MetalBrass => "MetalBrass",
            Self::MetalCopper => "MetalCopper",
            Self::TrimCream => "TrimCream",
            Self::WoodOak => "WoodOak",
            Self::WoodBark => "WoodBark",
            Self::FoliageCard => "FoliageCard",
            Self::FoliageLight => "FoliageLight",
            Self::FoliageLeaf => "FoliageLeaf",
            Self::FoliageDark => "FoliageDark",
            Self::WaterBasin => "WaterBasin",
            Self::TramYellow => "TramYellow",
            Self::PoliceNavy => "PoliceNavy",
            Self::AwningRed => "AwningRed",
            Self::AwningSage => "AwningSage",
            Self::BannerCoral => "BannerCoral",
            Self::BannerAmber => "BannerAmber",
            Self::BannerTeal => "BannerTeal",
            Self::CraneYellow => "CraneYellow",
            Self::ClothCoat => "ClothCoat",
            Self::SkinWarm => "SkinWarm",
            Self::HairDark => "HairDark",
        }
    }

    /// Resolves a semantic material name back to its [`MaterialSlot`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.as_str() == name)
    }

    /// Returns the calibrated PBR descriptor for this material slot.
    #[must_use]
    pub fn spec(self) -> MaterialSlotSpec {
        match self {
            Self::WindowLit
            | Self::WindowDark
            | Self::WindowClub
            | Self::WindowBeacon
            | Self::GlassCrown => self.glazing_spec(),
            Self::PlasterOchre
            | Self::PlasterRose
            | Self::PlasterMint
            | Self::PlasterCream
            | Self::PlasterWhite
            | Self::PlasterMuted
            | Self::PlasterLimestone
            | Self::BrickRed
            | Self::BrickDark
            | Self::ConcretePanel
            | Self::StonePlinth
            | Self::RoofClay
            | Self::RoofSlate
            | Self::RoofTar => self.masonry_spec(),
            _ => self.accent_spec(),
        }
    }

    fn glazing_spec(self) -> MaterialSlotSpec {
        match self {
            Self::WindowLit => mk_emissive(
                self,
                [228, 174, 92],
                0.10,
                0.0,
                [1.0, 0.72, 0.30],
                EmissiveRole::WindowWarm,
            ),
            Self::WindowClub => mk_emissive(
                self,
                [204, 96, 134],
                0.10,
                0.0,
                [0.95, 0.32, 0.56],
                EmissiveRole::WindowClub,
            ),
            Self::WindowBeacon => mk_emissive(
                self,
                [72, 148, 232],
                0.12,
                0.0,
                [0.18, 0.56, 1.0],
                EmissiveRole::PoliceBeacon,
            ),
            Self::GlassCrown => mk_mat(self, [34, 48, 62], 0.05, 0.25, None),
            _ => mk_mat(self, [32, 42, 54], 0.06, 0.12, None),
        }
    }

    fn masonry_spec(self) -> MaterialSlotSpec {
        match self {
            Self::PlasterOchre => mk_mat(
                self,
                [226, 190, 132],
                0.86,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterRose => mk_mat(
                self,
                [212, 148, 132],
                0.86,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterMint => mk_mat(
                self,
                [158, 190, 168],
                0.86,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterCream => mk_mat(
                self,
                [232, 224, 206],
                0.84,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterWhite => mk_mat(
                self,
                [238, 235, 228],
                0.82,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterMuted => mk_mat(
                self,
                [202, 194, 180],
                0.90,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::PlasterLimestone => mk_mat(
                self,
                [222, 212, 192],
                0.80,
                0.0,
                Some(ProceduralTextureKind::Plaster),
            ),
            Self::BrickRed => mk_mat(
                self,
                [172, 80, 62],
                0.88,
                0.0,
                Some(ProceduralTextureKind::Brick),
            ),
            Self::BrickDark => mk_mat(
                self,
                [116, 62, 54],
                0.88,
                0.0,
                Some(ProceduralTextureKind::Brick),
            ),
            Self::ConcretePanel => mk_mat(
                self,
                [182, 180, 174],
                0.86,
                0.0,
                Some(ProceduralTextureKind::Concrete),
            ),
            Self::StonePlinth => mk_mat(
                self,
                [118, 114, 108],
                0.88,
                0.0,
                Some(ProceduralTextureKind::Cobble),
            ),
            Self::RoofClay => mk_mat(
                self,
                [188, 98, 64],
                0.84,
                0.0,
                Some(ProceduralTextureKind::RoofTile),
            ),
            Self::RoofSlate => mk_mat(
                self,
                [82, 92, 104],
                0.78,
                0.0,
                Some(ProceduralTextureKind::RoofTile),
            ),
            _ => mk_mat(
                self,
                [98, 96, 92],
                0.92,
                0.0,
                Some(ProceduralTextureKind::Concrete),
            ),
        }
    }

    fn accent_spec(self) -> MaterialSlotSpec {
        match self {
            Self::CopperPatina => mk_mat(self, [86, 156, 136], 0.42, 0.45, None),
            Self::MetalSteel => mk_mat(self, [188, 194, 202], 0.28, 0.85, None),
            Self::MetalIron => mk_mat(self, [52, 56, 62], 0.42, 0.72, None),
            Self::MetalBrass => mk_mat(self, [206, 172, 102], 0.40, 0.78, None),
            Self::MetalCopper => mk_mat(self, [192, 118, 78], 0.30, 0.82, None),
            Self::TrimCream => mk_mat(self, [236, 230, 216], 0.76, 0.0, None),
            Self::WoodOak => mk_mat(self, [176, 128, 82], 0.72, 0.0, None),
            Self::WoodBark => mk_mat(self, [104, 78, 58], 0.90, 0.0, None),
            Self::FoliageCard => mk_mat(self, [240, 240, 236], 0.78, 0.0, None),
            Self::FoliageLight => mk_mat(self, [138, 170, 78], 0.82, 0.0, None),
            Self::FoliageLeaf => mk_mat(self, [84, 122, 62], 0.84, 0.0, None),
            Self::FoliageDark => mk_mat(self, [46, 76, 44], 0.86, 0.0, None),
            Self::WaterBasin => mk_mat(self, [56, 124, 122], 0.06, 0.10, None),
            Self::TramYellow => mk_mat(self, [234, 186, 36], 0.32, 0.12, None),
            Self::PoliceNavy => mk_mat(self, [42, 66, 108], 0.30, 0.15, None),
            Self::AwningRed => mk_mat(self, [198, 66, 54], 0.78, 0.0, None),
            Self::AwningSage => mk_mat(self, [96, 126, 90], 0.78, 0.0, None),
            Self::BannerCoral => mk_mat(self, [222, 92, 76], 0.80, 0.0, None),
            Self::BannerAmber => mk_mat(self, [232, 174, 54], 0.80, 0.0, None),
            Self::BannerTeal => mk_mat(self, [64, 158, 152], 0.80, 0.0, None),
            Self::CraneYellow => mk_mat(self, [226, 174, 42], 0.36, 0.25, None),
            Self::ClothCoat => mk_mat(self, [114, 128, 146], 0.82, 0.0, None),
            Self::SkinWarm => mk_mat(self, [224, 184, 154], 0.72, 0.0, None),
            _ => mk_mat(self, [58, 46, 40], 0.78, 0.0, None),
        }
    }
}

/// Calibrated PBR specification for one semantic material slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialSlotSpec {
    /// Semantic enum variant.
    pub slot: MaterialSlot,
    /// Exact semantic `PascalCase` name.
    pub name: &'static str,
    /// Base albedo in `sRGB` `[30, 240]` (no crushed blacks or clipped whites).
    pub base_srgb: [u8; 3],
    /// Linear RGBA base color ready for `glTF` 2.0 and Bevy `StandardMaterial`.
    pub base_linear: [f32; 4],
    /// Perceptual roughness in `[0.0, 1.0]`.
    pub roughness: f32,
    /// Metallic factor in `[0.0, 1.0]`.
    pub metallic: f32,
    /// Baseline linear emissive RGB tint (`[0, 0, 0]` for non-emissive surfaces).
    pub emissive_linear: [f32; 3],
    /// Emissive animation role for `bg_render` lighting moods.
    pub emissive_role: EmissiveRole,
    /// Optional paired procedural texture family.
    pub texture_kind: Option<ProceduralTextureKind>,
}

impl MaterialSlotSpec {
    /// Returns the complete catalog of calibrated [`MaterialSlotSpec`] entries.
    #[must_use]
    pub fn all() -> Vec<Self> {
        MaterialSlot::ALL
            .into_iter()
            .map(MaterialSlot::spec)
            .collect()
    }

    /// Looks up a calibrated specification by exact semantic name.
    #[must_use]
    pub fn by_name(name: &str) -> Option<Self> {
        MaterialSlot::from_name(name).map(MaterialSlot::spec)
    }

    /// Converts this descriptor into a `glb_kit` [`PbrMaterialSpec`].
    #[must_use]
    pub fn to_glb_spec(self) -> PbrMaterialSpec<'static> {
        PbrMaterialSpec {
            name: self.name,
            base_rgba: [
                srgb_u8_to_linear_f64(self.base_srgb[0]),
                srgb_u8_to_linear_f64(self.base_srgb[1]),
                srgb_u8_to_linear_f64(self.base_srgb[2]),
                1.0,
            ],
            roughness: f64::from(self.roughness),
            metallic: f64::from(self.metallic),
            textured: None,
            alpha_mode: AlphaMode::Opaque,
        }
    }
}

/// Converts a single `sRGB` `u8` channel to linear `[0.0, 1.0]` `f32`.
#[must_use]
pub fn srgb_u8_to_linear_f32(channel: u8) -> f32 {
    let s = f32::from(channel) / 255.0;
    if s <= 0.040_45 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_u8_to_linear_f64(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.040_45 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn mk_mat(
    slot: MaterialSlot,
    base_srgb: [u8; 3],
    roughness: f32,
    metallic: f32,
    texture_kind: Option<ProceduralTextureKind>,
) -> MaterialSlotSpec {
    MaterialSlotSpec {
        slot,
        name: slot.as_str(),
        base_srgb,
        base_linear: [
            srgb_u8_to_linear_f32(base_srgb[0]),
            srgb_u8_to_linear_f32(base_srgb[1]),
            srgb_u8_to_linear_f32(base_srgb[2]),
            1.0,
        ],
        roughness,
        metallic,
        emissive_linear: [0.0, 0.0, 0.0],
        emissive_role: EmissiveRole::None,
        texture_kind,
    }
}

fn mk_emissive(
    slot: MaterialSlot,
    base_srgb: [u8; 3],
    roughness: f32,
    metallic: f32,
    emissive_linear: [f32; 3],
    emissive_role: EmissiveRole,
) -> MaterialSlotSpec {
    let mut spec = mk_mat(slot, base_srgb, roughness, metallic, None);
    spec.emissive_linear = emissive_linear;
    spec.emissive_role = emissive_role;
    spec
}

/// One material-bucketed triangle submesh ready for direct Bevy `Mesh` construction.
#[derive(Debug, Clone, PartialEq)]
pub struct ForgeSubmesh {
    /// Exact semantic material slot name (e.g. `"PlasterOchre"`, `"WindowLit"`).
    pub material_name: String,
    /// Typed semantic material slot.
    pub material: MaterialSlot,
    /// Pivot-relative float32 vertex positions (`[x, y, z]`, `+Y` up, `-Z` forward, meters).
    pub positions: Vec<[f32; 3]>,
    /// Outward unit float32 vertex normals (`[nx, ny, nz]`).
    pub normals: Vec<[f32; 3]>,
    /// Planar float32 `TEXCOORD_0` UVs in `[0.0, 1.0]`.
    pub uvs: Vec<[f32; 2]>,
    /// Linear RGBA float32 `COLOR_0` vertex ambient occlusion colors.
    pub colors: Vec<[f32; 4]>,
    /// Outward CCW triangle vertex indices.
    pub indices: Vec<u32>,
}

/// Complete pure-Rust procedural mesh asset with all material-bucketed submeshes and bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct ForgeMeshAsset {
    /// Canonical asset identifier.
    pub id: AssetMeshId,
    /// Submeshes sorted deterministically by material name.
    pub submeshes: Vec<ForgeSubmesh>,
    /// Local-space AABB minimum corner (`m`).
    pub aabb_min: [f32; 3],
    /// Local-space AABB maximum corner (`m`).
    pub aabb_max: [f32; 3],
    /// Total vertex count summed across all submeshes.
    pub total_vertices: usize,
    /// Total triangle count summed across all submeshes.
    pub total_triangles: usize,
}
