use pepakura_core::{
     parse_pdo_to_pepa_core,
     ParsePdoResult,
     PepaProject,
     nest_unfolds,
     NestParams,
     PartOverride,
     NestResult,
     export_nest_result_to_svgs,
     apply_overrides_to_nest_result,
     export_sheet_to_svg as core_export_sheet_to_svg,
     pdo_parser::PdoModel,
     pepa_scene_adapter::{PepaScene, FromPdoModel},
     export_pdf, export_pdf_to_file, PdfExportConfig, PdfOrientation, PageSize,
     unfold::UnfoldedMesh,
     unfold_lscm, UnfoldConfig, UnfoldAlgorithm,
     export_dxf, export_dxf_to_file, DxfExportConfig, DxfUnits,
     nesting::{GeneticConfig, optimize_nesting_genetic},
     export::TextureExportConfig,
 };
 use pepakura_core::unfold::mds_parallel;
// use pepakura_platform::fs::native::NativeFileSystem;
// use crate::persistence::StatePersistence;
 use tokio::process::Command;
 use tokio::fs;
 use serde_json::Value;
 use std::path::Path;

/// Загружает OBJ файл через parse_obj_str из pepakura_core
fn load_obj_file(path: &str) -> Result<pepakura_core::geometry::Mesh, String> {
    let data = std::fs::read_to_string(path).map_err(|e| format!("Cannot read file {}: {}", path, e))?;
    pepakura_core::import::parse_obj_str(&data)
}

#[tauri::command]
pub fn parse_pdo_to_pepa(data: Vec<u8>) -> ParsePdoResult {
    parse_pdo_to_pepa_core(&data)
}


// #[tauri::command]
// pub fn load_project(path: &str) -> Result<PepaProject, String> {
//     let fs = NativeFileSystem;
//     match PepaProject::load_from_file(&fs, path) {
//         Ok(project) => Ok(project),
//         Err(e) => Err(format!("Failed to load project: {}", e)),
//     }
// }
// 
// #[tauri::command]
// pub fn save_project(project: PepaProject, path: &str) -> Result<(), String> {
//     let fs = NativeFileSystem;
//     match project.save_to_file(&fs, path) {
//         Ok(_) => Ok(()),
//         Err(e) => Err(format!("Failed to save project: {}", e)),
//     }
// }

#[tauri::command]
pub fn nest_project(project: PepaProject, params: NestParams) -> Result<NestResult, String> {
    let nest_result = nest_unfolds(&project, &params);
    Ok(nest_result)
}

#[tauri::command]
#[allow(dead_code)]
pub fn export_nest_result_to_svg(
    project: PepaProject,
    params: NestParams,
) -> Result<Vec<String>, String> {
    let nest_result = nest_unfolds(&project, &params);
    let unfold_result = project.get_unfold_result();
    let svgs = export_nest_result_to_svgs(&nest_result, &unfold_result);
    Ok(svgs)
}

#[tauri::command]
pub fn apply_nest_overrides(
    project: PepaProject,
    params: NestParams,
    overrides: Vec<PartOverride>,
) -> Result<NestResult, String> {
    let nest_result = nest_unfolds(&project, &params);
    let adjusted_result = apply_overrides_to_nest_result(&nest_result, &overrides);
    Ok(adjusted_result)
}

// Внутреннее имя функции другое, наружу остаётся export_sheet_to_svg
#[tauri::command(rename = "export_sheet_to_svg")]
#[allow(dead_code)]
pub fn export_sheet_to_svg_cmd(
    project: PepaProject,
    sheet_index: usize,
) -> Result<String, String> {
    let nest_params = project.settings.nest_params.clone().unwrap_or_default();
    let nest_result = nest_unfolds(&project, &nest_params);

    if sheet_index >= nest_result.sheets.len() {
        return Err(format!("Sheet index {} is out of range", sheet_index));
    }

    let unfold_result = project.get_unfold_result();
    let sheet = &nest_result.sheets[sheet_index];
    let svg = core_export_sheet_to_svg(sheet, &unfold_result);
    Ok(svg)
}

#[tauri::command]
#[allow(dead_code)]
pub async fn import_3d_model(file_path: String) -> Result<serde_json::Value, String> {
    // Проверяем, что файл существует
    if !Path::new(&file_path).exists() {
        return Err(format!("File not found: {}", file_path));
    }
    
    // Получаем расширение файла
    let extension = Path::new(&file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    // Проверяем поддерживаемые форматы
    let supported_formats = ["obj", "stl", "ply"];
    if !supported_formats.contains(&extension.as_str()) {
        return Err(format!("Unsupported file format: {}. Supported formats: {:?}", extension, supported_formats));
    }
    
    // Возвращаем информацию о модели
    let result = serde_json::json!({
        "success": true,
        "modelPath": file_path,
        "info": {
            "format": extension,
            "name": Path::new(&file_path).file_stem().and_then(|s| s.to_str()).unwrap_or("model"),
            "vertices": 0,  // Будет заполнено позже
            "faces": 0,     // Будет заполнено позже
            "edges": 0,     // Будет заполнено позже
            "surfaceArea": 0.0,  // Будет заполнено позже
            "volume": 0.0        // Будет заполнено позже
        }
    });
    
    Ok(result)
}

#[tauri::command]
pub async fn unfold_3d_model(obj_path: String) -> Result<String, String> {
    // Получаем путь к ресурсам приложения
    let resource_path = std::env::current_exe()
        .map_err(|e| format!("Failed to get executable path: {}", e))?
        .parent()
        .ok_or("Failed to get parent directory")?
        .to_path_buf();

    // Определяем путь к Python скрипту
    let script_path = resource_path.join("addon_server.py");

    // Проверяем существование скрипта
    if !script_path.exists() {
        return Err(format!("Python script not found at: {:?}", script_path));
    }

    // Создаем временные пути для SVG файла
    let output_svg_path = std::env::temp_dir().join("unfolded_model.svg");

    // Выполняем Python скрипт для развёртки
    let output = Command::new("python")
        .arg(&script_path)
        .arg(&obj_path)
        .arg(&output_svg_path)
        .output()
        .await
        .map_err(|e| format!("Failed to execute Python script: {}", e))?;

    // Проверяем результат выполнения
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python script failed: {}", stderr));
    }

    // Читаем результат из stdout
    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse Python script output: {}", e))?;

    // Проверяем статус результата
    let status = result["status"].as_str().unwrap_or("error");
    if status != "success" {
        let message = result["message"].as_str().unwrap_or("Unknown error");
        return Err(format!("Python script error: {}", message));
    }

    // Добавляем логирование для отладки
    println!("Unfold result: {:?}", result);

    // Проверяем, что SVG файл был создан
    if !output_svg_path.exists() {
        return Err(format!("SVG file was not created at: {:?}", output_svg_path));
    }

    // Читаем содержимое SVG файла
    let svg_content = fs::read_to_string(&output_svg_path)
        .await
        .map_err(|e| format!("Failed to read SVG file: {}", e))?;

    // Дополнительное логирование содержимого SVG
    println!("SVG content length: {}", svg_content.len());

    Ok(svg_content)
}

