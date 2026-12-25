with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Nufft.Fourier;

package body Ricemath_Nufft.Line
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package Ft is new Ricemath_Nufft.Fourier (Real, Ops, Ty, Nd);

   use type Ty.Complex;

   Tau        : constant Long_Float := 2.0 * Ada.Numerics.Pi;
   Frac_Pi_2  : constant Long_Float := Ada.Numerics.Pi / 2.0;
   Node_Steps : constant := 256;
   Max_Width  : constant := 32;
   --  The kernel width is at most 19 for the allowed tolerances.

   type Node_Array is array (0 .. Node_Steps) of Long_Float;

   type Nodes is record
      Half    : Long_Float;
      Sines   : Node_Array;
      Weights : Node_Array;
   end record;
   --  Quadrature nodes of the Fourier integral. They depend only on the
   --  kernel width, so a call computes them once.

   type Index_Array is array (0 .. Max_Width) of Natural;
   type Weight_Array is array (0 .. Max_Width) of Real;

   type Taps is record
      Index  : Index_Array;
      Weight : Weight_Array;
   end record;
   --  The grid cells and the kernel weights around one point.

   type Generated_Kind is (Plain, Square_Difference, Moved_Square, Derivative);
   --  How a grid value comes from the inputs.

   type Geometry_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Width : Natural := 0;
            Grid  : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Geometry
     (N : Long_Long_Integer; Eps : Real) return Geometry_Result;
   function Work
     (Scratch_Length : Natural; N : Long_Long_Integer; Eps : Real)
      return Geometry_Result;
   function Output_Len
     (Found : Natural; Expected : Natural; Name : String) return Status;
   function Deviations
     (Std_Dev : Nd.Input_Std_Dev; Samples, Points : Natural) return Status;
   function Dev_C (List : Nd.Complex_Array; I : Natural) return Ty.Complex;
   function Dev_R (List : Nd.Real_Array; I : Natural) return Real;
   function Kernel (Distance : Long_Float; Width : Natural) return Long_Float;
   function Make_Nodes (Width : Natural) return Nodes;
   function Response
     (K : Long_Float; Len : Natural; N : Nodes) return Long_Float;
   procedure Stencil (X : Real; Len, Width : Natural; Result : out Taps);
   function Interpolate
     (X : Real; Grid : Nd.Complex_Array; Width : Natural) return Ty.Complex;
   function Coefficient
     (Grid : Nd.Complex_Array; I, Middle : Natural; Table : Nodes)
      return Ty.Complex;
   function Squares_Total
     (Std_Dev : Nd.Input_Std_Dev; N : Natural) return Real;
   function Moved_Total
     (Std_Dev : Nd.Input_Std_Dev; Strengths : Nd.Complex_Array) return Real;

   function Check_Inputs
     (Points   : Nd.Real_Array;
      Values   : Nd.Complex_Array;
      Expected : Natural;
      Name     : String) return Status;

   function Generated
     (Kind    : Generated_Kind;
      J       : Natural;
      Values  : Nd.Complex_Array;
      Std_Dev : Nd.Input_Std_Dev) return Ty.Complex;

   procedure Spread
     (Points   : Nd.Real_Array;
      Values   : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Kind     : Generated_Kind;
      Exponent : Sign;
      Width    : Natural;
      Grid     : in out Nd.Complex_Array);

   procedure Mode_Grid
     (Values   : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Kind     : Generated_Kind;
      Exponent : Sign;
      Width    : Natural;
      Grid     : in out Nd.Complex_Array);

   function "+" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "*" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Fail (Item : Error) return Status
   is (Ok => False, Failure => Item);

   function Scale_Of (V : Real) return Ty.Complex
   is (Re => V, Im => 0.0);
   --  A real factor as a complex number.

   function Fmod (X, Y : Long_Float) return Long_Float;
   --  The remainder of X / Y with the sign of X (the Rust operator %).

   function Fmod (X, Y : Long_Float) return Long_Float is
      R : Long_Float := abs X;
      D : Long_Float;
   begin
      while R >= Y loop
         D :=
           Long_Float'Scaling
             (Y, Long_Float'Exponent (R) - Long_Float'Exponent (Y));
         if D > R then
            D := D / 2.0;
         end if;
         R := R - D;
      end loop;
      return Long_Float'Copy_Sign (R, X);
   end Fmod;
   --  Each subtraction is exact because D <= R < 2 D.

   function Angle (X : Real) return Long_Float
   is (Fmod (Ops.To_F64 (X), Tau));
   --  Reduce a position before multiplication by a frequency or length.

   function Geometry (N : Long_Long_Integer; Eps : Real) return Geometry_Result
   is
      Minimum   : constant Long_Float :=
        (if Ops.To_F64 (Ops.Epsilon) > 1.0E-10 then 1.0E-5 else 1.0E-12);
      Width     : Natural := 7;
      Threshold : Long_Float := 0.1;
      Largest   : Long_Long_Integer;
      Power     : Long_Long_Integer := 1;
   begin
      if not Ops.Is_Finite (Eps)
        or else Eps < Ops.From_F64 (Minimum)
        or else Eps > Ops.From_F64 (0.1)
      then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("eps", "must be between the precision limit and 0.1"));
      end if;
      if N = 0 then
         return
           (Ok      => False,
            Failure => Invalid_Input_Error ("modes", "must not be empty"));
      end if;
      while Threshold > Ops.To_F64 (Eps) * 1.000_001 loop
         Threshold := Threshold * 0.1;
         Width := Width + 1;
      end loop;
      Largest := Long_Long_Integer'Max (N, Long_Long_Integer (Width));
      if Largest > 2**29 then
         --  Rust allows up to 2**30; the grid must fit in a Natural here.
         return (Ok => False, Failure => Overflow_Error ("nufft_scratch_len"));
      end if;
      while Power < Largest loop
         Power := Power * 2;
      end loop;
      return (Ok => True, Width => Width, Grid => Natural (Power * 2));
   end Geometry;
   --  The kernel width and the smallest grid length.

   function Work
     (Scratch_Length : Natural; N : Long_Long_Integer; Eps : Real)
      return Geometry_Result
   is
      G : constant Geometry_Result := Geometry (N, Eps);
   begin
      if G.Ok and then Scratch_Length < G.Grid then
         return
           (Ok      => False,
            Failure => Length_Error ("scratch", G.Grid, Scratch_Length));
      end if;
      return G;
   end Work;
   --  The geometry, and a check that the scratch holds the grid.

   function Nufft_Scratch_Len (N : Natural; Eps : Real) return Length_Result is
      G : constant Geometry_Result := Geometry (Long_Long_Integer (N), Eps);
   begin
      if G.Ok then
         return (Ok => True, Value => G.Grid);
      end if;
      return (Ok => False, Failure => G.Failure);
   end Nufft_Scratch_Len;

   function Check_Inputs
     (Points   : Nd.Real_Array;
      Values   : Nd.Complex_Array;
      Expected : Natural;
      Name     : String) return Status is
   begin
      if Values'Length /= Expected then
         return Fail (Length_Error (Name, Expected, Values'Length));
      end if;
      for V of Points loop
         if not Ops.Is_Finite (V) then
            return Fail (Invalid_Input_Error ("points", "must be finite"));
         end if;
      end loop;
      for V of Values loop
         if not (Ops.Is_Finite (V.Re) and then Ops.Is_Finite (V.Im)) then
            return Fail (Invalid_Input_Error (Name, "must be finite"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Inputs;
   --  Finite inputs and the shape, before any output is changed.

   function Output_Len
     (Found : Natural; Expected : Natural; Name : String) return Status is
   begin
      if Found /= Expected then
         return Fail (Length_Error (Name, Expected, Found));
      end if;
      return (Ok => True);
   end Output_Len;

   function Deviations
     (Std_Dev : Nd.Input_Std_Dev; Samples, Points : Natural) return Status
   is
      function Good (V : Real) return Boolean
      is (Ops.Is_Finite (V) and then V >= 0.0);
   begin
      if Std_Dev.Strengths_Length /= 1
        and then Std_Dev.Strengths_Length /= Samples
      then
         return
           Fail (Length_Error ("std_dev", Samples, Std_Dev.Strengths_Length));
      end if;
      if Std_Dev.Points_Length /= 1 and then Std_Dev.Points_Length /= Points
      then
         return Fail (Length_Error ("std_dev", Points, Std_Dev.Points_Length));
      end if;
      for S of Std_Dev.Strengths loop
         if not (Good (S.Re) and then Good (S.Im)) then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      for P of Std_Dev.Points loop
         if not Good (P) then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      return (Ok => True);
   end Deviations;
   --  The lists of standard uncertainties: one item or one for each input.

   function Dev_C (List : Nd.Complex_Array; I : Natural) return Ty.Complex is
      Pick : constant Natural := (if List'Length = 1 then 0 else I);
   begin
      if Pick < List'Length then
         return List (List'First + Pick);
      end if;
      return Ty.Complex_Zero;
   end Dev_C;

   function Dev_R (List : Nd.Real_Array; I : Natural) return Real is
      Pick : constant Natural := (if List'Length = 1 then 0 else I);
   begin
      if Pick < List'Length then
         return List (List'First + Pick);
      end if;
      return 0.0;
   end Dev_R;

   function Kernel (Distance : Long_Float; Width : Natural) return Long_Float
   is
      T : constant Long_Float := Distance * 2.0 / Long_Float (Width);
   begin
      if abs T >= 1.0 then
         return 0.0;
      end if;
      return
        Fns.Exp (2.3 * Long_Float (Width) * (Fns.Sqrt (1.0 - T * T) - 1.0));
   end Kernel;
   --  The exponential-of-semicircle kernel at a grid distance.

   function Make_Nodes (Width : Natural) return Nodes is
      Result : Nodes;
      Step   : constant Long_Float := Frac_Pi_2 / Long_Float (Node_Steps);
      Theta  : Long_Float;
      C      : Long_Float;
      Weight : Long_Float;
   begin
      Result.Half := Long_Float (Width) / 2.0;
      for J in 0 .. Node_Steps loop
         Theta := Long_Float (J) * Step;
         C := Fns.Cos (Theta);
         Weight := (if J = 0 or else J = Node_Steps then 0.5 else 1.0);
         Result.Sines (J) := Fns.Sin (Theta);
         Result.Weights (J) :=
           Weight * Fns.Exp (2.3 * Long_Float (Width) * (C - 1.0)) * C;
      end loop;
      return Result;
   end Make_Nodes;

   function Response
     (K : Long_Float; Len : Natural; N : Nodes) return Long_Float
   is
      Step   : constant Long_Float := Frac_Pi_2 / Long_Float (Node_Steps);
      Phase  : constant Long_Float := Tau * K * N.Half;
      Length : constant Long_Float := Long_Float (Len);
      Sum    : Long_Float := 0.0;
   begin
      for J in 0 .. Node_Steps loop
         Sum := Sum + N.Weights (J) * Fns.Cos (Phase * N.Sines (J) / Length);
      end loop;
      return 2.0 * N.Half * Step * Sum;
   end Response;
   --  Fourier integral of the kernel. The sine substitution removes the
   --  endpoint root.

   procedure Stencil (X : Real; Len, Width : Natural; Result : out Taps) is
      Position : Long_Float := Angle (X) * Long_Float (Len) / Tau;
      Center   : Long_Float;
      Origin   : Long_Long_Integer;
      Wrapped  : Long_Long_Integer;
      Cell     : Long_Float;
   begin
      if Position < 0.0 then
         Position := Position + Long_Float (Len);
      end if;
      Center := Long_Float'Floor (Position);
      Origin :=
        Long_Long_Integer (Center)
        + Long_Long_Integer (Len)
        - Long_Long_Integer (Width / 2);
      for Offset in 0 .. Width loop
         Cell := Center + Long_Float (Offset) - Long_Float (Width / 2);
         Wrapped :=
           (Origin + Long_Long_Integer (Offset)) mod Long_Long_Integer (Len);
         Result.Index (Offset) := Natural (Wrapped);
         Result.Weight (Offset) :=
           Ops.From_F64 (Kernel (Cell - Position, Width));
      end loop;
   end Stencil;
   --  The compact support around one periodic point. Cells wrap with an
   --  integer remainder.

   function Frequency_Index (I, Middle, Len : Natural) return Natural
   is (if I >= Middle then I - Middle else Len - (Middle - I));
   --  Select a signed Fourier frequency from the periodic grid.

   function Generated
     (Kind    : Generated_Kind;
      J       : Natural;
      Values  : Nd.Complex_Array;
      Std_Dev : Nd.Input_Std_Dev) return Ty.Complex
   is
      C : constant Ty.Complex := Values (Values'First + J);
      S : Ty.Complex;
      P : Real;
      K : Real;
   begin
      case Kind is
         when Plain             =>
            return C;

         when Square_Difference =>
            S := Dev_C (Std_Dev.Strengths, J);
            return (Re => S.Re * S.Re - S.Im * S.Im, Im => 0.0);

         when Moved_Square      =>
            P := Dev_R (Std_Dev.Points, J);
            return C * C * Scale_Of (P * P);

         when Derivative        =>
            K :=
              Ops.From_F64 (Long_Float (J) - Long_Float (Values'Length / 2));
            return (Re => -K * C.Im, Im => K * C.Re);
      end case;
   end Generated;
   --  The complex number that goes into the grid for input J.

   procedure Spread
     (Points   : Nd.Real_Array;
      Values   : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Kind     : Generated_Kind;
      Exponent : Sign;
      Width    : Natural;
      Grid     : in out Nd.Complex_Array)
   is
      T : Taps;
      C : Ty.Complex;
      G : Natural;
   begin
      Grid := [others => Ty.Complex_Zero];
      for J in 0 .. Points'Length - 1 loop
         C := Generated (Kind, J, Values, Std_Dev);
         Stencil (Points (Points'First + J), Grid'Length, Width, T);
         for Offset in 0 .. Width loop
            G := Grid'First + T.Index (Offset);
            Grid (G) := Grid (G) + C * Scale_Of (T.Weight (Offset));
         end loop;
      end loop;
      Ft.Transform (Grid, Exponent);
   end Spread;
   --  Spread generated strengths and take their Fourier sum.

   procedure Mode_Grid
     (Values   : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Kind     : Generated_Kind;
      Exponent : Sign;
      Width    : Natural;
      Grid     : in out Nd.Complex_Array)
   is
      Len   : constant Natural := Grid'Length;
      N     : constant Natural := Values'Length;
      Table : constant Nodes := Make_Nodes (Width);
      Scale : Real;
      Where : Natural;
   begin
      Grid := [others => Ty.Complex_Zero];
      for I in 0 .. N - 1 loop
         Scale :=
           Ops.From_F64
             (1.0
              / Response (Long_Float (I) - Long_Float (N / 2), Len, Table));
         Where := Grid'First + Frequency_Index (I, N / 2, Len);
         Grid (Where) :=
           Generated (Kind, I, Values, Std_Dev) * Scale_Of (Scale);
      end loop;
      Ft.Transform (Grid, Exponent);
   end Mode_Grid;
   --  Fill the grid with deconvolved modes and take its Fourier sum.

   function Interpolate
     (X : Real; Grid : Nd.Complex_Array; Width : Natural) return Ty.Complex
   is
      T   : Taps;
      Sum : Ty.Complex := Ty.Complex_Zero;
   begin
      Stencil (X, Grid'Length, Width, T);
      for Offset in 0 .. Width loop
         Sum :=
           Sum
           + Grid (Grid'First + T.Index (Offset))
             * Scale_Of (T.Weight (Offset));
      end loop;
      return Sum;
   end Interpolate;
   --  Interpolate the Fourier grid at one point.

   function Coefficient
     (Grid : Nd.Complex_Array; I, Middle : Natural; Table : Nodes)
      return Ty.Complex
   is
      K     : constant Long_Float := Long_Float (I) - Long_Float (Middle);
      Value : constant Ty.Complex :=
        Grid (Grid'First + Frequency_Index (I, Middle, Grid'Length));
      Scale : constant Real :=
        Ops.From_F64 (1.0 / Response (K, Grid'Length, Table));
   begin
      return Value * Scale_Of (Scale);
   end Coefficient;
   --  Deconvolve one Fourier coefficient.

   function Nufft1
     (Points    : Nd.Real_Array;
      Strengths : Nd.Complex_Array;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      Checked : constant Status :=
        Check_Inputs (Points, Strengths, Points'Length, "strengths");
      W       : Geometry_Result;
      None    : constant Nd.Input_Std_Dev := (0, 0, [], []);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Output'Length = 0 then
         return Fail (Invalid_Input_Error ("out", "must not be empty"));
      end if;
      W := Work (Scratch'Length, Long_Long_Integer (Output'Length), Eps);
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      declare
         Grid   : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
         Middle : constant Natural := Output'Length / 2;
         Table  : constant Nodes := Make_Nodes (W.Width);
      begin
         Spread (Points, Strengths, None, Plain, Exponent, W.Width, Grid);
         for I in 0 .. Output'Length - 1 loop
            Output (Output'First + I) := Coefficient (Grid, I, Middle, Table);
         end loop;
      end;
      return (Ok => True);
   end Nufft1;

   function Nufft2
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is
      Checked : constant Status :=
        Check_Inputs (Points, Modes, Modes'Length, "modes");
      Lengths : constant Status :=
        Output_Len (Output'Length, Points'Length, "out");
      W       : Geometry_Result;
      None    : constant Nd.Input_Std_Dev := (0, 0, [], []);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      W := Work (Scratch'Length, Long_Long_Integer (Modes'Length), Eps);
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      declare
         Grid : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
      begin
         Mode_Grid (Modes, None, Plain, Exponent, W.Width, Grid);
         for J in 0 .. Points'Length - 1 loop
            Output (Output'First + J) :=
              Interpolate (Points (Points'First + J), Grid, W.Width);
         end loop;
      end;
      return (Ok => True);
   end Nufft2;

   function Nudft2_Direct
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Exponent : Sign;
      Output   : in out Nd.Complex_Array) return Status
   is
      Checked   : constant Status :=
        Check_Inputs (Points, Modes, Modes'Length, "modes");
      Lengths   : constant Status :=
        Output_Len (Output'Length, Points'Length, "out");
      Direction : constant Long_Float :=
        (if Exponent = Plus then 1.0 else -1.0);
      Sum       : Ty.Complex;
      Phase     : Long_Float;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      if Modes'Length = 0 then
         return
           Fail
             (Invalid_Input_Error
                ("modes", "length must fit in 32 bits and not be zero"));
      end if;
      for J in 0 .. Points'Length - 1 loop
         Sum := Ty.Complex_Zero;
         for I in 0 .. Modes'Length - 1 loop
            Phase :=
              Direction
              * (Long_Float (I) - Long_Float (Modes'Length / 2))
              * Angle (Points (Points'First + J));
            Sum :=
              Sum
              + Modes (Modes'First + I)
                * (Re => Ops.From_F64 (Fns.Cos (Phase)),
                   Im => Ops.From_F64 (Fns.Sin (Phase)));
         end loop;
         Output (Output'First + J) := Sum;
      end loop;
      return (Ok => True);
   end Nudft2_Direct;

   function Squares_Total (Std_Dev : Nd.Input_Std_Dev; N : Natural) return Real
   is
      Total : Real := 0.0;
      S     : Ty.Complex;
   begin
      for J in 0 .. N - 1 loop
         S := Dev_C (Std_Dev.Strengths, J);
         Total := Total + S.Re * S.Re + S.Im * S.Im;
      end loop;
      return Total;
   end Squares_Total;
   --  The sum of the squared real and imaginary uncertainties.

   function Moved_Total
     (Std_Dev : Nd.Input_Std_Dev; Strengths : Nd.Complex_Array) return Real
   is
      Total : Real := 0.0;
      P     : Real;
      C     : Ty.Complex;
   begin
      for J in 0 .. Strengths'Length - 1 loop
         C := Strengths (Strengths'First + J);
         P := Dev_R (Std_Dev.Points, J);
         Total := Total + P * P * (C.Re * C.Re + C.Im * C.Im);
      end loop;
      return Total;
   end Moved_Total;
   --  The sum of the squared strengths times the squared position error.

   function Nufft1_U
     (Points    : Nd.Real_Array;
      Strengths : Nd.Complex_Array;
      Std_Dev   : Nd.Input_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      Devs    : constant Status :=
        Deviations (Std_Dev, Points'Length, Points'Length);
      Lengths : constant Status :=
        Output_Len (Variance'Length, Output'Length, "variance");
      Doubled : constant Long_Long_Integer :=
        2 * Long_Long_Integer (Output'Length) + 1;
      W       : Geometry_Result;
      Plain_S : Status;
      Half    : constant Real := Ops.From_F64 (0.5);
      Total   : Real;
      Moved   : Real;
      Q       : Ty.Complex;
      K       : Real;
      Factor  : Real;
   begin
      if not Devs.Ok then
         return Devs;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      W := Work (Scratch'Length, Doubled, Eps);
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      Plain_S := Nufft1 (Points, Strengths, Exponent, Eps, Output, Scratch);
      if not Plain_S.Ok then
         return Plain_S;
      end if;
      declare
         Grid   : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
         Middle : constant Natural := Output'Length / 2;
         Table  : constant Nodes := Make_Nodes (W.Width);
      begin
         Total := Squares_Total (Std_Dev, Points'Length);
         Spread
           (Points,
            Strengths,
            Std_Dev,
            Square_Difference,
            Exponent,
            W.Width,
            Grid);
         for I in 0 .. Variance'Length - 1 loop
            Q := Coefficient (Grid, 2 * I, 2 * Middle, Table);
            Variance (Variance'First + I) :=
              (Re         => Half * (Total + Q.Re),
               Im         => Half * (Total - Q.Re),
               Covariance => Half * Q.Im);
         end loop;
         Moved := Moved_Total (Std_Dev, Strengths);
         Spread
           (Points, Strengths, Std_Dev, Moved_Square, Exponent, W.Width, Grid);
         for I in 0 .. Variance'Length - 1 loop
            Q := Coefficient (Grid, 2 * I, 2 * Middle, Table);
            K := Ops.From_F64 (Long_Float (I) - Long_Float (Middle));
            Factor := Half * K * K;
            declare
               V : Ty.Complex_Variance renames Variance (Variance'First + I);
            begin
               V.Re := V.Re + Factor * (Moved - Q.Re);
               V.Im := V.Im + Factor * (Moved + Q.Re);
               V.Covariance := V.Covariance - Factor * Q.Im;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft1_U;

   function Nufft2_U
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is
      Devs    : constant Status :=
        Deviations (Std_Dev, Modes'Length, Points'Length);
      Lengths : constant Status :=
        Output_Len (Variance'Length, Points'Length, "variance");
      Half    : constant Real := Ops.From_F64 (0.5);
      W       : Geometry_Result;
      Plain_S : Status;
      Total   : Real;
      Q       : Ty.Complex;
      D       : Ty.Complex;
   begin
      if not Devs.Ok then
         return Devs;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      Plain_S := Nufft2 (Points, Modes, Exponent, Eps, Output, Scratch);
      if not Plain_S.Ok then
         return Plain_S;
      end if;
      W := Work (Scratch'Length, Long_Long_Integer (Modes'Length), Eps);
      declare
         Grid : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
      begin
         Total := Squares_Total (Std_Dev, Modes'Length);
         Mode_Grid
           (Modes, Std_Dev, Square_Difference, Exponent, W.Width, Grid);
         for J in 0 .. Points'Length - 1 loop
            Q :=
              Interpolate
                (Ops.From_F64 (2.0 * Angle (Points (Points'First + J))),
                 Grid,
                 W.Width);
            Variance (Variance'First + J) :=
              (Re         => Half * (Total + Q.Re),
               Im         => Half * (Total - Q.Re),
               Covariance => Half * Q.Im);
         end loop;
         Mode_Grid (Modes, Std_Dev, Derivative, Exponent, W.Width, Grid);
         for J in 0 .. Points'Length - 1 loop
            D :=
              Interpolate (Points (Points'First + J), Grid, W.Width)
              * Scale_Of (Dev_R (Std_Dev.Points, J));
            declare
               V : Ty.Complex_Variance renames Variance (Variance'First + J);
            begin
               V.Re := V.Re + D.Re * D.Re;
               V.Im := V.Im + D.Im * D.Im;
               V.Covariance := V.Covariance + D.Re * D.Im;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft2_U;

end Ricemath_Nufft.Line;
