use std::os::raw::c_void;

use sys_wrapper::{open_raw, read_raw, write_raw, close_raw};

fn main() { 
    unsafe { 
        let path = "./sys-wrap.txt";
        let fd = open_raw(path, libc::O_CREAT | libc::O_WRONLY | libc::O_TRUNC, 0o644);
        if fd < 0 { 
            let failed = b"open failed\n";
            write_raw(2, failed.as_ptr() as *const c_void, failed.len());
        }

        let hello_greet = b"hello this is new path\n";
        write_raw(fd as i32, hello_greet.as_ptr() as *const c_void, hello_greet.len());
        let _ = close_raw(fd as i32);


        // open and read again
        let fd2 = open_raw(path, libc::O_RDONLY, 0);
        if fd2 < 0 {
            let _ = write_raw(2, b"open2 failed\n".as_ptr() as *const c_void, 13);
        }

        let mut local = [0u8; 128];
        let n = read_raw(fd2 as i32, local.as_mut_ptr() as *mut c_void, 128);
        if n > 0 {
            let _ = write_raw(1, local.as_ptr() as *const c_void, n as usize);
        }
        let _ = close_raw(fd2 as i32);
    }
}