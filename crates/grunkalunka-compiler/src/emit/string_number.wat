;; StringNumericLiteral on the existing packed UTF-16 representation.
;; A decimal very close to a rounding boundary needs an exact comparison
;; against an odd integer times 2^power. Expand just that midpoint in base
;; 10^9. At most 54 binary bits times 5^1075 need 768 digits (86 limbs).
(type $decimal_limbs (array (mut i32)))
(func $decimal_round_up (param $text (ref $gc_key)) (param $pos i32) (param $end i32)
  (param $point i32) (param $odd i64) (param $power i32) (param $tie i32) (result i32)
  (local $limbs (ref $decimal_limbs)) (local $top i32) (local $i i32)
  (local $factor i64) (local $carry i64) (local $product i64)
  (local $places i32) (local $block i32) (local $divisor i32)
  (local $digit i32) (local $expected i32)
  i32.const 86 array.new_default $decimal_limbs local.set $limbs
  local.get $limbs i32.const 0 local.get $odd i64.const 1000000000 i64.rem_u i32.wrap_i64
  array.set $decimal_limbs
  local.get $odd i64.const 1000000000 i64.div_u local.tee $carry i64.const 0 i64.ne
  if
    local.get $limbs i32.const 1 local.get $carry i32.wrap_i64 array.set $decimal_limbs
    i32.const 1 local.set $top
  end
  ;; For negative powers 2^-k = 5^k * 10^-k. Keep the decimal shift
  ;; separate and multiply by chunks smaller than the limb base.
  local.get $power i32.const 0 i32.lt_s
  if local.get $power local.set $places end
  block $scaled
    loop $scale
      local.get $power i32.eqz br_if $scaled
      local.get $power i32.const 0 i32.gt_s
      if
        local.get $power i32.const 29 local.get $power i32.const 29 i32.lt_s select local.set $i
        i64.const 1 local.get $i i64.extend_i32_u i64.shl local.set $factor
        local.get $power local.get $i i32.sub local.set $power
      else
        local.get $power i32.const -12 i32.le_s
        if
          i64.const 244140625 local.set $factor
          local.get $power i32.const 12 i32.add local.set $power
        else
          i64.const 1 local.set $factor
          loop $fives
            local.get $factor i64.const 5 i64.mul local.set $factor
            local.get $power i32.const 1 i32.add local.tee $power br_if $fives
          end
        end
      end
      i64.const 0 local.set $carry
      i32.const 0 local.set $i
      loop $multiply
        local.get $limbs local.get $i array.get $decimal_limbs i64.extend_i32_u
        local.get $factor i64.mul local.get $carry i64.add local.set $product
        local.get $limbs local.get $i
        local.get $product i64.const 1000000000 i64.rem_u i32.wrap_i64 array.set $decimal_limbs
        local.get $product i64.const 1000000000 i64.div_u local.set $carry
        local.get $i i32.const 1 i32.add local.tee $i local.get $top i32.le_u br_if $multiply
      end
      local.get $carry i64.const 0 i64.ne
      if
        local.get $limbs local.get $i local.tee $top local.get $carry i32.wrap_i64 array.set $decimal_limbs
      end
      br $scale
    end
  end
  local.get $limbs local.get $top array.get $decimal_limbs local.set $block
  local.get $places local.get $top i32.const 9 i32.mul i32.add i32.const 1 i32.add local.set $places
  i32.const 1 local.set $divisor
  block $width_done
    loop $width
      local.get $block local.get $divisor i32.const 10 i32.mul i32.lt_u br_if $width_done
      local.get $divisor i32.const 10 i32.mul local.set $divisor
      local.get $places i32.const 1 i32.add local.set $places
      br $width
    end
  end
  local.get $point local.get $places i32.ne
  if local.get $point local.get $places i32.gt_s return end

  ;; Equal magnitudes. Compare all significant digits, padding with zeros.
  loop $compare
    i32.const 0 local.set $digit
    local.get $pos local.get $end i32.lt_u
    if
      local.get $text local.get $pos array.get_u $gc_key local.set $digit
      local.get $pos i32.const 1 i32.add local.set $pos
      local.get $digit i32.const 46 i32.eq br_if $compare
      local.get $digit i32.const 48 i32.sub local.set $digit
    end
    local.get $block local.get $divisor i32.div_u local.tee $expected local.get $digit i32.ne
    if local.get $digit local.get $expected i32.gt_u return end
    local.get $block local.get $divisor i32.rem_u local.set $block
    local.get $divisor i32.const 10 i32.div_u local.tee $divisor br_if $compare
    local.get $top
    if
      local.get $limbs local.get $top i32.const 1 i32.sub local.tee $top
      array.get $decimal_limbs local.set $block
      i32.const 100000000 local.set $divisor
      br $compare
    end
    local.get $pos local.get $end i32.lt_u
    if i32.const 1 local.set $divisor br $compare end
  end
  local.get $tie)

