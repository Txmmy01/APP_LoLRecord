use serde::Serialize;
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const PROCESS_STOP_TIMEOUT: Duration = Duration::from_secs(8);
const SEGMENT_START_TIMEOUT: Duration = Duration::from_secs(10);
const EXPORT_TIMEOUT: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Copy, PartialEq)]
enum Phase { Idle, Recording, Paused, Finalizing, Error }

struct Segment { path: PathBuf, speed: u32 }
struct Active { child: Child, input: ChildStdin, path: PathBuf }

#[derive(Serialize)]
pub struct RecorderStatus {
    pub state: String,
    pub speed: u32,
    pub output: Option<String>,
}

pub struct Recorder {
    phase: Phase,
    speed: u32,
    fps: u32,
    camera_device: Option<String>,
    output: Option<PathBuf>,
    segments: Vec<Segment>,
    active: Option<Active>,
    ffmpeg_path: PathBuf,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            speed: 1,
            fps: 30,
            camera_device: None,
            output: None,
            segments: vec![],
            active: None,
            ffmpeg_path: PathBuf::from("ffmpeg.exe"),
        }
    }
}

fn wait_for_child(child: &mut Child, timeout: Duration) -> Result<ExitStatus, String> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("FFmpeg wurde nach Ablauf des Zeitlimits beendet.".into());
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("FFmpeg-Prozessstatus konnte nicht gelesen werden: {error}"));
            }
        }
    }
}

fn validate_media(path: &PathBuf, ffmpeg_path: &PathBuf) -> Result<(), String> {
    let mut validator = Command::new(ffmpeg_path)
        .args(["-hide_banner", "-loglevel", "error", "-xerror", "-i"])
        .arg(path)
        .args(["-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Videodatei konnte nicht validiert werden: {error}"))?;
    let status = wait_for_child(&mut validator, EXPORT_TIMEOUT)?;
    if !status.success() {
        return Err(format!("FFmpeg-Decodierprüfung fehlgeschlagen ({status:?})"));
    }
    Ok(())
}

fn unique_output_path(folder: &PathBuf) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let base = format!("LoLRecord_{nanos}");
    let mut candidate = folder.join(format!("{base}.mp4"));
    let mut suffix = 1u32;
    while candidate.exists() {
        candidate = folder.join(format!("{base}_{suffix}.mp4"));
        suffix += 1;
    }
    candidate
}

impl Recorder {
    pub fn with_ffmpeg(ffmpeg_path: PathBuf) -> Self {
        let mut recorder = Self::default();
        recorder.ffmpeg_path = ffmpeg_path;
        recorder
    }

    pub fn status(&mut self) -> RecorderStatus {
        if self.phase == Phase::Recording {
            let process_failed = match self.active.as_mut() {
                Some(active) => !matches!(active.child.try_wait(), Ok(None)),
                None => true,
            };
            if process_failed {
                self.phase = Phase::Error;
            }
        }
        RecorderStatus {
            state: match self.phase {
                Phase::Idle => "idle",
                Phase::Recording => "recording",
                Phase::Paused => "paused",
                Phase::Finalizing => "finalizing",
                Phase::Error => "error",
            }.into(),
            speed: self.speed,
            output: self.output.as_ref().map(|p| p.to_string_lossy().to_string()),
        }
    }

    pub fn start(&mut self, dir: String, fps: u32, camera_device: Option<String>) -> Result<String, String> {
        if self.phase != Phase::Idle {
            return Err("Es läuft bereits eine Aufnahme oder es muss ein Fehlerzustand wiederhergestellt werden.".into());
        }
        if ![15, 24, 30, 60].contains(&fps) {
            return Err("Ungültige Bildrate.".into());
        }

        let folder = PathBuf::from(dir);
        fs::create_dir_all(&folder)
            .map_err(|e| format!("Ausgabeordner kann nicht erstellt werden: {e}"))?;
        let output = unique_output_path(&folder);

        self.output = Some(output);
        self.segments.clear();
        self.speed = 1;
        self.fps = fps;
        self.camera_device = camera_device.filter(|s| !s.trim().is_empty());

        if let Err(error) = self.spawn_segment() {
            self.output = None;
            self.camera_device = None;
            return Err(error);
        }

        self.phase = Phase::Recording;
        Ok(self.output.as_ref().ok_or("Aufnahmeziel ging beim Start verloren")?.to_string_lossy().to_string())
    }

