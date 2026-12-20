//! Bounded pending log queue shared by the runtime and its editor.
use std::{
    backtrace::Backtrace,
    collections::VecDeque,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};
type Messages = VecDeque<ConsoleEntry>;

pub(crate) struct ConsoleEntry {
    pub level: log::Level,
    pub message: String,
    pub source: Option<(PathBuf, u32)>,
    pub trace: Option<String>,
}

fn compiler_source(message: &str) -> Option<(PathBuf, u32)> {
    message.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("--> ")?;
        let mut parts = rest.rsplitn(3, ':');
        let _column: u32 = parts.next()?.parse().ok()?;
        let line = parts.next()?.parse().ok()?;
        Some((parts.next()?.into(), line))
    })
}

pub(crate) fn is_expected_gpu_warning(record: &log::Record<'_>) -> bool {
    if !cfg!(windows) || record.level() != log::Level::Warn {
        return false;
    }
    match record.target() {
        "wgpu_core::instance" => {
            // wgpu 24's DX12 backend omits this flag. The renderer uses direct draws.
            let missing = wgpu::DownlevelFlags::VERTEX_AND_INSTANCE_INDEX_RESPECTS_RESPECTIVE_FIRST_VALUE_IN_INDIRECT_DRAW;
            let mut dx12_caps = wgpu::DownlevelCapabilities::default();
            dx12_caps.flags.remove(missing);
            let message = record.args().to_string();
            message.starts_with(&format!("Missing downlevel flags: {missing:?}\n"))
                || message == format!("{dx12_caps:#?}")
        }
        "wgpu_hal::auxil::dxgi::exception" => {
            // D3D12 ignores the unused comparison function on regular samplers.
            record
                .args()
                .to_string()
                .contains("CREATE_SAMPLER_COMPARISON_FUNC_IGNORED")
        }
        _ => false,
    }
}
fn pending() -> &'static Mutex<Messages> {
    static PENDING: OnceLock<Mutex<Messages>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(VecDeque::new()))
}
pub(crate) fn capture(record: &log::Record<'_>) {
    let message = format!(
        "[{}] {}: {}",
        record.level(),
        record.target(),
        record.args()
    );
    let source = compiler_source(&message).or_else(|| {
        record
            .file()
            .zip(record.line())
            .map(|(file, line)| (file.into(), line))
    });
    let trace =
        (record.level() == log::Level::Error).then(|| Backtrace::force_capture().to_string());
    if let Ok(mut messages) = pending().lock() {
        if messages.len() == 500 {
            messages.pop_front();
        }
        messages.push_back(ConsoleEntry {
            level: record.level(),
            message,
            source,
            trace,
        });
    }
}
pub(crate) fn drain() -> Vec<ConsoleEntry> {
    pending()
        .lock()
        .map(|mut queue| queue.drain(..).collect())
        .unwrap_or_default()
}
