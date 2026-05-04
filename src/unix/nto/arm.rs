use crate::prelude::*;

pub type wchar_t = u32;
// Note: In QNX 7.0, time_t is 64-bit even on 32-bit ARM to avoid Y2038 issues
pub type time_t = i64;

s! {
    pub struct arm_fpu_registers {
        // ARMv7 usually provides 32 double-precision registers (d0-d31)
        pub reg: [u64; 32],
        pub fpscr: u32,
        pub fpexc: u32,
    }

    pub struct arm_cpu_registers {
        // ARMv7 has 16 core registers (r0-r15), but QNX usually
        // defines the struct with padding or extra slots for status.
        pub gpr: [u32; 16],
        pub cpsr: u32,
    }

    pub struct mcontext_t {
        pub cpu: crate::arm_cpu_registers,
        pub fpu: crate::arm_fpu_registers,
    }

    pub struct stack_t {
        pub ss_sp: *mut c_void,
        pub ss_size: size_t,
        pub ss_flags: c_int,
    }

    pub struct sigcontext {
        pub cpu: crate::arm_cpu_registers,
        pub fpu: crate::arm_fpu_registers,
    }
}
