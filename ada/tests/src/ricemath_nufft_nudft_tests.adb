with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;
with Ricemath_Nufft.Uncertainty;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Nudft_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft;
   use Ricemath_Nufft_Replay;

   Polar_Bound_Single : constant Long_Float := 1.0E-5;
   --  The stated relative bound of the f32 replay of polar: Rust has none.

   generic
      type Real is digits <>;
      Epsilon : Long_Float;
      Polar_Bound : Long_Float;
   package Cases is
      procedure Replay;
      --  Every fixture row of polar, type1_1d and type1_1d_u.
      procedure Rules;
      --  The ports of the Rust tests of polar and of the direct sums.
      procedure Examples;
      --  The examples of the doc comments.
   private
      pragma
        Warnings
          (Off,
           "formal parameter",
           Reason =>
             "A Tolerance has a fixed profile; a limit may skip a part");
      function Polar_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Polar_Bound * (1.0 + abs Expected));
      --  1e-14 for Long_Float, as in tests/polar.rs.

      function Direct_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Scale_Limit (8.0, Epsilon, R));
      --  The limit of tests/nudft.rs: 8 * epsilon * scale.

      pragma Warnings (On, "formal parameter");

      Polar_Tol  : constant Tolerance := Polar_Limit'Access;
      Direct_Tol : constant Tolerance := Direct_Limit'Access;
   end Cases;

   package body Cases is

      package Ops is new Ricemath_Nufft.Float_Ops (Real);
      package Ty is new Ricemath_Nufft.Types (Real);
      package Un is new Ricemath_Nufft.Uncertainty (Real, Ops, Ty);
      package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
      use type Nd.Complex_Array;
      use type Ty.Complex;

      function Not_A_Number return Real;
      function Numbers (Text : String) return Float_Vectors.Vector;
      function Reals (Text : String) return Nd.Real_Array;
      function Complexes (Text : String) return Nd.Complex_Array;
      procedure Check (R : Row; Got : Float_Vectors.Vector; Tol : Tolerance);
      procedure Replay_Polar;
      procedure Replay_Direct;
      procedure Replay_Uncertain;

      function Not_A_Number return Real is
         Value : Long_Float;
      begin
         Assert
           (Ricemath_Nufft_Fixture.Parse_Float ("nan", Value), "nan parses");
         return Ops.From_F64 (Value);
      end Not_A_Number;

      function Arg (R : Row; I : Positive) return String
      is (To_String (R.Args (I)));

      function Numbers (Text : String) return Float_Vectors.Vector is
         Items : Float_Vectors.Vector;
      begin
         Assert (List (Text, Items), "a list of numbers");
         return Items;
      end Numbers;

      function Reals (Text : String) return Nd.Real_Array is
         Items  : constant Float_Vectors.Vector := Numbers (Text);
         Result : Nd.Real_Array (1 .. Natural (Items.Length));
      begin
         for I in Result'Range loop
            Result (I) := Ops.From_F64 (Items (I));
         end loop;
         return Result;
      end Reals;

      function Complexes (Text : String) return Nd.Complex_Array is
         Flat   : constant Nd.Real_Array := Reals (Text);
         Result : Nd.Complex_Array (1 .. Flat'Length / 2);
      begin
         for I in Result'Range loop
            Result (I) := (Re => Flat (2 * I - 1), Im => Flat (2 * I));
         end loop;
         return Result;
      end Complexes;

      procedure Check (R : Row; Got : Float_Vectors.Vector; Tol : Tolerance) is
         Worst : Long_Float;
         Text  : constant String := Compare (R, Got, Tol, Worst);
      begin
         Assert (Text = "", Text);
         Assert (Worst >= 0.0, "the ratio of the worst error");
      end Check;

      procedure Replay_Polar is
         Found : constant Rows_Result := Rows ("polar");
      begin
         Assert (Found.Ok, "rows of polar");
         Assert (Natural (Found.Found.Length) = 12, "12 rows of polar");
         for R of Found.Found loop
            declare
               V   : constant Float_Vectors.Vector :=
                 Numbers
                   (Arg (R, 1)
                    & ","
                    & Arg (R, 2)
                    & ","
                    & Arg (R, 3)
                    & ","
                    & Arg (R, 4)
                    & ","
                    & Arg (R, 5));
               Run : constant Un.Polar_Result :=
                 Un.Polar
                   ((Re => Ops.From_F64 (V (1)), Im => Ops.From_F64 (V (2))),
                    (Re         => Ops.From_F64 (V (3)),
                     Im         => Ops.From_F64 (V (4)),
                     Covariance => Ops.From_F64 (V (5))));
               Got : Float_Vectors.Vector;
            begin
               Assert (Length (R.Error) = 0, "polar rows have no error");
               Assert (Run.Ok, "polar gives a value");
               Got.Append (Ops.To_F64 (Run.Value.Amplitude));
               Got.Append (Ops.To_F64 (Run.Value.Amplitude_Std_Dev));
               Got.Append (Ops.To_F64 (Run.Value.Phase));
               Got.Append (Ops.To_F64 (Run.Value.Phase_Std_Dev));
               Check (R, Got, Polar_Tol);
            end;
         end loop;
      end Replay_Polar;

      procedure Replay_Direct is
         Found : constant Rows_Result := Rows ("type1_1d");
      begin
         Assert (Found.Ok, "rows of type1_1d");
         for R of Found.Found loop
            declare
               Exponent : constant Sign :=
                 (if Arg (R, 1) = "1" then Plus else Minus);
               Out_Data : Nd.Complex_Array (1 .. Positive'Value (Arg (R, 2)));
               Run      : constant Status :=
                 Nd.Nudft1_Direct
                   (Reals (Arg (R, 3)),
                    Complexes (Arg (R, 4)),
                    Exponent,
                    Out_Data);
               Got      : Float_Vectors.Vector;
            begin
               Assert (Run.Ok, "type1_1d gives a value");
               for V of Out_Data loop
                  Got.Append (Ops.To_F64 (V.Re));
                  Got.Append (Ops.To_F64 (V.Im));
               end loop;
               Check (R, Got, Direct_Tol);
            end;
         end loop;
      end Replay_Direct;

      procedure Replay_Uncertain is
         Found : constant Rows_Result := Rows ("type1_1d_u");
      begin
         Assert (Found.Ok, "rows of type1_1d_u");
         for R of Found.Found loop
            declare
               N        : constant Positive := Positive'Value (Arg (R, 1));
               Points   : constant Nd.Real_Array := Reals (Arg (R, 2));
               C        : constant Nd.Complex_Array := Complexes (Arg (R, 3));
               S        : constant Nd.Complex_Array := Complexes (Arg (R, 4));
               P        : constant Nd.Real_Array := Reals (Arg (R, 5));
               Std      : constant Nd.Input_Std_Dev :=
                 (S'Length, P'Length, S, P);
               Out_Data : Nd.Complex_Array (1 .. N);
               Plain    : Nd.Complex_Array (1 .. N);
               Var      : Nd.Variance_Array (1 .. N);
               Run      : constant Status :=
                 Nd.Nudft1_Direct_U (Points, C, Std, Plus, Out_Data, Var);
               Again    : constant Status :=
                 Nd.Nudft1_Direct (Points, C, Plus, Plain);
               Got      : Float_Vectors.Vector;
            begin
               Assert (Run.Ok and then Again.Ok, "type1_1d_u gives a value");
               for V of Var loop
                  Got.Append (Ops.To_F64 (V.Re));
                  Got.Append (Ops.To_F64 (V.Im));
                  Got.Append (Ops.To_F64 (V.Covariance));
               end loop;
               Check (R, Got, Direct_Tol);
               Assert (Out_Data = Plain, "the value part has the same bits");
            end;
         end loop;
      end Replay_Uncertain;

      procedure Replay is
      begin
         Replay_Polar;
         Replay_Direct;
         Replay_Uncertain;
      end Replay;

      function Fails_With
        (Item : Un.Polar_Result; Name : String) return Boolean
      is (not Item.Ok
          and then Item.Failure.Kind = Invalid_Input
          and then Image (Item.Failure.Input_Name) = Name);

      function Fails_With
        (Item : Status; Kind : Status_Kind; Name : String) return Boolean
      is (not Item.Ok
          and then Item.Failure.Kind = Kind
          and then (if Kind = Length
                    then Image (Item.Failure.Length_Name) = Name
                    else Image (Item.Failure.Input_Name) = Name));

      procedure Rules is
         One   : constant Ty.Complex_Variance := (1.0, 1.0, 0.0);
         Bad   : constant Ty.Complex_Variance := (-1.0, 1.0, 0.0);
         Nan   : constant Real := Not_A_Number;
         Pair  : constant Nd.Complex_Array := [(1.0, 0.0), (1.0, 0.0)];
         X     : constant Nd.Real_Array := [0.0, 0.5];
         Out_2 : Nd.Complex_Array (1 .. 2) := [others => Ty.Complex_Zero];
         Var_2 : Nd.Variance_Array (1 .. 2) := [others => Ty.Variance_Zero];
         Empty : Nd.Complex_Array (1 .. 0);
         Plain : Status;
      begin
         --  tests/polar.rs: a value that is zero within its uncertainty.
         Assert (Fails_With (Un.Polar ((0.5, 0.5), One), "value"), "zero 1");
         Assert
           (Fails_With (Un.Polar (Ty.Complex_Zero, Ty.Variance_Zero), "value"),
            "zero 2");
         Assert (Fails_With (Un.Polar ((Nan, 0.0), One), "value"), "nan");
         Assert (Fails_With (Un.Polar ((5.0, 0.0), Bad), "variance"), "neg");
         Assert
           (Fails_With (Un.Polar ((5.0, 0.0), (1.0, 1.0, Nan)), "variance"),
            "nan covariance");
         Assert
           (Message (Un.Polar ((0.5, 0.5), One).Failure)
            = "value: is zero within its uncertainty",
            "polar error text");
         --  tests/nudft.rs: input_rules, by error kind and name.
         Plain := Nd.Nudft1_Direct (X, Pair (1 .. 1), Plus, Out_2);
         Assert (Fails_With (Plain, Length, "strengths"), "strengths length");
         Plain := Nd.Nudft1_Direct (X, Pair, Plus, Empty);
         Assert (Fails_With (Plain, Length, "out"), "empty out");
         Plain := Nd.Nudft1_Direct ([0.0, Nan], Pair, Plus, Out_2);
         Assert (Fails_With (Plain, Invalid_Input, "points"), "points");
         Plain := Nd.Nudft1_Direct (X, [(Nan, 0.0), (1.0, 0.0)], Plus, Out_2);
         Assert (Fails_With (Plain, Invalid_Input, "strengths"), "strengths");
         Assert
           (Out_2 (1) = Ty.Complex_Zero and then Out_2 (2) = Ty.Complex_Zero,
            "out is unchanged on error");
         Plain :=
           Nd.Nudft1_Direct_U
             (X, Pair, (1, 1, [(-1.0, 0.0)], [0.0]), Plus, Out_2, Var_2);
         Assert (Fails_With (Plain, Invalid_Input, "std_dev"), "std_dev");
         Plain :=
           Nd.Nudft1_Direct_U
             (X, Pair, (1, 1, [(0.0, 0.0)], [Nan]), Plus, Out_2, Var_2);
         Assert
           (Fails_With (Plain, Invalid_Input, "point_std_dev"),
            "point_std_dev");
         Plain :=
           Nd.Nudft1_Direct_U
             (X,
              Pair,
              (3, 1, [others => (0.0, 0.0)], [0.0]),
              Plus,
              Out_2,
              Var_2);
         Assert (Fails_With (Plain, Length, "std_dev"), "std_dev length");
         Plain :=
           Nd.Nudft1_Direct_U
             (X,
              Pair,
              (1, 1, [(0.0, 0.0)], [0.0]),
              Plus,
              Out_2,
              Var_2 (1 .. 1));
         Assert (Fails_With (Plain, Length, "variance"), "variance length");
         Assert
           (Message (Plain.Failure) = "variance: length 1, expected 2",
            "length text");
         Plain := Nd.Nudft1_Direct (X (1 .. 0), Pair (1 .. 0), Plus, Out_2);
         Assert (Plain.Ok and then Out_2 (1) = Ty.Complex_Zero, "no points");
      end Rules;

      procedure Examples is
         One   : constant Nd.Complex_Array := [(1.0, 0.0), (1.0, 0.0)];
         Out_3 : Nd.Complex_Array (1 .. 3);
         Var_3 : Nd.Variance_Array (1 .. 3);
         P     : constant Un.Polar_Result :=
           Un.Polar ((3.0, 4.0), (0.01, 0.01, 0.0));
         Run   : Status;
      begin
         Assert
           (P.Ok
            and then P.Value.Amplitude = 5.0
            and then abs (P.Value.Amplitude_Std_Dev - 0.1)
                     <= 4.0 * Ops.Epsilon,
            "polar example");
         Run := Nd.Nudft1_Direct ([0.0, 0.5], One, Plus, Out_3);
         Assert (Run.Ok and then Out_3 (2).Re = 2.0, "nudft1_direct example");
         Run :=
           Nd.Nudft1_Direct_U
             ([0.0, 0.5],
              One,
              (1, 1, [(0.5, 0.0)], [0.0]),
              Plus,
              Out_3,
              Var_3);
         Assert
           (Run.Ok and then Var_3 (2).Re = 0.5, "nudft1_direct_u example");
      end Examples;

   end Cases;

   package Double is new Cases (Long_Float, 2.0**(-52), 1.0E-14);
   package Single is new Cases (Float, 2.0**(-23), Polar_Bound_Single);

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

   procedure Check_Polar_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Double.Rules;
      Single.Rules;
   end Check_Polar_Rules;

   procedure Check_Nudft_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Double.Examples;
      Single.Examples;
   end Check_Nudft_Rules;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Replay_Double'Access, "Replay of the rows, Long_Float");
      Register_Routine
        (T, Check_Replay_Single'Access, "Replay of the rows, Float");
      Register_Routine
        (T, Check_Polar_Rules'Access, "Rules of polar and sums");
      Register_Routine (T, Check_Nudft_Rules'Access, "Doc examples");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertainty and direct sums");
   end Name;

end Ricemath_Nufft_Nudft_Tests;
