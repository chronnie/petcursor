// Nhúng toàn bộ hình vào file chạy, theo đúng thứ tự của não mèo
use std::{env, fmt::Write, fs, path::Path};
fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../core").canonicalize().unwrap();
    let n: usize = meo_nao::meo::SPRITES.iter().map(|s| s.1).sum(); let mut s = format!("pub static HINH: [[&[u8]; {n}]; 2] = [");
    for d in ["cam", "tam-the"] {
        s.push('[');
        for i in 0..n { let (t, k) = meo_nao::ten(i); write!(s, "include_bytes!({:?}),", root.join(d).join(format!("{t}-{k}.png"))).unwrap() }
        s.push_str("],");
        println!("cargo:rerun-if-changed={}", root.join(d).display());
    }
    s.push_str("];");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("hinh.rs"), s).unwrap();
    if env::var("CARGO_CFG_WINDOWS").is_ok() { if let Ok(r) = env::var("MEO_RES") { println!("cargo:rustc-link-arg-bins={r}") } }
    println!("cargo:rerun-if-env-changed=MEO_RES");
}
