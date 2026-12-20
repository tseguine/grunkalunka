// Core syntax over scalar data fields; no builtin calls.
export const numericPropertyUpdates = [
  ['numeric-property-postfix', 'const o={n:a};return o.n++;', 'const o={n:a};return o.n++;'],
  ['numeric-property-prefix', 'const o={n:a};return ++o.n;', 'const o={n:a};return ++o.n;'],
  ['numeric-property-array', 'const xs=[a,b];xs[0]++;return xs[0]+xs[1];', 'const xs=[a,b];xs[0]++;return xs[0]+xs[1];'],
];
for (const [name, operator] of [
  ['add', '+='], ['subtract', '-='], ['multiply', '*='], ['divide', '/='],
  ['remainder', '%='], ['and', '&='], ['or', '|='], ['xor', '^='],
  ['left', '<<='], ['right', '>>='], ['unsigned-right', '>>>='],
]) {
  const body = `const o={n:a};const value=o.n${operator}b;return o.n===value?value:NaN;`;
  numericPropertyUpdates.push([`numeric-property-${name}`, body, body]);
}
for (const [name, body] of [
  ['string-key', "const o={x:'2',y:'-0'};const k=a?'x':'y';const old=o[k]++;return old*10 + +o[k];"],
  ['string-array', "const xs=['4'];const i=a>>>0;return xs[i]>>>=b;"],
]) {
  numericPropertyUpdates.push([`numeric-property-${name}`, body, body]);
}
