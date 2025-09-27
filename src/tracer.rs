use std::{mem::zeroed, os::raw::c_void, ptr};

use libc::{pid_t, user_regs_struct, PTRACE_GETREGS, PTRACE_SYSCALL};

pub struct Tracer { 
    pid: pid_t
}


impl Tracer { 
    pub fn new(pid: pid_t) -> Self { 
        Self { pid}
    }

    pub fn continue_syscall(&self) -> std::io::Result<()> { 
        let res = unsafe { libc::ptrace(PTRACE_SYSCALL, self.pid, ptr::null_mut::<u8>(), ptr::null_mut::<u8>()) };
        if res == -1 { 
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn get_regs(&self) -> std::io::Result<user_regs_struct> { 
        let mut regs: user_regs_struct = unsafe { zeroed() };
        let res = unsafe { libc::ptrace(PTRACE_GETREGS, self.pid, ptr::null_mut::<c_void>(), &mut regs as *mut _ as *mut c_void) };
        if res == -1 { 
            return Err(std::io::Error::last_os_error());
        }
        Ok(regs)
    }
    pub fn set_options(&self) -> std::io::Result<()> {
        let opts = libc::PTRACE_O_TRACEFORK
            | libc::PTRACE_O_TRACECLONE
            | libc::PTRACE_O_TRACEEXEC;

        let res = unsafe { libc::ptrace(libc::PTRACE_SETOPTIONS, self.pid, ptr::null_mut::<u8>(), opts) };
        if res == -1 {
            println!("here");
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}