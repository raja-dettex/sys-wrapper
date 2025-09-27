use libc::user_regs_struct;

pub fn syscall_name(n: u64) -> &'static str {
    match n as i64 {
        libc::SYS_read => "read",
        libc::SYS_write => "write",
        libc::SYS_open => "open",
        libc::SYS_close => "close",
        libc::SYS_execve => "execve",
        libc::SYS_fork => "fork",
        libc::SYS_clone => "clone",
        libc::SYS_mmap => "mmap",
        libc::SYS_openat => "openat",
        _ => "unknown",
    }
}

pub fn format_syscall_entry(regs: &user_regs_struct) -> String {
    format!(
        "{}({:#x}, {:#x}, {:#x}, {:#x}, {:#x}, {:#x})",
        syscall_name(regs.orig_rax as u64),
        regs.rdi,
        regs.rsi,
        regs.rdx,
        regs.r10,
        regs.r8,
        regs.r9
    )
}

pub fn format_syscall_exit(regs: &user_regs_struct) -> String {
    format!(
        "{} = {:#x}",
        syscall_name(regs.orig_rax as u64),
        regs.rax
    )
}