;; n contains the leading (at most 19) significant digits. Compute a lower
;; bound h * 2^p by multiplying its normalized bits by a scaled power of ten.
(func $decimal_value (param $text (ref $gc_key)) (param $first i32) (param $end i32)
  (param $n i64) (param $digits i32) (param $q i32) (param $tail i32) (result f64)
  (local $table (ref $ryu_table)) (local $index i32) (local $lo i64) (local $hi i64)
  (local $middle i64)
  (local $lz i32) (local $h i64) (local $p i32) (local $e i32)
  (local $spacing i32) (local $shift i64) (local $twice i64)
  (local $bits i64) (local $odd i64) (local $distance i64)
  local.get $q i32.eqz local.get $tail i32.eqz i32.and
  if local.get $n f64.convert_i64_u return end
  ;; The formatter already stores normalized 125-bit powers of five.
  ;; For q < 0 undo its upward rounding so both tables give a lower bound.
  local.get $q i32.const 0 i32.lt_s
  if (result (ref $ryu_table) i32)
    global.get $inv5 i32.const 0 local.get $q i32.sub
  else
    global.get $pow5 local.get $q
  end
  local.set $index local.set $table
  local.get $table local.get $index i32.const 2 i32.mul local.tee $index array.get $ryu_table local.set $lo
  local.get $table local.get $index i32.const 1 i32.add array.get $ryu_table local.set $hi
  local.get $q i32.const 0 i32.lt_s
  if
    local.get $hi local.get $lo i64.eqz i64.extend_i32_u i64.sub local.set $hi
    local.get $lo i64.const 1 i64.sub local.set $lo
  end
  local.get $n i64.clz i32.wrap_i64 local.set $lz
  local.get $n local.get $lz i64.extend_i32_u i64.shl
  local.get $lo local.get $hi call $ryu_product local.set $middle local.set $h
  ;; h + middle / 2^64 is the product divided by 2^128. The table
  ;; significand has its leading bit at 124. build.rs checks the exponent.
  local.get $q i32.const 1741647 i32.mul i32.const 19 i32.shr_s
  i32.const 4 i32.add local.get $lz i32.sub local.set $p
  local.get $p i32.const 63 i32.add local.get $h i64.clz i32.wrap_i64 i32.sub local.set $e
  local.get $e i32.const 1023 i32.gt_s if f64.const inf return end
  ;; Keep one guard bit below the unit in the last place. Subnormals
  ;; share the spacing of the smallest normal.
  local.get $e i32.const 52 i32.sub i32.const -1074
  local.get $e i32.const -1022 i32.ge_s select local.set $spacing
  local.get $spacing local.get $p i32.sub i32.const 64 i32.gt_s
  if f64.const 0 return end
  local.get $spacing local.get $p i32.sub i32.const 1 i32.sub i64.extend_i32_u local.set $shift
  local.get $h local.get $shift i64.shr_u local.set $twice
  local.get $spacing i32.const 1074 i32.add i64.extend_i32_u i64.const 52 i64.shl
  local.get $twice i64.const 1 i64.shr_u i64.add local.set $bits

  ;; The product and table truncations together cost less than two
  ;; units of the middle limb. A nonzero discarded tail can add less
  ;; than 2^4 * 1/8 = 2 units of h (19 digits imply lz <= 4). Only
  ;; one midpoint can lie in this interval, as h has at least 60 bits.
  local.get $twice i64.const 1 i64.or local.tee $odd local.get $shift i64.shl
  local.get $h i64.sub local.set $distance
  local.get $distance i64.const 0 i64.lt_s
  local.get $distance i64.eqz
  local.get $middle i64.const 0 i64.ne local.get $tail i32.or i32.and i32.or
  if (result i32) i32.const 1
  else
    ;; With no tail, even a one-unit gap is decisive unless the middle
    ;; limb is all ones. Reserve exact expansion for genuine ambiguity.
    local.get $distance i64.const 4 i64.ge_s
    local.get $tail i32.eqz
    local.get $distance i64.const 1 i64.gt_s
    local.get $distance i64.const 1 i64.eq local.get $middle i64.const -1 i64.ne i32.and i32.or
    i32.and i32.or
    if (result i32) i32.const 0
    else
      local.get $text local.get $first local.get $end local.get $digits local.get $q i32.add
      local.get $odd local.get $spacing i32.const 1 i32.sub
      local.get $bits i32.wrap_i64 i32.const 1 i32.and call $decimal_round_up
    end
  end
  i64.extend_i32_u local.get $bits i64.add f64.reinterpret_i64)