    fn spawn_segment(&mut self) -> Result<(), String> {
        let base = self.output.as_ref().ok_or("Kein Aufnahmeziel gesetzt")?;
        let stem = base.file_stem().unwrap_or_default().to_string_lossy();
        let mut path = base.with_file_name(format!("{stem}_part_{:03}.mkv", self.segments.len() + 1));
        let mut suffix = 1u32;
        while path.exists() {
            path = base.with_file_name(format!("{stem}_part_{:03}_{suffix}.mkv", self.segments.len() + 1));
            suffix += 1;
        }

        let fps = self.fps.to_string();
        let mut command = Command::new(&self.ffmpeg_path);
        command.args(["-hide_banner", "-loglevel", "error", "-n", "-f", "gdigrab", "-framerate", &fps, "-draw_mouse", "1", "-i", "desktop"]);
        if let Some(camera) = &self.camera_device {
            command.args(["-f", "dshow", "-framerate", &fps, "-i"]).arg(format!("video={camera}"));
            command.args(["-filter_complex", "[1:v]scale=320:-1[cam];[0:v][cam]overlay=W-w-24:H-h-24"]);
        }

        let mut child = command
            .args(["-an", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-f", "matroska"])
            .arg(&path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Mitgelieferte ffmpeg.exe konnte nicht gestartet werden: {e}. Pfad: {}", self.ffmpeg_path.display()))?;

        let input = match child.stdin.take() {
            Some(input) => input,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("FFmpeg-Eingabe konnte nicht geöffnet werden.".into());
            }
        };

        // Do not publish Recording until FFmpeg has stayed alive and started
        // writing media. This catches missing devices and immediate input/encoder
        // failures that otherwise look like a successful process spawn.
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    drop(input);
                    return Err(format!("FFmpeg wurde beim Start mit {status:?} beendet. Temporäre Datei: {}", path.display()));
                }
                Ok(None) => {
                    let size = fs::metadata(&path).map(|metadata| metadata.len()).unwrap_or(0);
                    if size >= 1024 {
                        break;
                    }
                    if started.elapsed() >= SEGMENT_START_TIMEOUT {
                        let _ = child.kill();
                        let _ = child.wait();
                        drop(input);
                        return Err(format!("FFmpeg hat innerhalb von 10 Sekunden keine Videodaten geschrieben. Temporäre Datei: {}", path.display()));
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    drop(input);
                    return Err(format!("FFmpeg-Startstatus konnte nicht geprüft werden: {error}. Temporäre Datei: {}", path.display()));
                }
            }
        }

        self.active = Some(Active { child, input, path });
        Ok(())
    }

    fn close_segment(&mut self) -> Result<(), String> {
        let Some(mut active) = self.active.take() else {
            return Err("Es ist kein aktiver FFmpeg-Aufnahmeprozess vorhanden.".into());
        };

        // FFmpeg can return non-zero after its interactive quit command.
        // Validate the actual media before deciding whether the segment is usable.
        let _write_result = active.input.write_all(b"q\n");
        drop(active.input);
        let status = match wait_for_child(&mut active.child, PROCESS_STOP_TIMEOUT) {
            Ok(status) => status,
            Err(error) => {
                self.phase = Phase::Error;
                return Err(format!("{error} Die temporäre Datei bleibt erhalten: {}", active.path.display()));
            }
        };

        let size = fs::metadata(&active.path).map(|metadata| metadata.len()).unwrap_or(0);
        if size < 1024 {
            self.phase = Phase::Error;
            return Err(format!("FFmpeg hat keine ausreichend große Videosequenz erzeugt. Die temporäre Datei bleibt erhalten: {}", active.path.display()));
        }
        if let Err(error) = validate_media(&active.path, &self.ffmpeg_path) {
            self.phase = Phase::Error;
            return Err(format!("Aufnahmesegment ist nicht vollständig decodierbar ({status:?}): {error}. Datei bleibt erhalten: {}", active.path.display()));
        }

        self.segments.push(Segment { path: active.path, speed: self.speed });
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), String> {
        if self.phase != Phase::Recording {
            return Err("Es läuft gerade keine Aufnahme.".into());
        }
        self.close_segment()?;
        self.phase = Phase::Paused;
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), String> {
        if self.phase != Phase::Paused {
            return Err("Die Aufnahme ist nicht pausiert.".into());
        }
        if let Err(error) = self.spawn_segment() {
            self.phase = Phase::Error;
            return Err(error);
        }
        self.phase = Phase::Recording;
        Ok(())
    }

    pub fn set_speed(&mut self, speed: u32) -> Result<(), String> {
        if ![1, 2, 4, 8, 16].contains(&speed) {
            return Err("Erlaubte Geschwindigkeiten: 1x, 2x, 4x, 8x, 16x.".into());
        }
        match self.phase {
            Phase::Recording => {
                self.close_segment()?;
                self.speed = speed;
                if let Err(error) = self.spawn_segment() {
                    self.phase = Phase::Error;
                    return Err(error);
                }
            }
            Phase::Paused | Phase::Idle => self.speed = speed,
            Phase::Finalizing | Phase::Error => return Err("Die Aufnahme befindet sich in einem Fehler- oder Exportzustand.".into()),
        }
        Ok(())
    }

