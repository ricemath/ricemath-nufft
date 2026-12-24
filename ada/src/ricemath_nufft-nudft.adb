package body Ricemath_Nufft.Nudft
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   use type Ty.Complex;

   function Index_Real (I : Natural) return Real
   is (Ops.From_F64 (Long_Float (I)));
   --  An index as a float. A Natural fits in 32 bits here.

   function "*" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function "+" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function Unit (K, X : Real; Exponent : Sign) return Ty.Complex;
   --  e^(-+i k x).

   function Check_Std_Dev (N : Natural; Std_Dev : Input_Std_Dev) return Status;
   --  Checks the lists of standard uncertainties.

   function Term_Variance
     (K, X, P : Real;
      C, S    : Ty.Complex;
      Exponent : Sign) return Ty.Complex_Variance;
   --  The variance of one input at one mode.

   function Unit (K, X : Real; Exponent : Sign) return Ty.Complex is
      S, C : Real;
   begin
      Ops.Sin_Cos (K * X, S, C);
      if Exponent = Minus then
         return (Re => C, Im => -S);
      end if;
      return (Re => C, Im => S);
   end Unit;

   function Fail (Item : Error) return Status
   is (Ok => False, Failure => Item);

   function Nudft1_Direct
     (Points    : Real_Array;
      Strengths : Complex_Array;
      Exponent  : Sign;
      Output    : in out Complex_Array) return Status
   is
      Middle : Real;
      K      : Real;
      Sum    : Ty.Complex;
   begin
      if Strengths'Length /= Points'Length then
         return
           Fail (Length_Error ("strengths", Points'Length, Strengths'Length));
      end if;
      if Output'Length = 0 then
         return Fail (Length_Error ("out", 1, Output'Length));
      end if;
      for V of Points loop
         if not Ops.Is_Finite (V) then
            return Fail (Invalid_Input_Error ("points", "must be finite"));
         end if;
      end loop;
      for V of Strengths loop
         if not (Ops.Is_Finite (V.Re) and then Ops.Is_Finite (V.Im)) then
            return Fail (Invalid_Input_Error ("strengths", "must be finite"));
         end if;
      end loop;
      Middle := Index_Real (Output'Length / 2);
      for I in 0 .. Output'Length - 1 loop
         K := Index_Real (I) - Middle;
         Sum := Ty.Complex_Zero;
         for J in 0 .. Points'Length - 1 loop
            Sum :=
              Sum
              + Strengths (Strengths'First + J)
                * Unit (K, Points (Points'First + J), Exponent);
         end loop;
         Output (Output'First + I) := Sum;
      end loop;
      return (Ok => True);
   end Nudft1_Direct;

   function Check_Std_Dev
     (N : Natural; Std_Dev : Input_Std_Dev) return Status
   is
      function Good (V : Real) return Boolean
      is (Ops.Is_Finite (V) and then V >= 0.0);
   begin
      if Std_Dev.Strengths_Length /= N and then Std_Dev.Strengths_Length /= 1
      then
         return
           Fail (Length_Error ("std_dev", N, Std_Dev.Strengths_Length));
      end if;
      for S of Std_Dev.Strengths loop
         if not (Good (S.Re) and then Good (S.Im)) then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      if Std_Dev.Points_Length /= N and then Std_Dev.Points_Length /= 1 then
         return
           Fail (Length_Error ("point_std_dev", N, Std_Dev.Points_Length));
      end if;
      for P of Std_Dev.Points loop
         if not Good (P) then
            return
              Fail
                (Invalid_Input_Error
                   ("point_std_dev", "must be finite and not negative"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Std_Dev;

   function Term_Variance
     (K, X, P : Real;
      C       : Ty.Complex;
      S       : Ty.Complex;
      Exponent : Sign) return Ty.Complex_Variance
   is
      W      : constant Ty.Complex := Unit (K, X, Exponent);
      A      : constant Real := S.Re * S.Re;
      B      : constant Real := S.Im * S.Im;
      --  The derivative with the position is i k times the term; the sign
      --  has no effect.
      Term   : constant Ty.Complex := C * W;
      D      : constant Real := -(K * P * Term.Im);
      E      : constant Real := K * P * Term.Re;
   begin
      return
        (Re         => A * (W.Re * W.Re) + B * (W.Im * W.Im) + D * D,
         Im         => A * (W.Im * W.Im) + B * (W.Re * W.Re) + E * E,
         Covariance => (A - B) * (W.Re * W.Im) + D * E);
   end Term_Variance;

   function Nudft1_Direct_U
     (Points    : Real_Array;
      Strengths : Complex_Array;
      Std_Dev   : Input_Std_Dev;
      Exponent  : Sign;
      Output    : in out Complex_Array;
      Variance  : in out Variance_Array) return Status
   is
      N      : constant Natural := Points'Length;
      Check  : constant Status := Check_Std_Dev (N, Std_Dev);
      Middle : Real;
      K      : Real;
      Sum    : Ty.Complex_Variance;
      Item   : Ty.Complex_Variance;
      Inner  : Status;
      Si, Pi : Natural;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Variance'Length /= Output'Length then
         return
           Fail (Length_Error ("variance", Output'Length, Variance'Length));
      end if;
      Inner := Nudft1_Direct (Points, Strengths, Exponent, Output);
      if not Inner.Ok then
         return Inner;
      end if;
      Middle := Index_Real (Output'Length / 2);
      for I in 0 .. Variance'Length - 1 loop
         K := Index_Real (I) - Middle;
         Sum := Ty.Variance_Zero;
         for J in 0 .. N - 1 loop
            Si := (if Std_Dev.Strengths_Length = 1 then 1 else J + 1);
            Pi := (if Std_Dev.Points_Length = 1 then 1 else J + 1);
            Item :=
              Term_Variance
                (K, Points (Points'First + J), Std_Dev.Points (Pi),
                 Strengths (Strengths'First + J), Std_Dev.Strengths (Si),
                 Exponent);
            Sum :=
              (Re         => Sum.Re + Item.Re,
               Im         => Sum.Im + Item.Im,
               Covariance => Sum.Covariance + Item.Covariance);
         end loop;
         Variance (Variance'First + I) := Sum;
      end loop;
      return (Ok => True);
   end Nudft1_Direct_U;

end Ricemath_Nufft.Nudft;
