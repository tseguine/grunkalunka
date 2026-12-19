// Generate immutable power tables for both directions of binary64 conversion.
// WasmGC arrays keep the guest independent of linear memory.
use num_bigint::BigUint;
use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Keep formatting-only modules small. A module that also parses
    // numbers needs a wider inverse exponent range, but only one table pair.
    write_tables("ryu-tables.wat", 291);
    write_tables("decimal-tables.wat", 343);
}

fn write_tables(file: &str, inverse_count: i32) {
    let mut wat = String::from("(type $ryu_table (array i64))\n");
    for (name, inverse, count) in [("pow5", false, 326), ("inv5", true, inverse_count)] {
        writeln!(
            wat,
            "(global ${name} (ref $ryu_table) (array.new_fixed $ryu_table {}",
            2 * count
        )
        .unwrap();
        let mut power = BigUint::from(1u32);
        for index in 0..count {
            let bits = power.bits() as usize;
            // The parser retains 19 significant digits. Its decimal exponents
            // span -342 through 308. Check the guest's fixed-point formula for
            // floor(log2(10^q)) using the exact bit length of 5^|q|.
            if index != 0 {
                let (q, log5) = if inverse {
                    (-index, -(bits as i32))
                } else {
                    (index, bits as i32 - 1)
                };
                assert_eq!(q + log5, (q * 1741647) >> 19);
            }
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
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(file),
        wat,
    )
    .unwrap();
}
