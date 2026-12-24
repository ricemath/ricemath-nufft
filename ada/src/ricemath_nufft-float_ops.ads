--  The float helpers of the Rust trait Float (src/float.rs), over one float type.

generic
   type Real is digits <>;
package Ricemath_Nufft.Float_Ops with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: the generic type has no SPARK proof.
is

   function Epsilon return Real;
   --  The machine epsilon: 2**(-23) for Float, 2**(-52) for Long_Float.

   function From_F64 (V : Long_Float) return Real;
   --  The value nearest to V.

   function To_F64 (V : Real) return Long_Float;
   --  The value as Long_Float (exact).

   function Is_Finite (V : Real) return Boolean;
   --  True when V is neither infinite nor NaN.

   function Round (V : Real) return Real;
   --  The nearest integer, a tie away from 0.

   function Sqrt (V : Real) return Real
   with Pre => V >= 0.0;
   --  The square root.

   function Cos (V : Real) return Real;
   --  The cosine of an angle in radians.

   function Ln (V : Real) return Real
   with Pre => V > 0.0;
   --  The natural logarithm.

   function Exp (V : Real) return Real;
   --  The exponential function.

   procedure Sin_Cos (V : Real; Sin, Cos : out Real);
   --  The sine and the cosine.

   function Atan2 (Y, X : Real) return Real;
   --  The angle of the point (X, Y). The angle of (0, 0) is 0.

   function Hypot (X, Y : Real) return Real;
   --  The square root of X * X + Y * Y, without overflow of the squares.

end Ricemath_Nufft.Float_Ops;
