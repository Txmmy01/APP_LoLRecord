#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod recorder;
use recorder::{Recorder, RecorderStatus};
use std::{path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Emitter, Manager, path::BaseDirectory};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, ShortcutState};

#[tauri::command]
fn start_recording(output_dir: String, fps: u32, camera_device: Option<String>, state: tauri::State<'_, Mutex<Recorder>>) -> Result<String, String> {
    state.lock().map_err(|e| e.to_string())?.start(output_dir, fps, camera_device)
}
#[tauri::command]
fn pause_recording(state: tauri::State<'_, Mutex<Recorder>>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.pause()
}
#[tauri::command]
fn resume_recording(state: tauri::State<'_, Mutex<Recorder>>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.resume()
}
#[tauri::command]
fn set_recording_speed(speed: u32, state: tauri::State<'_, Mutex<Recorder>>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.set_speed(speed)
}
#[tauri::command]
fn stop_recording(state: tauri::State<'_, Mutex<Recorder>>) -> Result<String, String> {
    state.lock().map_err(|e| e.to_string())?.stop()
}
#[tauri::command]
fn recording_status(state: tauri::State<'_, Mutex<Recorder>>) -> Result<RecorderStatus, String> {
    let mut recorder = state.lock().map_err(|e| e.to_string())?;
    Ok(recorder.status())
}
fn resolve_ffmpeg(app: &AppHandle) -> PathBuf {
    let bundled = app.path().resolve("resources/ffmpeg/ffmpeg.exe", BaseDirectory::Resource).ok();
    if let Some(path) = bundled.filter(|path| path.is_file()) { return path; }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources").join("ffmpeg").join("ffmpeg.exe")
}

#[tauri::command]
fn list_video_devices(app: AppHandle) -> Result<Vec<String>, String> {
    let ffmpeg = resolve_ffmpeg(&app);
    let output = std::process::Command::new(&ffmpeg)
        .args(["-list_devices", "true", "-f", "dshow", "-i", "dummy"])
        .output()
        .map_err(|e| format!("FFmpeg konnte nicht gestartet werden: {e}"))?;
    // DirectShow lists devices on stderr and returns a non-zero status for the dummy input.
    let text = String::from_utf8_lossy(&output.stderr);
    let mut devices = Vec::new();
    for line in text.lines().filter(|line| line.contains("(video)")) {
        if let Some(start) = line.find('"') {
            if let Some(end) = line[start + 1..].find('"') {
                let name = line[start + 1..start + 1 + end].trim().to_string();
                if !name.is_empty() && !devices.contains(&name) {
                    devices.push(name);
                }
            }
        }
    }
    Ok(devices)
}
#[tauri::command]
fn check_ffmpeg(app: AppHandle) -> Result<String, String> {
    let ffmpeg = resolve_ffmpeg(&app);
    let output = std::process::Command::new(&ffmpeg).arg("-version").output().map_err(|error| format!("Die mitgelieferte ffmpeg.exe fehlt: {} ({error})", ffmpeg.display()))?;
    if !output.status.success() { return Err("FFmpeg konnte nicht gestartet werden.".into()); }
    Ok(String::from_utf8_lossy(&output.stdout).lines().next().unwrap_or("FFmpeg verfügbar").to_string())
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, shortcut, event| {
            if event.state == ShortcutState::Pressed {
                if shortcut.matches(Modifiers::ALT, Code::KeyR) { let _ = app.emit("global-hotkey", "toggle"); }
                if shortcut.matches(Modifiers::ALT, Code::KeyP) { let _ = app.emit("global-hotkey", "pause"); }
            }
        }).build())
        .setup(|app| {
            let _ = app.global_shortcut().register("Alt+R");
            let _ = app.global_shortcut().register("Alt+P");
            let app_handle = app.handle().clone();
            let ffmpeg_path = resolve_ffmpeg(&app_handle);
            app.manage(Mutex::new(Recorder::with_ffmpeg(ffmpeg_path)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![start_recording, pause_recording, resume_recording, set_recording_speed, stop_recording, recording_status, check_ffmpeg, list_video_devices])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von LoLRecord");
}