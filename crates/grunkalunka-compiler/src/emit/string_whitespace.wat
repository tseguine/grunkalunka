;; ECMAScript WhiteSpace plus LineTerminator, not Unicode's broader
;; White_Space property. Every member fits one UTF-16 code unit; surrogates,
;; U+0085, U+180E and U+200B are retained. Unsigned range checks handle underflow.
(func $gc_string_whitespace (param $unit i32) (result i32)
  local.get $unit i32.const 0x0009 i32.sub i32.const 4 i32.le_u
  local.get $unit i32.const 0x0020 i32.eq i32.or
  local.get $unit i32.const 0x00a0 i32.eq i32.or
  local.get $unit i32.const 0x1680 i32.eq i32.or
  local.get $unit i32.const 0x2000 i32.sub i32.const 10 i32.le_u i32.or
  local.get $unit i32.const 0x2028 i32.sub i32.const 1 i32.le_u i32.or
  local.get $unit i32.const 0x202f i32.eq i32.or
  local.get $unit i32.const 0x205f i32.eq i32.or
  local.get $unit i32.const 0x3000 i32.eq i32.or
  local.get $unit i32.const 0xfeff i32.eq i32.or)
