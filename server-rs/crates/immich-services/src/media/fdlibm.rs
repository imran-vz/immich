const C1: f64 = f64::from_bits(0x3fa5_5555_5555_554c);
const C2: f64 = f64::from_bits(0xbf56_c16c_16c1_5177);
const C3: f64 = f64::from_bits(0x3efa_01a0_19cb_1590);
const C4: f64 = f64::from_bits(0xbe92_7e4f_809c_52ad);
const C5: f64 = f64::from_bits(0x3e21_ee9e_bdb4_b1c4);
const C6: f64 = f64::from_bits(0xbda8_fae9_be88_38d4);

const S1: f64 = f64::from_bits(0xbfc5_5555_5555_5549);
const S2: f64 = f64::from_bits(0x3f81_1111_1110_f8a6);
const S3: f64 = f64::from_bits(0xbf2a_01a0_19c1_61d5);
const S4: f64 = f64::from_bits(0x3ec7_1de3_57b1_fe7d);
const S5: f64 = f64::from_bits(0xbe5a_e5e6_8a2b_9ceb);
const S6: f64 = f64::from_bits(0x3de5_d93a_5acf_d57c);

const INV_PIO2: f64 = f64::from_bits(0x3fe4_5f30_6dc9_c883);
const PIO2_1: f64 = f64::from_bits(0x3ff9_21fb_5440_0000);
const PIO2_1T: f64 = f64::from_bits(0x3dd0_b461_1a62_6331);
const PIO2_2: f64 = f64::from_bits(0x3dd0_b461_1a60_0000);
const PIO2_2T: f64 = f64::from_bits(0x3ba3_198a_2e03_7073);
const PIO2_3: f64 = f64::from_bits(0x3ba3_198a_2e00_0000);
const PIO2_3T: f64 = f64::from_bits(0x397b_839a_2520_49c1);

const NPIO2_HW: [u32; 32] = [
    0x3FF9_21FB,
    0x4009_21FB,
    0x4012_D97C,
    0x4019_21FB,
    0x401F_6A7A,
    0x4022_D97C,
    0x4025_FDBB,
    0x4029_21FB,
    0x402C_463A,
    0x402F_6A7A,
    0x4031_475C,
    0x4032_D97C,
    0x4034_6B9C,
    0x4035_FDBB,
    0x4037_8FDB,
    0x4039_21FB,
    0x403A_B41B,
    0x403C_463A,
    0x403D_D85A,
    0x403F_6A7A,
    0x4040_7E4C,
    0x4041_475C,
    0x4042_106C,
    0x4042_D97C,
    0x4043_A28C,
    0x4044_6B9C,
    0x4045_34AC,
    0x4045_FDBB,
    0x4046_C6CB,
    0x4047_8FDB,
    0x4048_58EB,
    0x4049_21FB,
];

#[cfg(target_arch = "aarch64")]
fn madd(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}

#[cfg(not(target_arch = "aarch64"))]
fn madd(a: f64, b: f64, c: f64) -> f64 {
    a * b + c
}

fn high_word(x: f64) -> u32 {
    ((x.to_bits() >> 32) & 0x7fff_ffff) as u32
}

fn from_high_word(high: u32) -> f64 {
    f64::from_bits(u64::from(high) << 32)
}

fn exponent(x: f64) -> i32 {
    ((x.to_bits() >> 52) & 0x7ff) as i32
}

fn kernel_cos(x: f64, y: f64) -> f64 {
    let ix = high_word(x);
    if ix < 0x3e40_0000 {
        return 1.0;
    }
    let z = x * x;
    let r = z * madd(
        z,
        madd(z, madd(z, madd(z, madd(z, C6, C5), C4), C3), C2),
        C1,
    );
    let tail = madd(z, r, -(x * y));
    if ix < 0x3FD3_3333 {
        return 1.0 - madd(0.5, z, -tail);
    }
    let qx = if ix > 0x3fe9_0000 {
        0.28125
    } else {
        from_high_word(ix - 0x0020_0000)
    };
    let hz = madd(0.5, z, -qx);
    let a = 1.0 - qx;
    a - (hz - tail)
}

