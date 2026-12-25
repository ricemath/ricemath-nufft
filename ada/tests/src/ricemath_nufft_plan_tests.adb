with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Plan;
with Ricemath_Nufft.Types;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Plan_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft;
   use Ricemath_Nufft_Replay;

   package Lf is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   type U64 is mod 2**64;

   function Random (State : in out U64) return Long_Float;
   --  The fixed generator of tests/plan.rs, from -1 to 1.

   function Random (State : in out U64) return Long_Float is
   begin
      State := State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
      return Long_Float (State / 2**33) / 1_073_741_824.0 - 1.0;
   end Random;

   generic
      type Real is digits <>;
      Replay_Eps : Long_Float;
      Prop_Eps : Long_Float;
      Prop_Tol : Long_Float;
   package Cases is
      procedure Replay;
      --  Every fixture row of type1_1d, in both mode orders.
      procedure Rules;
      --  The ports of the Rust tests of the plans.
   private
      pragma
        Warnings
          (Off,
           "formal parameter",
           Reason =>
             "A Tolerance has a fixed profile; a limit may skip a part");
      function Fast_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Scale_Limit (10.0, Replay_Eps, R));
      --  The limit of tests/plan.rs: 10 * eps * scale.

      pragma Warnings (On, "formal parameter");

      Fast_Tol : constant Tolerance := Fast_Limit'Access;
   end Cases;

   package body Cases is

      package Ops is new Ricemath_Nufft.Float_Ops (Real);
      package Ty is new Ricemath_Nufft.Types (Real);
      package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
      package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
      package Pl is new Ricemath_Nufft.Plan (Real, Ops, Ty, Nd, Ln);
      use type Nd.Complex_Array;
      use type Ty.Complex;

      Zero : constant Ty.Complex := Ty.Complex_Zero;

      function Arg (R : Row; I : Positive) return String
      is (To_String (R.Args (I)));

      function Reals (Text : String) return Nd.Real_Array;
      function Complexes (Text : String) return Nd.Complex_Array;
      function Special (Text : String) return Real;
      function Scratch_For (N : Positive; Eps : Real) return Natural;
      function Named (Item : Status; Name : String) return Boolean;
      function Fft_Of (Rising : Nd.Complex_Array) return Nd.Complex_Array;
      function Std_Of
        (S : Nd.Complex_Array; P : Nd.Real_Array) return Nd.Input_Std_Dev;
      function Wave (I, N : Natural; Layout : Mode_Order) return Long_Float;
      procedure Check_Type1
        (Points, Strengths : Nd.Complex_Array; N : Positive; L : Mode_Order);
      procedure Flat
        (Items : Nd.Complex_Array; Got : in out Float_Vectors.Vector);
      procedure Replay_One (R : Row);
      function Run_Batch1
        (Points, Strengths : Nd.Complex_Array;
         Count, N          : Natural;
         L                 : Mode_Order) return Nd.Complex_Array;
      procedure Check_Type2
        (Points : Nd.Real_Array;
         Modes  : Nd.Complex_Array;
         N      : Positive;
         L      : Mode_Order);
      procedure Properties;
      procedure Plan_Errors;
      procedure Batch_Errors;
      procedure Std_Dev_Errors;
      procedure Type1_Uncertain;
      procedure Type2_Uncertain;

      function Reals (Text : String) return Nd.Real_Array is
         Items  : Float_Vectors.Vector;
         Parsed : constant Boolean := List (Text, Items);
         Result : Nd.Real_Array (1 .. Natural (Items.Length));
      begin
         Assert (Parsed, "a list of numbers");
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

      function Scratch_For (N : Positive; Eps : Real) return Natural is
         Len : constant Ln.Length_Result := Ln.Nufft_Scratch_Len (N, Eps);
      begin
         Assert (Len.Ok, "scratch length");
         return Len.Value;
      end Scratch_For;

      function Named (Item : Status; Name : String) return Boolean
      is (not Item.Ok
          and then Ada.Strings.Fixed.Index (Message (Item.Failure), Name)
                   /= 0);

      function Fft_Of (Rising : Nd.Complex_Array) return Nd.Complex_Array is
         N      : constant Natural := Rising'Length;
         Result : Nd.Complex_Array (1 .. N);
      begin
         for I in 0 .. N - 1 loop
            Result (I + 1) := Rising (Rising'First + (I + N / 2) mod N);
         end loop;
         return Result;
      end Fft_Of;
      --  The Rising vector in FFT order (tests/plan.rs fft_of).

      function Std_Of
        (S : Nd.Complex_Array; P : Nd.Real_Array) return Nd.Input_Std_Dev
      is (Strengths_Length => S'Length,
          Points_Length    => P'Length,
          Strengths        => S,
          Points           => P);

      function Wave (I, N : Natural; Layout : Mode_Order) return Long_Float
      is (case Layout is
            when Rising => Long_Float (I) - Long_Float (N / 2),
            when FFT    =>
              (if I < N - N / 2
               then Long_Float (I)
               else Long_Float (I) - Long_Float (N)));
      --  The wave number of item I of N modes in Layout.

      procedure Flat
        (Items : Nd.Complex_Array; Got : in out Float_Vectors.Vector) is
      begin
         for V of Items loop
            Got.Append (Ops.To_F64 (V.Re));
            Got.Append (Ops.To_F64 (V.Im));
         end loop;
      end Flat;

      procedure Replay_One (R : Row) is
         Exponent : constant Sign :=
           (if Arg (R, 1) = "1" then Plus else Minus);
         N        : constant Positive := Positive'Value (Arg (R, 2));
         Points   : constant Nd.Real_Array := Reals (Arg (R, 3));
         Values   : constant Nd.Complex_Array := Complexes (Arg (R, 4));
         Eps      : constant Real := Ops.From_F64 (Replay_Eps);
         Scratch  : Nd.Complex_Array (1 .. Scratch_For (N, Eps)) :=
           [others => Zero];
         Rise     : Nd.Complex_Array (1 .. N) := [others => Zero];
         Got      : Float_Vectors.Vector;
         Worst    : Long_Float;
      begin
         for Layout in Mode_Order loop
            declare
               P        : Pl.Plan1 (Points'Length);
               Out_Data : Nd.Complex_Array (1 .. N) := [others => Zero];
            begin
               Assert
                 (Pl.New_Plan (P, N, Eps, Exponent, Layout, Scratch'Length).Ok,
                  "new plan");
               Assert (Pl.Set_Points (P, Points).Ok, "set points");
               Assert
                 (Pl.Execute1 (P, Values, Out_Data, Scratch).Ok,
                  "type1_1d gives a value");
               if Layout = Mode_Order'First then
                  Rise := Out_Data;
               else
                  Assert (Out_Data = Fft_Of (Rise), "FFT order is rotated");
               end if;
            end;
         end loop;
         Flat (Rise, Got);
         declare
            Text : constant String := Compare (R, Got, Fast_Tol, Worst);
         begin
            Assert (Text = "", Text);
            Assert (Worst >= 0.0, "the ratio of the worst error");
         end;
      end Replay_One;

      procedure Replay is
         First : constant Rows_Result := Rows ("type1_1d");
      begin
         Assert (First.Ok, "rows");
         for R of First.Found loop
            Replay_One (R);
         end loop;
      end Replay;

      function Run_Batch1
        (Points, Strengths : Nd.Complex_Array;
         Count, N          : Natural;
         L                 : Mode_Order) return Nd.Complex_Array
      is
         Eps     : constant Real := Ops.From_F64 (Prop_Eps);
         Pts     : Nd.Real_Array (1 .. Points'Length);
         Output  : Nd.Complex_Array (1 .. N * Count) := [others => Zero];
         Scratch : Nd.Complex_Array (1 .. Scratch_For (N, Eps)) :=
           [others => Zero];
      begin
         for I in Pts'Range loop
            Pts (I) := Points (Points'First + I - 1).Re;
         end loop;
         Assert
           (Pl.Nufft1_Batch
              (Pts,
               Strengths,
               (Count, Minus, Eps, L),
               Pts'Length,
               Output,
               Scratch)
              .Ok,
            "nufft1_batch");
         return Output;
      end Run_Batch1;
      --  Type 1 batch of Count vectors with N modes; the points are the
      --  real parts of Points.

      procedure Check_Type1
        (Points, Strengths : Nd.Complex_Array; N : Positive; L : Mode_Order)
      is
         M      : constant Natural := Points'Length;
         Count  : constant := 3;
         Pts    : Nd.Real_Array (1 .. M);
         Output : constant Nd.Complex_Array :=
           Run_Batch1 (Points, Strengths, Count, N, L);
      begin
         for I in Pts'Range loop
            Pts (I) := Points (I).Re;
         end loop;
         for K in 0 .. Count - 1 loop
            declare
               Part   : constant Nd.Complex_Array :=
                 Strengths (K * M + 1 .. (K + 1) * M);
               Single : constant Nd.Complex_Array :=
                 Run_Batch1 (Points, Part, 1, N, L);
               Direct : Nd.Complex_Array (1 .. N) := [others => Zero];
            begin
               Assert
                 (Output (K * N + 1 .. (K + 1) * N) = Single,
                  "a batch vector has the bits of the single vector");
               Assert
                 (Nd.Nudft1_Direct (Pts, Part, Minus, Direct).Ok, "direct");
               if L = FFT then
                  Direct := Fft_Of (Direct);
               end if;
               for I in Single'Range loop
                  Assert
                    (abs (Ops.To_F64 (Single (I).Re - Direct (I).Re))
                     < Prop_Tol
                     and then abs (Ops.To_F64 (Single (I).Im - Direct (I).Im))
                              < Prop_Tol,
                     "type 1 batch against the direct sum");
               end loop;
            end;
         end loop;
      end Check_Type1;

      procedure Check_Type2
        (Points : Nd.Real_Array;
         Modes  : Nd.Complex_Array;
         N      : Positive;
         L      : Mode_Order)
      is
         M       : constant Natural := Points'Length;
         Count   : constant := 3;
         Eps     : constant Real := Ops.From_F64 (Prop_Eps);
         Got     : Nd.Complex_Array (1 .. M * Count) := [others => Zero];
         Scratch : Nd.Complex_Array (1 .. Scratch_For (N, Eps)) :=
           [others => Zero];
      begin
         Assert
           (Pl.Nufft2_Batch
              (Points, Modes, (Count, Plus, Eps, L), M, Got, Scratch)
              .Ok,
            "nufft2_batch");
         for K in 0 .. Count - 1 loop
            for J in 1 .. M loop
               declare
                  Re : Long_Float := 0.0;
                  Im : Long_Float := 0.0;
                  X  : constant Long_Float := Ops.To_F64 (Points (J));
               begin
                  for I in 0 .. N - 1 loop
                     declare
                        Phase : constant Long_Float := Wave (I, N, L) * X;
                        V     : constant Ty.Complex := Modes (K * N + I + 1);
                        C     : constant Long_Float := Lf.Cos (Phase);
                        S     : constant Long_Float := Lf.Sin (Phase);
                     begin
                        Re :=
                          Re + Ops.To_F64 (V.Re) * C - Ops.To_F64 (V.Im) * S;
                        Im :=
                          Im + Ops.To_F64 (V.Re) * S + Ops.To_F64 (V.Im) * C;
                     end;
                  end loop;
                  Assert
                    (abs (Ops.To_F64 (Got (K * M + J).Re) - Re) < Prop_Tol
                     and then abs (Ops.To_F64 (Got (K * M + J).Im) - Im)
                              < Prop_Tol,
                     "type 2 batch against the defining sum");
               end;
            end loop;
         end loop;
      end Check_Type2;

      procedure Properties is
         State  : U64 := 7;
         Sizes  : constant array (1 .. 8) of Positive :=
           [1, 2, 3, 7, 8, 15, 16, 33];
         Counts : constant array (1 .. 4) of Natural := [0, 1, 5, 40];
      begin
         for N of Sizes loop
            for M of Counts loop
               declare
                  Points    : Nd.Complex_Array (1 .. M);
                  Pts       : Nd.Real_Array (1 .. M);
                  Strengths : Nd.Complex_Array (1 .. M * 3);
                  Modes     : Nd.Complex_Array (1 .. N * 3);
               begin
                  for I in Points'Range loop
                     Points (I) :=
                       (Re => Ops.From_F64 (Random (State) * 9.0), Im => 0.0);
                     Pts (I) := Points (I).Re;
                  end loop;
                  for V of Strengths loop
                     V.Re := Ops.From_F64 (Random (State));
                     V.Im := Ops.From_F64 (Random (State));
                  end loop;
                  for V of Modes loop
                     V.Re := Ops.From_F64 (Random (State));
                     V.Im := Ops.From_F64 (Random (State));
                  end loop;
                  for L in Mode_Order loop
                     Check_Type1 (Points, Strengths, N, L);
                     Check_Type2 (Pts, Modes, N, L);
                  end loop;
               end;
            end loop;
         end loop;
      end Properties;
      --  tests/plan.rs property_sizes_batches_and_type2.

      procedure Plan_Errors is
         Eps     : constant Real := Ops.From_F64 (1.0E-4);
         Ok      : constant Nd.Complex_Array (1 .. 2) :=
           [others => (Re => 1.0, Im => 0.0)];
         Bad     : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => Special ("inf"), Im => 0.0)];
         Scratch : Nd.Complex_Array (1 .. 64) := [others => Zero];
         Tiny    : Nd.Complex_Array (1 .. 2) := [others => Zero];
         Output  : Nd.Complex_Array (1 .. 4) := [others => Zero];
         Two     : Pl.Plan1 (2);
         One     : Pl.Plan1 (1);
         Half    : constant Nd.Real_Array (1 .. 1) := [0.5];
      begin
         Assert
           (Named (Pl.New_Plan (Two, 0, Eps, Plus, Rising, 64), "modes"),
            "n = 0 names modes");
         Assert
           (Named
              (Pl.New_Plan (Two, 4, Ops.From_F64 (2.0), Plus, Rising, 64),
               "eps"),
            "a big tolerance names eps");
         Assert
           (Named
              (Pl.New_Plan (Two, 4, Eps, Plus, Rising, Tiny'Length),
               "scratch"),
            "a short scratch names scratch");
         Assert
           (Pl.New_Plan (One, 4, Eps, Plus, Rising, 64).Ok, "a good plan");
         Assert
           (Named (Pl.Set_Points (One, [0.0, 1.0]), "order"),
            "a short order buffer names order");
         Assert
           (Named (Pl.Set_Points (One, [Special ("nan")]), "points"),
            "a NaN point names points");
         Assert (Pl.Set_Points (One, Half).Ok, "one point");
         Assert
           (Named (Pl.Execute1 (One, Ok, Output, Scratch), "strengths"),
            "two strengths for one point");
         Assert
           (Named
              (Pl.Execute1 (One, Ok (1 .. 1), Output (1 .. 3), Scratch),
               "out"),
            "a short output names out");
         Assert
           (Named (Pl.Execute2 (One, Ok, Output, Scratch), "modes"),
            "two modes for four modes");
         Assert
           (Named (Pl.Execute1 (One, Bad, Output, Scratch), "strengths"),
            "an infinite strength names strengths");
         Assert (Output = [1 .. 4 => Zero], "the output is unchanged");
      end Plan_Errors;
      --  tests/plan.rs plan_errors_name_the_argument.

      procedure Batch_Errors is
         Eps     : constant Real := Ops.From_F64 (1.0E-4);
         Ok      : constant Nd.Complex_Array (1 .. 2) :=
           [others => (Re => 1.0, Im => 0.0)];
         Zero_P  : constant Nd.Real_Array (1 .. 1) := [0.0];
         Output  : Nd.Complex_Array (1 .. 4) := [others => Zero];
         Scratch : Nd.Complex_Array (1 .. 64) := [others => Zero];
      begin
         Assert
           (Named
              (Pl.Nufft1_Batch
                 (Zero_P,
                  Ok (1 .. 1),
                  (0, Plus, Eps, Rising),
                  1,
                  Output,
                  Scratch),
               "count"),
            "count 0 names count");
         Assert
           (Named
              (Pl.Nufft2_Batch
                 (Zero_P, Ok, (2, Plus, Eps, Rising), 1, Output, Scratch),
               "out"),
            "a wrong output length names out");
      end Batch_Errors;
      --  tests/plan.rs batch_errors_name_the_argument.

      procedure Std_Dev_Errors is
         Eps      : constant Real := Ops.From_F64 (Prop_Eps);
         Points   : constant Nd.Real_Array (1 .. 3) := [0.1, 0.7, 1.3];
         C        : constant Nd.Complex_Array (1 .. 3) :=
           [others => (Re => 1.0, Im => 0.5)];
         One      : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => 1.0, Im => 0.0)];
         Zero_P   : constant Nd.Real_Array (1 .. 1) := [0.0];
         Negative : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => -1.0, Im => 0.0)];
         Not_Num  : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => Special ("nan"), Im => 0.0)];
         Many     : constant Nd.Complex_Array (1 .. 2) :=
           [others => (Re => 1.0, Im => 0.0)];
      begin
         for Which in 1 .. 7 loop
            declare
               Bad      : constant Nd.Input_Std_Dev :=
                 (case Which is
                    when 1 => Std_Of (Negative, Zero_P),
                    when 2 => Std_Of (Not_Num, Zero_P),
                    when 3 => Std_Of (Many, Zero_P),
                    when 4 => Std_Of (One, [0.0, 0.0]),
                    when 5 => Std_Of (One, [0.5]),
                    when 6 => Std_Of (One, [-0.5]),
                    when 7 => Std_Of (One, [Special ("inf")]));
               Output   : Nd.Complex_Array (1 .. 9) := [others => Zero];
               Variance : Nd.Variance_Array (1 .. 9) :=
                 [others => Ty.Variance_Zero];
               Scratch  : Nd.Complex_Array (1 .. Scratch_For (19, Eps)) :=
                 [others => Zero];
               Out2     : Nd.Complex_Array (1 .. 3) := [others => Zero];
               Var2     : Nd.Variance_Array (1 .. 3) :=
                 [others => Ty.Variance_Zero];
               Big      : Nd.Complex_Array (1 .. 256) := [others => Zero];
            begin
               Assert
                 (Named
                    (Pl.Nufft1_Batch_U
                       (Points,
                        C,
                        Bad,
                        (1, Plus, Eps, Rising),
                        3,
                        Output,
                        Variance,
                        Scratch),
                     "std_dev"),
                  "type 1 batch names std_dev");
               Assert
                 (Named
                    (Pl.Nufft2_Batch_U
                       (Points,
                        C,
                        Bad,
                        (1, Plus, Eps, Rising),
                        3,
                        Out2,
                        Var2,
                        Big),
                     "std_dev"),
                  "type 2 batch names std_dev");
            end;
         end loop;
      end Std_Dev_Errors;
      --  tests/plan.rs std_dev_errors_name_std_dev.

      procedure Type1_Uncertain is
         State : U64 := 11;
         N     : constant := 9;
         M     : constant := 6;
         Count : constant := 3;
         Eps   : constant Real := Ops.From_F64 (Prop_Eps);
         Pts   : Nd.Real_Array (1 .. M);
         Str   : Nd.Complex_Array (1 .. M * Count);
         S     : Nd.Complex_Array (1 .. M);
      begin
         for X of Pts loop
            X := Ops.From_F64 (Random (State) * 3.0);
         end loop;
         for V of Str loop
            V.Re := Ops.From_F64 (Random (State));
            V.Im := Ops.From_F64 (Random (State));
         end loop;
         for V of S loop
            V.Re := Ops.From_F64 (abs Random (State));
            V.Im := Ops.From_F64 (abs Random (State));
         end loop;
         for L in Mode_Order loop
            declare
               Std      : constant Nd.Input_Std_Dev := Std_Of (S, [0.0]);
               Output   : Nd.Complex_Array (1 .. N * Count) :=
                 [others => Zero];
               Plain    : Nd.Complex_Array (1 .. N * Count) :=
                 [others => Zero];
               Variance : Nd.Variance_Array (1 .. N) :=
                 [others => Ty.Variance_Zero];
               Direct   : Nd.Complex_Array (1 .. N) := [others => Zero];
               Dv       : Nd.Variance_Array (1 .. N) :=
                 [others => Ty.Variance_Zero];
               Scratch  :
                 Nd.Complex_Array (1 .. Scratch_For (2 * N + 1, Eps)) :=
                   [others => Zero];
               Setup    : constant Pl.Batch_Setup := (Count, Plus, Eps, L);
            begin
               Assert
                 (Pl.Nufft1_Batch_U
                    (Pts, Str, Std, Setup, M, Output, Variance, Scratch)
                    .Ok,
                  "nufft1_batch_u");
               Assert
                 (Pl.Nufft1_Batch (Pts, Str, Setup, M, Plain, Scratch).Ok,
                  "nufft1_batch");
               Assert (Output = Plain, "the values have the same bits");
               Assert
                 (Nd.Nudft1_Direct_U (Pts, Str (1 .. M), Std, Plus, Direct, Dv)
                    .Ok,
                  "direct sum with uncertainties");
               if L = FFT then
                  declare
                     Copy : constant Nd.Variance_Array := Dv;
                  begin
                     for I in 0 .. N - 1 loop
                        Dv (I + 1) := Copy (1 + (I + N / 2) mod N);
                     end loop;
                  end;
               end if;
               for I in 1 .. N loop
                  Assert
                    (abs (Ops.To_F64 (Variance (I).Re - Dv (I).Re)) < Prop_Tol
                     and then abs (Ops.To_F64 (Variance (I).Im - Dv (I).Im))
                              < Prop_Tol
                     and then abs (Ops.To_F64
                                     (Variance (I).Covariance
                                      - Dv (I).Covariance))
                              < Prop_Tol,
                     "variance against the direct sum");
               end loop;
            end;
         end loop;
      end Type1_Uncertain;
      --  tests/plan.rs type1_uncertainty_agrees_with_direct_sum_and_has_
      --  same_bits.

      procedure Type2_Uncertain is
         State : U64 := 12;
         N     : constant := 9;
         M     : constant := 6;
         Eps   : constant Real := Ops.From_F64 (Prop_Eps);
         Pts   : Nd.Real_Array (1 .. M);
         Modes : Nd.Complex_Array (1 .. N);
         Sm    : constant Nd.Complex_Array (1 .. N) :=
           [others => (Re => 0.1, Im => 0.2)];
         Std   : constant Nd.Input_Std_Dev := Std_Of (Sm, [0.0]);
         Out_U : Nd.Complex_Array (1 .. M) := [others => Zero];
         Plain : Nd.Complex_Array (1 .. M) := [others => Zero];
         Var   : Nd.Variance_Array (1 .. M) := [others => Ty.Variance_Zero];
         Big   : Nd.Complex_Array (1 .. 256) := [others => Zero];
         Setup : constant Pl.Batch_Setup := (1, Plus, Eps, Rising);
      begin
         for X of Pts loop
            X := Ops.From_F64 (Random (State) * 3.0);
         end loop;
         for V of Modes loop
            V.Re := Ops.From_F64 (Random (State));
            V.Im := Ops.From_F64 (Random (State));
         end loop;
         Assert
           (Pl.Nufft2_Batch_U (Pts, Modes, Std, Setup, M, Out_U, Var, Big).Ok,
            "nufft2_batch_u");
         Assert
           (Pl.Nufft2_Batch (Pts, Modes, Setup, M, Plain, Big).Ok,
            "nufft2_batch");
         Assert (Out_U = Plain, "the values have the same bits");
         Assert
           (Named
              (Pl.Nufft2_Batch_U
                 (Pts, Modes, Std, (1, Plus, Eps, FFT), M, Out_U, Var, Big),
               "mode_order"),
            "FFT order names mode_order");
         for J in 1 .. M loop
            declare
               X   : constant Long_Float := Ops.To_F64 (Pts (J));
               Re  : Long_Float := 0.0;
               Im  : Long_Float := 0.0;
               Cov : Long_Float := 0.0;
            begin
               for I in 0 .. N - 1 loop
                  declare
                     K  : constant Long_Float := Wave (I, N, Rising);
                     Si : constant Long_Float := Lf.Sin (K * X);
                     Co : constant Long_Float := Lf.Cos (K * X);
                  begin
                     Re := Re + (Co * 0.1)**2 + (Si * 0.2)**2;
                     Im := Im + (Si * 0.1)**2 + (Co * 0.2)**2;
                     Cov := Cov + Co * Si * (0.01 - 0.04);
                  end;
               end loop;
               Assert
                 (abs (Ops.To_F64 (Var (J).Re) - Re) < Prop_Tol
                  and then abs (Ops.To_F64 (Var (J).Im) - Im) < Prop_Tol
                  and then abs (Ops.To_F64 (Var (J).Covariance) - Cov)
                           < Prop_Tol,
                  "type 2 variance against the squares");
            end;
         end loop;
      end Type2_Uncertain;
      --  tests/plan.rs type2_uncertainty_agrees_with_direct_sum_and_has_
      --  same_bits.

      procedure Rules is
      begin
         Properties;
         Plan_Errors;
         Batch_Errors;
         Std_Dev_Errors;
         Type1_Uncertain;
         Type2_Uncertain;
      end Rules;

   end Cases;

   package Double is new Cases (Long_Float, 1.0E-12, 1.0E-10, 1.0E-8);
   package Single is new Cases (Float, 1.0E-5, 1.0E-5, 2.0E-3);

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
        (T, Check_Replay_Double'Access, "Plan replay of the rows, Long_Float");
      Register_Routine
        (T, Check_Replay_Single'Access, "Plan replay of the rows, Float");
      Register_Routine
        (T, Check_Rules_Double'Access, "Plan rules, Long_Float");
      Register_Routine (T, Check_Rules_Single'Access, "Plan rules, Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Plans and batches");
   end Name;

end Ricemath_Nufft_Plan_Tests;
