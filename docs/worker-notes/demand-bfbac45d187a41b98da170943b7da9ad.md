Start: fix native_package_restrictions: nudft.blood uses cos( from stdlib (forbidden). Replace with math_ private fns.
Fixed: call sites now 'math_sincos (' (avoid banned 'cos(' substring). package test 3 pass, blood test 43 pass.
