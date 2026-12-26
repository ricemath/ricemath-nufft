# Methods: complex

## Complex::new

What it calculates: the complex number `re + i im`. It is a definition.

Equation: `z = re + i im`, with `re` and `im` real numbers of the type `T` (`f32` or `f64`). The type has no unit.

Steps of the code: the function stores `re` and then `im` in the two fields of the struct. It does no
arithmetic and has no branch.

Range and errors: any value of `T`, also not finite ones. It returns no error. The check of finite values is in
the functions that take the number.

Source: the definition of a complex number. No other source is needed.
