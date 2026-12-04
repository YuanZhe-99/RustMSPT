pub mod backend;
pub mod exact_memory;
pub mod mc_memory;
pub mod render_memory;

pub use backend::{AccelerationMode, BackendCaps, ComputeBackend};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mode_is_auto() {
        assert_eq!(AccelerationMode::default(), AccelerationMode::Auto);
    }

    #[test]
    fn display_formats_correctly() {
        assert_eq!(format!("{}", AccelerationMode::Auto), "auto");
        assert_eq!(format!("{}", AccelerationMode::Cpu), "cpu");
        assert_eq!(format!("{}", AccelerationMode::Gpu), "gpu");
        assert_eq!(format!("{}", ComputeBackend::Cpu), "cpu");
    }

    #[test]
    fn cpu_caps_show_no_gpu_support() {
        let caps = ComputeBackend::Cpu.caps();
        assert!(!caps.supports_gpu);
        assert_eq!(caps.name, "cpu");
    }
}
