--  An in-place radix-two Fourier sum (src/fft.rs). Neither sign divides by
--  the length.

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
   with package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
package Ricemath_Nufft.Fourier with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   procedure Transform (Values : in out Nd.Complex_Array; Exponent : Sign);
   --  Formula: Values (k) = sum over j of Values (j) * e^(+-2 pi i j k / n)
   --  with n = Values'Length. Plus gives e^(+i ...), Minus gives e^(-i ...).
   --  Units: no unit; the length n must be a power of two (the caller
   --  checks it; any other length gives a wrong result, as in Rust).
   --  Errors: none. Twiddle factors use Long_Float sine and cosine.

end Ricemath_Nufft.Fourier;
