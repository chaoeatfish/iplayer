use libmpv2::*;

pub struct PlayerState {
    mpv: Mpv,
    pub filename: Option<String>,
}

impl PlayerState {
    pub fn new() -> Result<PlayerState> {
        let mpv = Mpv::new()?;
        mpv.set_property("idle", "yes")?;
        mpv.set_property("keep-open", "yes")?;
        mpv.set_property("vo", "libmpv")?;
        mpv.set_property("hwdec", "auto")?;
        mpv.set_property("osd-level", 0i64)?;
        mpv.set_property("cursor-autohide", "always")?;
        mpv.set_property("input-default-bindings", "no")?;
        mpv.set_property("input-vo-keyboard", "no")?;
        Ok(PlayerState {
            mpv,
            filename: None,
        })
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        self.mpv.command("loadfile", &[path, "replace"])?;
        self.filename = Some(path.into());
        Ok(())
    }

    pub fn add_subtitle(&self, path: &str) -> Result<()> {
        self.mpv.command("sub-add", &[path, "select"])?;
        Ok(())
    }

    pub fn toggle_pause(&self) -> Result<()> {
        let paused: bool = self.mpv.get_property("pause")?;
        self.mpv.set_property("pause", !paused)?;
        Ok(())
    }

    pub fn stop_playback(&mut self) -> Result<()> {
        self.mpv.command("stop", &[])?;
        self.filename = None;
        Ok(())
    }

    pub fn seek(&self, pos: f64) -> Result<()> {
        self.mpv.set_property("time-pos", pos)?;
        Ok(())
    }

    pub fn seek_relative(&self, delta: f64) -> Result<()> {
        let current: f64 = self.mpv.get_property("time-pos").unwrap_or(0.0);
        let duration: f64 = self.mpv.get_property("duration").unwrap_or(0.0);
        let target = (current + delta).clamp(0.0, duration);
        self.mpv.set_property("time-pos", target)?;
        Ok(())
    }

    pub fn set_volume(&self, vol: f64) -> Result<()> {
        let clamped = vol.clamp(0.0, 100.0);
        self.mpv.set_property("volume", clamped)?;
        Ok(())
    }

    pub fn toggle_mute(&self) -> Result<()> {
        let muted: bool = self.mpv.get_property("mute")?;
        self.mpv.set_property("mute", !muted)?;
        Ok(())
    }

    pub fn get_volume(&self) -> Result<f64> {
        self.mpv.get_property("volume")
    }

    pub fn is_muted(&self) -> Result<bool> {
        self.mpv.get_property("mute")
    }

    pub fn get_time_pos(&self) -> Result<f64> {
        self.mpv.get_property("time-pos")
    }

    pub fn get_duration(&self) -> Result<f64> {
        self.mpv.get_property("duration")
    }

    pub fn is_paused(&self) -> Result<bool> {
        self.mpv.get_property("pause")
    }

    pub fn is_eof(&self) -> bool {
        self.mpv
            .get_property::<bool>("eof-reached")
            .unwrap_or(false)
    }

    /// 从头重新播放当前文件
    pub fn replay(&self) -> Result<()> {
        self.mpv.set_property("time-pos", 0.0_f64)?;
        self.mpv.set_property("pause", false)?;
        Ok(())
    }

    pub fn set_vo_gpu(&self) -> Result<()> {
        self.mpv.set_property("vo", "gpu")
    }

    pub fn raw_handle(&mut self) -> &mut libmpv2_sys::mpv_handle {
        unsafe { self.mpv.ctx.as_ptr().as_mut().unwrap() }
    }
}
