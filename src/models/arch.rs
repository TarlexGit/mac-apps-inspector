use crate::utils::helpers::ansi;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Arch {
    Universal,
    AppleSilicon,
    Intel,
    Unknown,
}

pub const ARCH_ORDER: [Arch; 4] = [
    Arch::Universal,
    Arch::AppleSilicon,
    Arch::Intel,
    Arch::Unknown,
];

impl Arch {
    pub fn label(self) -> &'static str {
        match self {
            Arch::Universal => "Universal",
            Arch::AppleSilicon => "Apple Silicon",
            Arch::Intel => "Intel",
            Arch::Unknown => "Unknown",
        }
    }

    pub fn section_title(self) -> &'static str {
        match self {
            Arch::Universal => "Universal (Intel + Apple Silicon)",
            Arch::AppleSilicon => "Apple Silicon (ARM64 only)",
            Arch::Intel => "Intel only (x86_64)",
            Arch::Unknown => "Unknown / unrecognised",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Arch::Universal => "◆",
            Arch::AppleSilicon => "●",
            Arch::Intel => "○",
            Arch::Unknown => "?",
        }
    }

    pub fn colour(self) -> &'static str {
        match self {
            Arch::Universal => ansi::BLUE,
            Arch::AppleSilicon => ansi::GREEN,
            Arch::Intel => ansi::YELLOW,
            Arch::Unknown => ansi::MAGENTA,
        }
    }

    /// Ключ в JSON-отчёте (как в Python: arch.value).
    pub fn json_key(self) -> &'static str {
        match self {
            Arch::Universal => "universal",
            Arch::AppleSilicon => "apple_silicon",
            Arch::Intel => "intel",
            Arch::Unknown => "unknown",
        }
    }
}
