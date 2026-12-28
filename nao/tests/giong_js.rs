//! So từng bước với bản JS: cong-cu/vet-js.js ghi vết, bài này chạy lại cùng đầu vào.
use meo_nao::Nha;
#[test] fn giong_js() {
    let f = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vet.txt")).expect("chạy cong-cu/vet-js.js trước");
    let mut n = Nha::new(41); n.screens(&[[0., 0., 1920., 1080., 0., 30., 1920., 1010.], [1920., 0., 1280., 1024., 1920., 0., 1280., 984.]]); n.setup(97., 150., [true, true]);
    let mut k = 0;
    for l in f.lines() {
        let (a, b) = l.split_once('|').unwrap(); let v: Vec<f64> = a.split(',').map(|s| s.parse().unwrap()).collect();
        if v[4] >= 0. { n.press(v[4] as usize, v[1], v[2]) }
        let r = n.step(v[0], v[1], v[2], v[3] == 1.);
        let s = r.meo.iter().map(|m| format!("{},{},{},{},{}", m.hinh, m.lat as u8, m.x, m.y, m.bam as u8)).collect::<Vec<_>>().join(";") + ";" + &(r.ngu as u8).to_string();
        assert_eq!(s, b, "lệch ở bước {k}"); k += 1;
    }
    println!("{k} buoc giong het");
}
