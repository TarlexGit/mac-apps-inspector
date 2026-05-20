use crate::models::Arch;

const MAGIC_FAT: [u8; 4] = [0xCA, 0xFE, 0xBA, 0xBE];
const MAGIC_64_LE: [u8; 4] = [0xCF, 0xFA, 0xED, 0xFE];
const MAGIC_64_BE: [u8; 4] = [0xFE, 0xED, 0xFA, 0xCF];
const MAGIC_32_LE: [u8; 4] = [0xCE, 0xFA, 0xED, 0xFE];
const MAGIC_32_BE: [u8; 4] = [0xFE, 0xED, 0xFA, 0xCE];

const CPU_ARCH_ABI64: i32 = 0x0100_0000;
const CPU_TYPE_X86: i32 = 7;
const CPU_TYPE_ARM: i32 = 12;
const CPU_X86_64: i32 = CPU_TYPE_X86 | CPU_ARCH_ABI64;
const CPU_ARM64: i32 = CPU_TYPE_ARM | CPU_ARCH_ABI64;

fn cputype_flags(cputype: i32) -> (bool, bool) {
    match cputype {
        CPU_X86_64 | CPU_TYPE_X86 => (true, false),
        CPU_ARM64 | CPU_TYPE_ARM => (false, true),
        _ => (false, false),
    }
}

fn parse_fat(data: &[u8]) -> Arch {
    if data.len() < 8 {
        return Arch::Unknown;
    }

    let nfat = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if nfat == 0 || nfat > 32 {
        return Arch::Unknown;
    }

    let mut has_intel = false;
    let mut has_arm64 = false;

    for i in 0..nfat {
        let off = 8 + i * 20;
        if off + 4 > data.len() {
            break;
        }

        let cputype = i32::from_be_bytes([
            data[off],
            data[off + 1],
            data[off + 2],
            data[off + 3],
        ]);
        let (intel, arm) = cputype_flags(cputype);
        has_intel |= intel;
        has_arm64 |= arm;
    }

    match (has_intel, has_arm64) {
        (true, true) => Arch::Universal,
        (true, false) => Arch::Intel,
        (false, true) => Arch::AppleSilicon,
        _ => Arch::Unknown,
    }
}

pub fn detect_arch(data: &[u8]) -> Arch {
    if data.len() < 8 {
        return Arch::Unknown;
    }

    let magic: [u8; 4] = data[0..4].try_into().unwrap();

    if magic == MAGIC_FAT {
        return parse_fat(data);
    }

    let (cputype, ok) = match magic {
        MAGIC_64_LE | MAGIC_32_LE => (
            i32::from_le_bytes([data[4], data[5], data[6], data[7]]),
            true,
        ),
        MAGIC_64_BE | MAGIC_32_BE => (
            i32::from_be_bytes([data[4], data[5], data[6], data[7]]),
            true,
        ),
        _ => (0, false),
    };

    if !ok {
        return Arch::Unknown;
    }

    let (intel, arm) = cputype_flags(cputype);
    match (intel, arm) {
        (true, _) => Arch::Intel,
        (_, true) => Arch::AppleSilicon,
        _ => Arch::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fat_universal_header() {
        // CA FE BA BE 00 00 00 02 + two fat_arch slices (x86_64 + arm64)
        let mut data = vec![
            0xCA, 0xFE, 0xBA, 0xBE, // magic
            0x00, 0x00, 0x00, 0x02, // nfat_arch = 2
        ];
        // x86_64 cputype 0x01000007
        data.extend_from_slice(&[
            0x01, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]);
        // arm64 cputype 0x0100000c
        data.extend_from_slice(&[
            0x01, 0x00, 0x00, 0x0c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
            0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]);

        assert_eq!(detect_arch(&data), Arch::Universal);
    }

    #[test]
    fn arm64_thin_binary() {
        let data = [
            0xCF, 0xFA, 0xED, 0xFE, // MH_MAGIC_64 LE
            0x0c, 0x00, 0x00, 0x01, // CPU_TYPE_ARM | ABI64
        ];
        assert_eq!(detect_arch(&data), Arch::AppleSilicon);
    }

    #[test]
    fn unknown_magic() {
        assert_eq!(detect_arch(&[0, 0, 0, 0, 0, 0, 0, 0]), Arch::Unknown);
    }
}
