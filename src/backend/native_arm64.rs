pub const DEVICE: &str = "/dev/rosemary";

#[cfg(target_arch = "aarch64")]
mod rosemary_module {
    use nix::sched::{CpuSet, sched_getaffinity, sched_getcpu, sched_setaffinity};
    use nix::unistd::Pid;
    use std::fs::File;
    use std::os::fd::{AsRawFd, RawFd};

    const SUPPORTED_VERSION: u32 = 1;
    const KERNEL_USES_KPTI: u64 = 1;
    const SENTINEL: u64 = 0x0051_5541_4452_4100;

    nix::ioctl_read!(module_version, 0xD7, 0, u32);
    nix::ioctl_read!(module_info, 0xD7, 1, u64);
    nix::ioctl_write_ptr!(set_thread_register, 0xD7, 2, u64);

    pub fn keeps_the_darwin_thread_register() -> bool {
        let Ok(device) = File::open(super::DEVICE) else {
            return false;
        };
        let fd = device.as_raw_fd();
        let mut version = 0;
        let mut info = 0;
        // SAFETY: each request writes one value of the pointed-to type.
        let answered = unsafe {
            module_version(fd, &mut version).is_ok() && module_info(fd, &mut info).is_ok()
        };
        if !answered || version != SUPPORTED_VERSION || info & KERNEL_USES_KPTI != 0 {
            return false;
        }
        let kept = keeps(fd, SENTINEL);
        // SAFETY: the module reads one u64 through the pointer.
        let _ = unsafe { set_thread_register(fd, &0) };
        kept
    }

    fn keeps(fd: RawFd, value: u64) -> bool {
        // SAFETY: the module reads one u64 through the pointer.
        if unsafe { set_thread_register(fd, &value) }.is_err() || read() != value {
            return false;
        }
        nix::unistd::getppid();
        if read() != value {
            return false;
        }
        std::thread::yield_now();
        if read() != value {
            return false;
        }
        !moved_to_another_cpu_and_back() || read() == value
    }

    fn moved_to_another_cpu_and_back() -> bool {
        let this_thread = Pid::from_raw(0);
        let (Ok(allowed), Ok(current)) = (sched_getaffinity(this_thread), sched_getcpu()) else {
            return false;
        };
        let another = (0..CpuSet::count())
            .find(|&cpu| cpu != current && allowed.is_set(cpu).unwrap_or(false));
        let Some(another) = another else {
            return false;
        };
        let mut only_another = CpuSet::new();
        let moved = only_another.set(another).is_ok()
            && sched_setaffinity(this_thread, &only_another).is_ok();
        let _ = sched_setaffinity(this_thread, &allowed);
        moved
    }

    fn read() -> u64 {
        let value: u64;
        // SAFETY: userspace may always read TPIDRRO_EL0.
        unsafe {
            std::arch::asm!("mrs {}, tpidrro_el0", out(reg) value, options(nomem, nostack, preserves_flags))
        };
        value
    }
}

#[cfg(target_arch = "aarch64")]
pub fn roblox_arm64_runs_natively() -> bool {
    rosemary_module::keeps_the_darwin_thread_register()
}

#[cfg(not(target_arch = "aarch64"))]
pub fn roblox_arm64_runs_natively() -> bool {
    false
}
