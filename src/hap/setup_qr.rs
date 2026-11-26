use std::io;

use qrcode::{Color, EcLevel, QrCode};
use zeroize::Zeroizing;

pub(super) const CATEGORY: u8 = 2;
const IP_FLAG: u64 = 2;
const DIGITS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn base36<const N: usize>(mut value: u64) -> [u8; N] {
    let mut digits = [b'0'; N];
    for digit in digits.iter_mut().rev() {
        *digit = DIGITS[(value % 36) as usize];
        value /= 36;
    }
    digits
}

pub(super) fn setup_id(device: [u8; 6]) -> String {
    let suffix = u32::from_be_bytes([device[2], device[3], device[4], device[5]]);
    String::from_utf8(base36::<4>(u64::from(suffix)).to_vec()).expect("ASCII setup identifier")
}

fn payload(code: &str, setup_id: &str) -> Zeroizing<Vec<u8>> {
    let code = code
        .bytes()
        .filter(|&byte| byte != b'-')
        .fold(0_u64, |value, digit| value * 10 + u64::from(digit - b'0'));
    // Version and reserved bits are zero. Category, flags and PIN occupy the lower 39 bits.
    let bits = (u64::from(CATEGORY) << 31) | (IP_FLAG << 27) | code;
    let mut uri = Zeroizing::new(b"X-HM://".to_vec());
    let digits = Zeroizing::new(base36::<9>(bits));
    uri.extend_from_slice(digits.as_slice());
    uri.extend_from_slice(setup_id.as_bytes());
    uri
}

pub(super) fn png(code: &str, setup_id: &str) -> io::Result<Vec<u8>> {
    const BORDER: usize = 4;
    const SCALE: usize = 8;
    let qr = QrCode::with_error_correction_level(payload(code, setup_id).as_slice(), EcLevel::M)
        .map_err(io::Error::other)?;
    let width = (qr.width() + 2 * BORDER) * SCALE;
    let mut pixels = Zeroizing::new(vec![255; width * width]);
    for y in 0..qr.width() {
        for x in 0..qr.width() {
            if qr[(x, y)] == Color::Dark {
                let start = (y + BORDER) * SCALE * width + (x + BORDER) * SCALE;
                for row in 0..SCALE {
                    let offset = start + row * width;
                    pixels[offset..offset + SCALE].fill(0);
                }
            }
        }
    }
    let mut image = Vec::new();
    let mut encoder = png::Encoder::new(&mut image, width as u32, width as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&pixels)?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_independent_hap_setup_payload_vector() {
        assert_eq!(
            payload("518-08-582", "7OSX").as_slice(),
            b"X-HM://0024BRZUU7OSX"
        );
    }
}
