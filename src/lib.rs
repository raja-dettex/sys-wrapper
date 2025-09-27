//src/lib.rs
// raw syscall helpers are a wrapper around libc syscall to read child memory 
// target x86_64 linux distros

pub mod tracer;
pub mod syscall;
pub mod child;

use libc::{c_long, pid_t};
use std::{ffi::CString, os::raw::c_void, ptr, result};
pub unsafe  fn raw_syscall(num: c_long, args: &[c_long]) -> c_long {
    let mut a = [0i64; 6];
    for (i, &v) in args.iter().enumerate() {
        a[i] = v as i64;
    }
    unsafe { libc::syscall(num, a[0], a[1], a[2], a[3], a[4], a[5]) as c_long}
}


pub unsafe fn open_raw(path: &str, flags: i32, mode: u32) -> i64 { 
    let c = CString::new(path).unwrap();
    raw_syscall(libc::SYS_open as c_long, &[c.as_ptr() as c_long, flags as c_long, mode as c_long]) as i64
}

pub unsafe fn read_raw(fd: i32, buf: *mut c_void, count: usize) -> i64 { 
    raw_syscall(libc::SYS_read as c_long, &[fd as c_long, buf as c_long, count as c_long]) as i64 
}

pub unsafe fn write_raw(fd: i32, buf: *const c_void, count: usize) -> i64 { 
    raw_syscall(libc::SYS_write as c_long, &[fd as c_long, buf as c_long, count as c_long]) as i64
}

pub unsafe fn close_raw(fd: i32) -> i64 { 
    raw_syscall(libc::SYS_close, &[fd as c_long]) as i64
}


// read a nul terminated string from another process memory using ptrace_peekdata
// returns vec<u8> not yet validated 
pub unsafe  fn read_from(pid: pid_t, addr: *mut c_void) -> Result<Vec<u8>, String> { 
    use libc::{PTRACE_PEEKDATA}; 
    let mut count  = 0usize;
    let mut out = Vec::new();
    let mut cur = addr as usize;
    let word_size = std::mem::size_of::<usize>();
    loop { 
        let data = unsafe { libc::ptrace(PTRACE_PEEKDATA, pid , cur as *mut c_void, ptr::null_mut::<u8>()) };
        if data == -1 { 

        } 
        let bytes = data.to_ne_bytes();
        for &b in &bytes[..word_size] { 
            if b == 0 { 
                return Ok(out);
            }
            out.push(b);
        }
        cur += word_size;
        if out.len() > 16 * 1024 { 
            return Err("String to loing".into());
        }
    }
}
 
