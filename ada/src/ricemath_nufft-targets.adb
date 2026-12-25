with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Nufft.Fourier;

package body Ricemath_Nufft.Targets
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package Ft is new Ricemath_Nufft.Fourier (Real, Ops, Ty, Nd);

   Pi  : constant Long_Float := Ada.Numerics.Pi;
   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   Max_Axes   : constant := 3;
   Max_Window : constant := 65;
   --  A kernel window has at most 65 cells on one axis.

   subtype Axis_Count is Natural range 0 .. Max_Axes;
   type Axes is array (1 .. Max_Axes) of Long_Float;
   type Sizes is array (1 .. Max_Axes) of Natural;
   type Window is array (0 .. Max_Window - 1) of Natural;
   type Window_Weights is array (0 .. Max_Window - 1) of Long_Float;
   type Window_Index is array (1 .. Max_Axes) of Window;
   type Window_Weight is array (1 .. Max_Axes) of Window_Weights;

   type Geometry is record
      D      : Axis_Count := 0;
      Center : Axes := [others => 0.0];
      Target : Axes := [others => 0.0];
      Step   : Axes := [others => 1.0];
      Shape  : Sizes := [others => 1];
      Fft    : Sizes := [others => 1];
      Cells  : Natural := 0;
      Modes  : Natural := 0;
      Radius : Natural := 0;
      Alpha  : Long_Float := 0.0;
      Needed : Natural := 0;
   end record;

   type Geometry_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Geometry;

         when False =>
            Failure : Error;
      end case;
   end record;

   function "+" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "*" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Fail (Item : Error) return Status
   is (Ok => False, Failure => Item);

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   function Index (V : Long_Float) return Natural;
   function Finite (V : Long_Float) return Boolean;
   function Phase (Angle : Long_Float; Exponent : Sign) return Ty.Complex;
   function Response (V, Alpha : Long_Float) return Long_Float;
   function At_Axis
     (P : Gr.Point_Array; Row : Natural; Axis : Positive) return Long_Float;
   function Dot
     (P, Q : Gr.Point_Array; I, K : Natural; D : Natural) return Long_Float;
   procedure Range_Of
     (Values : Gr.Point_Array; Axis : Positive; Mid, Half : out Long_Float);
   function Product (Shape : Sizes; D : Natural) return Long_Long_Integer;
   function Make_Geometry
     (Points, Targets : Gr.Point_Array; Eps : Real) return Geometry_Result;
   function Set_Axis
     (Points, Targets : Gr.Point_Array;
      Axis            : Positive;
      G               : in out Geometry;
      Bound           : in out Long_Float;
      Largest         : in out Natural) return Status;
   procedure Stencil
     (Position : Axes;
      Shape    : Sizes;
      G        : Geometry;
      Visit    :
        not null access procedure (Index : Natural; Weight : Long_Float));
   procedure Transform
     (Grid  : in out Nd.Complex_Array;
      Shape : Sizes;
      D     : Natural;
      Line  : in out Nd.Complex_Array;
      Expo  : Sign);
   procedure Direct_Sums
     (Points, Targets : Gr.Point_Array;
      Value           :
        not null access function (J : Natural) return Ty.Complex;
      Exponent        : Sign;
      Factor          : Long_Float;
      G               : Geometry;
      Output          :
        not null access procedure (K : Natural; Item : Ty.Complex));
   procedure Execute
     (Points, Targets : Gr.Point_Array;
      Value           :
        not null access function (J : Natural) return Ty.Complex;
      Exponent        : Sign;
      Factor          : Long_Float;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry;
      Output          :
        not null access procedure (K : Natural; Item : Ty.Complex));
   procedure Spread
     (Points   : Gr.Point_Array;
      Value    : not null access function (J : Natural) return Ty.Complex;
      Exponent : Sign;
      Factor   : Long_Float;
      Modes    : in out Nd.Complex_Array;
      G        : Geometry);
   procedure Type_Two
     (Modes    : Nd.Complex_Array;
      Grid     : in out Nd.Complex_Array;
      Line     : in out Nd.Complex_Array;
      G        : Geometry;
      Exponent : Sign);

   function Index (V : Long_Float) return Natural is
   begin
      if V < 1.0 then
         return 0;
      end if;
      return Natural (Long_Float'Truncation (V));
   end Index;
   --  The whole part of a number that is not negative.

   function Finite (V : Long_Float) return Boolean
   is (V = V and then abs V <= Long_Float'Last);

   function Phase (Angle : Long_Float; Exponent : Sign) return Ty.Complex
   is (Re => Ops.From_F64 (Fns.Cos (Angle)),
       Im =>
         Ops.From_F64
           (if Exponent = Plus then Fns.Sin (Angle) else -Fns.Sin (Angle)));
   --  e^(+-i angle).

   function Response (V, Alpha : Long_Float) return Long_Float
   is (Fns.Sqrt (Pi / Alpha) * Fns.Exp (-V * V / (4.0 * Alpha)));
   --  The Fourier integral of the Gaussian: sqrt (pi / alpha) e^(-v^2 / 4a).

   function At_Axis
     (P : Gr.Point_Array; Row : Natural; Axis : Positive) return Long_Float
   is (Ops.To_F64 (P (P'First (1) + Row, P'First (2) + Axis - 1)));

   function Dot
     (P, Q : Gr.Point_Array; I, K : Natural; D : Natural) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for A in 1 .. D loop
         Sum := Sum + At_Axis (P, I, A) * At_Axis (Q, K, A);
      end loop;
      return Sum;
   end Dot;
   --  The scalar product of row I of P and row K of Q.

   procedure Range_Of
     (Values : Gr.Point_Array; Axis : Positive; Mid, Half : out Long_Float)
   is
      Low  : Long_Float := Long_Float'Last;
      High : Long_Float := -Long_Float'Last;
      Rows : constant Natural := Values'Length (1);
   begin
      for I in 0 .. Rows - 1 loop
         Low := Long_Float'Min (Low, At_Axis (Values, I, Axis));
         High := Long_Float'Max (High, At_Axis (Values, I, Axis));
      end loop;
      if Rows = 0 then
         Mid := 0.0;
         Half := 0.0;
      else
         Mid := Low * 0.5 + High * 0.5;
         Half := High * 0.5 - Low * 0.5;
      end if;
   end Range_Of;
   --  The middle and the half width of the values on one axis.

   function Product (Shape : Sizes; D : Natural) return Long_Long_Integer is
      Total : Long_Long_Integer := 1;
   begin
      for A in 1 .. D loop
         Total := Total * Long_Long_Integer (Shape (A));
         if Total > 2**32 - 1 then
            return -1;
         end if;
      end loop;
      return Total;
   end Product;
   --  The product of the sizes, or -1 when it is 2**32 or more.

   function Set_Axis
     (Points, Targets : Gr.Point_Array;
      Axis            : Positive;
      G               : in out Geometry;
      Bound           : in out Long_Float;
      Largest         : in out Natural) return Status
   is
      X, Xr, S, Sr, H, Extent : Long_Float;
      N, Fft                  : Natural;
   begin
      Range_Of (Points, Axis, X, Xr);
      Range_Of (Targets, Axis, S, Sr);
      H :=
        (if Sr > 0.0
         then Long_Float'Min (Pi / 4.0 / Sr, Long_Float'Max (Xr, 1.0))
         else Long_Float'Max (Xr, 1.0));
      Bound := Bound + (abs X + Xr) * (abs S + Sr) * 2.0;
      if H = 0.0 or else not Finite (Bound) then
         return
           Fail
             (Invalid_Input_Error
                ("targets", "range product or phase is too large"));
      end if;
      Extent := Xr / H + Real_Of (G.Radius) + 2.0;
      if not Finite (Extent) or else Extent > Long_Float (2**30 - 1) then
         return
           Fail
             (Invalid_Input_Error
                ("targets", "range product or phase is too large"));
      end if;
      N := Index (Long_Float'Ceiling (Extent)) * 2 + 1;
      if N > 2**29 then
         --  Rust allows up to 2**32 cells; a Natural holds less.
         return Fail (Overflow_Error ("nufft3_scratch_len"));
      end if;
      Fft := 1;
      while Fft < N * 2 loop
         Fft := Fft * 2;
      end loop;
      G.Center (Axis) := X;
      G.Target (Axis) := S;
      G.Step (Axis) := H;
      G.Shape (Axis) := N;
      G.Fft (Axis) := Fft;
      Largest := Natural'Max (Largest, Fft);
      return (Ok => True);
   end Set_Axis;
   --  The center, the step and the sizes of the grids on one axis.

   function Make_Geometry
     (Points, Targets : Gr.Point_Array; Eps : Real) return Geometry_Result
   is
      D       : constant Natural := Points'Length (2);
      Scratch : constant Ln.Length_Result := Ln.Nufft_Scratch_Len (1, Eps);
      Log     : Long_Float;
      G       : Geometry;
      Bound   : Long_Float := 0.0;
      Largest : Natural := 0;
      Cells   : Long_Long_Integer;
      Modes   : Long_Long_Integer;

      function Bad (Name, Reason : String) return Geometry_Result
      is (Ok => False, Failure => Invalid_Input_Error (Name, Reason));
   begin
      if D not in 1 .. Max_Axes then
         return Bad ("points", "dimension must be 1, 2 or 3");
      end if;
      if Targets'Length (2) /= D then
         return
           (Ok      => False,
            Failure => Length_Error ("targets", D, Targets'Length (2)));
      end if;
      if not Scratch.Ok then
         return (Ok => False, Failure => Scratch.Failure);
      end if;
      for P of Points loop
         if not Ops.Is_Finite (P) then
            return Bad ("points", "must be finite");
         end if;
      end loop;
      for P of Targets loop
         if not Ops.Is_Finite (P) then
            return Bad ("targets", "must be finite");
         end if;
      end loop;
      Log := -Fns.Log (Ops.To_F64 (Eps) * 0.0001);
      G.D := D;
      G.Alpha := (Pi * Pi) / (2.0 * Log);
      G.Radius :=
        Index (Long_Float'Ceiling (Fns.Sqrt (1.25 * Log / G.Alpha))) + 1;
      for Axis in 1 .. D loop
         declare
            Done : constant Status :=
              Set_Axis (Points, Targets, Axis, G, Bound, Largest);
         begin
            if not Done.Ok then
               return (Ok => False, Failure => Done.Failure);
            end if;
         end;
      end loop;
      Cells := Product (G.Fft, D);
      Modes := Product (G.Shape, D);
      if Cells < 0 or else Modes < 0 then
         return Bad ("targets", "grid must have fewer than 2^32 cells");
      end if;
      if Cells + Modes + Long_Long_Integer (Largest)
        > Long_Long_Integer (Natural'Last)
      then
         --  Rust allows up to 2**64; the scratch must fit a Natural here.
         return
           (Ok => False, Failure => Overflow_Error ("nufft3_scratch_len"));
      end if;
      G.Cells := Natural (Cells);
      G.Modes := Natural (Modes);
      G.Needed := G.Cells + G.Modes + Largest;
      return (Ok => True, Value => G);
   end Make_Geometry;
   --  The grids of a type 3 sum: the center and the step of each axis, the
   --  kernel radius and width, and the scratch size.

   function Nufft3_Scratch_Len
     (Points, Targets : Gr.Point_Array; Eps : Real) return Ln.Length_Result
   is
      G : constant Geometry_Result := Make_Geometry (Points, Targets, Eps);
   begin
      if G.Ok then
         return (Ok => True, Value => G.Value.Needed);
      end if;
      return (Ok => False, Failure => G.Failure);
   end Nufft3_Scratch_Len;

   procedure Stencil
     (Position : Axes;
      Shape    : Sizes;
      G        : Geometry;
      Visit    :
        not null access procedure (Index : Natural; Weight : Long_Float))
   is
      Used  : constant Natural := 2 * G.Radius + 1;
      Cells : Window_Index := [others => [others => 0]];
      Wts   : Window_Weight := [others => [others => 0.0]];

      Count : array (1 .. Max_Axes) of Natural := [others => 0];
   begin
      for Axis in 1 .. G.D loop
         declare
            X      : constant Long_Float := Position (Axis);
            N      : constant Long_Float := Real_Of (Shape (Axis));
            Center : constant Long_Float := Long_Float'Floor (X);
         begin
            for K in 0 .. Used - 1 loop
               declare
                  Cell     : constant Long_Float :=
                    Center + Real_Of (K) - Real_Of (G.Radius);
                  Distance : constant Long_Float := Cell - X;
                  Sum      : constant Long_Float := Cell + N;
                  --  Rust % keeps the sign of the dividend; the whole
                  --  numbers are exact, so the integer remainder agrees.
                  Wrapped  : constant Long_Long_Integer :=
                    abs (Long_Long_Integer (Sum) rem Long_Long_Integer (N));
               begin
                  Cells (Axis) (K) := Natural (Wrapped);
                  Wts (Axis) (K) := Fns.Exp (-G.Alpha * Distance * Distance);
               end;
            end loop;
         end;
      end loop;
      --  A counter with one digit for each axis; the last axis varies
      --  fastest. The weights multiply from the first axis, as in Rust.
      loop
         declare
            Where  : Natural := 0;
            Weight : Long_Float := 1.0;
            Axis   : Natural := G.D;
         begin
            for A in 1 .. G.D loop
               Where := Where * Shape (A) + Cells (A) (Count (A));
               Weight := Weight * Wts (A) (Count (A));
            end loop;
            Visit (Where, Weight);
            while Axis >= 1 and then Count (Axis) = Used - 1 loop
               Count (Axis) := 0;
               Axis := Axis - 1;
            end loop;
            exit when Axis = 0;
            Count (Axis) := Count (Axis) + 1;
         end;
      end loop;
   end Stencil;
   --  The cells and the Gaussian weights around a position on a grid of
   --  the given shape; the last axis varies fastest.

   procedure Transform
     (Grid  : in out Nd.Complex_Array;
      Shape : Sizes;
      D     : Natural;
      Line  : in out Nd.Complex_Array;
      Expo  : Sign)
   is
      Stride : Natural := 1;
   begin
      for Axis in reverse 1 .. D loop
         declare
            N      : constant Natural := Shape (Axis);
            Blocks : constant Natural := Grid'Length / (N * Stride);
         begin
            for B in 0 .. Blocks - 1 loop
               for Offset in 0 .. Stride - 1 loop
                  for J in 0 .. N - 1 loop
                     Line (Line'First + J) :=
                       Grid
                         (Grid'First + B * N * Stride + Offset + J * Stride);
                  end loop;
                  Ft.Transform (Line (Line'First .. Line'First + N - 1), Expo);
                  for J in 0 .. N - 1 loop
                     Grid
                       (Grid'First + B * N * Stride + Offset + J * Stride) :=
                       Line (Line'First + J);
                  end loop;
               end loop;
            end loop;
            Stride := Stride * N;
         end;
      end loop;
   end Transform;
   --  A Fourier sum along each axis of a tensor grid.

   procedure Spread
     (Points   : Gr.Point_Array;
      Value    : not null access function (J : Natural) return Ty.Complex;
      Exponent : Sign;
      Factor   : Long_Float;
      Modes    : in out Nd.Complex_Array;
      G        : Geometry)
   is
      Held : Ty.Complex;
   begin
      Modes := [others => Ty.Complex_Zero];
      for J in 0 .. Points'Length (1) - 1 loop
         declare
            Shift    : Long_Float := 0.0;
            Position : Axes := [others => 0.0];
            C        : Ty.Complex;

            procedure Add (Where : Natural; Weight : Long_Float);

            procedure Add (Where : Natural; Weight : Long_Float) is
            begin
               Modes (Modes'First + Where) :=
                 Modes (Modes'First + Where)
                 + C * (Re => Ops.From_F64 (Weight), Im => 0.0);
            end Add;
         begin
            for A in 1 .. G.D loop
               declare
                  X : constant Long_Float :=
                    At_Axis (Points, J, A) - G.Center (A);
               begin
                  Shift := Shift + X * G.Target (A) * Factor;
                  Position (A) := X / G.Step (A) + Real_Of (G.Shape (A) / 2);
               end;
            end loop;
            Held := Value (J);
            C := Held * Phase (Shift, Exponent);
            Stencil (Position, G.Shape, G, Add'Access);
         end;
      end loop;
   end Spread;
   --  Spread the shifted values of the points on the small grid.

   procedure Type_Two
     (Modes    : Nd.Complex_Array;
      Grid     : in out Nd.Complex_Array;
      Line     : in out Nd.Complex_Array;
      G        : Geometry;
      Exponent : Sign) is
   begin
      Grid := [others => Ty.Complex_Zero];
      for I in 0 .. Modes'Length - 1 loop
         declare
            Flat   : Natural := I;
            Where  : Natural := 0;
            Stride : Natural := 1;
            Scale  : Long_Float := 1.0;
         begin
            for Axis in reverse 1 .. G.D loop
               declare
                  N       : constant Natural := G.Shape (Axis);
                  Fft     : constant Natural := G.Fft (Axis);
                  J       : constant Natural := Flat mod N;
                  K       : constant Long_Float :=
                    Real_Of (J) - Real_Of (N / 2);
                  Wrapped : constant Natural :=
                    (if J < N / 2 then Fft - (N / 2 - J) else J - N / 2);
               begin
                  Flat := Flat / N;
                  Where := Where + Wrapped * Stride;
                  Stride := Stride * Fft;
                  Scale := Scale / Response (Tau * K / Real_Of (Fft), G.Alpha);
               end;
            end loop;
            Grid (Grid'First + Where) :=
              Modes (Modes'First + I)
              * (Re => Ops.From_F64 (Scale), Im => 0.0);
         end;
      end loop;
      Transform (Grid, G.Fft, G.D, Line, Exponent);
   end Type_Two;
   --  Deconvolve the modes onto the Fourier grid and take its Fourier sum.

   procedure Direct_Sums
     (Points, Targets : Gr.Point_Array;
      Value           :
        not null access function (J : Natural) return Ty.Complex;
      Exponent        : Sign;
      Factor          : Long_Float;
      G               : Geometry;
      Output          :
        not null access procedure (K : Natural; Item : Ty.Complex))
   is
      M : constant Natural := Points'Length (1);
      T : constant Natural := Targets'Length (1);
   begin
      for K in 0 .. T - 1 loop
         declare
            Sum : Ty.Complex := Ty.Complex_Zero;
         begin
            for J in 0 .. M - 1 loop
               Sum :=
                 Sum
                 + Value (J)
                   * Phase
                       (Factor * Dot (Points, Targets, J, K, G.D), Exponent);
            end loop;
            Output (K, Sum);
         end;
      end loop;
   end Direct_Sums;
   --  The defining sums, for small problems.

   procedure Execute
     (Points, Targets : Gr.Point_Array;
      Value           :
        not null access function (J : Natural) return Ty.Complex;
      Exponent        : Sign;
      Factor          : Long_Float;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry;
      Output          :
        not null access procedure (K : Natural; Item : Ty.Complex))
   is
      M : constant Natural := Points'Length (1);
      T : constant Natural := Targets'Length (1);
   begin
      --  Small sums avoid the grid. Both paths use the same generated values.
      if M * T <= 4096 or else M = 0 or else T = 0 then
         Direct_Sums (Points, Targets, Value, Exponent, Factor, G, Output);
         return;
      end if;
      declare
         First : constant Natural := Scratch'First;
         Modes : Nd.Complex_Array renames
           Scratch (First .. First + G.Modes - 1);
         Grid  : Nd.Complex_Array renames
           Scratch (First + G.Modes .. First + G.Modes + G.Cells - 1);
         Line  : Nd.Complex_Array renames
           Scratch (First + G.Modes + G.Cells .. Scratch'Last);
      begin
         Spread (Points, Value, Exponent, Factor, Modes, G);
         Type_Two (Modes, Grid, Line, G, Exponent);
         for K in 0 .. T - 1 loop
            declare
               Correction : Ty.Complex := (Re => 1.0, Im => 0.0);
               Position   : Axes := [others => 0.0];
               Sum        : Ty.Complex := Ty.Complex_Zero;
               Shift      : Long_Float := 0.0;

               procedure Add (Where : Natural; Weight : Long_Float);

               procedure Add (Where : Natural; Weight : Long_Float) is
               begin
                  Sum :=
                    Sum
                    + Grid (Grid'First + Where)
                      * (Re => Ops.From_F64 (Weight), Im => 0.0);
               end Add;
            begin
               for A in 1 .. G.D loop
                  declare
                     S : constant Long_Float := At_Axis (Targets, K, A);
                     V : constant Long_Float :=
                       Factor * (S - G.Target (A)) * G.Step (A);
                     W : constant Long_Float := V / Tau + 1.0;
                  begin
                     Correction :=
                       Correction
                       * (Re => Ops.From_F64 (1.0 / Response (V, G.Alpha)),
                          Im => 0.0);
                     Position (A) :=
                       (W - Long_Float'Truncation (W)) * Real_Of (G.Fft (A));
                     Shift := Shift + S * G.Center (A) * Factor;
                  end;
               end loop;
               Stencil (Position, G.Fft, G, Add'Access);
               Output (K, Sum * Correction * Phase (Shift, Exponent));
            end;
         end loop;
      end;
   end Execute;
   --  The sums of the generated values at all targets.

   function Validate
     (Points, Targets : Gr.Point_Array;
      Strengths       : Nd.Complex_Array;
      Eps             : Real;
      Out_Length      : Natural;
      Scratch_Length  : Natural) return Geometry_Result;

   function Validate
     (Points, Targets : Gr.Point_Array;
      Strengths       : Nd.Complex_Array;
      Eps             : Real;
      Out_Length      : Natural;
      Scratch_Length  : Natural) return Geometry_Result
   is
      M : constant Natural := Points'Length (1);
      T : constant Natural := Targets'Length (1);
   begin
      if Strengths'Length /= M then
         return
           (Ok      => False,
            Failure => Length_Error ("strengths", M, Strengths'Length));
      end if;
      if Out_Length /= T then
         return (Ok => False, Failure => Length_Error ("out", T, Out_Length));
      end if;
      for C of Strengths loop
         if not (Ops.Is_Finite (C.Re) and then Ops.Is_Finite (C.Im)) then
            return
              (Ok      => False,
               Failure => Invalid_Input_Error ("strengths", "must be finite"));
         end if;
      end loop;
      declare
         G : constant Geometry_Result := Make_Geometry (Points, Targets, Eps);
      begin
         if G.Ok and then Scratch_Length < G.Value.Needed then
            return
              (Ok      => False,
               Failure =>
                 Length_Error ("scratch", G.Value.Needed, Scratch_Length));
         end if;
         return G;
      end;
   end Validate;
   --  The checks of a type 3 call, before any output is changed.

   function Nufft3
     (Points    : Gr.Point_Array;
      Strengths : Nd.Complex_Array;
      Targets   : Gr.Point_Array;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      G : constant Geometry_Result :=
        Validate
          (Points, Targets, Strengths, Eps, Output'Length, Scratch'Length);

      function Strength (J : Natural) return Ty.Complex
      is (Strengths (Strengths'First + J));

      procedure Store (K : Natural; Item : Ty.Complex);

      procedure Store (K : Natural; Item : Ty.Complex) is
      begin
         Output (Output'First + K) := Item;
      end Store;
   begin
      if not G.Ok then
         return Fail (G.Failure);
      end if;
      Execute
        (Points,
         Targets,
         Strength'Access,
         Exponent,
         1.0,
         Scratch,
         G.Value,
         Store'Access);
      return (Ok => True);
   end Nufft3;

   function Std_Row (Std_Dev : Gr.Grid_Std_Dev; J : Natural) return Natural
   is (if Std_Dev.Points_Length = 1 then 0 else J);
   --  The row of the position uncertainties for point J.

   function Std_Strength
     (Std_Dev : Gr.Grid_Std_Dev; J : Natural) return Ty.Complex
   is (if Std_Dev.Strengths_Length = 1
       then Std_Dev.Strengths (1)
       else Std_Dev.Strengths (1 + J));
   --  The strength uncertainty of point J.

   function Check_Std
     (Std_Dev : Gr.Grid_Std_Dev; Count, D : Natural) return Status;

   function Check_Std
     (Std_Dev : Gr.Grid_Std_Dev; Count, D : Natural) return Status is
   begin
      if Std_Dev.Strengths_Length /= 1
        and then Std_Dev.Strengths_Length /= Count
      then
         return
           Fail (Length_Error ("std_dev", Count, Std_Dev.Strengths_Length));
      end if;
      if Std_Dev.Points_Length /= 1 and then Std_Dev.Points_Length /= Count
      then
         return Fail (Length_Error ("std_dev", Count, Std_Dev.Points_Length));
      end if;
      if Std_Dev.Axes /= D then
         return Fail (Length_Error ("std_dev", D, Std_Dev.Axes));
      end if;
      for V of Std_Dev.Strengths loop
         if not (Ops.Is_Finite (V.Re)
                 and then Ops.Is_Finite (V.Im)
                 and then V.Re >= 0.0
                 and then V.Im >= 0.0)
         then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      for V of Std_Dev.Points loop
         if not (Ops.Is_Finite (V) and then V >= 0.0) then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Std;
   --  The uncertainty lists: one item or one for each point; not negative.

   procedure Sample_Variance
     (Points, Targets : Gr.Point_Array;
      Std_Dev         : Gr.Grid_Std_Dev;
      Exponent        : Sign;
      Variance        : in out Nd.Variance_Array;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry);

   procedure Sample_Variance
     (Points, Targets : Gr.Point_Array;
      Std_Dev         : Gr.Grid_Std_Dev;
      Exponent        : Sign;
      Variance        : in out Nd.Variance_Array;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry)
   is
      Total : Real := 0.0;

      function Squares (J : Natural) return Ty.Complex;

      function Squares (J : Natural) return Ty.Complex is
         S : constant Ty.Complex := Std_Strength (Std_Dev, J);
      begin
         return (Re => S.Re * S.Re - S.Im * S.Im, Im => 0.0);
      end Squares;

      procedure Store (K : Natural; Q : Ty.Complex);

      procedure Store (K : Natural; Q : Ty.Complex) is
         Half : constant Real := Ops.From_F64 (0.5);
      begin
         Variance (Variance'First + K) :=
           (Re         => Half * (Total + Q.Re),
            Im         => Half * (Total - Q.Re),
            Covariance => Half * Q.Im);
      end Store;
   begin
      for J in 0 .. Points'Length (1) - 1 loop
         declare
            S : constant Ty.Complex := Std_Strength (Std_Dev, J);
         begin
            Total := Total + S.Re * S.Re + S.Im * S.Im;
         end;
      end loop;
      Execute
        (Points,
         Targets,
         Squares'Access,
         Exponent,
         2.0,
         Scratch,
         G,
         Store'Access);
   end Sample_Variance;
   --  The part of the variance from the strength uncertainties.

   procedure Position_Variance
     (Points, Targets : Gr.Point_Array;
      Strengths       : Nd.Complex_Array;
      Std_Dev         : Gr.Grid_Std_Dev;
      Exponent        : Sign;
      Variance        : in out Nd.Variance_Array;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry);

   procedure Position_Variance
     (Points, Targets : Gr.Point_Array;
      Strengths       : Nd.Complex_Array;
      Std_Dev         : Gr.Grid_Std_Dev;
      Exponent        : Sign;
      Variance        : in out Nd.Variance_Array;
      Scratch         : in out Nd.Complex_Array;
      G               : Geometry) is
   begin
      for Axis in 1 .. G.D loop
         declare
            Total : Real := 0.0;

            function Moved (J : Natural) return Ty.Complex;

            function Moved (J : Natural) return Ty.Complex is
               P : constant Real :=
                 Std_Dev.Points (1 + Std_Row (Std_Dev, J), Axis);
               C : constant Ty.Complex := Strengths (Strengths'First + J);
            begin
               return C * (Re => P, Im => 0.0);
            end Moved;

            function Squared (J : Natural) return Ty.Complex;

            function Squared (J : Natural) return Ty.Complex is
               V : constant Ty.Complex := Moved (J);
            begin
               return V * V;
            end Squared;

            procedure Store (K : Natural; Q : Ty.Complex);

            procedure Store (K : Natural; Q : Ty.Complex) is
               S    : constant Real :=
                 Targets (Targets'First (1) + K, Targets'First (2) + Axis - 1);
               Half : constant Real := S * S * Ops.From_F64 (0.5);
               To   : Ty.Complex_Variance renames
                 Variance (Variance'First + K);
            begin
               To.Re := To.Re + Half * (Total - Q.Re);
               To.Im := To.Im + Half * (Total + Q.Re);
               To.Covariance := To.Covariance - Half * Q.Im;
            end Store;
         begin
            for J in 0 .. Points'Length (1) - 1 loop
               declare
                  V : constant Ty.Complex := Moved (J);
               begin
                  Total := Total + V.Re * V.Re + V.Im * V.Im;
               end;
            end loop;
            Execute
              (Points,
               Targets,
               Squared'Access,
               Exponent,
               2.0,
               Scratch,
               G,
               Store'Access);
         end;
      end loop;
   end Position_Variance;
   --  The part of the variance from the position uncertainties, one axis
   --  after the other (first derivative).

   function Nufft3_U
     (Points    : Gr.Point_Array;
      Strengths : Nd.Complex_Array;
      Targets   : Gr.Point_Array;
      Std_Dev   : Gr.Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      G : constant Geometry_Result :=
        Validate
          (Points, Targets, Strengths, Eps, Output'Length, Scratch'Length);
   begin
      if not G.Ok then
         return Fail (G.Failure);
      end if;
      declare
         Listed  : constant Status :=
           Check_Std (Std_Dev, Points'Length (1), G.Value.D);
         Lengths : constant Status :=
           Ln.Output_Len (Variance'Length, Targets'Length (1), "variance");
      begin
         if not Listed.Ok then
            return Listed;
         end if;
         if not Lengths.Ok then
            return Lengths;
         end if;
      end;
      declare
         function Strength (J : Natural) return Ty.Complex
         is (Strengths (Strengths'First + J));

         procedure Store (K : Natural; Item : Ty.Complex);

         procedure Store (K : Natural; Item : Ty.Complex) is
         begin
            Output (Output'First + K) := Item;
         end Store;
      begin
         Execute
           (Points,
            Targets,
            Strength'Access,
            Exponent,
            1.0,
            Scratch,
            G.Value,
            Store'Access);
      end;
      Sample_Variance
        (Points, Targets, Std_Dev, Exponent, Variance, Scratch, G.Value);
      Position_Variance
        (Points,
         Targets,
         Strengths,
         Std_Dev,
         Exponent,
         Variance,
         Scratch,
         G.Value);
      return (Ok => True);
   end Nufft3_U;

end Ricemath_Nufft.Targets;
