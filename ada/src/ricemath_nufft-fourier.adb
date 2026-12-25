with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Nufft.Fourier
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   procedure Reverse_Bits (Values : in out Nd.Complex_Array);

   procedure Reverse_Bits (Values : in out Nd.Complex_Array) is
      F        : constant Integer := Values'First;
      N        : constant Natural := Values'Length;
      Reversed : Natural := 0;
      Bit      : Natural;
      Saved    : Ty.Complex;
   begin
      for I in 1 .. N - 1 loop
         Bit := N / 2;
         while Bit /= 0 and then (Reversed / Bit) mod 2 = 1 loop
            Reversed := Reversed - Bit;
            Bit := Bit / 2;
         end loop;
         Reversed := Reversed + Bit;
         if I < Reversed then
            Saved := Values (F + I);
            Values (F + I) := Values (F + Reversed);
            Values (F + Reversed) := Saved;
         end if;
      end loop;
   end Reverse_Bits;
   --  The bit reversal permutation of the input.

   procedure Transform (Values : in out Nd.Complex_Array; Exponent : Sign) is
      F         : constant Integer := Values'First;
      N         : constant Natural := Values'Length;
      Direction : constant Long_Float :=
        (if Exponent = Plus then 1.0 else -1.0);
      Width     : Natural := 2;
      Half      : Natural;
      Denom     : Long_Float;
      Angle     : Long_Float;
      Twiddle   : Ty.Complex;
      Block     : Natural;
      Turned    : Ty.Complex;
      First     : Ty.Complex;
   begin
      Reverse_Bits (Values);
      while Width <= N loop
         Half := Width / 2;
         Denom := Long_Float (Width);
         for J in 0 .. Half - 1 loop
            Angle := Direction * Tau * Long_Float (J) / Denom;
            Twiddle :=
              (Re => Ops.From_F64 (Fns.Cos (Angle)),
               Im => Ops.From_F64 (Fns.Sin (Angle)));
            Block := 0;
            while Block + Width <= N loop
               declare
                  A : Ty.Complex renames Values (F + Block + J);
                  B : Ty.Complex renames Values (F + Block + Half + J);
               begin
                  Turned :=
                    (Re => B.Re * Twiddle.Re - B.Im * Twiddle.Im,
                     Im => B.Re * Twiddle.Im + B.Im * Twiddle.Re);
                  First := A;
                  A :=
                    (Re => First.Re + Turned.Re, Im => First.Im + Turned.Im);
                  B :=
                    (Re => First.Re - Turned.Re, Im => First.Im - Turned.Im);
               end;
               Block := Block + Width;
            end loop;
         end loop;
         exit when Width = N;
         Width := Width * 2;
      end loop;
   end Transform;

end Ricemath_Nufft.Fourier;
