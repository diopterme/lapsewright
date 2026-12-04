use std::ops::RangeInclusive;

use crate::settings::{Chroma, Codec, Profile, Settings};

/// A video chip ffmpeg can encode on. Measured in notes/09 §18.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Accel {
    /// Every Apple silicon Mac.
    VideoToolbox,
    /// NVIDIA graphics cards on Windows; Intel and AMD come later.
    Nvenc,
}

/// HEVC `Settings::nv_quality` at or below this needs `-maxrate`: without it nvenc caps the
/// bitrate (4K30: cq 20 and 22 both 5.4 MB), but with it the video is level 6.2, which older TVs
/// may refuse. H.264 never hit the cap (cq 18–24 the same either way), so it goes without.
/// ponytail: measured at 4K30 only; the cap may sit elsewhere at other sizes and rates.
pub const NV_HEVC_UNCAPPED_AT: u8 = 22;

impl Accel {
    /// The chip this build looks for. Whether this computer has it is `binaries::probe_accel`.
    pub const fn native() -> Option<Accel> {
        if cfg!(target_os = "macos") {
            Some(Accel::VideoToolbox)
        } else if cfg!(target_os = "windows") {
            Some(Accel::Nvenc)
        } else {
            None
        }
    }

    /// `None` for ProRes: prores_ks is already fast, and only some Macs have a ProRes chip.
    pub fn encoder(self, codec: Codec) -> Option<&'static str> {
        match (self, codec) {
            (Accel::VideoToolbox, Codec::H264) => Some("h264_videotoolbox"),
            (Accel::VideoToolbox, Codec::Hevc) => Some("hevc_videotoolbox"),
            (Accel::Nvenc, Codec::H264) => Some("h264_nvenc"),
            (Accel::Nvenc, Codec::Hevc) => Some("hevc_nvenc"),
            (_, Codec::ProRes) => None,
        }
    }

    /// Chroma the chip encodes `profile` in; empty when it can't (M1, RTX 3080 Ti: no H.264 10-bit,
    /// HEVC 4:4:4 on Macs, HEVC 4:2:2 on NVIDIA).
    pub fn chroma(self, profile: Profile) -> &'static [Chroma] {
        use Profile::*;
        match (self, profile) {
            (_, H264Baseline | H264Main | H264High | HevcMain | HevcMain10) => &[Chroma::Yuv420],
            (Accel::VideoToolbox, HevcMain422_10) => &[Chroma::Yuv422],
            (Accel::Nvenc, HevcMain444_10) => &[Chroma::Yuv444],
            _ => &[],
        }
    }

    /// Whether `s` (normalized) encodes on the chip.
    pub fn supports(self, s: &Settings) -> bool {
        self.chroma(s.profile).contains(&s.chroma)
    }

    /// The chip's quality number: `-q:v` higher is better, `-cq` lower is better.
    pub fn quality(self, s: &Settings) -> u8 {
        match self {
            Accel::VideoToolbox => s.vt_quality,
            Accel::Nvenc => s.nv_quality,
        }
    }

    pub fn quality_range(self) -> RangeInclusive<u8> {
        match self {
            Accel::VideoToolbox => VT_QUALITY,
            Accel::Nvenc => NV_QUALITY,
        }
    }
}

/// `-q:v` 0 turns the quality target off, so it starts at 1.
pub const VT_QUALITY: RangeInclusive<u8> = 1..=100;
/// `-cq` 0 means "let nvenc pick".
pub const NV_QUALITY: RangeInclusive<u8> = 1..=51;

/// The chip that will encode `s` (normalized): asked for, built for, and able to do the profile.
pub fn pick(s: &Settings) -> Option<Accel> {
    Accel::native().filter(|a| s.hw && a.supports(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(profile: Profile, chroma: Chroma) -> Settings {
        Settings { profile, chroma, hw: true, ..Settings::default() }
    }

    #[test]
    fn each_chip_takes_only_the_profiles_it_was_measured_with() {
        let vt = Accel::VideoToolbox;
        let nv = Accel::Nvenc;
        assert!(vt.supports(&with(Profile::HevcMain10, Chroma::Yuv420)));
        assert!(vt.supports(&with(Profile::HevcMain422_10, Chroma::Yuv422)));
        assert!(!vt.supports(&with(Profile::HevcMain422_10, Chroma::Yuv420)));
        assert!(!vt.supports(&with(Profile::HevcMain444_10, Chroma::Yuv444)));
        assert!(nv.supports(&with(Profile::HevcMain444_10, Chroma::Yuv444)));
        assert!(!nv.supports(&with(Profile::HevcMain422_10, Chroma::Yuv422)));
        for a in [vt, nv] {
            assert!(a.supports(&with(Profile::H264High, Chroma::Yuv420)));
            assert!(!a.supports(&with(Profile::H264High10, Chroma::Yuv420)));
            assert!(!a.supports(&with(Profile::ProResHq, Chroma::Yuv422)));
            assert_eq!(a.encoder(Codec::ProRes), None);
        }
    }
}
