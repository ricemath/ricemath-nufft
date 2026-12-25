with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Grid;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Grid_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft;
   use Ricemath_Nufft_Replay;

   package Lf is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   type U32 is mod 2**32;

   function Random (Seed : in out U32) return Long_Float;
   --  The fixed generator of tests/grid.rs, from -1 to 1.

   function Random (Seed : in out U32) return Long_Float is
   begin
      Seed := Seed * 1_664_525 + 1_013_904_223;
      return Long_Float (Seed) / 4_294_967_295.0 * 2.0 - 1.0;
   end Random;

   generic
      type Real is digits <>;
      Replay_Eps : Long_Float;
      Power_Max : Positive;
   package Cases is
      procedure Replay;
      --  Every fixture row of type1_2d, type2_2d, type1_3d and type2_3d.
      procedure Rules;
      --  The ports of the Rust tests of the grid sums.
   private
      pragma
        Warnings
          (Off,
           "formal parameter",
           Reason =>
             "A Tolerance has a fixed profile; a limit may skip a part");
      function Fast_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Scale_Limit (10.0, Replay_Eps, R));
      --  The limit of tests/grid.rs: 10 * eps * scale.

      pragma Warnings (On, "formal parameter");

      Fast_Tol : constant Tolerance := Fast_Limit'Access;
   end Cases;

   package body Cases is

      package Ops is new Ricemath_Nufft.Float_Ops (Real);
      package Ty is new Ricemath_Nufft.Types (Real);
      package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
      package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
      package Gr is new Ricemath_Nufft.Grid (Real, Ops, Ty, Nd);

      function Arg (R : Row; I : Positive) return String;

      function Numbers (Text : String) return Float_Vectors.Vector;

      function Points_Of
        (Text : String; Axes : Positive) return Gr.Point_Array;

      function Complexes (Text : String) return Nd.Complex_Array;

      function Special (Text : String) return Real;

      function Eps_Of (Value : Long_Float) return Real;

      function Named (Item : Status; Name : String) return Boolean;

      function Scratch_For (Shape : Gr.Shape_Array; Eps : Real) return Natural;

      procedure Check (R : Row; Items : Nd.Complex_Array);

      function Modes_Of (Shape : Gr.Shape_Array) return Natural;

      function Run
        (Axes     : Positive;
         Type_2   : Boolean;
         Points   : Gr.Point_Array;
         Values   : Nd.Complex_Array;
         Shape    : Gr.Shape_Array;
         Exponent : Sign;
         Eps      : Real;
         Output   : in out Nd.Complex_Array;
         Scratch  : in out Nd.Complex_Array) return Status;

      procedure Replay_One (R : Row; Axes : Positive; Type_2 : Boolean);

      procedure Center;

      procedure Direct_Sums (Axes : Positive; Shape : Gr.Shape_Array);

      procedure Errors;

      procedure Uncertain;

      procedure Variance_Positive;

      use type Nd.Complex_Array;
      use type Ty.Complex;

      Zero : constant Ty.Complex := Ty.Complex_Zero;

      function Arg (R : Row; I : Positive) return String
      is (To_String (R.Args (I)));

      function Numbers (Text : String) return Float_Vectors.Vector is
         Items : Float_Vectors.Vector;
      begin
         Assert (List (Text, Items), "a list of numbers");
         return Items;
      end Numbers;

      function Points_Of (Text : String; Axes : Positive) return Gr.Point_Array
      is
         Items  : constant Float_Vectors.Vector := Numbers (Text);
         Count  : constant Natural := Natural (Items.Length) / Axes;
         Result : Gr.Point_Array (1 .. Count, 1 .. Axes);
      begin
         for J in 1 .. Count loop
            for A in 1 .. Axes loop
               Result (J, A) :=
                 Ops.From_F64
                   (Items (Items.First_Index + (J - 1) * Axes + A - 1));
            end loop;
         end loop;
         return Result;
      end Points_Of;

      function Complexes (Text : String) return Nd.Complex_Array is
         Items  : constant Float_Vectors.Vector := Numbers (Text);
         Result : Nd.Complex_Array (1 .. Natural (Items.Length) / 2);
      begin
         for I in Result'Range loop
            Result (I) :=
              (Re => Ops.From_F64 (Items (Items.First_Index + 2 * I - 2)),
               Im => Ops.From_F64 (Items (Items.First_Index + 2 * I - 1)));
         end loop;
         return Result;
      end Complexes;

      function Special (Text : String) return Real is
         Value : Long_Float;
      begin
         Assert (Ricemath_Nufft_Fixture.Parse_Float (Text, Value), Text);
         return Ops.From_F64 (Value);
      end Special;

      function Eps_Of (Value : Long_Float) return Real
      is (Ops.From_F64 (Value));

      function Named (Item : Status; Name : String) return Boolean
      is (not Item.Ok
          and then Ada.Strings.Fixed.Index (Message (Item.Failure), Name)
                   /= 0);

      function Scratch_For (Shape : Gr.Shape_Array; Eps : Real) return Natural
      is
         Len : constant Gr.Length_Result :=
           Gr.Nufft_Grid_Scratch_Len (Shape, Eps);
      begin
         Assert (Len.Ok, "grid scratch length");
         return Len.Value;
      end Scratch_For;

      procedure Check (R : Row; Items : Nd.Complex_Array) is
         Got   : Float_Vectors.Vector;
         Worst : Long_Float;
      begin
         for V of Items loop
            Got.Append (Ops.To_F64 (V.Re));
            Got.Append (Ops.To_F64 (V.Im));
         end loop;
         declare
            Text : constant String := Compare (R, Got, Fast_Tol, Worst);
         begin
            Assert (Text = "", Text);
            Assert (Worst >= 0.0, "the ratio of the worst error");
         end;
      end Check;

      function Modes_Of (Shape : Gr.Shape_Array) return Natural is
         N : Natural := 1;
      begin
         for V of Shape loop
            N := N * V;
         end loop;
         return N;
      end Modes_Of;

      function Run
        (Axes     : Positive;
         Type_2   : Boolean;
         Points   : Gr.Point_Array;
         Values   : Nd.Complex_Array;
         Shape    : Gr.Shape_Array;
         Exponent : Sign;
         Eps      : Real;
         Output   : in out Nd.Complex_Array;
         Scratch  : in out Nd.Complex_Array) return Status is
      begin
         if Axes = 2 then
            return
              (if Type_2
               then
                 Gr.Nufft2_2D
                   (Points, Values, Shape, Exponent, Eps, Output, Scratch)
               else
                 Gr.Nufft1_2D
                   (Points, Values, Shape, Exponent, Eps, Output, Scratch));
         end if;
         return
           (if Type_2
            then
              Gr.Nufft2_3D
                (Points, Values, Shape, Exponent, Eps, Output, Scratch)
            else
              Gr.Nufft1_3D
                (Points, Values, Shape, Exponent, Eps, Output, Scratch));
      end Run;
      --  One call of the four value functions by axis count and type.

      procedure Replay_One (R : Row; Axes : Positive; Type_2 : Boolean) is
         Exponent : constant Sign :=
           (if Arg (R, 1) = "1" then Plus else Minus);
         Shape    : constant Gr.Shape_Array :=
           (if Axes = 2 then [3, 4] else [2, 3, 4]);
         Points   : constant Gr.Point_Array := Points_Of (Arg (R, 3), Axes);
         Values   : constant Nd.Complex_Array := Complexes (Arg (R, 4));
         Eps      : constant Real := Eps_Of (Replay_Eps);
         Scratch  : Nd.Complex_Array (1 .. Scratch_For (Shape, Eps)) :=
           [others => Zero];
         Output   :
           Nd.Complex_Array
             (1 .. (if Type_2 then Points'Length (1) else Modes_Of (Shape))) :=
             [others => Zero];
      begin
         Assert (To_String (R.Error) = "", "a fixture row without error");
         Assert
           (Run
              (Axes,
               Type_2,
               Points,
               Values,
               Shape,
               Exponent,
               Eps,
               Output,
               Scratch)
              .Ok,
            "grid fixture row gives a value");
         Check (R, Output);
      end Replay_One;

      procedure Replay is
      begin
         for Axes in 2 .. 3 loop
            for Kind in 1 .. 2 loop
               declare
                  Name  : constant String :=
                    "type"
                    & Character'Val (48 + Kind)
                    & "_"
                    & Character'Val (48 + Axes)
                    & "d";
                  Found : constant Rows_Result := Rows (Name);
               begin
                  Assert (Found.Ok, "rows of " & Name);
                  for R of Found.Found loop
                     Replay_One (R, Axes, Kind = 2);
                  end loop;
               end;
            end loop;
         end loop;
      end Replay;

      procedure Center is
         Eps     : constant Real :=
           Eps_Of (Long_Float'Max (1.0E-9, Replay_Eps));
         Shape   : constant Gr.Shape_Array := [3, 4];
         Points  : constant Gr.Point_Array (1 .. 1, 1 .. 2) :=
           [[Ops.From_F64 (0.1), Ops.From_F64 (-0.4)]];
         Values  : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => 2.0, Im => -1.0)];
         Output  : Nd.Complex_Array (1 .. 12) := [others => Zero];
         Scratch : Nd.Complex_Array (1 .. Scratch_For (Shape, Eps)) :=
           [others => Zero];
      begin
         Assert
           (Gr.Nufft1_2D (Points, Values, Shape, Plus, Eps, Output, Scratch)
              .Ok,
            "center call");
         Assert
           (abs (Ops.To_F64 (Output (7).Re) - 2.0) < 1.0E-4,
            "the center mode is the strength sum");
      end Center;
      --  The port of grid_center_is_strength_sum (the f32 bound is wider).

      procedure Direct_Sums (Axes : Positive; Shape : Gr.Shape_Array) is
         Seed   : U32 := 711;
         Points : Gr.Point_Array (1 .. 7, 1 .. Axes);
         Tau    : constant Long_Float := 2.0 * Ada.Numerics.Pi;

         function Unit
           (J : Positive; K : Natural; Exponent : Sign) return Ty.Complex;

         procedure One (Power : Positive; Exponent : Sign; Type_2 : Boolean);

         function Unit
           (J : Positive; K : Natural; Exponent : Sign) return Ty.Complex
         is
            Phase : Long_Float := 0.0;
            Rest  : Natural := K;
            F     : Long_Float;
         begin
            for A in reverse 1 .. Axes loop
               F :=
                 Long_Float (Rest mod Shape (A)) - Long_Float (Shape (A) / 2);
               Rest := Rest / Shape (A);
               Phase := Phase + Ln.Angle (Points (J, A)) * F;
            end loop;
            return
              (Re => Ops.From_F64 (Lf.Cos (Phase)),
               Im =>
                 Ops.From_F64
                   (if Exponent = Plus
                    then Lf.Sin (Phase)
                    else -Lf.Sin (Phase)));
         end Unit;

         procedure One (Power : Positive; Exponent : Sign; Type_2 : Boolean) is
            Eps      : constant Real := Ops.From_F64 (10.0**(-Power));
            Count    : constant Natural :=
              (if Type_2 then Modes_Of (Shape) else 7);
            Size     : constant Natural :=
              (if Type_2 then 7 else Modes_Of (Shape));
            Values   : Nd.Complex_Array (1 .. Count);
            Expected : Nd.Complex_Array (1 .. Size) := [others => Zero];
            Output   : Nd.Complex_Array (1 .. Size) := [others => Zero];
            Scratch  : Nd.Complex_Array (1 .. Scratch_For (Shape, Eps)) :=
              [others => Zero];
            Scale    : Long_Float := 0.0;
            Worst    : Long_Float := 0.0;
            Error    : Long_Float := 0.0;
            Norm     : Long_Float := 0.0;
            U        : Ty.Complex;
            C        : Ty.Complex;
            DR       : Long_Float;
            DI       : Long_Float;
         begin
            for V of Values loop
               V.Re := Ops.From_F64 (Random (Seed));
               V.Im := Ops.From_F64 (Random (Seed));
               Scale :=
                 Scale + Lf.Sqrt (Ops.To_F64 (V.Re)**2 + Ops.To_F64 (V.Im)**2);
            end loop;
            for I in 1 .. Size loop
               for J in 1 .. Count loop
                  U :=
                    (if Type_2
                     then Unit (I, J - 1, Exponent)
                     else Unit (J, I - 1, Exponent));
                  C := Values (J);
                  Expected (I) :=
                    (Re => Expected (I).Re + (C.Re * U.Re - C.Im * U.Im),
                     Im => Expected (I).Im + (C.Re * U.Im + C.Im * U.Re));
               end loop;
            end loop;
            Assert
              (Run
                 (Axes,
                  Type_2,
                  Points,
                  Values,
                  Shape,
                  Exponent,
                  Eps,
                  Output,
                  Scratch)
                 .Ok,
               "random call");
            for I in 1 .. Size loop
               DR := Ops.To_F64 (Output (I).Re) - Ops.To_F64 (Expected (I).Re);
               DI := Ops.To_F64 (Output (I).Im) - Ops.To_F64 (Expected (I).Im);
               Error := Error + DR * DR + DI * DI;
               Norm :=
                 Norm
                 + Ops.To_F64 (Expected (I).Re)**2
                 + Ops.To_F64 (Expected (I).Im)**2;
               Worst := Long_Float'Max (Worst, Lf.Sqrt (DR * DR + DI * DI));
            end loop;
            Assert
              (Lf.Sqrt (Error)
               <= 10.0
                  * Ops.To_F64 (Eps)
                  * Long_Float'Max (Lf.Sqrt (Norm), 1.0),
               "the error norm is within 10 eps");
            Assert
              (Worst <= 10.0 * Ops.To_F64 (Eps) * Long_Float'Max (Scale, 1.0),
               "each value is within 10 eps of the direct sum");
         end One;
      begin
         for A in 1 .. Axes loop
            for J in 1 .. 7 loop
               Points (J, A) := Ops.From_F64 (50.0 * Random (Seed));
            end loop;
         end loop;
         pragma Unreferenced (Tau);
         for Power in 1 .. Power_Max loop
            for Exponent in Sign loop
               One (Power, Exponent, False);
               One (Power, Exponent, True);
            end loop;
         end loop;
      end Direct_Sums;
      --  The port of properties: random points against the defining sum.

      procedure Errors is
         Eps     : constant Real := Eps_Of (1.0E-5);
         Shape   : constant Gr.Shape_2 := [3, 4];
         Points  : constant Gr.Point_Array (1 .. 2, 1 .. 2) :=
           [[0.1, 0.2], [0.3, 0.4]];
         Values  : constant Nd.Complex_Array (1 .. 2) := [others => Zero];
         Needed  : constant Natural := Scratch_For (Shape, Eps);
         Marker  : constant Ty.Complex := (Re => 7.0, Im => 7.0);
         Output  : Nd.Complex_Array (1 .. 12) := [others => Marker];
         Scratch : Nd.Complex_Array (1 .. Needed) := [others => Zero];
         Short   : Nd.Complex_Array (1 .. Needed - 1) := [others => Zero];
         Wide    : constant Gr.Point_Array (1 .. 2, 1 .. 3) :=
           [others => [others => 0.0]];
         Bad     : Gr.Point_Array := Points;
         Bad_V   : Nd.Complex_Array := Values;
         Small   : Nd.Complex_Array (1 .. 11) := [others => Marker];
         Result  : Status;
      begin
         Result :=
           Gr.Nufft1_2D (Wide, Values, Shape, Plus, Eps, Output, Scratch);
         Assert (Named (Result, "points"), "a wrong axis count");
         Result :=
           Gr.Nufft1_2D (Points, Values, [0, 4], Plus, Eps, Output, Scratch);
         Assert (Named (Result, "shape"), "a zero axis");
         Result :=
           Gr.Nufft1_2D
             (Points, Values (1 .. 1), Shape, Plus, Eps, Output, Scratch);
         Assert (Named (Result, "strengths"), "strengths length");
         Result :=
           Gr.Nufft1_2D (Points, Values, Shape, Plus, Eps, Small, Scratch);
         Assert (Named (Result, "out"), "out length");
         Bad (2, 2) := Special ("inf");
         Result :=
           Gr.Nufft1_2D (Bad, Values, Shape, Plus, Eps, Output, Scratch);
         Assert (Named (Result, "points"), "a point that is not finite");
         Bad_V (1).Im := Special ("inf");
         Result :=
           Gr.Nufft1_2D (Points, Bad_V, Shape, Plus, Eps, Output, Scratch);
         Assert (Named (Result, "strengths"), "a strength that is not finite");
         Result :=
           Gr.Nufft1_2D
             (Points, Values, Shape, Plus, Eps_Of (1.0E-30), Output, Scratch);
         Assert (Named (Result, "eps"), "eps below the limit");
         Result :=
           Gr.Nufft1_2D (Points, Values, Shape, Plus, Eps, Output, Short);
         Assert (Named (Result, "scratch"), "short scratch");
         Result :=
           Gr.Nufft2_2D (Points, Values, Shape, Plus, Eps, Small, Scratch);
         Assert (Named (Result, "modes"), "modes length");
         for V of Output loop
            Assert (V = Marker, "Output unchanged after an error");
         end loop;
         Assert
           (not Gr.Nufft_Grid_Scratch_Len ([3], Eps).Ok
            and then not Gr.Nufft_Grid_Scratch_Len ([1, 2, 3, 4], Eps).Ok,
            "one or four axes");
      end Errors;

      procedure Uncertain is
         Eps      : constant Real := Eps_Of (1.0E-5);
         Shape    : constant Gr.Shape_2 := [3, 4];
         Points   : constant Gr.Point_Array (1 .. 2, 1 .. 2) :=
           [[0.1, 0.2], [0.3, 0.4]];
         Values   : constant Nd.Complex_Array (1 .. 2) :=
           [(Re => 1.0, Im => 2.0), (Re => -0.5, Im => 0.25)];
         Modes    : constant Nd.Complex_Array (1 .. 12) :=
           [for I in 1 .. 12 => (Re => Real (I) / 4.0, Im => 0.5)];
         Exact    : constant Gr.Grid_Std_Dev (1, 1, 2) :=
           (1, 1, 2, [(Re => 0.0, Im => 0.0)], [[0.0, 0.0]]);
         Neg      : constant Gr.Grid_Std_Dev (1, 1, 2) :=
           (1, 1, 2, [(Re => -1.0, Im => 0.0)], [[0.0, 0.0]]);
         Long_Std : constant Gr.Grid_Std_Dev (3, 1, 2) :=
           (3, 1, 2, [others => (Re => 0.0, Im => 0.0)], [[0.0, 0.0]]);
         Scratch  : Nd.Complex_Array (1 .. Scratch_For (Shape, Eps));
         Plain_1  : Nd.Complex_Array (1 .. 12);
         Plain_2  : Nd.Complex_Array (1 .. 2);
         Out_1    : Nd.Complex_Array (1 .. 12);
         Out_2    : Nd.Complex_Array (1 .. 2);
         Var_1    : Nd.Variance_Array (1 .. 12);
         Var_2    : Nd.Variance_Array (1 .. 2);
         Short_V  : Nd.Variance_Array (1 .. 11);
         Result   : Status;
      begin
         Scratch := [others => Zero];
         Assert
           (Gr.Nufft1_2D (Points, Values, Shape, Plus, Eps, Plain_1, Scratch)
              .Ok,
            "plain type 1");
         Result :=
           Gr.Nufft1_2D_U
             (Points, Values, Shape, Exact, Plus, Eps, Out_1, Var_1, Scratch);
         Assert (Result.Ok, "type 1 with uncertainties");
         Assert (Out_1 = Plain_1, "type 1 value bits do not change");
         for V of Var_1 loop
            Assert
              (V.Re = 0.0 and then V.Im = 0.0 and then V.Covariance = 0.0,
               "zero uncertainties give zero variance (type 1)");
         end loop;
         Assert
           (Gr.Nufft2_2D (Points, Modes, Shape, Plus, Eps, Plain_2, Scratch)
              .Ok,
            "plain type 2");
         Result :=
           Gr.Nufft2_2D_U
             (Points, Modes, Shape, Exact, Plus, Eps, Out_2, Var_2, Scratch);
         Assert (Result.Ok, "type 2 with uncertainties");
         Assert (Out_2 = Plain_2, "type 2 value bits do not change");
         for V of Var_2 loop
            Assert
              (V.Re = 0.0 and then V.Im = 0.0 and then V.Covariance = 0.0,
               "zero uncertainties give zero variance (type 2)");
         end loop;
         Result :=
           Gr.Nufft1_2D_U
             (Points, Values, Shape, Neg, Plus, Eps, Out_1, Var_1, Scratch);
         Assert (Named (Result, "std_dev"), "a negative uncertainty");
         Result :=
           Gr.Nufft1_2D_U
             (Points,
              Values,
              Shape,
              Long_Std,
              Plus,
              Eps,
              Out_1,
              Var_1,
              Scratch);
         Assert (Named (Result, "std_dev"), "a wrong uncertainty length");
         Result :=
           Gr.Nufft1_2D_U
             (Points,
              Values,
              Shape,
              Exact,
              Plus,
              Eps,
              Out_1,
              Short_V,
              Scratch);
         Assert (Named (Result, "variance"), "a short variance");
      end Uncertain;
      --  The port of the uncertainty and the invalid uncertainty tests.

      procedure Variance_Positive is
         Eps     : constant Real := Eps_Of (1.0E-5);
         Shape   : constant Gr.Shape_3 := [2, 3, 4];
         Points  : constant Gr.Point_Array (1 .. 1, 1 .. 3) :=
           [[0.5, -0.25, 1.0]];
         Values  : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => 1.0, Im => 0.5)];
         Std     : constant Gr.Grid_Std_Dev (1, 1, 3) :=
           (1, 1, 3, [(Re => 0.1, Im => 0.2)], [[0.01, 0.02, 0.03]]);
         Scratch : Nd.Complex_Array (1 .. Scratch_For (Shape, Eps)) :=
           [others => Zero];
         Output  : Nd.Complex_Array (1 .. 24);
         Var     : Nd.Variance_Array (1 .. 24);
      begin
         Assert
           (Gr.Nufft1_3D_U
              (Points, Values, Shape, Std, Minus, Eps, Output, Var, Scratch)
              .Ok,
            "type 1 in 3 dimensions with uncertainties");
         for V of Var loop
            Assert
              (V.Re >= 0.0 and then V.Im >= 0.0, "variances are not negative");
         end loop;
      end Variance_Positive;
      --  Uncertainty propagation in three dimensions (type 1).

      procedure Rules is
      begin
         Center;
         Direct_Sums (2, [5, 7]);
         Direct_Sums (3, [1, 5, 2]);
         Errors;
         Uncertain;
         Variance_Positive;
      end Rules;

   end Cases;

   package Double is new Cases (Long_Float, 1.0E-12, 12);
   package Single is new Cases (Float, 1.0E-5, 5);

   procedure Check_Replay_Double (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Double.Replay;
   end Check_Replay_Double;

   procedure Check_Replay_Single (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Single.Replay;
   end Check_Replay_Single;

   procedure Check_Rules_Double (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Double.Rules;
   end Check_Rules_Double;

   procedure Check_Rules_Single (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Single.Rules;
   end Check_Rules_Single;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Replay_Double'Access, "Grid replay of the rows, Long_Float");
      Register_Routine
        (T, Check_Replay_Single'Access, "Grid replay of the rows, Float");
      Register_Routine
        (T, Check_Rules_Double'Access, "Grid rules, Long_Float");
      Register_Routine (T, Check_Rules_Single'Access, "Grid rules, Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Tensor grid fast sums");
   end Name;

end Ricemath_Nufft_Grid_Tests;
