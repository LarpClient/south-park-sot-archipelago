//! Wygładzanie krawędzi: rysujemy w podwójnej rozdzielczości i pomniejszamy. Kolor "wycinany"
//! staje się przezroczystością, więc rogi i kółka są gładkie na tle gry.

use super::draw::{panel, View, KEY};

#[repr(C)]
struct BitmapInfo { size: u32, width: i32, height: i32, planes: u16, bits: u16, rest: [u32; 6] }
#[repr(C)]
struct Transform { m11: f32, m12: f32, m21: f32, m22: f32, dx: f32, dy: f32 }

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn CreateDIBSection(dc: isize, info: *const BitmapInfo, usage: u32, bits: *mut *mut u32, section: isize, offset: u32) -> isize;
    fn SelectObject(dc: isize, obj: isize) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn DeleteObject(o: isize) -> i32;
    fn SetGraphicsMode(dc: isize, mode: i32) -> i32;
    fn SetWorldTransform(dc: isize, t: *const Transform) -> i32;
    fn GdiFlush() -> i32;
}

/// Bitmapa 32-bitowa z góry na dół wraz z kontekstem, w którym można po niej rysować.
pub struct Surface {
    pub dc: isize,
    bitmap: isize,
    old: isize,
    bits: *mut u32,
    pub width: i32,
    pub height: i32,
}

impl Surface {
    pub unsafe fn new(width: i32, height: i32) -> Option<Surface> {
        let dc = CreateCompatibleDC(0);
        let info = BitmapInfo { size: 40, width, height: -height, planes: 1, bits: 32, rest: [0; 6] };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, 0, 0);
        if bitmap == 0 || bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        Some(Surface { dc, bitmap, old: SelectObject(dc, bitmap), bits, width, height })
    }

    pub fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// Cztery punkty na jeden. Punkty w kolorze KEY są przezroczyste; wynik ma kolor przemnożony
/// przez przezroczystość, tak jak chce tego Windows.
pub fn shrink(big: &[u32], width: usize, out: &mut [u32]) {
    let key = KEY & 0x00FF_FFFF; // magenta czyta się tak samo jako BGR i RGB
    for (index, pixel) in out.iter_mut().enumerate() {
        let (x, y) = (index % width, index / width);
        let top = y * 4 * width + x * 2;
        let (mut r, mut g, mut b, mut covered) = (0, 0, 0, 0);
        for sample in [big[top], big[top + 1], big[top + 2 * width], big[top + 2 * width + 1]] {
            if sample & 0x00FF_FFFF != key {
                r += sample >> 16 & 0xFF;
                g += sample >> 8 & 0xFF;
                b += sample & 0xFF;
                covered += 1;
            }
        }
        *pixel = (covered * 255 / 4) << 24 | (r / 4) << 16 | (g / 4) << 8 | b / 4;
    }
}

/// Gotowy, wygładzony obraz panelu o wymiarach width x height.
pub unsafe fn render(view: &View, width: i32, height: i32) -> Option<Surface> {
    let mut big = Surface::new(width * 2, height * 2)?;
    big.pixels().fill(KEY);
    SetGraphicsMode(big.dc, 2);
    SetWorldTransform(big.dc, &Transform { m11: 2.0, m12: 0.0, m21: 0.0, m22: 2.0, dx: 0.0, dy: 0.0 });
    panel(big.dc, view, width, true);
    GdiFlush();
    let mut out = Surface::new(width, height)?;
    shrink(big.pixels(), width as usize, out.pixels());
    Some(out)
}