;; Accumulate whole binary, octal or hex digits until the integer has at
;; least 55 bits. The low bit then lies strictly below the rounding bit.
;; Fold any remaining nonzero digits into that bit before a single rounding.
(func $radix_value (param $text (ref $gc_key)) (param $pos i32) (param $end i32)
  (param $width i32) (result f64)
  (local $digit i32) (local $bits i64) (local $shift i32)
  local.get $pos local.get $end i32.eq if f64.const nan return end
  loop $digits
    local.get $text local.get $pos array.get_u $gc_key local.set $digit
    local.get $digit i32.const 48 i32.sub i32.const 9 i32.le_u
    if local.get $digit i32.const 48 i32.sub local.set $digit
    else
      local.get $digit i32.const 32 i32.or i32.const 97 i32.sub local.tee $digit
      i32.const 5 i32.gt_u if f64.const nan return end
      local.get $digit i32.const 10 i32.add local.set $digit
    end
    local.get $digit i32.const 1 local.get $width i32.shl i32.ge_u
    if f64.const nan return end
    local.get $bits i64.const 0x40000000000000 i64.lt_u
    if
      local.get $bits local.get $width i64.extend_i32_u i64.shl
      local.get $digit i64.extend_i32_u i64.or local.set $bits
    else
      local.get $digit
      if local.get $bits i64.const 1 i64.or local.set $bits end
      local.get $shift i32.const 1024 i32.lt_u
      if local.get $shift local.get $width i32.add local.set $shift end
    end
    local.get $pos i32.const 1 i32.add local.tee $pos local.get $end i32.lt_u br_if $digits
  end
  local.get $bits f64.convert_i64_u i64.reinterpret_f64
  local.get $shift i64.extend_i32_u i64.const 52 i64.shl i64.add local.tee $bits
  i64.const 0x7ff0000000000000 i64.ge_u if f64.const inf return end
  local.get $bits f64.reinterpret_i64)

(func $decimal_parse (param $text (ref $gc_key)) (param $pos i32) (param $end i32) (result f64)
  (local $first i32) (local $last i32) (local $unit i32) (local $dot i32)
  (local $tail i32) (local $seen i32) (local $digits i32) (local $n i64) (local $q i64)
  (local $negative i32) (local $exponent i64)
  block $mantissa_done
    loop $mantissa
      local.get $pos local.get $end i32.eq br_if $mantissa_done
      local.get $text local.get $pos array.get_u $gc_key local.tee $unit i32.const 46 i32.eq
      if
        local.get $dot if f64.const nan return end
        i32.const 1 local.set $dot
      else
        local.get $unit i32.const 48 i32.sub local.tee $unit i32.const 9 i32.gt_u br_if $mantissa_done
        i32.const 1 local.set $seen
        local.get $q local.get $dot i64.extend_i32_u i64.sub local.set $q
        local.get $digits i32.const 19 i32.eq
        if
          local.get $unit if i32.const 1 local.set $tail end
          local.get $q i64.const 1 i64.add local.set $q
        else
          local.get $digits i32.eqz if local.get $pos local.set $first end
          local.get $n i64.const 10 i64.mul local.get $unit i64.extend_i32_u i64.add
          local.tee $n i64.const 0 i64.ne
          if local.get $digits i32.const 1 i32.add local.set $digits end
        end
      end
      local.get $pos i32.const 1 i32.add local.set $pos
      br $mantissa
    end
  end
  local.get $seen i32.eqz if f64.const nan return end
  local.get $pos local.tee $last local.get $end i32.lt_u
  if
    local.get $text local.get $pos array.get_u $gc_key i32.const 32 i32.or
    i32.const 101 i32.ne if f64.const nan return end
    local.get $pos i32.const 1 i32.add local.tee $pos local.get $end i32.eq
    if f64.const nan return end
    local.get $text local.get $pos array.get_u $gc_key local.tee $unit
    i32.const 45 i32.eq local.tee $negative local.get $unit i32.const 43 i32.eq i32.or
    if
      local.get $pos i32.const 1 i32.add local.tee $pos local.get $end i32.eq
      if f64.const nan return end
    end
    loop $exp
      local.get $text local.get $pos array.get_u $gc_key i32.const 48 i32.sub
      local.tee $unit i32.const 9 i32.gt_u if f64.const nan return end
      ;; Beyond any possible UTF-16 length, only syntax can affect the result.
      local.get $exponent i64.const 0x100000000 i64.lt_u
      if
        local.get $exponent i64.const 10 i64.mul local.get $unit i64.extend_i32_u
        i64.add local.set $exponent
      end
      local.get $pos i32.const 1 i32.add local.tee $pos local.get $end i32.lt_u br_if $exp
    end
    local.get $q i64.const 0 local.get $exponent i64.sub local.get $exponent
    local.get $negative select i64.add local.set $q
  end
  local.get $n i64.eqz local.get $q i64.const -342 i64.lt_s i32.or
  if f64.const 0 return end
  local.get $q i64.const 308 i64.gt_s if f64.const inf return end
  local.get $text local.get $first local.get $last local.get $n local.get $digits
  local.get $q i32.wrap_i64 local.get $tail call $decimal_value)