    pub fn stop(&mut self) -> Result<String, String> {
        if self.phase == Phase::Idle {
            return Err("Es gibt keine aktive Aufnahme.".into());
        }
        if self.phase == Phase::Finalizing {
            return Err("Die Aufnahme wird bereits exportiert.".into());
        }
        // If the very first segment failed, there is nothing valid to export.
        // Release the recorder state so the user can start a fresh recording;
        // the failed temporary file is deliberately left on disk for recovery.
        if self.active.is_none() && self.segments.is_empty() {
            let output = self.output.as_ref().map(|path| path.display().to_string());
            self.output = None;
            self.camera_device = None;
            self.phase = Phase::Idle;
            self.speed = 1;
            return Err(match output {
                Some(path) => format!("Keine gültigen Segmente zum Exportieren. Die temporären Aufnahmedaten bleiben im Ausgabeordner. Aufnahmeziel: {path}"),
                None => "Keine gültigen Segmente zum Exportieren.".into(),
            });
        }
        if self.active.is_some() {
            if let Err(error) = self.close_segment() {
                self.phase = Phase::Error;
                return Err(error);
            }
        }

        self.phase = Phase::Finalizing;
        match self.render() {
            Ok(path) => {
                for segment in &self.segments {
                    let _ = fs::remove_file(&segment.path);
                }
                self.segments.clear();
                self.active = None;
                self.output = None;
                self.camera_device = None;
                self.phase = Phase::Idle;
                Ok(path)
            }
            Err(error) => {
                self.phase = Phase::Error;
                Err(error)
            }
        }
    }

    fn render(&mut self) -> Result<String, String> {
        let output = self.output.clone().ok_or("Ausgabedatei fehlt")?;
        if self.segments.is_empty() {
            return Err("Die Aufnahme enthält keine abgeschlossenen Videosegmente. Temporäre Dateien wurden nicht gelöscht.".into());
        }

        let mut command = Command::new(&self.ffmpeg_path);
        command.args(["-hide_banner", "-loglevel", "error", "-n"]);
        for segment in &self.segments {
            command.arg("-i").arg(&segment.path);
        }

        let mut filters = Vec::new();
        let mut labels = String::new();
        for (index, segment) in self.segments.iter().enumerate() {
            filters.push(format!("[{index}:v]setpts=PTS/{}[v{index}]", segment.speed));
            labels.push_str(&format!("[v{index}]"));
        }
        filters.push(format!("{labels}concat=n={}:v=1:a=0[outv]", self.segments.len()));

        let fps = self.fps.to_string();
        let mut child = command
            .args(["-filter_complex", &filters.join(";"), "-map", "[outv]", "-r", &fps, "-c:v", "libx264", "-preset", "medium", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .arg(&output)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("MP4-Export konnte nicht gestartet werden: {e}"))?;

        let status = match wait_for_child(&mut child, EXPORT_TIMEOUT) {
            Ok(status) => status,
            Err(error) => {
                let _ = fs::remove_file(&output);
                return Err(format!("MP4-Export fehlgeschlagen: {error}. Die temporären Segmente bleiben erhalten."));
            }
        };
        if !status.success() {
            let _ = fs::remove_file(&output);
            return Err(format!("FFmpeg konnte die MP4-Datei nicht finalisieren ({status:?}). Die temporären Segmente bleiben erhalten."));
        }
        let size = fs::metadata(&output).map(|metadata| metadata.len()).unwrap_or(0);
        if size < 1024 {
            let _ = fs::remove_file(&output);
            return Err("Die erzeugte MP4-Datei ist leer oder unvollständig. Temporäre Segmente bleiben erhalten.".into());
        }

        // Decode the completed file before discarding the source segments.
        let mut validator = Command::new(&self.ffmpeg_path)
            .args(["-hide_banner", "-loglevel", "error", "-xerror", "-i"])
            .arg(&output)
            .args(["-f", "null", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| {
                let _ = fs::remove_file(&output);
                format!("MP4-Validierung konnte nicht gestartet werden: {error}")
            })?;
        let validation = match wait_for_child(&mut validator, EXPORT_TIMEOUT) {
            Ok(status) => status,
            Err(error) => {
                let _ = fs::remove_file(&output);
                return Err(format!("MP4-Validierung fehlgeschlagen: {error}. Die temporären Segmente bleiben erhalten."));
            }
        };
        if !validation.success() {
            let _ = fs::remove_file(&output);
            return Err(format!("Die erzeugte MP4-Datei besteht die vollständige FFmpeg-Decodierprüfung nicht ({validation:?}). Die temporären Segmente bleiben erhalten."));
        }

        Ok(output.to_string_lossy().to_string())
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if let Some(mut active) = self.active.take() {
            let _ = active.input.write_all(b"q\n");
            drop(active.input);
            if wait_for_child(&mut active.child, PROCESS_STOP_TIMEOUT).is_err() {
                let _ = active.child.kill();
                let _ = active.child.wait();
            }
        }
    }
}
