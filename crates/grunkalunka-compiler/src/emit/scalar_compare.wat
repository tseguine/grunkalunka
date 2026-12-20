;; Produce the two inputs to the ordinary numeric comparison. For a String
;; pair, compare the signed UTF-16 ordering result with zero. For abstract
;; equality only, null and undefined are equal exclusively to one another
;; and themselves. Every other scalar pair uses ToNumber on both operands.
(func $gc_comparison_operands (param $a (ref null $gc_value)) (param $b (ref null $gc_value))
  (param $equality i32) (result f64 f64)
  (local $left i32) (local $right i32)
  local.get $a struct.get $gc_value 0 local.tee $left i32.const 5 i32.eq
  local.get $b struct.get $gc_value 0 local.tee $right i32.const 5 i32.eq i32.and
  if
    local.get $a local.get $b call $gc_string_compare f64.convert_i32_s f64.const 0 return
  end
  local.get $equality
  if
    local.get $left i32.const 1 i32.le_u local.tee $left
    local.get $right i32.const 1 i32.le_u local.tee $right i32.or
    if local.get $left f64.convert_i32_u local.get $right f64.convert_i32_u return end
  end
  local.get $a call $gc_to_number local.get $b call $gc_to_number)
