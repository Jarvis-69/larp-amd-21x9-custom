//! Samplers as the host describes them, from the console's sampler
//! description (`CreateSamplerX`), which names the hardware's sampler
//! fields. (Immediate samplers in shader code come decoded with the
//! translation.)

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

/// perso: the least number of samples an anisotropic sampler of the title
/// filters with (`LARP_ANISOTROPY`, 2 to 16; 0: the title's own). A sampler
/// the title made anisotropic keeps its own number where that is higher;
/// one it made bilinear or trilinear stays so.
fn anisotropy_floor() -> u32 {
    static FLOOR: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *FLOOR.get_or_init(|| {
        let floor = std::env::var("LARP_ANISOTROPY")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|n| (2..=16).contains(n))
            .unwrap_or(0);
        if floor != 0 {
            tracing::info!(floor, "samplers: the title's anisotropic ones filter with at least this many samples (LARP_ANISOTROPY)");
        }
        floor
    })
}

/// D3D12's anisotropic filtering bit of a filter.
const ANISOTROPIC: i32 = 0x40;

/// perso: samplers seen, for the log line: the title's descriptor-heap ones
/// (0) and the ones in shader code, put in root signatures (1); by the
/// title's anisotropy: none, 1, 2, 4, 8, 16 samples.
static SEEN: [[AtomicU64; 6]; 2] = [const { [const { AtomicU64::new(0) }; 6] }; 2];
static SEEN_ALL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

fn seen(kind: usize, filter: i32, samples: u32) {
    let bucket = if filter & ANISOTROPIC == 0 {
        0
    } else {
        match samples {
            0..=1 => 1,
            2..=3 => 2,
            4..=7 => 3,
            8..=15 => 4,
            _ => 5,
        }
    };
    SEEN[kind][bucket].fetch_add(1, Relaxed);
    let all = SEEN_ALL[kind].fetch_add(1, Relaxed) + 1;
    // Lines at 256, 1024, 4096 ... samplers of the kind.
    if all >= 256 && all.is_power_of_two() && all.trailing_zeros() % 2 == 0 {
        let c: Vec<u64> = SEEN[kind].iter().map(|c| c.load(Relaxed)).collect();
        tracing::info!(
            "samplers {}: {all} made; by the title's anisotropy: not anisotropic {}, 1 sample {}, 2 {}, 4 {}, 8 {}, 16 {}{}",
            if kind == 0 { "of the title's descriptor heaps" } else { "in shader code (root signatures)" },
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            match anisotropy_floor() {
                0 => String::new(),
                floor => format!("; the anisotropic ones raised to at least {floor} (LARP_ANISOTROPY)"),
            }
        );
    }
}

/// perso: a sampler of the title's descriptor heaps as the host makes it:
/// counted, and raised to the anisotropy `LARP_ANISOTROPY` asks for where
/// the title made it anisotropic with fewer samples.
pub(crate) fn host_sampler(desc: &mut D3D12_SAMPLER_DESC) {
    seen(0, desc.Filter.0, desc.MaxAnisotropy);
    let floor = anisotropy_floor();
    if floor != 0 && desc.Filter.0 & ANISOTROPIC != 0 && desc.MaxAnisotropy < floor {
        desc.MaxAnisotropy = floor;
    }
}

/// perso: a sampler in shader code, as put in a root signature: counted,
/// and the number of samples it filters with returned, raised as
/// [`host_sampler`] raises one of the heaps (the idea of larpcity/larp
/// PR 2910). A raised one changes its root signature, so the pipelines
/// that hold it are made once more by the driver (their translation is
/// kept).
pub(crate) fn static_sampler(filter: u32, samples: u32) -> u32 {
    seen(1, filter as i32, samples);
    raised(filter as i32, samples, anisotropy_floor())
}

/// The samples an anisotropic filter of `samples` takes with `floor`
/// (0: the title's own); a filter that is not anisotropic keeps its own.
fn raised(filter: i32, samples: u32, floor: u32) -> u32 {
    if floor != 0 && filter & ANISOTROPIC != 0 && samples < floor { floor } else { samples }
}

