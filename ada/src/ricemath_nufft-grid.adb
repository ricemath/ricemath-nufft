with Ricemath_Nufft.Fourier;
with Ricemath_Nufft.Line;

package body Ricemath_Nufft.Grid
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
   package Ft is new Ricemath_Nufft.Fourier (Real, Ops, Ty, Nd);

   Grid_Name : constant String := "nufft_grid_scratch_len";

   type Geom is record
      Dim      : Natural := 0;
      Shape    : Shape_Array (1 .. 3) := [others => 0];
      Lengths  : Shape_Array (1 .. 3) := [others => 0];
      Width    : Natural := 0;
      Cells    : Natural := 0;
      Line_Len : Natural := 0;
      Table    : Ln.Nodes;
   end record;
   --  Tensor work geometry, including doubled frequencies for the
   --  uncertainty sums. Unused axes hold 0.

   type Geometry_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Geom;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Size_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Long_Long_Integer := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Freq is array (1 .. 3) of Long_Float;
   --  A vector of signed frequencies.

   type Tap_Set is array (1 .. 3) of Ln.Taps;
   --  The cached one-dimensional stencils of one point.

   type Kind is (Plain, Square_Difference, Position_One, Position_Two);
   --  How a grid value comes from the inputs.

   function Scale_Of (V : Real) return Ty.Complex;

   function Fail (Item : Error) return Status;

   function Count (Shape : Shape_Array) return Size_Result;

   function Modes_Of (N : Long_Long_Integer) return Natural;

   function Geometry (Shape : Shape_Array; Eps : Real) return Geometry_Result;

   function Length_Check
     (Found, Expected : Natural; Name : String) return Status;

   function Validate
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Eps      : Real;
      Out_Len  : Natural;
      Scratch  : Natural;
      Type_One : Boolean) return Geometry_Result;

   function Frequency (Flat : Natural; G : Geom) return Freq;

   procedure Coefficient
     (K      : Freq;
      G      : Geom;
      Factor : Long_Float;
      Index  : out Natural;
      Scale  : out Long_Float);

   function Cell_Count (G : Geom) return Natural;

   procedure Taps_Of
     (Points : Point_Array;
      J      : Natural;
      G      : Geom;
      Factor : Long_Float;
      Set    : out Tap_Set);

   procedure Tap_Cell
     (Set    : Tap_Set;
      G      : Geom;
      Flat   : Natural;
      Index  : out Natural;
      Weight : out Real);

   procedure Transform
     (Scratch : in out Nd.Complex_Array; G : Geom; Exponent : Sign);

   function Dev_C (List : Nd.Complex_Array; I : Natural) return Ty.Complex;

   function Dev_R (List : Point_Array; I, Axis : Natural) return Real;

   function Generated
     (What   : Kind;
      J      : Natural;
      Axis   : Natural;
      G      : Geom;
      Values : Nd.Complex_Array;
      Dev_S  : Nd.Complex_Array;
      Dev_P  : Point_Array) return Ty.Complex;

   procedure Spread
     (Points   : Point_Array;
      What     : Kind;
      Axis     : Natural;
      Values   : Nd.Complex_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Scratch  : in out Nd.Complex_Array);

   procedure Mode_Grid
     (What     : Kind;
      Axis     : Natural;
      Values   : Nd.Complex_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Scratch  : in out Nd.Complex_Array);

   function Read
     (Scratch : Nd.Complex_Array; K : Freq; G : Geom; Factor : Long_Float)
      return Ty.Complex;

   function Interpolate
     (Points  : Point_Array;
      J       : Natural;
      Scratch : Nd.Complex_Array;
      G       : Geom;
      Factor  : Long_Float) return Ty.Complex;

   procedure Execute
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Exponent : Sign;
      G        : Geom;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array);

   function Deviations
     (Dev_S : Nd.Complex_Array; Dev_P : Point_Array; Samples, Points : Natural)
      return Status;

   procedure Sample_Variance
     (Points   : Point_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Type_One : Boolean;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array);

   procedure Positions_One
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array);

   procedure Positions_Two
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array);

   function Run
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Exponent : Sign;
      Eps      : Real;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status;

   function Run_U
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status;

   function "+" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "*" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Scale_Of (V : Real) return Ty.Complex
   is (Re => V, Im => 0.0);
   --  A real factor as a complex number.

   function Fail (Item : Error) return Status
   is (Ok => False, Failure => Item);

   function Count (Shape : Shape_Array) return Size_Result is
      N : Long_Long_Integer := 1;
   begin
      if Shape'Length < 2
        or else Shape'Length > 3
        or else (for some V of Shape => V = 0)
      then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("shape", "needs two or three nonzero axes"));
      end if;
      for V of Shape loop
         N := N * Long_Long_Integer (V);
         if N > 4_294_967_295 then
            return (Ok => False, Failure => Overflow_Error (Grid_Name));
         end if;
      end loop;
      return (Ok => True, Value => N);
   end Count;
   --  Checked product of the axis sizes.

   function Modes_Of (N : Long_Long_Integer) return Natural
   is (Natural (Long_Long_Integer'Min (N, Long_Long_Integer (Natural'Last))));
   --  A count as a Natural, cut at the largest Natural.

   function Geometry (Shape : Shape_Array; Eps : Real) return Geometry_Result
   is
      C         : constant Size_Result := Count (Shape);
      G         : Geom;
      Cells     : Long_Long_Integer := 1;
      Threshold : Long_Float := 0.1;
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      G.Dim := Shape'Length;
      for A in 1 .. G.Dim loop
         G.Shape (A) := Shape (Shape'First + A - 1);
         declare
            Doubled : constant Long_Long_Integer :=
              2 * Long_Long_Integer (G.Shape (A)) + 1;
            L       : constant Ln.Length_Result :=
              Ln.Nufft_Scratch_Len (Modes_Of (Doubled), Eps);
         begin
            if not L.Ok then
               return (Ok => False, Failure => L.Failure);
            end if;
            G.Lengths (A) := L.Value;
            if Cells
              > Long_Long_Integer (Natural'Last) / Long_Long_Integer (L.Value)
            then
               return (Ok => False, Failure => Overflow_Error (Grid_Name));
            end if;
            Cells := Cells * Long_Long_Integer (L.Value);
            G.Line_Len := Natural'Max (G.Line_Len, L.Value);
         end;
      end loop;
      G.Cells := Natural (Cells);
      G.Width := 7;
      while Threshold > Ops.To_F64 (Eps) * 1.000_001 loop
         Threshold := Threshold * 0.1;
         G.Width := G.Width + 1;
      end loop;
      G.Table := Ln.Make_Nodes (G.Width);
      return (Ok => True, Value => G);
   end Geometry;
   --  Select a kernel width and the oversampled tensor sizes.

   function Nufft_Grid_Scratch_Len
     (Shape : Shape_Array; Eps : Real) return Length_Result
   is
      G : constant Geometry_Result := Geometry (Shape, Eps);
   begin
      if not G.Ok then
         return (Ok => False, Failure => G.Failure);
      end if;
      if G.Value.Cells > Natural'Last - G.Value.Line_Len then
         return (Ok => False, Failure => Overflow_Error (Grid_Name));
      end if;
      return (Ok => True, Value => G.Value.Cells + G.Value.Line_Len);
   end Nufft_Grid_Scratch_Len;

   function Length_Check
     (Found, Expected : Natural; Name : String) return Status
   is (if Found = Expected
       then (Ok => True)
       else Fail (Length_Error (Name, Expected, Found)));
   --  Validate an exact length.

   function Validate
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Eps      : Real;
      Out_Len  : Natural;
      Scratch  : Natural;
      Type_One : Boolean) return Geometry_Result
   is
      Name    : constant String := (if Type_One then "strengths" else "modes");
      C       : constant Size_Result := Count (Shape);
      Samples : constant Natural := Points'Length (1);
      Needed  : Length_Result;
      Check   : Status;
   begin
      if Points'Length (2) /= Shape'Length then
         return
           (Ok      => False,
            Failure =>
              Length_Error ("points", Shape'Length, Points'Length (2)));
      end if;
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      Check :=
        Length_Check
          (Values'Length,
           (if Type_One then Samples else Modes_Of (C.Value)),
           Name);
      if Check.Ok then
         Check :=
           Length_Check
             (Out_Len,
              (if Type_One then Modes_Of (C.Value) else Samples),
              "out");
      end if;
      if not Check.Ok then
         return (Ok => False, Failure => Check.Failure);
      end if;
      if (for some P of Points => not Ops.Is_Finite (P)) then
         return
           (Ok      => False,
            Failure => Invalid_Input_Error ("points", "must be finite"));
      end if;
      if (for some V of Values =>
            not Ops.Is_Finite (V.Re) or else not Ops.Is_Finite (V.Im))
      then
         return
           (Ok      => False,
            Failure => Invalid_Input_Error (Name, "must be finite"));
      end if;
      Needed := Nufft_Grid_Scratch_Len (Shape, Eps);
      if not Needed.Ok then
         return (Ok => False, Failure => Needed.Failure);
      end if;
      if Scratch < Needed.Value then
         return
           (Ok      => False,
            Failure => Length_Error ("scratch", Needed.Value, Scratch));
      end if;
      return Geometry (Shape, Eps);
   end Validate;
   --  All checks precede output writes.

   function Frequency (Flat : Natural; G : Geom) return Freq is
      K : Freq := [others => 0.0];
      F : Natural := Flat;
      N : Natural;
   begin
      for A in reverse 1 .. G.Dim loop
         N := G.Shape (A);
         K (A) := Long_Float (F mod N) - Long_Float (N / 2);
         F := F / N;
      end loop;
      return K;
   end Frequency;
   --  A flat rising mode as a vector of signed frequencies.

   procedure Coefficient
     (K      : Freq;
      G      : Geom;
      Factor : Long_Float;
      Index  : out Natural;
      Scale  : out Long_Float)
   is
      Resp     : Long_Float := 1.0;
      V        : Long_Float;
      N        : Natural;
      Absolute : Natural;
   begin
      Index := 0;
      for A in 1 .. G.Dim loop
         N := G.Lengths (A);
         V := K (A) * Factor;
         Absolute := Natural (Long_Float'Truncation (abs V));
         Index := Index * N + (if V < 0.0 then N - Absolute else Absolute);
         Resp := Resp * Ln.Response (V, N, G.Table);
      end loop;
      Scale := 1.0 / Resp;
   end Coefficient;
   --  Wrapped tensor index and deconvolution factor for one mode.

   function Cell_Count (G : Geom) return Natural
   is (case G.Dim is
         when 2      => (G.Width + 1)**2,
         when others => (G.Width + 1)**3);
   --  The number of cells in the tensor stencil of one point.

   procedure Taps_Of
     (Points : Point_Array;
      J      : Natural;
      G      : Geom;
      Factor : Long_Float;
      Set    : out Tap_Set) is
   begin
      Set := [others => <>];
      for A in 1 .. G.Dim loop
         Ln.Stencil
           (Ops.From_F64
              (Ln.Angle
                 (Points (Points'First (1) + J, Points'First (2) + A - 1))
               * Factor),
            G.Lengths (A),
            G.Width,
            Set (A));
      end loop;
   end Taps_Of;
   --  The stencil of each axis for point J, the angle scaled by Factor.

   procedure Tap_Cell
     (Set    : Tap_Set;
      G      : Geom;
      Flat   : Natural;
      Index  : out Natural;
      Weight : out Real)
   is
      Digits_Of : array (1 .. 3) of Natural := [others => 0];
      Rest      : Natural := Flat;
   begin
      for A in reverse 1 .. G.Dim loop
         Digits_Of (A) := Rest mod (G.Width + 1);
         Rest := Rest / (G.Width + 1);
      end loop;
      Index := 0;
      Weight := 1.0;
      for A in 1 .. G.Dim loop
         Index := Index * G.Lengths (A) + Set (A).Index (Digits_Of (A));
         Weight := Weight * Set (A).Weight (Digits_Of (A));
      end loop;
   end Tap_Cell;
   --  One cell of the tensor product of the axis stencils, first axis
   --  outermost.

   procedure Transform
     (Scratch : in out Nd.Complex_Array; G : Geom; Exponent : Sign)
   is
      Base   : constant Integer := Scratch'First;
      Work   : constant Integer := Base + G.Cells;
      Stride : Natural := 1;
      Len    : Natural;
   begin
      for A in reverse 1 .. G.Dim loop
         Len := G.Lengths (A);
         for Block in 0 .. G.Cells / (Len * Stride) - 1 loop
            for Offset in 0 .. Stride - 1 loop
               for J in 0 .. Len - 1 loop
                  Scratch (Work + J) :=
                    Scratch
                      (Base + Block * Len * Stride + Offset + J * Stride);
               end loop;
               Ft.Transform (Scratch (Work .. Work + Len - 1), Exponent);
               for J in 0 .. Len - 1 loop
                  Scratch
                    (Base + Block * Len * Stride + Offset + J * Stride) :=
                    Scratch (Work + J);
               end loop;
            end loop;
         end loop;
         Stride := Stride * Len;
      end loop;
   end Transform;
   --  Fourier sum along each axis; the last axis first. The line buffer
   --  follows the grid in Scratch.

   function Dev_C (List : Nd.Complex_Array; I : Natural) return Ty.Complex is
      Pos : constant Natural := (if List'Length = 1 then 0 else I);
   begin
      if Pos < List'Length then
         return List (List'First + Pos);
      end if;
      return Ty.Complex_Zero;
   end Dev_C;
   --  Broadcast a validated uncertainty list.

   function Dev_R (List : Point_Array; I, Axis : Natural) return Real is
      Pos : constant Natural := (if List'Length (1) = 1 then 0 else I);
   begin
      if Pos < List'Length (1) and then Axis < List'Length (2) then
         return List (List'First (1) + Pos, List'First (2) + Axis);
      end if;
      return 0.0;
   end Dev_R;
   --  The uncertainty of axis Axis (from 0) of point I, broadcast.

   function Generated
     (What   : Kind;
      J      : Natural;
      Axis   : Natural;
      G      : Geom;
      Values : Nd.Complex_Array;
      Dev_S  : Nd.Complex_Array;
      Dev_P  : Point_Array) return Ty.Complex
   is
      C : constant Ty.Complex :=
        (if J < Values'Length
         then Values (Values'First + J)
         else Ty.Complex_Zero);
      S : Ty.Complex;
      P : Real;
      K : Real;
   begin
      case What is
         when Plain             =>
            return C;

         when Square_Difference =>
            S := Dev_C (Dev_S, J);
            return (Re => S.Re * S.Re - S.Im * S.Im, Im => 0.0);

         when Position_One      =>
            P := Dev_R (Dev_P, J, Axis);
            return
              (Re => (C.Im * C.Im - C.Re * C.Re) * P * P,
               Im => -Ops.From_F64 (2.0) * C.Re * C.Im * P * P);

         when Position_Two      =>
            K := Ops.From_F64 (Frequency (J, G) (Axis + 1));
            return (Re => -K * C.Im, Im => K * C.Re);
      end case;
   end Generated;
   --  The complex number that goes into the grid for input J.

   procedure Spread
     (Points   : Point_Array;
      What     : Kind;
      Axis     : Natural;
      Values   : Nd.Complex_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Scratch  : in out Nd.Complex_Array)
   is
      Set    : Tap_Set;
      C      : Ty.Complex;
      Index  : Natural;
      Weight : Real;
      Cell   : Natural;
   begin
      Scratch (Scratch'First .. Scratch'First + G.Cells - 1) :=
        [others => Ty.Complex_Zero];
      for J in 0 .. Points'Length (1) - 1 loop
         C := Generated (What, J, Axis, G, Values, Dev_S, Dev_P);
         Taps_Of (Points, J, G, 1.0, Set);
         for Flat in 0 .. Cell_Count (G) - 1 loop
            Tap_Cell (Set, G, Flat, Index, Weight);
            Cell := Scratch'First + Index;
            Scratch (Cell) := Scratch (Cell) + C * Scale_Of (Weight);
         end loop;
      end loop;
      Transform (Scratch, G, Exponent);
   end Spread;
   --  Spread generated strengths, then take each axis Fourier sum.

   procedure Mode_Grid
     (What     : Kind;
      Axis     : Natural;
      Values   : Nd.Complex_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Scratch  : in out Nd.Complex_Array)
   is
      Index : Natural;
      Scale : Long_Float;
      Modes : Natural := 1;
   begin
      for A in 1 .. G.Dim loop
         Modes := Modes * G.Shape (A);
      end loop;
      Scratch (Scratch'First .. Scratch'First + G.Cells - 1) :=
        [others => Ty.Complex_Zero];
      for I in 0 .. Modes - 1 loop
         Coefficient (Frequency (I, G), G, 1.0, Index, Scale);
         Scratch (Scratch'First + Index) :=
           Generated (What, I, Axis, G, Values, Dev_S, Dev_P)
           * Scale_Of (Ops.From_F64 (Scale));
      end loop;
      Transform (Scratch, G, Exponent);
   end Mode_Grid;
   --  Fill deconvolved modes, then take each axis Fourier sum.

   function Read
     (Scratch : Nd.Complex_Array; K : Freq; G : Geom; Factor : Long_Float)
      return Ty.Complex
   is
      Index : Natural;
      Scale : Long_Float;
   begin
      Coefficient (K, G, Factor, Index, Scale);
      return Scratch (Scratch'First + Index) * Scale_Of (Ops.From_F64 (Scale));
   end Read;
   --  Read one Fourier coefficient after spreading.

   function Interpolate
     (Points  : Point_Array;
      J       : Natural;
      Scratch : Nd.Complex_Array;
      G       : Geom;
      Factor  : Long_Float) return Ty.Complex
   is
      Set    : Tap_Set;
      Sum    : Ty.Complex := Ty.Complex_Zero;
      Index  : Natural;
      Weight : Real;
   begin
      Taps_Of (Points, J, G, Factor, Set);
      for Flat in 0 .. Cell_Count (G) - 1 loop
         Tap_Cell (Set, G, Flat, Index, Weight);
         Sum := Sum + Scratch (Scratch'First + Index) * Scale_Of (Weight);
      end loop;
      return Sum;
   end Interpolate;
   --  Interpolate a point from a periodic tensor grid.

   procedure Execute
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Exponent : Sign;
      G        : Geom;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array)
   is
      None_S : constant Nd.Complex_Array (1 .. 0) := [];
      None_P : constant Point_Array (1 .. 0, 1 .. 1) :=
        (1 .. 0 => (1 .. 1 => 0.0));
   begin
      if Type_One then
         Spread
           (Points, Plain, 0, Values, None_S, None_P, Exponent, G, Scratch);
         for I in 0 .. Output'Length - 1 loop
            Output (Output'First + I) :=
              Read (Scratch, Frequency (I, G), G, 1.0);
         end loop;
      else
         Mode_Grid (Plain, 0, Values, None_S, None_P, Exponent, G, Scratch);
         for J in 0 .. Output'Length - 1 loop
            Output (Output'First + J) :=
              Interpolate (Points, J, Scratch, G, 1.0);
         end loop;
      end if;
   end Execute;
   --  Common value transform. Geometry has been validated.

   function Deviations
     (Dev_S : Nd.Complex_Array; Dev_P : Point_Array; Samples, Points : Natural)
      return Status
   is
      Check : Status := Length_Check (Dev_S'Length, Samples, "std_dev");
   begin
      if Dev_S'Length = 1 then
         Check := (Ok => True);
      end if;
      if Check.Ok and then Dev_P'Length (1) /= 1 then
         Check := Length_Check (Dev_P'Length (1), Points, "std_dev");
      end if;
      if not Check.Ok then
         return Check;
      end if;
      if (for some V of Dev_S =>
            not (Ops.Is_Finite (V.Re) and then V.Re >= 0.0)
            or else not (Ops.Is_Finite (V.Im) and then V.Im >= 0.0))
        or else (for some V of Dev_P =>
                   not (Ops.Is_Finite (V) and then V >= 0.0))
      then
         return
           Fail
             (Invalid_Input_Error
                ("std_dev", "must be finite and not negative"));
      end if;
      return (Ok => True);
   end Deviations;
   --  Validate both uncertainty lists with the shared argument name.

   procedure Sample_Variance
     (Points   : Point_Array;
      Dev_S    : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Type_One : Boolean;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array)
   is
      None_V  : constant Nd.Complex_Array (1 .. 0) := [];
      Samples : Natural := Points'Length (1);
      Total   : Real := 0.0;
      Half    : constant Real := Ops.From_F64 (0.5);
      S       : Ty.Complex;
      Q       : Ty.Complex;
   begin
      if not Type_One then
         Samples := 1;
         for A in 1 .. G.Dim loop
            Samples := Samples * G.Shape (A);
         end loop;
      end if;
      for J in 0 .. Samples - 1 loop
         S := Dev_C (Dev_S, J);
         Total := Total + S.Re * S.Re + S.Im * S.Im;
      end loop;
      if Type_One then
         Spread
           (Points,
            Square_Difference,
            0,
            None_V,
            Dev_S,
            Dev_P,
            Exponent,
            G,
            Scratch);
      else
         Mode_Grid
           (Square_Difference, 0, None_V, Dev_S, Dev_P, Exponent, G, Scratch);
      end if;
      for I in 0 .. Variance'Length - 1 loop
         if Type_One then
            Q := Read (Scratch, Frequency (I, G), G, 2.0);
         elsif I < Points'Length (1) then
            Q := Interpolate (Points, I, Scratch, G, 2.0);
         else
            Q := Ty.Complex_Zero;
         end if;
         Variance (Variance'First + I) :=
           (Re         => Half * (Total + Q.Re),
            Im         => Half * (Total - Q.Re),
            Covariance => Half * Q.Im);
      end loop;
   end Sample_Variance;
   --  Propagate independent sample errors through a doubled Fourier
   --  transform.

   procedure Positions_One
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array)
   is
      None_S : constant Nd.Complex_Array (1 .. 0) := [];
      Total  : Real;
      P      : Real;
      Q      : Ty.Complex;
      K      : Freq;
      V      : Real;
      Factor : Real;
      Item   : Natural;
   begin
      for Axis in 0 .. G.Dim - 1 loop
         Total := 0.0;
         Spread
           (Points,
            Position_One,
            Axis,
            Values,
            None_S,
            Dev_P,
            Exponent,
            G,
            Scratch);
         for J in 0 .. Values'Length - 1 loop
            P := Dev_R (Dev_P, J, Axis);
            Total :=
              Total
              + (Values (Values'First + J).Re
                 * Values (Values'First + J).Re
                 + Values (Values'First + J).Im * Values (Values'First + J).Im)
                * P
                * P;
         end loop;
         for I in 0 .. Variance'Length - 1 loop
            Item := Variance'First + I;
            K := Frequency (I, G);
            Q := Read (Scratch, K, G, 2.0);
            V := Ops.From_F64 (K (Axis + 1));
            Factor := V * V * Ops.From_F64 (0.5);
            Variance (Item).Re := Variance (Item).Re + Factor * (Total + Q.Re);
            Variance (Item).Im := Variance (Item).Im + Factor * (Total - Q.Re);
            Variance (Item).Covariance :=
              Variance (Item).Covariance + Factor * Q.Im;
         end loop;
      end loop;
   end Positions_One;
   --  Type 1 position covariance uses two doubled-frequency sums per axis.

   procedure Positions_Two
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Dev_P    : Point_Array;
      Exponent : Sign;
      G        : Geom;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array)
   is
      None_S : constant Nd.Complex_Array (1 .. 0) := [];
      P      : Real;
      D      : Ty.Complex;
      Item   : Natural;
   begin
      for Axis in 0 .. G.Dim - 1 loop
         Mode_Grid
           (Position_Two, Axis, Values, None_S, Dev_P, Exponent, G, Scratch);
         for J in 0 .. Natural'Min (Points'Length (1), Variance'Length) - 1
         loop
            P := Dev_R (Dev_P, J, Axis);
            D := Interpolate (Points, J, Scratch, G, 1.0) * Scale_Of (P);
            Item := Variance'First + J;
            Variance (Item).Re := Variance (Item).Re + D.Re * D.Re;
            Variance (Item).Im := Variance (Item).Im + D.Im * D.Im;
            Variance (Item).Covariance :=
              Variance (Item).Covariance + D.Re * D.Im;
         end loop;
      end loop;
   end Positions_Two;
   --  Type 2 position covariance transforms one derivative per axis.

   function Run
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Exponent : Sign;
      Eps      : Real;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is
      V : constant Geometry_Result :=
        Validate
          (Points,
           Values,
           Shape,
           Eps,
           Output'Length,
           Scratch'Length,
           Type_One);
   begin
      if not V.Ok then
         return Fail (V.Failure);
      end if;
      Execute (Points, Values, Exponent, V.Value, Type_One, Output, Scratch);
      return (Ok => True);
   end Run;
   --  The value transforms: validate, then execute.

   function Run_U
     (Points   : Point_Array;
      Values   : Nd.Complex_Array;
      Shape    : Shape_Array;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Type_One : Boolean;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is
      V     : constant Geometry_Result :=
        Validate
          (Points,
           Values,
           Shape,
           Eps,
           Output'Length,
           Scratch'Length,
           Type_One);
      Check : Status;
   begin
      if not V.Ok then
         return Fail (V.Failure);
      end if;
      if Std_Dev.Axes /= Shape'Length then
         return Fail (Length_Error ("std_dev", Shape'Length, Std_Dev.Axes));
      end if;
      Check :=
        Deviations
          (Std_Dev.Strengths,
           Std_Dev.Points,
           Values'Length,
           Points'Length (1));
      if Check.Ok then
         Check := Length_Check (Variance'Length, Output'Length, "variance");
      end if;
      if not Check.Ok then
         return Check;
      end if;
      Execute (Points, Values, Exponent, V.Value, Type_One, Output, Scratch);
      Sample_Variance
        (Points,
         Std_Dev.Strengths,
         Std_Dev.Points,
         Exponent,
         V.Value,
         Type_One,
         Variance,
         Scratch);
      if Type_One then
         Positions_One
           (Points,
            Values,
            Std_Dev.Points,
            Exponent,
            V.Value,
            Variance,
            Scratch);
      else
         Positions_Two
           (Points,
            Values,
            Std_Dev.Points,
            Exponent,
            V.Value,
            Variance,
            Scratch);
      end if;
      return (Ok => True);
   end Run_U;
   --  The uncertainty transforms: validate, check the lists, execute.

   function Nufft1_2D
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_2;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is (Run (Points, Strengths, Shape, Exponent, Eps, True, Output, Scratch));

   function Nufft1_2D_U
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_2;
      Std_Dev   : Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is (Run_U
         (Points,
          Strengths,
          Shape,
          Std_Dev,
          Exponent,
          Eps,
          True,
          Output,
          Variance,
          Scratch));

   function Nufft2_2D
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_2;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is (Run (Points, Modes, Shape, Exponent, Eps, False, Output, Scratch));

   function Nufft2_2D_U
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_2;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is (Run_U
         (Points,
          Modes,
          Shape,
          Std_Dev,
          Exponent,
          Eps,
          False,
          Output,
          Variance,
          Scratch));

   function Nufft1_3D
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_3;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is (Run (Points, Strengths, Shape, Exponent, Eps, True, Output, Scratch));

   function Nufft1_3D_U
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_3;
      Std_Dev   : Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is (Run_U
         (Points,
          Strengths,
          Shape,
          Std_Dev,
          Exponent,
          Eps,
          True,
          Output,
          Variance,
          Scratch));

   function Nufft2_3D
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_3;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is (Run (Points, Modes, Shape, Exponent, Eps, False, Output, Scratch));

   function Nufft2_3D_U
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_3;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status
   is (Run_U
         (Points,
          Modes,
          Shape,
          Std_Dev,
          Exponent,
          Eps,
          False,
          Output,
          Variance,
          Scratch));

end Ricemath_Nufft.Grid;
