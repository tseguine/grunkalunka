// Generate immutable power tables for both directions of binary64 conversion.
// The table is immutable WasmGC data. The generated code needs no linear memory.
use num_bigint::BigUint;
use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    decimal_powers();
    let mut wat = String::from("(type $ryu_table (array i64))\n");
    for (name, inverse, count) in [("pow5", false, 326), ("inv5", true, 291)] {
        writeln!(
            wat,
            "(global ${name} (ref $ryu_table) (array.new_fixed $ryu_table {}",
            2 * count
        )
        .unwrap();
        let mut power = BigUint::from(1u32);
        for _ in 0..count {
            let bits = power.bits() as usize;
            let normalized = if inverse {
                (BigUint::from(1u32) << (bits + 124)) / &power + 1u32
            } else if bits <= 125 {
                &power << (125 - bits)
            } else {
                &power >> (bits - 125)
            };
            let limbs = normalized.to_u64_digits();
            writeln!(wat, "  (i64.const {}) (i64.const {})", limbs[0], limbs[1]).unwrap();
            power *= 5u32;
        }
        wat.push_str("))\n");
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ryu-tables.wat"),
        wat,
    )
    .unwrap();
}

// For each decimal power q, store floor(10^q * 2^(62 - floor(log2(10^q)))).
// The guest keeps 19 significant digits. Outside this exponent interval
// even the largest coefficient underflows or the smallest overflows.
fn decimal_powers() {
    let mut wat = String::from("(type $decimal_table (array i64))\n");
    let range = -342_i32..=308;
    writeln!(
        wat,
        "(global $decimal_powers (ref $decimal_table) (array.new_fixed $decimal_table {}",
        range.clone().count()
    )
    .unwrap();
    for q in range {
        let power = BigUint::from(10u32).pow(q.unsigned_abs());
        let bits = power.bits() as i32;
        let exponent = if q < 0 { -bits } else { bits - 1 };
        // Prove the guest's fixed-point exponent formula over its whole domain.
        assert_eq!(exponent, (q * 1741647) >> 19);
        let value = if q < 0 {
            (BigUint::from(1u32) << (62 - exponent) as usize) / power
        } else if exponent <= 62 {
            power << (62 - exponent) as usize
        } else {
            power >> (exponent - 62) as usize
        };
        assert_eq!(value.bits(), 63);
        writeln!(wat, "  (i64.const {value})").unwrap();
    }
    wat.push_str("))\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("decimal-powers.wat"),
        wat,
    )
    .unwrap();
}