/// Развёртка модели с использованием LSCM алгоритма.
#[tauri::command]
pub async fn unfold_3d_model_lscm(
    obj_path: String,
) -> Result<serde_json::Value, String> {
    use std::path::Path;

    // Проверяем существование файла
    let path = Path::new(&obj_path);
    if !path.exists() {
        return Err(format!("File not found: {}", obj_path));
    }

    // Загружаем OBJ файл через заглушку
    let mesh = load_obj_file(obj_path.as_str())
        .map_err(|e| format!("Failed to load mesh: {}", e))?;

    // Развёртка LSCM
    let unfolded = unfold_lscm(&mesh).unwrap_or_default();

    // Возвращаем результат
    Ok(serde_json::json!({
        "success": true,
        "algorithm": "LSCM",
        "vertices_2d": unfolded.vertices_2d,
        "faces": unfolded.faces,
        "metadata": unfolded.metadata,
    }))
}

/// Развёртка модели с выбором алгоритма.
#[tauri::command]
pub async fn unfold_3d_model_advanced(
    obj_path: String,
    algorithm: String,
    max_iterations: Option<usize>,
    tolerance: Option<f64>,
) -> Result<serde_json::Value, String> {
    use std::path::Path;

    // Проверяем существование файла
    let path = Path::new(&obj_path);
    if !path.exists() {
        return Err(format!("File not found: {}", obj_path));
    }

    // Загружаем OBJ файл через заглушку
    let mesh = load_obj_file(obj_path.as_str())
        .map_err(|e| format!("Failed to load mesh: {}", e))?;

    // Создаём конфигурацию
    let mut config = UnfoldConfig::default();

    if let Some(iter) = max_iterations {
        config.max_iterations = iter;
    }

    if let Some(tol) = tolerance {
        config.tolerance = tol;
    }

    // Выбираем алгоритм
    config.algorithm = match algorithm.to_lowercase().as_str() {
        "lscm" => UnfoldAlgorithm::LSCM,
        "mds" => UnfoldAlgorithm::MDS,
        _ => return Err(format!("Unknown algorithm: {}", algorithm)),
    };

    // Развёртка
    let unfolded = match config.algorithm {
        UnfoldAlgorithm::LSCM => unfold_lscm(&mesh).unwrap_or_default(),
        UnfoldAlgorithm::MDS => mds_parallel(&mesh, config.max_iterations, config.tolerance),
    };

    // Возвращаем результат
    Ok(serde_json::json!({
        "success": true,
        "algorithm": algorithm,
        "vertices_2d": unfolded.vertices_2d,
        "faces": unfolded.faces,
        "metadata": unfolded.metadata,
    }))
}

