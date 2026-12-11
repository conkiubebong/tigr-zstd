// Reference frames from libzstd (through the `zstd` crate) for tigr-zstd.
//
//   zstdref ref CORPUS OUT    compress every corpus file at several levels into OUT/NAME.Lx.zst
//                             (Lx.c = with content checksum); the corpus comes from tigr-deflate/tests/reference/go/zref
use std::fs;
use std::io::Write;
use std::path::Path;

fn bench(path: &str, rounds: usize) {
    use std::io::Read;
    use std::time::Instant;
    let z = fs::read(path).unwrap();
    let t = Instant::now();
    let mut n = 0;
    for _ in 0..rounds {
        n = zstd::stream::decode_all(&z[..]).unwrap().len();
    }
    let a = t.elapsed().as_secs_f64();
    let t = Instant::now();
    for _ in 0..rounds {
        let mut d = ruzstd::decoding::StreamingDecoder::new(&z[..]).unwrap();
        let mut out = Vec::new();
        d.read_to_end(&mut out).unwrap();
    }
    let b = t.elapsed().as_secs_f64();
    let mb = (n * rounds) as f64 / 1e6;
    println!("rust libzstd decompress_MBps={:.1} ruzstd decompress_MBps={:.1} in={} out={}", mb / a, mb / b, z.len(), n);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "bench" {
        bench(&a[2], a[3].parse().unwrap());
        return;
    }
    let corpus = Path::new(&a[2]);
    let out = Path::new(&a[3]);
    fs::create_dir_all(out).unwrap();
    let names = fs::read_to_string(corpus.join("manifest.txt")).unwrap();
    for n in names.split_whitespace() {
        let data = fs::read(corpus.join(format!("{n}.bin"))).unwrap();
        for level in [-5i32, 1, 3, 9, 19, 22] {
            for checksum in [false, true] {
                let mut enc = zstd::stream::Encoder::new(Vec::new(), level).unwrap();
                enc.include_checksum(checksum).unwrap();
                enc.set_pledged_src_size(Some(data.len() as u64)).unwrap();
                enc.include_contentsize(true).unwrap();
                if level == 22 {
                    enc.window_log(20).unwrap();
                }
                enc.write_all(&data).unwrap();
                let z = enc.finish().unwrap();
                let suffix = if checksum { "c" } else { "" };
                fs::write(out.join(format!("{n}.L{level}{suffix}.zst")), z).unwrap();
            }
        }
        // no declared size, multi segment frame
        let mut enc = zstd::stream::Encoder::new(Vec::new(), 3).unwrap();
        enc.include_contentsize(false).unwrap();
        enc.write_all(&data).unwrap();
        fs::write(out.join(format!("{n}.Lstream.zst")), enc.finish().unwrap()).unwrap();
    }
}