#[cfg(test)]
mod anisotropy_tests {
    use super::raised;

    #[test]
    fn only_anisotropic_filters_below_the_floor_are_raised() {
        // D3D12_FILTER_ANISOTROPIC and COMPARISON_ANISOTROPIC.
        assert_eq!(raised(0x55, 4, 16), 16);
        assert_eq!(raised(0xd5, 2, 16), 16);
        // One the title made with more samples keeps them.
        assert_eq!(raised(0x55, 16, 8), 16);
        // Trilinear and comparison-linear stay as they are.
        assert_eq!(raised(0x15, 1, 16), 1);
        assert_eq!(raised(0x95, 0, 16), 0);
        // No floor: the title's own.
        assert_eq!(raised(0x55, 4, 0), 4);
    }
}

/// The fields both forms share.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fields {
    /// Point 0, bilinear 1, anisotropic point 2, anisotropic bilinear 3.
    mag: u32,
    min: u32,
    /// None 0, point 1, linear 2.
    mip: u32,
    /// Plain 0, minimum 1, maximum 2.
    mode: u32,
    /// Host address modes.
    address: [u32; 3],
    anisotropy: u32,
    /// Host comparison function.
    compare: u32,
    min_lod: f32,
    max_lod: f32,
    bias: f32,
    border: [f32; 4],
}

impl Fields {
    fn host(&self) -> D3D12_SAMPLER_DESC {
        let linear = |f: u32| u32::from(f == 1 || f == 3);
        let aniso = self.mag >= 2 || self.min >= 2;
        // The console compares when the instruction says so, with the
        // sampler's function; the host needs a comparison sampler for that.
        // A sampler given a real test (less ... greater-or-equal) is one;
        // never, always and none are plain samplers.
        const LESS: u32 = 2;
        const GREATER_EQUAL: u32 = 7;
        let compares = (LESS..=GREATER_EQUAL).contains(&self.compare);
        let reduction = match self.mode {
            1 => 2,
            2 => 3,
            _ => u32::from(compares),
        };
        let filter = if aniso {
            0x55
        } else {
            linear(self.min) << 4 | linear(self.mag) << 2 | u32::from(self.mip == 2)
        };
        D3D12_SAMPLER_DESC {
            Filter: D3D12_FILTER((reduction << 7 | filter) as i32),
            AddressU: D3D12_TEXTURE_ADDRESS_MODE(self.address[0] as i32),
            AddressV: D3D12_TEXTURE_ADDRESS_MODE(self.address[1] as i32),
            AddressW: D3D12_TEXTURE_ADDRESS_MODE(self.address[2] as i32),
            MipLODBias: self.bias,
            MaxAnisotropy: if aniso {
                self.anisotropy.clamp(1, 16)
            } else {
                1
            },
            ComparisonFunc: D3D12_COMPARISON_FUNC(self.compare.max(1) as i32),
            BorderColor: self.border,
            MinLOD: self.min_lod,
            // Without a mip filter the console samples mip 0 only.
            MaxLOD: if self.mip == 0 {
                self.min_lod
            } else {
                self.max_lod
            },
        }
    }
}

/// The console's sampler description (27 words): flags, magnification,
/// minification, mip and depth filters, filter mode, three address modes,
/// minimum and maximum LOD, LOD bias, secondary bias, anisotropy, its bias
/// and threshold, comparison, border color, then tuning words.
pub(crate) fn console(words: &[u32; 27]) -> D3D12_SAMPLER_DESC {
    let f = |i: usize| f32::from_bits(words[i]);
    Fields {
        mag: words[1],
        min: words[2],
        mip: words[3],
        mode: words[5],
        address: [words[6], words[7], words[8]],
        min_lod: f(9),
        max_lod: f(10),
        bias: f(11),
        anisotropy: words[13],
        compare: words[16],
        border: [f(17), f(18), f(19), f(20)],
    }
    .host()
}
