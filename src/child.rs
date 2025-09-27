use libc::{pid_t, PTRACE_TRACEME, SIGSTOP};
use std::{ffi::CString, ptr};


pub fn spawn_traced(target: &str, args: &[&str]) -> pid_t {
    unsafe { 
        let pid = libc::fork(); 
        if pid == 0 { 
            libc::ptrace(PTRACE_TRACEME, pid, ptr::null_mut::<u8>(), ptr::null_mut::<u8>());
            libc::raise(SIGSTOP);
            let progs = CString::new(target).unwrap();
            let args :Vec<CString>= std::iter::once(target).chain(args.iter().cloned())
                .map(|s| CString::new(s).unwrap()).collect();
            let args_v : Vec<*const i8> = args.iter().map(|arg| arg.as_ptr() as *const i8).collect();
            libc::execv(progs.as_ptr(), args_v.as_ptr());
            libc::exit(1);
        }
        pid as pid_t 
    }
}