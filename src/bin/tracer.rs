

use std::os::raw::c_void;

use sys_wrapper::{child::spawn_traced, read_from, syscall::*, tracer::Tracer};

fn main() -> std::io::Result<()> {
    let target = "/bin/ls"; // or "./target/debug/target"
    let args: [&str; 0] = [];

    let pid = spawn_traced(target, &args);
    let tracer = Tracer::new(pid);

    

    let mut status = 0;
    unsafe { libc::waitpid(pid, &mut status, 0); }
    tracer.set_options()?;

    loop {
        tracer.continue_syscall()?;
        unsafe { libc::waitpid(pid, &mut status, 0); }
        if libc::WIFEXITED(status) { break; }

        if libc::WIFSTOPPED(status) {
            if let Ok(regs) = tracer.get_regs() {
                println!("entry: {}", format_syscall_entry(&regs));
                if regs.orig_rax == libc::SYS_openat as u64 { 
                    let addr = regs.rsi as *mut c_void;
                    unsafe { 
                        match read_from(pid, addr) { 
                            Ok(bytes) => { 
                                if let Ok(str) = String::from_utf8(bytes)  { 
                                    println!("open filename: {str:?}")
                                }
                            },
                            Err(_) => {}
                        }
                    }
                }
            }
        }

        tracer.continue_syscall()?;
        unsafe { libc::waitpid(pid, &mut status, 0); }
        if libc::WIFEXITED(status) { break; }

        if libc::WIFSTOPPED(status) {
            if let Ok(regs) = tracer.get_regs() {
                println!("exit: {}", format_syscall_exit(&regs));
            }
        }
    }

    Ok(())
}