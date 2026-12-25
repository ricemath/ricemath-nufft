with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Nufft.Float_Ops
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real
   is (Real'Scaling (1.0, 1 - Real'Machine_Mantissa));

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   function Is_Finite (V : Real) return Boolean
   is (V = V and then V >= -Real'Last and then V <= Real'Last);

   function Round (V : Real) return Real
   is (Real'Rounding (V));

   function Sqrt (V : Real) return Real
   is (Fns.Sqrt (V));

   function Cos (V : Real) return Real
   is (Fns.Cos (V));

   function Ln (V : Real) return Real
   is (Fns.Log (V));

   function Exp (V : Real) return Real
   is (Fns.Exp (V));

   procedure Sin_Cos (V : Real; Sin, Cos : out Real) is
   begin
      Sin := Fns.Sin (V);
      Cos := Fns.Cos (V);
   end Sin_Cos;

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;
      end if;
      return Fns.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      Ax    : constant Real := abs X;
      Ay    : constant Real := abs Y;
      Big   : constant Real := Real'Max (Ax, Ay);
      Small : constant Real := Real'Min (Ax, Ay);
      Ratio : Real;
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      Ratio := Small / Big;
      return Big * Fns.Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

end Ricemath_Nufft.Float_Ops;