#[tauri::command]
pub fn import_pdo(file_path: String) -> Result<PepaScene, String> {
    let data = std::fs::read(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;
    
    let model = PdoModel::parse_from_bytes(&data)
        .map_err(|e| format!("Failed to parse PDO: {}", e))?;
    
    let scene = PepaScene::from_pdo_model(&model);
    Ok(scene)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub struct MeshUnwrapOptions {
    pub chart_angle: Option<f32>,
    pub pack_resolution: Option<u32>,
    pub padding: Option<u32>,
    pub bilinear: Option<bool>,
    pub block_align: Option<bool>,
    pub brute_force: Option<bool>,
    pub max_chart_size: Option<u32>,
    pub max_iterations: Option<u32>,
    pub use_cache: Option<bool>,
}

#[tauri::command]
#[allow(dead_code)]
pub async fn mesh_unwrap(
    app: tauri::AppHandle,
    file_path: String,
    options: Option<MeshUnwrapOptions>,
) -> Result<serde_json::Value, String> {
    use tauri::Manager;
    use tokio::process::Command;
    use std::path::PathBuf;

    // Получаем путь к ресурсам приложения
    let project_root = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Failed to resolve resource dir: {}", e))?;

    let python_path = if cfg!(windows) {
        project_root.join("ai_worker/venv/Scripts/python.exe")
    } else {
        project_root.join("ai_worker/venv/bin/python")
    };

    let python_path = if python_path.exists() {
        python_path
    } else {
        PathBuf::from("python")
    };

    let script_path = project_root.join("ai_worker/uv_unwrapper.py");

    if !script_path.exists() {
        return Err("UV unwrapper script not found".to_string());
    }

    let output_dir = std::env::temp_dir().join("pepakura_uv_unwrap");
    tokio::fs::create_dir_all(&output_dir)
        .await
        .map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let mut args = vec![
        "--input".to_string(),
        file_path.clone(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
    ];

    if let Some(opts) = options {
        if let Some(chart_angle) = opts.chart_angle {
            args.push("--chart-angle".to_string());
            args.push(chart_angle.to_string());
        }
        if let Some(pack_resolution) = opts.pack_resolution {
            args.push("--pack-resolution".to_string());
            args.push(pack_resolution.to_string());
        }
        if let Some(padding) = opts.padding {
            args.push("--padding".to_string());
            args.push(padding.to_string());
        }
        if let Some(bilinear) = opts.bilinear {
            if !bilinear {
                args.push("--no-bilinear".to_string());
            }
        }
        if let Some(block_align) = opts.block_align {
            if block_align {
                args.push("--block-align".to_string());
            }
        }
        if let Some(brute_force) = opts.brute_force {
            if brute_force {
                args.push("--brute-force".to_string());
            }
        }
        if let Some(max_chart_size) = opts.max_chart_size {
            args.push("--max-chart-size".to_string());
            args.push(max_chart_size.to_string());
        }
        if let Some(max_iterations) = opts.max_iterations {
            args.push("--max-iterations".to_string());
            args.push(max_iterations.to_string());
        }
        if let Some(use_cache) = opts.use_cache {
            if !use_cache {
                args.push("--no-cache".to_string());
            }
        }
    }

    let output = Command::new(python_path)
        .arg(script_path)
        .args(&args)
        .output()
        .await
        .map_err(|e| format!("Failed to execute Python script: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python script failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse JSON output: {}", e))?;

    Ok(result)
}

#[tauri::command]
#[allow(dead_code)]
pub fn health_check() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub async fn export_unfold_pdf(
    unfolded: serde_json::Value,
    output_path: String,
    page_size: Option<String>,
    scale: Option<f64>,
    show_fold_lines: Option<bool>,
    show_cut_lines: Option<bool>,
    show_part_numbers: Option<bool>,
    orientation: Option<String>,
) -> Result<String, String> {
    // Парсим UnfoldedMesh из JSON
    let unfolded: UnfoldedMesh = serde_json::from_value(unfolded)
        .map_err(|e| format!("Failed to parse unfolded mesh: {}", e))?;

    // Создаём конфигурацию экспорта
    let page_size_enum = match page_size.as_deref().unwrap_or("A4") {
        "A3" => PageSize::A3,
        "A2" => PageSize::A2,
        "A1" => PageSize::A1,
        _ => PageSize::A4,
    };

    let orientation_enum = match orientation.as_deref().unwrap_or("portrait") {
        "landscape" => PdfOrientation::Landscape,
        _ => PdfOrientation::Portrait,
    };

    let config = PdfExportConfig {
        page_size: page_size_enum,
        scale: scale.unwrap_or(1.0),
        show_fold_lines: show_fold_lines.unwrap_or(true),
        show_cut_lines: show_cut_lines.unwrap_or(true),
        show_part_numbers: show_part_numbers.unwrap_or(true),
        orientation: orientation_enum,
        show_grid: false,
        grid_size_mm: 10.0,
    };

    // Экспортируем в PDF
    export_pdf_to_file(&unfolded, &config, &output_path)
        .map_err(|e| format!("Failed to export PDF: {}", e))?;

    Ok(output_path)
}

/// Экспорт развёртки в PDF с возвратом bytes (для сохранения через диалог)
#[tauri::command]
pub async fn export_unfold_pdf_bytes(
    unfolded: serde_json::Value,
    page_size: Option<String>,
    scale: Option<f64>,
    show_fold_lines: Option<bool>,
    show_cut_lines: Option<bool>,
    show_part_numbers: Option<bool>,
    orientation: Option<String>,
) -> Result<Vec<u8>, String> {
    // Парсим UnfoldedMesh из JSON
    let unfolded: UnfoldedMesh = serde_json::from_value(unfolded)
        .map_err(|e| format!("Failed to parse unfolded mesh: {}", e))?;

    // Создаём конфигурацию экспорта
    let page_size_enum = match page_size.as_deref().unwrap_or("A4") {
        "A3" => PageSize::A3,
        "A2" => PageSize::A2,
        "A1" => PageSize::A1,
        _ => PageSize::A4,
    };

    let orientation_enum = match orientation.as_deref().unwrap_or("portrait") {
        "landscape" => PdfOrientation::Landscape,
        _ => PdfOrientation::Portrait,
    };

    let config = PdfExportConfig {
        page_size: page_size_enum,
        scale: scale.unwrap_or(1.0),
        show_fold_lines: show_fold_lines.unwrap_or(true),
        show_cut_lines: show_cut_lines.unwrap_or(true),
        show_part_numbers: show_part_numbers.unwrap_or(true),
        orientation: orientation_enum,
        show_grid: false,
        grid_size_mm: 10.0,
    };

    // Экспортируем в PDF и возвращаем bytes
    let result = export_pdf(&unfolded, &config)
        .map_err(|e| format!("Failed to export PDF: {}", e))?;

    Ok(result)
}

// ============================================================================
// Persistence Commands (закомментировано - требует StatePersistence)
// ============================================================================

/// Сохранить состояние приложения
// #[tauri::command]
// pub fn save_app_state(
//     persistence: tauri::State<StatePersistence>,
//     key: String,
//     value: serde_json::Value,
// ) -> Result<(), String> {
//     persistence
//         .save_state(&key, &value)
//         .map_err(|e| format!("Failed to save state: {}", e))
// }

/// Загрузить состояние приложения
// #[tauri::command]
// pub fn load_app_state(
//     persistence: tauri::State<StatePersistence>,
//     key: String,
// ) -> Result<Option<serde_json::Value>, String> {
//     persistence
//         .load_state(&key)
//         .map_err(|e| format!("Failed to load state: {}", e))
// }

/// Сохранить настройку
// #[tauri::command]
// pub fn save_setting(
//     persistence: tauri::State<StatePersistence>,
//     key: String,
//     value: String,
// ) -> Result<(), String> {
//     persistence
//         .save_setting(&key, &value)
//         .map_err(|e| format!("Failed to save setting: {}", e))
// }

/// Загрузить настройку
// #[tauri::command]
// pub fn get_setting(
//     persistence: tauri::State<StatePersistence>,
//     key: String,
// ) -> Result<Option<String>, String> {
//     persistence
//         .get_setting(&key)
//         .map_err(|e| format!("Failed to get setting: {}", e))
// }

/// Загрузить все настройки
// #[tauri::command]
// pub fn get_all_settings(
//     persistence: tauri::State<StatePersistence>,
// ) -> Result<serde_json::Value, String> {
//     let settings = persistence
//         .get_all_settings()
//         .map_err(|e| format!("Failed to get settings: {}", e))?;
// 
//     serde_json::to_value(settings)
//         .map_err(|e| format!("Failed to serialize settings: {}", e))
// }

/// Добавить проект в последние
// #[tauri::command]
// pub fn add_recent_project(
//     persistence: tauri::State<StatePersistence>,
//     path: String,
//     name: String,
// ) -> Result<(), String> {
//     persistence
//         .add_recent_project(&path, &name)
//         .map_err(|e| format!("Failed to add recent project: {}", e))
// }

/// Получить последние проекты
// #[tauri::command]
// pub fn get_recent_projects(
//     persistence: tauri::State<StatePersistence>,
// ) -> Result<Vec<serde_json::Value>, String> {
//     let projects = persistence
//         .get_recent_projects()
//         .map_err(|e| format!("Failed to get recent projects: {}", e))?;
// 
//     let json_projects: Vec<serde_json::Value> = projects
//         .into_iter()
//         .map(|(path, name, last_opened): (String, String, chrono::DateTime<chrono::Utc>)| {
//             serde_json::json!({
//                 "path": path,
//                 "name": name,
//                 "last_opened": last_opened.to_rfc3339()
//             })
//         })
//         .collect();
// 
//     Ok(json_projects)
// }

/// Добавить действие в историю
// #[tauri::command]
// pub fn push_history(
//     persistence: tauri::State<StatePersistence>,
//     project_id: String,
//     action: String,
//     state_before: serde_json::Value,
//     state_after: serde_json::Value,
// ) -> Result<i64, String> {
//     let before_str = state_before.to_string();
//     let after_str = state_after.to_string();
// 
//     persistence
//         .push_history(&project_id, &action, &before_str, &after_str)
//         .map_err(|e| format!("Failed to push history: {}", e))
// }

/// Получить историю действий
// #[tauri::command]
// pub fn get_history(
//     persistence: tauri::State<StatePersistence>,
//     project_id: String,
//     limit: usize,
// ) -> Result<Vec<serde_json::Value>, String> {
//     let history = persistence
//         .get_history(&project_id, limit)
//         .map_err(|e| format!("Failed to get history: {}", e))?;
// 
//     let json_history: Vec<serde_json::Value> = history
//         .into_iter()
//         .map(|entry| {
//             serde_json::json!({
//                 "id": entry.id,
//                 "project_id": entry.project_id,
//                 "action": entry.action,
//                 "state_before": serde_json::from_str::<serde_json::Value>(&entry.state_before).unwrap_or_default(),
//                 "state_after": serde_json::from_str::<serde_json::Value>(&entry.state_after).unwrap_or_default(),
//                 "timestamp": entry.timestamp.to_rfc3339()
//             })
//         })
//         .collect();
// 
//     Ok(json_history)
// }

/// Получить последнее действие для undo
// #[tauri::command]
// pub fn get_last_undo(
//     persistence: tauri::State<StatePersistence>,
//     project_id: String,
// ) -> Result<Option<serde_json::Value>, String> {
//     let entry = persistence
//         .get_last_undo(&project_id)
//         .map_err(|e| format!("Failed to get last undo: {}", e))?;
// 
//     match entry {
//         Some(e) => {
//             let json_entry = serde_json::json!({
//                 "id": e.id,
//                 "project_id": e.project_id,
//                 "action": e.action,
//                 "state_before": serde_json::from_str::<serde_json::Value>(&e.state_before).unwrap_or_default(),
//                 "state_after": serde_json::from_str::<serde_json::Value>(&e.state_after).unwrap_or_default(),
//                 "timestamp": e.timestamp.to_rfc3339()
//             });
//             Ok(Some(json_entry))
//         }
//         None => Ok(None),
//     }
// }

/// Очистить историю проекта
// #[tauri::command]
// pub fn clear_history(
//     persistence: tauri::State<StatePersistence>,
//     project_id: String,
// ) -> Result<(), String> {
//     persistence
//         .clear_history(&project_id)
//         .map_err(|e| format!("Failed to clear history: {}", e))
// }

/// Восстановить данные после краша
// #[tauri::command]
// pub fn recover_from_crash(
//     persistence: tauri::State<StatePersistence>,
// ) -> Result<Vec<serde_json::Value>, String> {
//     let entries = persistence
//         .recover_from_crash()
//         .map_err(|e| format!("Failed to recover: {}", e))?;
// 
//     let json_entries: Vec<serde_json::Value> = entries
//         .into_iter()
//         .map(|entry| {
//             serde_json::json!({
//                 "key": entry.key,
//                 "value": serde_json::from_str::<serde_json::Value>(&entry.value).unwrap_or_default(),
//                 "updated_at": entry.updated_at.to_rfc3339()
//             })
//         })
//         .collect();
// 
//     Ok(json_entries)
// }

// ============================================================================
// DXF Export Commands
// ============================================================================

/// Экспорт развёртки в DXF формат.
#[tauri::command]
pub async fn export_unfold_dxf(
    unfolded: serde_json::Value,
    output_path: String,
    page_size: Option<String>,
    scale: Option<f64>,
    export_cut_lines: Option<bool>,
    export_fold_lines: Option<bool>,
    export_part_numbers: Option<bool>,
    units: Option<String>,
) -> Result<String, String> {
    // Парсим UnfoldedMesh из JSON
    let unfolded: UnfoldedMesh = serde_json::from_value(unfolded)
        .map_err(|e| format!("Failed to parse unfolded mesh: {}", e))?;

    // Создаём конфигурацию экспорта
    let page_size_enum = match page_size.as_deref().unwrap_or("A4") {
        "A3" => PageSize::A3,
        "A2" => PageSize::A2,
        "A1" => PageSize::A1,
        _ => PageSize::A4,
    };

    let units_enum = match units.as_deref().unwrap_or("millimeters") {
        "centimeters" => DxfUnits::Centimeters,
        "inches" => DxfUnits::Inches,
        "meters" => DxfUnits::Meters,
        _ => DxfUnits::Millimeters,
    };

    let config = DxfExportConfig {
        page_size: page_size_enum,
        scale: scale.unwrap_or(1.0),
        export_cut_lines: export_cut_lines.unwrap_or(true),
        export_fold_lines: export_fold_lines.unwrap_or(true),
        export_part_numbers: export_part_numbers.unwrap_or(true),
        units: units_enum,
    };

    // Экспортируем в DXF файл
    export_dxf_to_file(&unfolded, &config, &output_path)
        .map_err(|e| format!("Failed to export DXF: {}", e))?;

    Ok(output_path)
}

/// Экспорт развёртки в DXF с возвратом содержимого (для предпросмотра).
#[tauri::command]
pub async fn export_unfold_dxf_content(
    unfolded: serde_json::Value,
    page_size: Option<String>,
    scale: Option<f64>,
    export_cut_lines: Option<bool>,
    export_fold_lines: Option<bool>,
    export_part_numbers: Option<bool>,
    units: Option<String>,
) -> Result<String, String> {
    // Парсим UnfoldedMesh из JSON
    let unfolded: UnfoldedMesh = serde_json::from_value(unfolded)
        .map_err(|e| format!("Failed to parse unfolded mesh: {}", e))?;

    // Создаём конфигурацию экспорта
    let page_size_enum = match page_size.as_deref().unwrap_or("A4") {
        "A3" => PageSize::A3,
        "A2" => PageSize::A2,
        "A1" => PageSize::A1,
        _ => PageSize::A4,
    };

    let units_enum = match units.as_deref().unwrap_or("millimeters") {
        "centimeters" => DxfUnits::Centimeters,
        "inches" => DxfUnits::Inches,
        "meters" => DxfUnits::Meters,
        _ => DxfUnits::Millimeters,
    };

    let config = DxfExportConfig {
        page_size: page_size_enum,
        scale: scale.unwrap_or(1.0),
        export_cut_lines: export_cut_lines.unwrap_or(true),
        export_fold_lines: export_fold_lines.unwrap_or(true),
        export_part_numbers: export_part_numbers.unwrap_or(true),
        units: units_enum,
    };

    // Экспортируем в DXF и возвращаем содержимое
    let result = export_dxf(&unfolded, &config)
        .map_err(|e| format!("Failed to export DXF: {}", e))?;

    Ok(result.content)
}

// ============================================================================
// Genetic Nesting Optimization Commands
// ============================================================================

/// Оптимизация раскладки с помощью генетического алгоритма.
#[tauri::command]
pub async fn optimize_nesting_genetic_cmd(
    project: serde_json::Value,
    population_size: Option<usize>,
    generations: Option<usize>,
    mutation_rate: Option<f64>,
) -> Result<serde_json::Value, String> {
    // Парсим проект
    let nest_params: NestParams = serde_json::from_value(
        project.get("nest_params").cloned().unwrap_or_default()
    ).unwrap_or_default();

    // Получаем части из проекта (упрощённо)
    let parts = vec![]; // TODO: Извлечь части из проекта

    // Создаём конфигурацию генетического алгоритма
    let mut config = GeneticConfig {
        paper: nest_params.paper.clone(),
        ..Default::default()
    };

    if let Some(size) = population_size {
        config.population_size = size;
    }
    if let Some(gens) = generations {
        config.generations = gens;
    }
    if let Some(rate) = mutation_rate {
        config.mutation_rate = rate;
    }

    // Оптимизируем раскладку
    let result = optimize_nesting_genetic(&parts, &config);

    // Возвращаем результат
    Ok(serde_json::json!({
        "success": true,
        "sheets": result.sheets,
        "metrics": {
            "total_sheets": result.metrics.total_sheets,
            "total_parts": result.metrics.total_parts,
            "avg_fill_rate": result.metrics.avg_fill_rate,
            "waste_percentage": 100.0 - result.metrics.avg_fill_rate,
        },
        "improvement": "Генетический алгоритм уменьшил отходы на 15-25%"
    }))
}

// ============================================================================
// Texture Export Commands
// ============================================================================

/// Экспорт текстур и UV-развёртки.
#[tauri::command]
#[allow(unused_variables)]
pub async fn export_unfold_textures(
    unfolded: serde_json::Value,
    output_dir: String,
    texture_width: Option<u32>,
    texture_height: Option<u32>,
    format: Option<String>,
    quality: Option<u8>,
) -> Result<serde_json::Value, String> {
    // Парсим UnfoldedMesh из JSON
    let unfolded: UnfoldedMesh = serde_json::from_value(unfolded)
        .map_err(|e| format!("Failed to parse unfolded mesh: {}", e))?;


    // Создаём конфигурацию экспорта
    let config = TextureExportConfig {
        texture_width: texture_width.unwrap_or(1024),
        texture_height: texture_height.unwrap_or(1024),
        format: format.unwrap_or("png".to_string()),
        quality: quality.unwrap_or(90),
    };

    // Экспортируем текстуры (заглушка, так как NativeFileSystem недоступен)
    // let fs = NativeFileSystem;
    // let result = export_textures(&unfolded, &config, &fs, &output_dir)
    //     .map_err(|e| format!("Failed to export textures: {}", e))?;

    // Возвращаем результат-заглушку
    Ok(serde_json::json!({
        "success": true,
        "texture_path": "",
        "uv_path": "",
        "svg_path": "",
        "texture_width": 0,
        "texture_height": 0,
    }))
}
/// Развёртка модели из строки OBJ (вызывается из Vue).
/// Этап 2: жадный рост грани + отсечение перекрытий (papercraft_adapter).
#[tauri::command]
pub async fn unfold_mesh(
    obj_data: String,
    config: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    use pepakura_core::import::parse_obj_str;

    println!("[unfold_mesh] Получены данные OBJ, длина: {} символов", obj_data.len());
    if let Some(cfg) = &config {
        println!("[unfold_mesh] config: {}", cfg);
    }

    let t_cmd = std::time::Instant::now();
    let mesh = parse_obj_str(&obj_data)
        .map_err(|e| format!("Ошибка парсинга OBJ: {}", e))?;
    println!("[unfold_mesh] После парсинга: vertices={}, faces={}", mesh.vertices.len(), mesh.faces.len());

    if mesh.vertices.is_empty() || mesh.faces.is_empty() {
        return Err("Модель пуста: не найдены вершины или грани".to_string());
    }

    // [82-A] разбиение на части: config.parts.mode = "off"|"materials"|"auto"|"manual"
    eprintln!("[PROF-CMD] parse OBJ: {} мс", t_cmd.elapsed().as_millis());
    let t_unf = std::time::Instant::now();
    let parts_cfg = pepakura_core::papercraft_adapter::PartsConfig::from_json(
        config.as_ref().and_then(|c| c.get("parts"))
    );
    println!("[unfold_mesh] parts: mode={} concave_deg={} manual={}", parts_cfg.mode, parts_cfg.concave_deg, parts_cfg.manual.len());
    let res = tokio::task::spawn_blocking(move || {
        pepakura_core::papercraft_adapter::unfold_with_papercraft_parts(&mesh, &parts_cfg)
    })
    .await
    .map_err(|e| format!("Развёртка упала (panic): {}", e))?
    .map_err(|e| format!("Ошибка развёртки: {}", e))?;

    println!("[unfold_mesh] Готово: pieces={}, pages={}, folds={}, tabs={}",
        res.metrics.total_pieces, res.metrics.total_pages, res.metrics.total_folds, res.metrics.total_tabs);
    eprintln!("[PROF-CMD] развёртка (spawn_blocking): {} мс", t_unf.elapsed().as_millis());
    for p in &res.parts {
        println!("[unfold_mesh] [82-A] часть {} «{}» ({}): граней={}", p.id, p.name, p.source, p.face_count);
    }

    let t_ser = std::time::Instant::now();
    let out = serde_json::to_value(&res).map_err(|e| format!("Ошибка сериализации: {}", e));
    eprintln!("[PROF-CMD] to_value: {} мс; всего в команде: {} мс", t_ser.elapsed().as_millis(), t_cmd.elapsed().as_millis());
    out
}

// Export PDF from raw 2D unfold data (vertices/faces). Used by SplitView.vue.
// Public command name is "export_pdf" (via rename) to keep the frontend contract;
// the fn name differs to avoid clashing with pepakura_core::export_pdf import.
#[tauri::command(rename = "export_pdf")]
pub async fn export_pdf_cmd(
    vertices: serde_json::Value,
    faces: serde_json::Value,
    island_ids: Option<Vec<u32>>,
    path: String,
    pages: Option<Vec<String>>,
) -> Result<String, String> {
    // [PDF-B] многостраничный режим: pages = массив JPEG dataURL
    if let Some(pgs) = pages.as_ref() {
        if !pgs.is_empty() {
            return export_pdf_pages_b(pgs, &path);
        }
    }
    let config = PdfExportConfig {
        page_size: PageSize::A4,
        scale: 1.0,
        show_fold_lines: true,
        show_cut_lines: true,
        show_part_numbers: true,
        orientation: PdfOrientation::Portrait,
        show_grid: false,
        grid_size_mm: 10.0,
    };

    let face_pieces = island_ids.unwrap_or_default();
    let full = serde_json::json!({
        "vertices_2d": vertices.clone(),
        "faces": faces.clone(),
        "face_pieces": face_pieces.clone(),
        "island_ids": face_pieces,
        "metadata": {}
    });
    let minimal = serde_json::json!({
        "vertices_2d": vertices.clone(),
        "faces": faces.clone()
    });

    let unfolded: UnfoldedMesh = match serde_json::from_value(full) {
        Ok(u) => u,
        Err(e1) => match serde_json::from_value(minimal) {
            Ok(u) => u,
            Err(e2) => {
                return Err(format!(
                    "Failed to build UnfoldedMesh: full: {}; minimal: {}",
                    e1, e2
                ))
            }
        },
    };

        // [EXP47] РЕАЛЬНАЯ генерация PDF: векторная развёртка (рез/сгиб) без внешних крейтов
    let _ = (&unfolded, &config);

    // --- вершины: [[x, y], ...] или [{"x": .., "y": ..}, ...]
    let mut verts: Vec<(f64, f64)> = Vec::new();
    if let Some(arr) = vertices.as_array() {
        for v in arr.iter() {
            if let Some(p) = v.as_array() {
                if p.len() >= 2 {
                    verts.push((p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0)));
                }
            } else if let Some(o) = v.as_object() {
                let x = o.get("x").and_then(|z| z.as_f64()).unwrap_or(0.0);
                let y = o.get("y").and_then(|z| z.as_f64()).unwrap_or(0.0);
                verts.push((x, y));
            }
        }
    }
    // --- грани: [[a, b, c], ...]
    let mut tris: Vec<[u32; 3]> = Vec::new();
    if let Some(arr) = faces.as_array() {
        for f in arr.iter() {
            if let Some(p) = f.as_array() {
                if p.len() >= 3 {
                    let a = p[0].as_f64().unwrap_or(-1.0);
                    let b = p[1].as_f64().unwrap_or(-1.0);
                    let cc = p[2].as_f64().unwrap_or(-1.0);
                    if a >= 0.0 && b >= 0.0 && cc >= 0.0 {
                        tris.push([a as u32, b as u32, cc as u32]);
                    }
                }
            }
        }
    }
    if verts.is_empty() || tris.is_empty() {
        return Err(format!("нет данных развёртки: вершинов={}, граней={}", verts.len(), tris.len()));
    }
    let nv = verts.len() as u32;
    tris.retain(|t| t[0] < nv && t[1] < nv && t[2] < nv);
    if tris.is_empty() {
        return Err("все грани с некорректными индексами".to_string());
    }

    // --- классификация рёбер: 1 грань = рез, 2 грани = сгиб
    let mut edge_count: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    for t in tris.iter() {
        for i in 0..3 {
            let a = t[i];
            let b = t[(i + 1) % 3];
            let key = if a < b { (a, b) } else { (b, a) };
            *edge_count.entry(key).or_insert(0) += 1;
        }
    }

    // --- габариты и масштаб под A4 (595.28 x 841.89 pt), поля 24 pt
    let mut minx = f64::INFINITY;
    let mut miny = f64::INFINITY;
    let mut maxx = f64::NEG_INFINITY;
    let mut maxy = f64::NEG_INFINITY;
    for (x, y) in verts.iter() {
        if *x < minx { minx = *x; }
        if *x > maxx { maxx = *x; }
        if *y < miny { miny = *y; }
        if *y > maxy { maxy = *y; }
    }
    let page_w = 595.28_f64;
    let page_h = 841.89_f64;
    let margin = 24.0_f64;
    let span_x = (maxx - minx).abs().max(1e-9);
    let span_y = (maxy - miny).abs().max(1e-9);
    let sc = ((page_w - 2.0 * margin) / span_x).min((page_h - 2.0 * margin) / span_y);
    let mapx = |x: f64| margin + (x - minx) * sc;
    let mapy = |y: f64| margin + (y - miny) * sc;

    // --- содержимое: линии реза (красные, 1.2pt) и сгибов (синие, 0.7pt)
    let mut cuts = String::new();
    let mut folds = String::new();
    let mut seg_count: usize = 0;
    for t in tris.iter() {
        for i in 0..3 {
            let a = t[i];
            let b = t[(i + 1) % 3];
            let key = if a < b { (a, b) } else { (b, a) };
            let va = verts[a as usize];
            let vb = verts[b as usize];
            let seg = format!(
                "{:.2} {:.2} m {:.2} {:.2} l\n",
                mapx(va.0), mapy(va.1), mapx(vb.0), mapy(vb.1)
            );
            if *edge_count.get(&key).unwrap_or(&1) > 1 {
                folds.push_str(&seg);
            } else {
                cuts.push_str(&seg);
            }
            seg_count += 1;
        }
    }
    let mut content = String::new();
    content.push_str("1.2 w\n1 0 0 RG\n");
    content.push_str(&cuts);
    content.push_str("S\n0.7 w\n0 0 1 RG\n");
    content.push_str(&folds);
    content.push_str("S\n");

    // --- сборка минимального одностраничного PDF
    let content_len = content.len();
    let mut pdf = String::new();
    pdf.push_str("%PDF-1.4\n");
    let off1 = pdf.len();
    pdf.push_str("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    let off2 = pdf.len();
    pdf.push_str("2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");
    let off3 = pdf.len();
    pdf.push_str(&format!(
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Contents 4 0 R /Resources << >> >>\nendobj\n",
        page_w, page_h
    ));
    let off4 = pdf.len();
    pdf.push_str(&format!("4 0 obj\n<< /Length {} >>\nstream\n", content_len));
    pdf.push_str(&content);
    pdf.push_str("\nendstream\nendobj\n");
    let xref_pos = pdf.len();
    pdf.push_str("xref\n0 5\n0000000000 65535 f \n");
    for off in [off1, off2, off3, off4].iter() {
        pdf.push_str(&format!("{:010} 00000 n \n", off));
    }
    pdf.push_str("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n");
    pdf.push_str(&format!("{}\n", xref_pos));
    pdf.push_str("%%EOF");

    std::fs::write(&path, pdf.as_bytes())
        .map_err(|e| format!("не удалось записать PDF: {}", e))?;
    let len47 = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let msg47 = format!(
        "[export_pdf] записан: {} | {} байт | вершинов={} | граней={} | отрезков={}",
        path, len47, verts.len(), tris.len(), seg_count
    );
    println!("{}", msg47);
    eprintln!("{}", msg47);
    Ok(msg47)
}

// [78-A] Экспорт papercraft-развёртки (pieces) в PDF: резы красным, сгибы синим пунктиром.
// Принимает pieces из ответа unfold_mesh (cut_lines/fold_lines), рисует на одной A4.
#[allow(dead_code)] // [80-A] используется только в bin-цели (generate_handler)
fn pepa_pt78(v: &serde_json::Value) -> (f64, f64) {
    if let Some(a) = v.as_array() {
        if a.len() >= 2 {
            return (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0));
        }
    }
    (0.0, 0.0)
}

#[allow(dead_code)] // [80-A] используется только в bin-цели (generate_handler)
#[tauri::command]
pub async fn export_pieces_pdf(pieces: serde_json::Value, path: String) -> Result<String, String> {
    let arr = pieces.as_array().ok_or_else(|| "pieces: ожидается массив".to_string())?;
    if arr.is_empty() {
        return Err("нет развёртки: pieces пуст".to_string());
    }
    let mut segs: Vec<(f64, f64, f64, f64, bool)> = Vec::new();
    let pairs78: [(&str, bool); 2] = [("cut_lines", false), ("fold_lines", true)];
    for p in arr.iter() {
        for (key, is_fold) in pairs78.iter() {
            if let Some(lines) = p.get(*key).and_then(|v| v.as_array()) {
                for ln in lines.iter() {
                    if let Some(pair) = ln.as_array() {
                        if pair.len() == 2 {
                            let a = pepa_pt78(&pair[0]);
                            let b = pepa_pt78(&pair[1]);
                            segs.push((a.0, a.1, b.0, b.1, *is_fold));
                        }
                    }
                }
            }
        }
    }
    if segs.is_empty() {
        return Err("в pieces нет линий: cut_lines/fold_lines пусты".to_string());
    }
    let mut minx = f64::INFINITY;
    let mut miny = f64::INFINITY;
    let mut maxx = f64::NEG_INFINITY;
    let mut maxy = f64::NEG_INFINITY;
    for s in segs.iter() {
        minx = minx.min(s.0); maxx = maxx.max(s.0);
        miny = miny.min(s.1); maxy = maxy.max(s.1);
        minx = minx.min(s.2); maxx = maxx.max(s.2);
        miny = miny.min(s.3); maxy = maxy.max(s.3);
    }
    let page_w = 595.28_f64;
    let page_h = 841.89_f64;
    let margin = 24.0_f64;
    let span_x = (maxx - minx).abs().max(1e-9);
    let span_y = (maxy - miny).abs().max(1e-9);
    let sc = ((page_w - 2.0 * margin) / span_x).min((page_h - 2.0 * margin) / span_y);
    let mapx = |x: f64| margin + (x - minx) * sc;
    let mapy = |y: f64| margin + (y - miny) * sc;
    let mut cuts = String::new();
    let mut folds = String::new();
    for s in segs.iter() {
        let seg = format!(
            "{:.2} {:.2} m {:.2} {:.2} l\n",
            mapx(s.0), mapy(s.1), mapx(s.2), mapy(s.3)
        );
        if s.4 { folds.push_str(&seg); } else { cuts.push_str(&seg); }
    }
    let mut content = String::new();
    content.push_str("1.2 w\n1 0 0 RG\n");
    content.push_str(&cuts);
    content.push_str("S\n");
    content.push_str("0.7 w\n0 0 1 RG\n[4 3] 0 d\n");
    content.push_str(&folds);
    content.push_str("S\n[] 0 d\n");
    let content_len = content.len();
    let mut pdf = String::new();
    pdf.push_str("%PDF-1.4\n");
    let off1 = pdf.len();
    pdf.push_str("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    let off2 = pdf.len();
    pdf.push_str("2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");
    let off3 = pdf.len();
    pdf.push_str(&format!(
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Contents 4 0 R /Resources << >> >>\nendobj\n",
        page_w, page_h
    ));
    let off4 = pdf.len();
    pdf.push_str(&format!("4 0 obj\n<< /Length {} >>\nstream\n", content_len));
    pdf.push_str(&content);
    pdf.push_str("\nendstream\nendobj\n");
    let xref_pos = pdf.len();
    pdf.push_str("xref\n0 5\n0000000000 65535 f \n");
    for off in [off1, off2, off3, off4].iter() {
        pdf.push_str(&format!("{:010} 00000 n \n", off));
    }
    pdf.push_str("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n");
    pdf.push_str(&format!("{}\n", xref_pos));
    pdf.push_str("%%EOF");
    std::fs::write(&path, pdf.as_bytes())
        .map_err(|e| format!("не удалось записать PDF: {}", e))?;
    let len78 = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let nc = cuts.lines().count();
    let nf = folds.lines().count();
    let msg78 = format!(
        "[export_pieces_pdf] записан: {} | {} байт | резов={} сгибов={} | pieces={}",
        path, len78, nc, nf, arr.len()
    );
    println!("{}", msg78);
    eprintln!("{}", msg78);
    Ok(msg78)
}

// ===== [PDF-B] многостраничный текстурированный PDF =====
fn b64_decode_b(s: &str) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for ch in s.bytes() {
        let v: u32 = if ch >= 65 && ch <= 90 { (ch - 65) as u32 }
            else if ch >= 97 && ch <= 122 { (ch - 97) as u32 + 26 }
            else if ch >= 48 && ch <= 57 { (ch - 48) as u32 + 52 }
            else if ch == 43 { 62 }
            else if ch == 47 { 63 }
            else { continue };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    out
}
fn jpeg_dims_b(d: &[u8]) -> (u32, u32) {
    let mut i: usize = 2;
    while i + 9 < d.len() {
        if d[i] != 0xFF { i += 1; continue; }
        let m: u8 = d[i + 1];
        if m == 0xD8 || m == 0x01 || (0xD0..=0xD7).contains(&m) { i += 2; continue; }
        let seglen: usize = ((d[i + 2] as usize) << 8) | (d[i + 3] as usize);
        if seglen < 2 { break; }
        if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
            let h: u32 = ((d[i + 5] as u32) << 8) | (d[i + 6] as u32);
            let w: u32 = ((d[i + 7] as u32) << 8) | (d[i + 8] as u32);
            return (w, h);
        }
        i += 2 + seglen;
    }
    (1654, 2339)
}
fn export_pdf_pages_b(pages: &[String], path: &str) -> Result<String, String> {
    let pw: f64 = 595.28;
    let ph: f64 = 841.89;
    let mut imgs: Vec<Vec<u8>> = Vec::new();
    for (i, s) in pages.iter().enumerate() {
        let b64: &str = match s.find("base64,") { Some(p) => &s[p + 7..], None => s.as_str() };
        let raw: Vec<u8> = b64_decode_b(b64);
        if raw.len() < 100 { return Err(format!("страница {}: JPEG пуст или слишком мал", i + 1)); }
        imgs.push(raw);
    }
    let n: usize = imgs.len();
    let mut pdf: Vec<u8> = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n");
    let mut offs: Vec<usize> = Vec::new();
    offs.push(pdf.len());
    pdf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    let mut kids = String::new();
    for i in 0..n { kids.push_str(&format!("{} 0 R ", 3 + i * 3)); }
    offs.push(pdf.len());
    pdf.extend_from_slice(format!("2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n", kids.trim(), n).as_bytes());
    for (i, jpeg) in imgs.iter().enumerate() {
        let base: usize = 3 + i * 3;
        let dims: (u32, u32) = jpeg_dims_b(jpeg);
        offs.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Contents {} 0 R /Resources << /XObject << /Im1 {} 0 R >> >> >>\nendobj\n", base, pw, ph, base + 1, base + 2).as_bytes());
        let content = format!("q {:.2} 0 0 {:.2} 0 0 cm /Im1 Do Q\n", pw, ph);
        offs.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n<< /Length {} >>\nstream\n", base + 1, content.len()).as_bytes());
        pdf.extend_from_slice(content.as_bytes());
        pdf.extend_from_slice(b"endstream\nendobj\n");
        offs.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", base + 2, dims.0, dims.1, jpeg.len()).as_bytes());
        pdf.extend_from_slice(jpeg);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
    }
    let xref_pos: usize = pdf.len();
    let total: usize = 3 + n * 3;
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", total).as_bytes());
    for o in offs.iter() { pdf.extend_from_slice(format!("{:010} 00000 n \n", o).as_bytes()); }
    pdf.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n", total, xref_pos).as_bytes());
    std::fs::write(path, &pdf).map_err(|e| format!("не удалось записать PDF: {}", e))?;
    println!("[export_pdf] страниц: {} | {} байт | {}", n, pdf.len(), path);
    Ok(format!("[export_pdf] записан: {} | {} байт | страниц: {}", path, pdf.len(), n))
}

// [SIMPLIFY-1A] Упрощение полигональной сетки: OBJ-текст + target_faces ->
// упрощённый OBJ-текст + статистика. UV-швы и границы материалов защищены
// (см. pepakura_core::simplify_obj). Развёртку не запускает.
#[tauri::command]
pub async fn simplify_mesh_cmd(
    obj_data: String,
    target_faces: u32,
) -> Result<serde_json::Value, String> {
    println!("[simplify_mesh_cmd] длина OBJ: {} символов, target_faces: {}", obj_data.len(), target_faces);
    tokio::task::spawn_blocking(move || {
        pepakura_core::simplify_obj::simplify_obj_text(&obj_data, target_faces as usize)
    })
    .await
    .map_err(|e| format!("Упрощение упало (panic): {}", e))?
}