;; WebAssembly adaptation of Ryū d2d (Ulf Adams, copyright 2018), as used by
;; ryu-js 1.0.3. Licensed under Apache-2.0, see ryu-LICENSE-APACHE.
;; Upper half of a 64-by-64 unsigned product, using four 32-bit limbs.
(func $ryu_mul_high (param $a i64) (param $b i64) (result i64)
  (local $al i64) (local $bl i64) (local $ah i64) (local $bh i64)
  (local $t i64) (local $middle i64)
  (local.set $al (i64.and (local.get $a) (i64.const 0xffffffff)))
  (local.set $bl (i64.and (local.get $b) (i64.const 0xffffffff)))
  (local.set $ah (i64.shr_u (local.get $a) (i64.const 32)))
  (local.set $bh (i64.shr_u (local.get $b) (i64.const 32)))
  (local.set $t (i64.add (i64.mul (local.get $ah) (local.get $bl))
    (i64.shr_u (i64.mul (local.get $al) (local.get $bl)) (i64.const 32))))
  (local.set $middle (i64.add (i64.and (local.get $t) (i64.const 0xffffffff))
    (i64.mul (local.get $al) (local.get $bh))))
  (i64.add (i64.mul (local.get $ah) (local.get $bh))
    (i64.add (i64.shr_u (local.get $t) (i64.const 32))
             (i64.shr_u (local.get $middle) (i64.const 32)))))

;; Upper two limbs of m * (hi:lo), shared by formatting and parsing.
(func $ryu_product (param $m i64) (param $lo i64) (param $hi i64) (result i64 i64)
  (local $add i64) (local $middle i64) (local $top i64)
  (local.set $add (call $ryu_mul_high (local.get $m) (local.get $lo)))
  (local.set $middle (i64.add (i64.mul (local.get $m) (local.get $hi)) (local.get $add)))
  (local.set $top (i64.add (call $ryu_mul_high (local.get $m) (local.get $hi))
    (i64.extend_i32_u (i64.lt_u (local.get $middle) (local.get $add)))))
  local.get $top local.get $middle)
