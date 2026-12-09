//! # Pepakura Core
//!
//! Ядро для генерации развёрток бумажных моделей (papercraft).
//! Фасад восстановлен блоком BLOK 54A.

pub mod compat;
pub mod error;
pub mod geometry;
pub mod import;
pub mod unfold;
pub mod export;
pub mod plugins;
#[cfg(feature = "native")]
pub mod ai;
pub mod analysis;
#[cfg(not(target_arch = "wasm32"))]
pub mod persistence;
pub mod pdo_parser;
pub mod pepa_scene_adapter;
pub mod pdo_to_pepa;
pub mod project;
pub mod nesting;
pub mod conversion;
pub mod sanitize;
pub mod papercraft_adapter;
// [SIMPLIFY-1A] упрощение с защитой UV-швов (meshopt, только native)
#[cfg(feature = "native")]
pub mod simplify_obj;
pub mod unwrap_types;

// Ре-экспорт основных типов
pub use import::parse_obj_str;
pub use error::{PepakuraError, Result};
pub use geometry::{Mesh, Vertex, Face, BoundingBox, MeshMetadata, MeshError};
pub use unfold::{UnfoldedMesh as UnfoldResult, UnfoldConfig, UnfoldMetadata, UnfoldError, UnfoldAlgorithm};
pub use unfold::unfold_lscm;
pub use unfold::mds_parallel;
pub use export::{SvgExportConfig, PageSize, ExportError};
pub use export::{PdfExportConfig, PdfOrientation, export_pdf, export_pdf_to_file};
pub use export::{DxfExportConfig, DxfUnits, export_dxf, export_dxf_to_file, DxfExportError, DxfExportResult};
pub use export::{TextureExportConfig, TextureExportResult, export_textures, TextureExportError};
pub use export::{UvData, UvVertex, UvFace, extract_uv_from_mesh, generate_uv_from_position};
pub use plugins::{PluginRegistry, ImportPlugin, ExportPlugin, UnfoldPlugin, PluginMetadata};
pub use plugins::builtin::create_builtin_registry;
#[cfg(feature = "native")]
pub use ai::{AiConfig, PepakuraAssistant, ChatMessage};
pub use analysis::{MeshAnalyzer, AnalysisResult, AiAnalysisResult, MeshStats, LlmStatusInfo, MeshProvider, DistortionAnalyzer, NestingOptimizer};
#[cfg(not(target_arch = "wasm32"))]
pub use persistence::Persistence;
pub use pdo_parser::*;
pub use pepa_scene_adapter::*;
pub use pdo_to_pepa::*;
pub use project::*;
pub use nesting::*;
pub use conversion::{
    convert_pdo_to_scene,
    convert_model_to_scene,
    convert_pdo_to_scene_with_progress,
    ConversionConfig,
    ConversionError,
    FromPdoModel,
    SceneConversionProgress,
    ConversionStage,
    ValidationResult,
    PdoValidator,
    GeometryValidator,
    RecoveryStrategy,
    validate_pdo_model,
    try_recover_pdo,
    is_encrypted_pdo,
};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct ParsePdoResult {
    pub success: bool,
    pub error: Option<String>,
    pub scene: Option<pepa_scene_adapter::PepaScene>,
}

/// Parse a PDO file and convert to PepaScene (core API, без Tauri)
pub fn parse_pdo_to_pepa_core(data: &[u8]) -> ParsePdoResult {
    match pdo_parser::PdoModel::parse_from_bytes(data) {
        Ok(pdo_model) => {
            let pepa_scene = pdo_to_pepa::convert_pdo_to_pepa_scene(&pdo_model);
            ParsePdoResult { success: true, error: None, scene: Some(pepa_scene) }
        }
        Err(e) => ParsePdoResult { success: false, error: Some(e.to_string()), scene: None },
    }
}

// Заглушки SVG-экспорта раскладки (контракт commands.rs; реальные алгоритмы - этап 3)
pub fn export_nest_result_to_svgs(_result: &nesting::NestResult, _unfold: &nesting::NestResult) -> Vec<String> {
    Vec::new()
}

pub fn export_sheet_to_svg(_sheet: &nesting::NestSheet, _unfold: &nesting::NestResult) -> String {
    String::new()
}