(func $gc_to_number (param $value (ref null $gc_value)) (result f64)
  (local $text (ref $gc_key)) (local $start i32) (local $end i32)
  (local $unit i32) (local $negative i32) (local $width i32) (local $magnitude f64)
  local.get $value struct.get $gc_value 0 i32.const 5 i32.ne
  if local.get $value call $gc_scalar_number return end
  local.get $value struct.get $gc_value 2 ref.cast (ref $gc_key)
  local.tee $text array.len local.set $end
  block $leading_done
    loop $leading
      local.get $start local.get $end i32.eq if f64.const 0 return end
      local.get $text local.get $start array.get_u $gc_key local.tee $unit
      call $gc_string_whitespace i32.eqz br_if $leading_done
      local.get $start i32.const 1 i32.add local.set $start
      br $leading
    end
  end
  ;; The first retained unit is known to be non-whitespace.
  loop $trailing
    local.get $text local.get $end i32.const 1 i32.sub array.get_u $gc_key
    call $gc_string_whitespace
    if local.get $end i32.const 1 i32.sub local.set $end br $trailing end
  end
  ;; A sign is permitted only on decimal text and Infinity.
  local.get $unit i32.const 48 i32.eq
  local.get $end local.get $start i32.sub i32.const 2 i32.ge_u i32.and
  if
    local.get $text local.get $start i32.const 1 i32.add array.get_u $gc_key
    i32.const 32 i32.or local.set $unit
    local.get $unit i32.const 120 i32.eq if i32.const 4 local.set $width end
    local.get $unit i32.const 111 i32.eq if i32.const 3 local.set $width end
    local.get $unit i32.const 98 i32.eq if i32.const 1 local.set $width end
    local.get $width
    if
      local.get $text local.get $start i32.const 2 i32.add local.get $end local.get $width
      call $radix_value return
    end
  else
    local.get $unit i32.const 45 i32.eq local.tee $negative local.get $unit i32.const 43 i32.eq i32.or
    if local.get $start i32.const 1 i32.add local.set $start end
  end
  local.get $end local.get $start i32.sub i32.const 8 i32.eq
  if
    local.get $text local.get $start array.get_u $gc_key i32.const 73 i32.eq
    local.get $text local.get $start i32.const 1 i32.add array.get_u $gc_key i32.const 110 i32.eq i32.and
    local.get $text local.get $start i32.const 2 i32.add array.get_u $gc_key i32.const 102 i32.eq i32.and
    local.get $text local.get $start i32.const 3 i32.add array.get_u $gc_key i32.const 105 i32.eq i32.and
    local.get $text local.get $start i32.const 4 i32.add array.get_u $gc_key i32.const 110 i32.eq i32.and
    local.get $text local.get $start i32.const 5 i32.add array.get_u $gc_key i32.const 105 i32.eq i32.and
    local.get $text local.get $start i32.const 6 i32.add array.get_u $gc_key i32.const 116 i32.eq i32.and
    local.get $text local.get $start i32.const 7 i32.add array.get_u $gc_key i32.const 121 i32.eq i32.and
    if f64.const -inf f64.const inf local.get $negative select return end
  end
  local.get $text local.get $start local.get $end call $decimal_parse local.set $magnitude
  local.get $magnitude f64.neg local.get $magnitude local.get $negative select)
