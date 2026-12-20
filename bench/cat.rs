use std::io::{self, Read, Write};
fn main() {
    let (mut i, mut o) = (io::stdin().lock(), io::stdout().lock());
    let mut buf = [0u8; 4096];
    loop {
        let n = match i.read(&mut buf) { Ok(n) => n, Err(_) => std::process::exit(1) };
        if n == 0 { return; }
        if o.write_all(&buf[..n]).is_err() { std::process::exit(1); }
    }
}
