//! Запись PNG без внешних библиотек (несжатый deflate) и пара операций с картинками.
use std::io::Write;
pub struct Img { pub w: usize, pub h: usize, pub px: Vec<[u8; 4]> }
impl Img {
    pub fn new(w: usize, h: usize, c: [u8; 4]) -> Img { Img { w, h, px: vec![c; w * h] } }
    pub fn save(&self, path: &str) {
        if let Some(d) = std::path::Path::new(path).parent() { let _ = std::fs::create_dir_all(d); }
        let mut raw = Vec::with_capacity((self.w * 4 + 1) * self.h);
        for y in 0..self.h { raw.push(0); for x in 0..self.w { raw.extend_from_slice(&self.px[y * self.w + x]); } }
        let mut z = vec![0x78, 0x01];
        let mut i = 0; while i < raw.len() { let n = (raw.len() - i).min(65535); let last = i + n == raw.len();
            z.push(last as u8); z.extend_from_slice(&(n as u16).to_le_bytes()); z.extend_from_slice(&(!(n as u16)).to_le_bytes()); z.extend_from_slice(&raw[i..i + n]); i += n; }
        let (mut a, mut b) = (1u32, 0u32); for &c in &raw { a = (a + c as u32) % 65521; b = (b + a) % 65521; }
        z.extend_from_slice(&((b << 16) | a).to_be_bytes());
        let mut t = [0u32; 256]; for n in 0..256u32 { let mut c = n; for _ in 0..8 { c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 }; } t[n as usize] = c; }
        let crc = |d: &[u8]| { let mut c = 0xffffffffu32; for &x in d { c = t[((c ^ x as u32) & 255) as usize] ^ (c >> 8); } c ^ 0xffffffff };
        let mut f = std::fs::File::create(path).unwrap();
        f.write_all(&[137, 80, 78, 71, 13, 10, 26, 10]).unwrap();
        let mut ch = |ty: &[u8], d: &[u8]| { let mut b = ty.to_vec(); b.extend_from_slice(d); f.write_all(&(d.len() as u32).to_be_bytes()).unwrap(); f.write_all(&b).unwrap(); f.write_all(&crc(&b).to_be_bytes()).unwrap(); };
        let mut ih = vec![]; ih.extend_from_slice(&(self.w as u32).to_be_bytes()); ih.extend_from_slice(&(self.h as u32).to_be_bytes()); ih.extend_from_slice(&[8, 6, 0, 0, 0]);
        ch(b"IHDR", &ih); ch(b"IDAT", &z); ch(b"IEND", &[]);
    }
    pub fn blit(&mut self, s: &Img, ox: usize, oy: usize) {
        for y in 0..s.h { for x in 0..s.w { if ox + x < self.w && oy + y < self.h { self.px[(oy + y) * self.w + ox + x] = s.px[y * s.w + x]; } } }
    }
    pub fn upscale(&self, k: usize) -> Img { let mut o = Img::new(self.w * k, self.h * k, [0; 4]); for y in 0..o.h { for x in 0..o.w { o.px[y * o.w + x] = self.px[(y / k) * self.w + x / k]; } } o }
}
pub fn g8(x: f32) -> u8 { (x.max(0.0).min(1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8 }
pub fn l8(x: f32) -> u8 { (x.max(0.0).min(1.0) * 255.0 + 0.5) as u8 }
