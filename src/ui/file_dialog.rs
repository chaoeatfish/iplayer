const VIDEO_EXTS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "ts", "mpg", "mpeg", "3gp",
    "ogv", "rmvb",
];

const SUBTITLE_EXTS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub"];

pub fn open_file_dialog() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter(
            "媒体文件",
            &[
                "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "ts", "mpg", "mpeg",
                "3gp", "ogv", "rmvb",
            ],
        )
        .add_filter("所有文件", &["*"])
        .pick_file()
        .map(|p| p.to_string_lossy().to_string())
}

pub fn extract_dropped_files(ctx: &egui::Context) -> Vec<(String, bool)> {
    ctx.input(|i| {
        let files = i.raw.dropped_files.clone();
        files
            .into_iter()
            .filter_map(|f| {
                let path = f.path?;
                let path_str = path.to_string_lossy().to_lowercase();
                let ext = path_str.rsplit('.').next().unwrap_or("");

                if VIDEO_EXTS.contains(&ext) {
                    Some((path.to_string_lossy().to_string(), false))
                } else if SUBTITLE_EXTS.contains(&ext) {
                    Some((path.to_string_lossy().to_string(), true))
                } else {
                    None
                }
            })
            .collect()
    })
}