fn kernel_sin(x: f64, y: f64) -> f64 {
    if high_word(x) < 0x3e40_0000 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = madd(z, madd(z, madd(z, madd(z, S6, S5), S4), S3), S2);
    x - madd(-v, S1, madd(z, madd(0.5, y, -(v * r)), -y))
}

fn rem_pio2(t: f64, ix: u32) -> (u32, f64, f64) {
    if ix < 0x4002_d97c {
        let z = t - PIO2_1;
        if ix != 0x3ff9_21fb {
            let y0 = z - PIO2_1T;
            return (1, y0, (z - y0) - PIO2_1T);
        }
        let z = z - PIO2_2;
        let y0 = z - PIO2_2T;
        return (1, y0, (z - y0) - PIO2_2T);
    }
    let n = madd(t, INV_PIO2, 0.5) as u32;
    let f = f64::from(n);
    let mut r = madd(-f, PIO2_1, t);
    let mut w = f * PIO2_1T;
    let mut y0 = r - w;
    let index = (n as usize).wrapping_sub(1);
    if n >= 32 || NPIO2_HW.get(index) == Some(&ix) {
        let j = (ix >> 20) as i32;
        if j - exponent(y0) > 16 {
            let previous = r;
            w = f * PIO2_2;
            r = previous - w;
            w = madd(f, PIO2_2T, -((previous - r) - w));
            y0 = r - w;
            if j - exponent(y0) > 49 {
                let previous = r;
                w = f * PIO2_3;
                r = previous - w;
                w = madd(f, PIO2_3T, -((previous - r) - w));
                y0 = r - w;
            }
        }
    }
    (n, y0, (r - y0) - w)
}

pub fn cos(x: f64) -> f64 {
    let t = x.abs();
    let ix = high_word(t);
    if ix <= 0x3fe9_21fb {
        return kernel_cos(t, 0.0);
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    if ix > 0x4139_21fb {
        return x.cos();
    }
    let (n, y0, y1) = rem_pio2(t, ix);
    match n & 3 {
        0 => kernel_cos(y0, y1),
        1 => -kernel_sin(y0, y1),
        2 => -kernel_cos(y0, y1),
        _ => kernel_sin(y0, y1),
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::cos;

    fn angle(w: u32, c: u32, x: u32) -> f64 {
        PI / f64::from(w) * f64::from(c) * (f64::from(x) + 0.5)
    }

    #[test]
    fn matches_std_closely() {
        for w in 1..=100 {
            for c in 0..8 {
                for x in 0..w {
                    let value = angle(w, c, x);
                    assert!((cos(value) - value.cos()).abs() < 1e-15, "{w} {c} {x}");
                }
            }
        }
        assert_eq!(cos(0.0), 1.0);
        assert!(cos(f64::NAN).is_nan());
        assert!(cos(f64::INFINITY).is_nan());
        assert_eq!(cos(-2.5), cos(2.5));
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn matches_v8_on_arm64() {
        let cases = [
            ((100, 1, 77), 0xbfe8_553e_e43d_ef13u64),
            ((100, 4, 81), 0xbfe5_e7cf_5511_2011),
            ((100, 5, 15), 0xbfe8_553e_e43d_ef13),
            ((75, 3, 31), 0xbfe5_e7cf_5511_2019),
            ((75, 3, 60), 0x3fcf_d511_fa1c_07cb),
            ((100, 1, 11), 0x3fed_ef28_51f4_e2e2),
            ((100, 1, 17), 0x3feb_48d4_06a5_0541),
            ((100, 1, 56), 0xbfc9_f4ef_20cc_dda7),
        ];
        for ((w, c, x), bits) in cases {
            assert_eq!(cos(angle(w, c, x)).to_bits(), bits, "{w} {c} {x}");
        }
    }
}
