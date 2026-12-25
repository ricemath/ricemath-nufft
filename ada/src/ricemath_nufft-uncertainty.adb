package body Ricemath_Nufft.Uncertainty
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   function Root (V : Real) return Real
   is (if V > 0.0 then Ops.Sqrt (V) else 0.0);

   function Polar
     (Value : Ty.Complex; Variance : Ty.Complex_Variance) return Polar_Result
   is
      Re                                                 : constant Real :=
        Variance.Re;
      Im                                                 : constant Real :=
        Variance.Im;
      Cov                                                : constant Real :=
        Variance.Covariance;
      Half                                               : constant Real :=
        Ops.From_F64 (0.5);
      Two                                                : constant Real :=
        Ops.From_F64 (2.0);
      Largest, Amplitude, Cos, Sin, Cross, Along, Across : Real;
   begin
      if not (Ops.Is_Finite (Value.Re) and then Ops.Is_Finite (Value.Im)) then
         return
           (Ok      => False,
            Failure => Invalid_Input_Error ("value", "must be finite"));
      end if;
      if not (Ops.Is_Finite (Re)
              and then Re >= 0.0
              and then Ops.Is_Finite (Im)
              and then Im >= 0.0
              and then Ops.Is_Finite (Cov))
      then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("variance", "must be finite and not negative"));
      end if;
      Largest := (Re + Im) * Half + Ops.Hypot ((Re - Im) * Half, Cov);
      Amplitude := Ops.Hypot (Value.Re, Value.Im);
      if Amplitude * Amplitude <= Largest then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error ("value", "is zero within its uncertainty"));
      end if;
      Cos := Value.Re / Amplitude;
      Sin := Value.Im / Amplitude;
      Cross := Cos * Sin * Cov * Two;
      Along := Cos * Cos * Re + Sin * Sin * Im + Cross;
      Across := Sin * Sin * Re + Cos * Cos * Im - Cross;
      return
        (Ok    => True,
         Value =>
           (Amplitude         => Amplitude,
            Amplitude_Std_Dev => Root (Along),
            Phase             => Ops.Atan2 (Value.Im, Value.Re),
            Phase_Std_Dev     => Root (Across) / Amplitude));
   end Polar;

end Ricemath_Nufft.Uncertainty;
