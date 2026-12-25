with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Line_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft;
   use Ricemath_Nufft_Replay;

   package Lf is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   type U32 is mod 2**32;

   function Random (Seed : in out U32) return Long_Float;
   --  The fixed generator of tests/line.rs, from -1 to 1.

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
      --  Every fixture row of type1_1d, type2_1d and type1_1d_u.
      procedure Rules;
      --  The ports of the Rust tests of the fast sums.
   private
      pragma
        Warnings
          (Off,
           "formal parameter",
           Reason =>
             "A Tolerance has a fixed profile; a limit may skip a part");
      function Fast_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Scale_Limit (10.0, Replay_Eps, R));
      --  The limit of tests/line.rs: 10 * eps * scale.

      pragma Warnings (On, "formal parameter");

      Fast_Tol : constant Tolerance := Fast_Limit'Access;
   end Cases;

   package body Cases is

      package Ops is new Ricemath_Nufft.Float_Ops (Real);
      package Ty is new Ricemath_Nufft.Types (Real);
      package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
      package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
      use type Nd.Complex_Array;
      use type Ty.Complex;
      use type Ty.Complex_Variance;

      function Numbers (Text : String) return Float_Vectors.Vector;
      function Reals (Text : String) return Nd.Real_Array;
      function Complexes (Text : String) return Nd.Complex_Array;
      function Special (Text : String) return Real;
      function Scratch_For (N : Positive; Eps : Real) return Natural;
      procedure Check (R : Row; Got : Float_Vectors.Vector);
      procedure Flat
        (Items : Nd.Complex_Array; Got : in out Float_Vectors.Vector);
      procedure Replay_One (R : Row; Type_2 : Boolean);
      procedure Replay_Uncertain (R : Row);
      function Close
        (A, B : Nd.Complex_Array; Limit : Long_Float) return Boolean;
      procedure Properties;
      procedure Argument_Errors;
      procedure Shape_Errors;
      procedure Uncertainty_Errors;
      procedure Zero_Uncertainties;
      procedure Edge_Inputs;
      procedure Fast_Against_Direct;
      procedure Uncertain_Sums;
      procedure Compare_Sums
        (Fast, Direct, Values : Nd.Complex_Array; Eps : Real);
      procedure Uncertain_Error
        (S                    : Nd.Complex_Array;
         P                    : Nd.Real_Array;
         Var_Len, Scratch_Len : Natural;
         Name                 : String);

      Zero : constant Ty.Complex := Ty.Complex_Zero;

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

      function Scratch_For (N : Positive; Eps : Real) return Natural is
         Len : constant Ln.Length_Result := Ln.Nufft_Scratch_Len (N, Eps);
      begin
         Assert (Len.Ok, "scratch length");
         return Len.Value;
      end Scratch_For;

      procedure Check (R : Row; Got : Float_Vectors.Vector) is
         Worst : Long_Float;
         Text  : constant String := Compare (R, Got, Fast_Tol, Worst);
      begin
         Assert (Text = "", Text);
         Assert (Worst >= 0.0, "the ratio of the worst error");
      end Check;

      procedure Flat
        (Items : Nd.Complex_Array; Got : in out Float_Vectors.Vector) is
      begin
         for V of Items loop
            Got.Append (Ops.To_F64 (V.Re));
            Got.Append (Ops.To_F64 (V.Im));
         end loop;
      end Flat;

      procedure Replay_One (R : Row; Type_2 : Boolean) is
         Exponent : constant Sign :=
           (if Arg (R, 1) = "1" then Plus else Minus);
         N        : constant Positive := Positive'Value (Arg (R, 2));
         Points   : constant Nd.Real_Array := Reals (Arg (R, 3));
         Values   : constant Nd.Complex_Array := Complexes (Arg (R, 4));
         Eps      : constant Real := Eps_Of (Replay_Eps);
         Scratch  : Nd.Complex_Array (1 .. Scratch_For (N, Eps)) :=
           [others => Zero];
         Out_Data :
           Nd.Complex_Array (1 .. (if Type_2 then Points'Length else N));
         Direct   : Nd.Complex_Array (1 .. Points'Length);
         Run      : Status;
         Got      : Float_Vectors.Vector;
      begin
         if Type_2 then
            Run :=
              Ln.Nufft2 (Points, Values, Exponent, Eps, Out_Data, Scratch);
            Assert (Run.Ok, "type2_1d gives a value");
            Run := Ln.Nudft2_Direct (Points, Values, Exponent, Direct);
            Assert (Run.Ok, "nudft2_direct gives a value");
            Flat (Direct, Got);
            Check (R, Got);
            Got.Clear;
         else
            Run :=
              Ln.Nufft1 (Points, Values, Exponent, Eps, Out_Data, Scratch);
            Assert (Run.Ok, "type1_1d gives a value");
         end if;
         Flat (Out_Data, Got);
         Check (R, Got);
      end Replay_One;

      procedure Replay_Uncertain (R : Row) is
         N        : constant Positive := Positive'Value (Arg (R, 1));
         Points   : constant Nd.Real_Array := Reals (Arg (R, 2));
         C        : constant Nd.Complex_Array := Complexes (Arg (R, 3));
         S        : constant Nd.Complex_Array := Complexes (Arg (R, 4));
         P        : constant Nd.Real_Array := Reals (Arg (R, 5));
         Std      : constant Nd.Input_Std_Dev := (S'Length, P'Length, S, P);
         Eps      : constant Real := Eps_Of (Replay_Eps);
         Scratch  : Nd.Complex_Array (1 .. Scratch_For (2 * N + 1, Eps)) :=
           [others => Zero];
         Out_Data : Nd.Complex_Array (1 .. N);
         Var      : Nd.Variance_Array (1 .. N);
         Run      : constant Status :=
           Ln.Nufft1_U (Points, C, Std, Plus, Eps, Out_Data, Var, Scratch);
         Got      : Float_Vectors.Vector;
      begin
         Assert (Run.Ok, "type1_1d_u gives a value");
         for V of Var loop
            Got.Append (Ops.To_F64 (V.Re));
            Got.Append (Ops.To_F64 (V.Im));
            Got.Append (Ops.To_F64 (V.Covariance));
         end loop;
         Check (R, Got);
      end Replay_Uncertain;

      procedure Replay is
         First  : constant Rows_Result := Rows ("type1_1d");
         Second : constant Rows_Result := Rows ("type2_1d");
         Third  : constant Rows_Result := Rows ("type1_1d_u");
      begin
         Assert (First.Ok and then Second.Ok and then Third.Ok, "rows");
         for R of First.Found loop
            Replay_One (R, False);
         end loop;
         for R of Second.Found loop
            Replay_One (R, True);
         end loop;
         for R of Third.Found loop
            Replay_Uncertain (R);
         end loop;
      end Replay;

      function Close
        (A, B : Nd.Complex_Array; Limit : Long_Float) return Boolean is
      begin
         for I in A'Range loop
            if abs (Ops.To_F64 (A (I).Re) - Ops.To_F64 (B (I).Re)) > Limit
              or else abs (Ops.To_F64 (A (I).Im) - Ops.To_F64 (B (I).Im))
                      > Limit
            then
               return False;
            end if;
         end loop;
         return True;
      end Close;

      procedure Compare_Sums
        (Fast, Direct, Values : Nd.Complex_Array; Eps : Real)
      is
         Scale : Long_Float := 0.0;
         Error : Long_Float;
         Sq_E  : Long_Float := 0.0;
         Sq_R  : Long_Float := 0.0;
         Limit : Long_Float;
         Pair  : Long_Float;
      begin
         for V of Values loop
            Scale :=
              Scale + Lf.Sqrt (Ops.To_F64 (V.Re)**2 + Ops.To_F64 (V.Im)**2);
         end loop;
         Limit := 10.0 * Ops.To_F64 (Eps) * Long_Float'Max (Scale, 1.0);
         for I in Fast'Range loop
            Error :=
              Lf.Sqrt
                ((Ops.To_F64 (Fast (I).Re) - Ops.To_F64 (Direct (I).Re))
                 **2
                 + (Ops.To_F64 (Fast (I).Im) - Ops.To_F64 (Direct (I).Im))**2);
            Pair :=
              Ops.To_F64 (Direct (I).Re)**2 + Ops.To_F64 (Direct (I).Im)**2;
            Sq_E := Sq_E + Error * Error;
            Sq_R := Sq_R + Pair;
            Assert (Error <= Limit, "error within the limit");
         end loop;
         Assert
           (Lf.Sqrt (Sq_E)
            <= 10.0
               * Ops.To_F64 (Eps)
               * Long_Float'Max (Lf.Sqrt (Sq_R), 1.0E-12),
            "relative error within the limit");
      end Compare_Sums;

      procedure Properties is
         Seed  : U32 := 991;
         Sizes : constant array (1 .. 7) of Positive :=
           [2, 3, 7, 19, 33, 65, 130];
      begin
         for N of Sizes loop
            declare
               Points : Nd.Real_Array (1 .. 31);
            begin
               for P of Points loop
                  P := Ops.From_F64 (30.0 * Random (Seed));
               end loop;
               for Exponent in Sign loop
                  for Power in 1 .. Power_Max loop
                     declare
                        Eps       : constant Real :=
                          Ops.From_F64 (10.0**(-Power));
                        Scratch   :
                          Nd.Complex_Array (1 .. Scratch_For (N, Eps)) :=
                            [others => Zero];
                        Strengths : Nd.Complex_Array (1 .. 31);
                        Modes     : Nd.Complex_Array (1 .. N);
                        Direct    : Nd.Complex_Array (1 .. N);
                        Fast      : Nd.Complex_Array (1 .. N);
                        Direct_P  : Nd.Complex_Array (1 .. 31);
                        Fast_P    : Nd.Complex_Array (1 .. 31);
                        Run       : Status;
                     begin
                        for C of Strengths loop
                           C.Re := Ops.From_F64 (Random (Seed));
                           C.Im := Ops.From_F64 (Random (Seed));
                        end loop;
                        for C of Modes loop
                           C.Re := Ops.From_F64 (Random (Seed));
                           C.Im := Ops.From_F64 (Random (Seed));
                        end loop;
                        Run :=
                          Nd.Nudft1_Direct
                            (Points, Strengths, Exponent, Direct);
                        Assert (Run.Ok, "direct type 1");
                        Run :=
                          Ln.Nufft1
                            (Points, Strengths, Exponent, Eps, Fast, Scratch);
                        Assert (Run.Ok, "fast type 1");
                        Compare_Sums (Fast, Direct, Strengths, Eps);
                        Run :=
                          Ln.Nudft2_Direct (Points, Modes, Exponent, Direct_P);
                        Assert (Run.Ok, "direct type 2");
                        Run :=
                          Ln.Nufft2
                            (Points, Modes, Exponent, Eps, Fast_P, Scratch);
                        Assert (Run.Ok, "fast type 2");
                        Compare_Sums (Fast_P, Direct_P, Modes, Eps);
                     end;
                  end loop;
               end loop;
            end;
         end loop;
      end Properties;
      --  tests/line.rs random_sizes_and_every_tolerance.

      procedure Argument_Errors is
         Good    : constant Real := Eps_Of (1.0E-5);
         Point   : constant Nd.Real_Array := [0.3];
         Value   : constant Nd.Complex_Array := [(2.0, 1.0)];
         Initial : constant Nd.Complex_Array := [(7.0, 8.0)];
         Out_1   : Nd.Complex_Array := Initial;
         Scratch : Nd.Complex_Array (1 .. 128) := [others => Zero];
         Empty_O : Nd.Complex_Array (1 .. 0);
         Bad_Eps : constant array (1 .. 6) of Real :=
           [0.0,
            -1.0,
            Eps_Of (1.1E-13),
            Eps_Of (0.11),
            Special ("nan"),
            Special ("inf")];
         Bad_X   : constant array (1 .. 3) of Real :=
           [Special ("nan"), Special ("inf"), Special ("-inf")];
      begin
         for E of Bad_Eps loop
            Assert
              (Named
                 (Ln.Nufft1 (Point, Value, Plus, E, Out_1, Scratch), "eps"),
               "nufft1 eps");
            Assert
              (Named
                 (Ln.Nufft2 (Point, Value, Plus, E, Out_1, Scratch), "eps"),
               "nufft2 eps");
         end loop;
         for B of Bad_X loop
            Assert
              (Named
                 (Ln.Nufft1 ([B], Value, Plus, Good, Out_1, Scratch),
                  "points"),
               "nufft1 points");
            Assert
              (Named
                 (Ln.Nufft2 ([B], Value, Plus, Good, Out_1, Scratch),
                  "points"),
               "nufft2 points");
            for C of Nd.Complex_Array'(1 => (B, 0.0), 2 => (0.0, B)) loop
               Assert
                 (Named
                    (Ln.Nufft1 (Point, [C], Plus, Good, Out_1, Scratch),
                     "strengths"),
                  "nufft1 strengths");
               Assert
                 (Named
                    (Ln.Nufft2 (Point, [C], Plus, Good, Out_1, Scratch),
                     "modes"),
                  "nufft2 modes");
            end loop;
         end loop;
         Assert
           (Named
              (Ln.Nufft1 (Point, Value (1 .. 0), Plus, Good, Out_1, Scratch),
               "strengths"),
            "strengths length");
         Assert
           (Named
              (Ln.Nufft1 (Point, Value, Plus, Good, Empty_O, Scratch), "out"),
            "nufft1 empty out");
         Assert
           (Named
              (Ln.Nufft2 (Point, Value, Plus, Good, Empty_O, Scratch), "out"),
            "nufft2 empty out");
         Assert
           (Named
              (Ln.Nufft2 (Point, Value (1 .. 0), Plus, Good, Out_1, Scratch),
               "modes"),
            "nufft2 empty modes");
         Assert (Out_1 = Initial, "out is unchanged on error");
      end Argument_Errors;
      --  tests/line.rs invalid_arguments_name_the_input_and_preserve_outputs.

      procedure Shape_Errors is
         Good    : constant Real := Eps_Of (1.0E-5);
         Point   : constant Nd.Real_Array := [0.3];
         Value   : constant Nd.Complex_Array := [(2.0, 1.0)];
         Initial : constant Nd.Complex_Array := [(7.0, 8.0)];
         Out_1   : Nd.Complex_Array := Initial;
         Scratch : Nd.Complex_Array (1 .. 128) := [others => Zero];
         Needed  : constant Natural := Scratch_For (1, Good);
         Empty_O : Nd.Complex_Array (1 .. 0);
         Run     : Ln.Length_Result;
         Lengths : constant array (1 .. 3) of Natural := [0, 1, Needed - 1];
      begin
         Assert
           (Named
              (Ln.Nudft2_Direct (Point, Value (1 .. 0), Plus, Out_1), "modes"),
            "direct empty modes");
         Assert
           (Named (Ln.Nudft2_Direct (Point, Value, Plus, Empty_O), "out"),
            "direct out");
         Assert
           (Named
              (Ln.Nudft2_Direct ([Special ("nan")], Value, Plus, Out_1),
               "points"),
            "direct points");
         Assert
           (Named
              (Ln.Nudft2_Direct (Point, [(Special ("inf"), 0.0)], Plus, Out_1),
               "modes"),
            "direct modes");
         Run := Ln.Nufft_Scratch_Len (0, Good);
         Assert (not Run.Ok, "zero modes");
         Run := Ln.Nufft_Scratch_Len (Natural'Last, Good);
         Assert (not Run.Ok and then Run.Failure.Kind = Overflow, "overflow");
         if Real'Digits < 10 then
            Run := Ln.Nufft_Scratch_Len (1, Eps_Of (1.0E-6));
            Assert (not Run.Ok, "f32 limit");
         end if;
         for Len of Lengths loop
            Assert
              (Named
                 (Ln.Nufft1
                    (Point, Value, Plus, Good, Out_1, Scratch (1 .. Len)),
                  "scratch"),
               "nufft1 scratch");
            Assert
              (Named
                 (Ln.Nufft2
                    (Point, Value, Plus, Good, Out_1, Scratch (1 .. Len)),
                  "scratch"),
               "nufft2 scratch");
         end loop;
         Assert (Out_1 = Initial, "out is unchanged on error");
      end Shape_Errors;
      --  tests/line.rs invalid_shapes_and_short_buffers.

      procedure Uncertain_Error
        (S                    : Nd.Complex_Array;
         P                    : Nd.Real_Array;
         Var_Len, Scratch_Len : Natural;
         Name                 : String)
      is
         Good     : constant Real := Eps_Of (1.0E-5);
         Initial  : constant Ty.Complex_Variance := (7.0, 8.0, 9.0);
         Std      : constant Nd.Input_Std_Dev := (S'Length, P'Length, S, P);
         Variance : Nd.Variance_Array (1 .. Var_Len) := [others => Initial];
         Scratch  : Nd.Complex_Array (1 .. Scratch_Len) := [others => Zero];
         Out_1    : Nd.Complex_Array := [(7.0, 8.0)];
      begin
         Assert
           (Named
              (Ln.Nufft1_U
                 ([0.3],
                  [(2.0, 1.0)],
                  Std,
                  Plus,
                  Good,
                  Out_1,
                  Variance,
                  Scratch),
               Name),
            "nufft1_u " & Name);
         Assert (Out_1 = [(7.0, 8.0)], "nufft1_u out is unchanged");
         Assert
           (Named
              (Ln.Nufft2_U
                 ([0.3],
                  [(2.0, 1.0)],
                  Std,
                  Plus,
                  Good,
                  Out_1,
                  Variance,
                  Scratch),
               Name),
            "nufft2_u " & Name);
         Assert (Out_1 = [(7.0, 8.0)], "nufft2_u out is unchanged");
         for V of Variance loop
            Assert (V = Initial, "variance is unchanged");
         end loop;
      end Uncertain_Error;

      procedure Uncertainty_Errors is
         Bad : constant array (1 .. 4) of Real :=
           [-1.0, Special ("nan"), Special ("inf"), Special ("-inf")];
         Z   : constant Nd.Complex_Array := [Zero];
      begin
         for B of Bad loop
            Uncertain_Error ([(B, 0.0)], [0.0], 1, 128, "std_dev");
            Uncertain_Error ([(0.0, B)], [0.0], 1, 128, "std_dev");
            Uncertain_Error (Z, [B], 1, 128, "std_dev");
         end loop;
         Uncertain_Error (Z (1 .. 0), [0.0], 1, 128, "std_dev");
         Uncertain_Error ([Zero, Zero], [0.0], 1, 128, "std_dev");
         Uncertain_Error (Z, [], 1, 128, "std_dev");
         Uncertain_Error (Z, [0.0, 0.0], 1, 128, "std_dev");
         Uncertain_Error (Z, [0.0], 0, 128, "variance");
         Uncertain_Error (Z, [0.0], 1, 0, "scratch");
      end Uncertainty_Errors;
      --  tests/line.rs invalid_uncertainties_name_std_dev.

      procedure Zero_Uncertainties is
         Eps      : constant Real := Eps_Of (Replay_Eps);
         Scratch  : Nd.Complex_Array (1 .. 128) := [others => Zero];
         Out_3    : Nd.Complex_Array (1 .. 3);
         Variance : Nd.Variance_Array (1 .. 3);
         Std      : constant Nd.Input_Std_Dev := (1, 1, [Zero], [0.0]);
         Values   : constant Nd.Complex_Array (1 .. 3) :=
           [others => (0.3, -1.1)];
         Points   : constant Nd.Real_Array := [-1.4, 0.0, 2.7];
      begin
         for Exponent in Sign loop
            Variance := [others => (1.0, 1.0, 1.0)];
            Assert
              (Ln.Nufft1_U
                 (Points, Values, Std, Exponent, Eps, Out_3, Variance, Scratch)
                 .Ok,
               "nufft1_u");
            for V of Variance loop
               Assert (V = Ty.Variance_Zero, "type 1 variance is zero");
            end loop;
            Variance := [others => (1.0, 1.0, 1.0)];
            Assert
              (Ln.Nufft2_U
                 (Points, Values, Std, Exponent, Eps, Out_3, Variance, Scratch)
                 .Ok,
               "nufft2_u");
            for V of Variance loop
               Assert (V = Ty.Variance_Zero, "type 2 variance is zero");
            end loop;
         end loop;
      end Zero_Uncertainties;
      --  tests/line.rs zero_uncertainties_are_exact_zero.

      procedure Edge_Inputs is
         Eps     : constant Real := Eps_Of (Replay_Eps);
         Scratch : Nd.Complex_Array (1 .. 128) := [others => Zero];
         Out_3   : Nd.Complex_Array (1 .. 3) := [others => (1.0, 1.0)];
         Other   : Nd.Complex_Array (1 .. 3);
         Var_3   : Nd.Variance_Array (1 .. 3) := [others => (1.0, 1.0, 1.0)];
         Values  : constant Nd.Complex_Array (1 .. 3) :=
           [others => (0.1, -0.2)];
         Empty_R : Nd.Real_Array (1 .. 0);
         Empty_C : Nd.Complex_Array (1 .. 0);
         Empty_V : Nd.Variance_Array (1 .. 0);
         Empty_S : constant Nd.Input_Std_Dev := (0, 0, [], []);
         Big     : constant Real := Real'Last;
         Extreme : constant Nd.Real_Array := [-Big, Big, -0.0];
      begin
         Assert
           (Ln.Nufft1 (Empty_R, Empty_C, Plus, Eps, Out_3, Scratch).Ok,
            "empty type 1");
         Assert ((for all V of Out_3 => V = Zero), "empty type 1 gives zero");
         Assert
           (Ln.Nufft2 (Empty_R, Out_3, Plus, Eps, Empty_C, Scratch).Ok,
            "empty type 2");
         Assert
           (Ln.Nufft1_U
              (Empty_R, Empty_C, Empty_S, Plus, Eps, Out_3, Var_3, Scratch)
              .Ok,
            "empty type 1 with uncertainty");
         Assert
           ((for all V of Var_3 => V = Ty.Variance_Zero),
            "empty variance is zero");
         Assert
           (Ln.Nufft2_U
              (Empty_R,
               Out_3,
               (1, 0, [Zero], []),
               Minus,
               Eps,
               Empty_C,
               Empty_V,
               Scratch)
              .Ok,
            "empty type 2 with uncertainty");
         Assert
           (Ln.Nufft2 (Extreme, Values, Plus, Eps, Out_3, Scratch).Ok,
            "extreme finite points");
         Assert
           (Ln.Nudft2_Direct (Extreme, Values, Plus, Other).Ok,
            "extreme direct");
         Compare_Sums (Out_3, Other, Values, Eps);
         if Real'Digits > 10 then
            for Exponent in Sign loop
               Assert
                 (Ln.Nufft1
                    ([0.2, -2.1],
                     Values (1 .. 2),
                     Exponent,
                     Eps,
                     Out_3,
                     Scratch)
                    .Ok,
                  "periodic 1");
               Assert
                 (Ln.Nufft1
                    ([0.2 + 8.0 * Ops.Hypot (3.141592653589793, 0.0),
                      -2.1 - 6.0 * Ops.Hypot (3.141592653589793, 0.0)],
                     Values (1 .. 2),
                     Exponent,
                     Eps,
                     Other,
                     Scratch)
                    .Ok,
                  "periodic 2");
               Compare_Sums (Out_3, Other, Values, Eps);
            end loop;
         end if;
      end Edge_Inputs;
      --  tests/line.rs empty_inputs_periodic_points_and_extreme_finite_points.

      procedure Fast_Against_Direct is
         Eps     : constant Real := Eps_Of (Replay_Eps);
         Points  : constant Nd.Real_Array := [0.1, -0.7, 1.9];
         Values  : constant Nd.Complex_Array (1 .. 3) :=
           [others => (0.3, -0.2)];
         Scratch : Nd.Complex_Array (1 .. Scratch_For (19, Eps)) :=
           [others => Zero];
         Fast    : Nd.Complex_Array (1 .. 19);
         Direct  : Nd.Complex_Array (1 .. 19);
         Back    : Nd.Complex_Array (1 .. 3);
      begin
         Assert (Nd.Nudft1_Direct (Points, Values, Plus, Direct).Ok, "direct");
         Assert
           (Ln.Nufft1 (Points, Values, Plus, Eps, Fast, Scratch).Ok, "fast");
         Assert (Close (Fast, Direct, 10.0 * Replay_Eps * 3.0), "close");
         Assert
           (Ln.Nufft2 (Points, Fast, Minus, Eps, Back, Scratch).Ok, "type 2");
      end Fast_Against_Direct;
      --  tests/line.rs fast_transforms_match_direct_sums and the doc examples.

      procedure Uncertain_Sums is
         Eps         : constant Real := Eps_Of (Replay_Eps);
         Seed        : U32 := 81;
         Small_Sizes : constant array (1 .. 4) of Positive := [1, 2, 9, 26];
      begin
         for N of Small_Sizes loop
            declare
               Points    : Nd.Real_Array (1 .. 13);
               Strengths : Nd.Complex_Array (1 .. 13);
               Modes     : Nd.Complex_Array (1 .. N);
            begin
               for P of Points loop
                  P := Ops.From_F64 (3.0 * Random (Seed));
               end loop;
               for C of Strengths loop
                  C.Re := Ops.From_F64 (Random (Seed));
                  C.Im := Ops.From_F64 (Random (Seed));
               end loop;
               for C of Modes loop
                  C.Re := Ops.From_F64 (Random (Seed));
                  C.Im := Ops.From_F64 (Random (Seed));
               end loop;
               for Exponent in Sign loop
                  declare
                     Scratch  :
                       Nd.Complex_Array (1 .. Scratch_For (2 * N + 1, Eps)) :=
                         [others => Zero];
                     Std_1    : constant Nd.Input_Std_Dev :=
                       (1, 1, [(0.1, 0.07)], [0.003]);
                     Values   : Nd.Complex_Array (1 .. N);
                     Plain    : Nd.Complex_Array (1 .. N);
                     Exact    : Nd.Complex_Array (1 .. N);
                     Variance : Nd.Variance_Array (1 .. N);
                     Wanted   : Nd.Variance_Array (1 .. N);
                     Values_P : Nd.Complex_Array (1 .. 13);
                     Plain_P  : Nd.Complex_Array (1 .. 13);
                     Var_P    : Nd.Variance_Array (1 .. 13);
                  begin
                     Assert
                       (Ln.Nufft1_U
                          (Points,
                           Strengths,
                           Std_1,
                           Exponent,
                           Eps,
                           Values,
                           Variance,
                           Scratch)
                          .Ok,
                        "nufft1_u");
                     Assert
                       (Ln.Nufft1
                          (Points, Strengths, Exponent, Eps, Plain, Scratch)
                          .Ok,
                        "nufft1");
                     Assert (Values = Plain, "type 1 value has the same bits");
                     Assert
                       (Nd.Nudft1_Direct_U
                          (Points, Strengths, Std_1, Exponent, Exact, Wanted)
                          .Ok,
                        "direct u");
                     for I in 1 .. N loop
                        declare
                           Limit : constant Long_Float :=
                             10.0
                             * Replay_Eps
                             * Long_Float'Max
                                 (Ops.To_F64 (Wanted (I).Re)
                                  + Ops.To_F64 (Wanted (I).Im),
                                  1.0E-9);
                        begin
                           Assert
                             (abs (Ops.To_F64
                                     (Variance (I).Re - Wanted (I).Re))
                              <= Limit
                              and then abs (Ops.To_F64
                                              (Variance (I).Im
                                               - Wanted (I).Im))
                                       <= Limit
                              and then abs (Ops.To_F64
                                              (Variance (I).Covariance
                                               - Wanted (I).Covariance))
                                       <= Limit,
                              "type 1 variance");
                        end;
                     end loop;
                     Assert
                       (Ln.Nufft2_U
                          (Points,
                           Modes,
                           (1, 1, [(0.04, 0.09)], [0.003]),
                           Exponent,
                           Eps,
                           Values_P,
                           Var_P,
                           Scratch)
                          .Ok,
                        "nufft2_u");
                     Assert
                       (Ln.Nufft2
                          (Points, Modes, Exponent, Eps, Plain_P, Scratch)
                          .Ok,
                        "nufft2");
                     Assert
                       (Values_P = Plain_P, "type 2 value has the same bits");
                  end;
               end loop;
            end;
         end loop;
      end Uncertain_Sums;
      --  tests/line.rs uncertainties_match_squares_and_values_match_bits.

      procedure Rules is
      begin
         Fast_Against_Direct;
         Properties;
         Argument_Errors;
         Shape_Errors;
         Uncertainty_Errors;
         Zero_Uncertainties;
         Edge_Inputs;
         Uncertain_Sums;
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
        (T, Check_Replay_Double'Access, "Line replay of the rows, Long_Float");
      Register_Routine
        (T, Check_Replay_Single'Access, "Line replay of the rows, Float");
      Register_Routine
        (T, Check_Rules_Double'Access, "Line rules, Long_Float");
      Register_Routine (T, Check_Rules_Single'Access, "Line rules, Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("One-dimensional fast sums");
   end Name;

end Ricemath_Nufft_Line_Tests;
