use serde::Serialize;
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Child, ChildStdin, Command, Stdio}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, PartialEq)]
enum Phase { Idle, Recording, Paused, Finalizing }
struct Segment { path: PathBuf, speed: u32 }
struct Active { child: Child, input: ChildStdin, path: PathBuf }
#[derive(Serialize)]
pub struct RecorderStatus { pub state: String, pub speed: u32, pub output: Option<String> }
pub struct Recorder { phase: Phase, speed: u32, fps: u32, camera_device: Option<String>, output: Option<PathBuf>, segments: Vec<Segment>, active: Option<Active> }
impl Default for Recorder { fn default() -> Self { Self { phase: Phase::Idle, speed: 1, fps: 30, camera_device: None, output: None, segments: vec![], active: None } } }

impl Recorder {
    pub fn status(&self) -> RecorderStatus {
        RecorderStatus { state: match self.phase { Phase::Idle=>"idle", Phase::Recording=>"recording", Phase::Paused=>"paused", Phase::Finalizing=>"finalizing" }.into(), speed:self.speed, output:self.output.as_ref().map(|p|p.to_string_lossy().to_string()) }
    }
    pub fn start(&mut self, dir: String, fps: u32, camera_device: Option<String>) -> Result<String,String> {
        if self.phase != Phase::Idle { return Err("Es läuft bereits eine Aufnahme.".into()); }
        if ![15,24,30,60].contains(&fps) { return Err("Ungültige Bildrate.".into()); }
        let folder=PathBuf::from(dir);
        fs::create_dir_all(&folder).map_err(|e|format!("Ausgabeordner kann nicht erstellt werden: {e}"))?;
        let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let output=folder.join(format!("LoLRecord_{stamp}.mp4"));
        self.output=Some(output); self.segments.clear(); self.speed=1; self.fps=fps; self.camera_device=camera_device.filter(|s| !s.trim().is_empty());
        self.spawn_segment()?; self.phase=Phase::Recording;
        Ok(self.output.as_ref().unwrap().to_string_lossy().to_string())
    }
    fn spawn_segment(&mut self) -> Result<(),String> {
        let base=self.output.as_ref().ok_or("Kein Aufnahmeziel gesetzt")?;
        let stem=base.file_stem().unwrap_or_default().to_string_lossy();
        let path=base.with_file_name(format!("{stem}_part_{:03}.mkv",self.segments.len()+1));
        let fps = self.fps.to_string();
        let mut command=Command::new("ffmpeg");
        command.args(["-hide_banner","-loglevel","error","-y","-f","gdigrab","-framerate",&fps,"-draw_mouse","1","-i","desktop"]);
        if let Some(camera) = &self.camera_device {
            command.args(["-f","dshow","-framerate",&fps,"-i"]).arg(format!("video={camera}"));
            command.args(["-filter_complex","[1:v]scale=320:-1[cam];[0:v][cam]overlay=W-w-24:H-h-24"]);
        }
        let mut child=command.args(["-an","-c:v","libx264","-preset","ultrafast","-pix_fmt","yuv420p","-f","matroska"])
            .arg(&path).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
            .map_err(|e|format!("FFmpeg konnte nicht gestartet werden: {e}. Ist FFmpeg installiert?"))?;
        let input=child.stdin.take().ok_or("FFmpeg-Eingabe konnte nicht geöffnet werden")?;
        self.active=Some(Active{child,input,path});
        Ok(())
    }
    fn close_segment(&mut self) -> Result<(),String> {
        if let Some(mut active)=self.active.take() {
            let _=active.input.write_all(b"q\n"); drop(active.input);
            let status=active.child.wait().map_err(|e|format!("Aufnahmeprozess fehlgeschlagen: {e}"))?;
            if !active.path.exists() || fs::metadata(&active.path).map(|m|m.len()).unwrap_or(0)<1024 { return Err("FFmpeg hat keine gültige Videosequenz erzeugt.".into()); }
            if !status.success() { /* FFmpeg can return nonzero after a graceful stop; validate the segment below. */ }
            self.segments.push(Segment{path:active.path,speed:self.speed});
        }
        Ok(())
    }
    pub fn pause(&mut self)->Result<(),String>{ if self.phase!=Phase::Recording{return Err("Es läuft gerade keine Aufnahme.".into())} self.close_segment()?; self.phase=Phase::Paused; Ok(()) }
    pub fn resume(&mut self)->Result<(),String>{ if self.phase!=Phase::Paused{return Err("Die Aufnahme ist nicht pausiert.".into())} self.spawn_segment()?; self.phase=Phase::Recording; Ok(()) }
    pub fn set_speed(&mut self,speed:u32)->Result<(),String>{
        if ![1,2,4,8,16].contains(&speed){return Err("Erlaubte Geschwindigkeiten: 1x, 2x, 4x, 8x, 16x.".into())}
        if self.phase==Phase::Recording { self.close_segment()?; self.speed=speed; self.spawn_segment()?; }
        else { self.speed=speed; }
        Ok(())
    }
    pub fn stop(&mut self)->Result<String,String>{
        if self.phase==Phase::Idle{return Err("Es gibt keine aktive Aufnahme.".into())}
        if self.phase==Phase::Recording { self.close_segment()?; }
        self.phase=Phase::Finalizing;
        let result=self.render();
        self.phase=Phase::Idle;
        self.active=None; self.segments.clear();
        result
    }
    fn render(&mut self)->Result<String,String>{
        let output=self.output.clone().ok_or("Ausgabedatei fehlt")?;
        if self.segments.is_empty(){return Err("Die Aufnahme enthält keine Videodaten.".into())}
        let mut cmd=Command::new("ffmpeg"); cmd.args(["-hide_banner","-loglevel","error","-y"]);
        for seg in &self.segments { cmd.arg("-i").arg(&seg.path); }
        let mut filters=Vec::new(); let mut labels=String::new();
        for (i,seg) in self.segments.iter().enumerate(){ filters.push(format!("[{i}:v]setpts=PTS/{}[v{i}]",seg.speed)); labels.push_str(&format!("[v{i}]")); }
        filters.push(format!("{labels}concat=n={}:v=1:a=0[outv]",self.segments.len()));
        let status=cmd.args(["-filter_complex",&filters.join(";"),"-map","[outv]","-r",&self.fps.to_string(),"-c:v","libx264","-preset","medium","-pix_fmt","yuv420p","-movflags","+faststart"])
            .arg(&output).status().map_err(|e|format!("MP4-Export fehlgeschlagen: {e}"))?;
        if !status.success(){return Err("FFmpeg konnte die MP4-Datei nicht finalisieren. Prüfe Speicherplatz und FFmpeg-Installation.".into())}
        for seg in &self.segments { let _=fs::remove_file(&seg.path); }
        Ok(output.to_string_lossy().to_string())
    }
}
