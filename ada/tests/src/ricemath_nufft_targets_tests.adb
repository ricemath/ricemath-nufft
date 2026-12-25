with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Grid;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Targets;
with Ricemath_Nufft.Types;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Targets_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft;
   use Ricemath_Nufft_Replay;

   package Lf is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   type U32 is mod 2**32;

   function Random (Seed : in out U32) return Long_Float;
   --  The fixed generator of tests/targets.rs, from -1 to 1.

   function Random (Seed : in out U32) return Long_Float is
   begin
      Seed := Seed * 1_664_525 + 1_013_904_223;
      return Long_Float (Seed) / 4_294_967_295.0 * 2.0 - 1.0;
   end Random;

   generic
      type Real is digits <>;
      Replay_Eps : Long_Float;
      Many_Eps : Boolean;
   package Cases is
      procedure Replay;
      --  Every fixture row of type3_1d, type3_2d and type3_3d.
      procedure Rules;
      --  The ports of the Rust tests of the targets.
   private
      pragma
        Warnings
          (Off,
           "formal parameter",
           Reason =>
             "A Tolerance has a fixed profile; a limit may skip a part");
      function Fast_Limit (R : Row; Expected : Long_Float) return Long_Float
      is (Scale_Limit (10.0, Replay_Eps, R));
      --  The limit of tests/targets.rs: 10 * eps * scale.

      pragma Warnings (On, "formal parameter");

      Fast_Tol : constant Tolerance := Fast_Limit'Access;
   end Cases;

   package body Cases is

      package Ops is new Ricemath_Nufft.Float_Ops (Real);
      package Ty is new Ricemath_Nufft.Types (Real);
      package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
      package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
      package Gr is new Ricemath_Nufft.Grid (Real, Ops, Ty, Nd);
      package Tg is new Ricemath_Nufft.Targets (Real, Ops, Ty, Nd, Ln, Gr);
      use type Nd.Complex_Array;
      use type Nd.Variance_Array;
      use type Ty.Complex;

      Zero : constant Ty.Complex := Ty.Complex_Zero;

      type Scratch_Access is access Nd.Complex_Array;
      --  The grids of three-dimensional sums are too big for the stack.

      function Arg (R : Row; I : Positive) return String
      is (To_String (R.Args (I)));

      function Special (Text : String) return Real;
      function Numbers (Text : String) return Float_Vectors.Vector;
      function Scratch_For
        (Points, Targets : Gr.Point_Array; Eps : Real) return Natural;
      function New_Scratch
        (Points, Targets : Gr.Point_Array; Eps : Real) return Scratch_Access;
      procedure Fill
        (Seed   : in out U32;
         M      : out Gr.Point_Array;
         Spread : Long_Float;
         Offset : Long_Float);
      function Named (Item : Status; Name : String) return Boolean;
      function Named (Item : Ln.Length_Result; Name : String) return Boolean;
      function Matrix (Text : String; D : Positive) return Gr.Point_Array;
      function Complexes (Text : String) return Nd.Complex_Array;
      procedure Replay_One (R : Row; D : Positive);
      procedure Property
        (D, Count, Target_Count : Positive; Offset, Eps_Value : Long_Float);
      procedure Uncertainty
        (D, Count, Target_Count : Positive; Eps_Value : Long_Float);
      procedure Input_Errors;
      procedure Std_Dev_Errors;
      procedure Degenerate;

      function Special (Text : String) return Real is
         Value : Long_Float;
      begin
         Assert (Ricemath_Nufft_Fixture.Parse_Float (Text, Value), Text);
         return Ops.From_F64 (Value);
      end Special;

      function Named (Item : Status; Name : String) return Boolean
      is (not Item.Ok
          and then Ada.Strings.Fixed.Index (Message (Item.Failure), Name)
                   /= 0);

      function Named (Item : Ln.Length_Result; Name : String) return Boolean
      is (not Item.Ok
          and then Ada.Strings.Fixed.Index (Message (Item.Failure), Name)
                   /= 0);

      function Numbers (Text : String) return Float_Vectors.Vector is
         Items  : Float_Vectors.Vector;
         Parsed : constant Boolean := List (Text, Items);
      begin
         Assert (Parsed, "a list of numbers");
         return Items;
      end Numbers;

      function Matrix (Text : String; D : Positive) return Gr.Point_Array is
         Items  : constant Float_Vectors.Vector := Numbers (Text);
         Rows   : constant Natural := Natural (Items.Length) / D;
         Result : Gr.Point_Array (1 .. Rows, 1 .. D);
      begin
         for I in 1 .. Rows loop
            for A in 1 .. D loop
               Result (I, A) := Ops.From_F64 (Items ((I - 1) * D + A));
            end loop;
         end loop;
         return Result;
      end Matrix;

      function Complexes (Text : String) return Nd.Complex_Array is
         Items  : constant Float_Vectors.Vector := Numbers (Text);
         Result : Nd.Complex_Array (1 .. Natural (Items.Length) / 2);
      begin
         for I in Result'Range loop
            Result (I) :=
              (Re => Ops.From_F64 (Items (2 * I - 1)),
               Im => Ops.From_F64 (Items (2 * I)));
         end loop;
         return Result;
      end Complexes;

      function Scratch_For
        (Points, Targets : Gr.Point_Array; Eps : Real) return Natural
      is
         Len : constant Ln.Length_Result :=
           Tg.Nufft3_Scratch_Len (Points, Targets, Eps);
      begin
         Assert (Len.Ok, "scratch length");
         return Len.Value;
      end Scratch_For;

      function New_Scratch
        (Points, Targets : Gr.Point_Array; Eps : Real) return Scratch_Access is
      begin
         return
           new Nd.Complex_Array'
             (1 .. Scratch_For (Points, Targets, Eps) => Zero);
      end New_Scratch;

      procedure Replay_One (R : Row; D : Positive) is
         Exponent    : constant Sign :=
           (if Arg (R, 1) = "1" then Plus else Minus);
         Targets     : constant Gr.Point_Array := Matrix (Arg (R, 2), D);
         Points      : constant Gr.Point_Array := Matrix (Arg (R, 3), D);
         Strengths   : constant Nd.Complex_Array := Complexes (Arg (R, 4));
         Eps         : constant Real := Ops.From_F64 (Replay_Eps);
         Scratch_Box : constant Scratch_Access :=
           New_Scratch (Points, Targets, Eps);
         Scratch     : Nd.Complex_Array renames Scratch_Box.all;
         Output      : Nd.Complex_Array (1 .. Targets'Length (1)) :=
           [others => Zero];
         Got         : Float_Vectors.Vector;
         Worst       : Long_Float;
      begin
         Assert
           (Tg.Nufft3
              (Points, Strengths, Targets, Exponent, Eps, Output, Scratch)
              .Ok,
            "type3 gives a value");
         for V of Output loop
            Got.Append (Ops.To_F64 (V.Re));
            Got.Append (Ops.To_F64 (V.Im));
         end loop;
         declare
            Text : constant String := Compare (R, Got, Fast_Tol, Worst);
         begin
            Assert (Text = "", Text);
            Assert (Worst >= 0.0, "the ratio of the worst error");
         end;
      end Replay_One;

      procedure Replay is
         Names : constant array (1 .. 3) of String (1 .. 8) :=
           ["type3_1d", "type3_2d", "type3_3d"];
      begin
         for D in 1 .. 3 loop
            declare
               Found : constant Rows_Result := Rows (Names (D));
            begin
               Assert (Found.Ok, "rows");
               for R of Found.Found loop
                  Replay_One (R, D);
               end loop;
            end;
         end loop;
      end Replay;

      procedure Fill
        (Seed   : in out U32;
         M      : out Gr.Point_Array;
         Spread : Long_Float;
         Offset : Long_Float) is
      begin
         for I in M'Range (1) loop
            for A in M'Range (2) loop
               M (I, A) := Ops.From_F64 (Spread * Random (Seed) + Offset);
            end loop;
         end loop;
      end Fill;
      --  Row-major values Spread * random + Offset, as in tests/targets.rs.

      procedure Property
        (D, Count, Target_Count : Positive; Offset, Eps_Value : Long_Float)
      is
         Seed      : U32 := 183;
         Eps       : constant Real := Ops.From_F64 (Eps_Value);
         Points    : Gr.Point_Array (1 .. Count, 1 .. D);
         Targets   : Gr.Point_Array (1 .. Target_Count, 1 .. D);
         Strengths : Nd.Complex_Array (1 .. Count);
      begin
         Fill (Seed, Points, 0.3, Offset);
         Fill (Seed, Targets, 0.7, -Offset);
         for C of Strengths loop
            C.Re := Ops.From_F64 (Random (Seed));
            C.Im := Ops.From_F64 (Random (Seed));
         end loop;
         declare
            Scratch_Box : constant Scratch_Access :=
              New_Scratch (Points, Targets, Eps);
            Scratch     : Nd.Complex_Array renames Scratch_Box.all;
            Output      : Nd.Complex_Array (1 .. Target_Count);
         begin
            for Exponent in Sign loop
               Assert
                 (Tg.Nufft3
                    (Points,
                     Strengths,
                     Targets,
                     Exponent,
                     Eps,
                     Output,
                     Scratch)
                    .Ok,
                  "nufft3");
               declare
                  Error : Long_Float := 0.0;
                  Norm  : Long_Float := 0.0;
               begin
                  for K in 1 .. Target_Count loop
                     declare
                        Re : Long_Float := 0.0;
                        Im : Long_Float := 0.0;
                     begin
                        for J in 1 .. Count loop
                           declare
                              Angle : Long_Float := 0.0;
                              C     : constant Ty.Complex := Strengths (J);
                           begin
                              for A in 1 .. D loop
                                 Angle :=
                                   Angle
                                   + Ops.To_F64 (Points (J, A))
                                     * Ops.To_F64 (Targets (K, A));
                              end loop;
                              declare
                                 Co : constant Long_Float := Lf.Cos (Angle);
                                 Si : constant Long_Float :=
                                   (if Exponent = Plus
                                    then Lf.Sin (Angle)
                                    else -Lf.Sin (Angle));
                                 Cr : constant Long_Float := Ops.To_F64 (C.Re);
                                 Ci : constant Long_Float := Ops.To_F64 (C.Im);
                              begin
                                 Re := Re + Cr * Co - Ci * Si;
                                 Im := Im + Cr * Si + Ci * Co;
                              end;
                           end;
                        end loop;
                        Error :=
                          Error
                          + (Ops.To_F64 (Output (K).Re) - Re)**2
                          + (Ops.To_F64 (Output (K).Im) - Im)**2;
                        Norm := Norm + Re**2 + Im**2;
                     end;
                  end loop;
                  Assert
                    (Lf.Sqrt (Error) <= 10.0 * Eps_Value * Lf.Sqrt (Norm),
                     "type 3 against the defining sum");
               end;
            end loop;
         end;
      end Property;
      --  tests/targets.rs random_fast_1d, random_fast_2d, random_fast_3d.

      procedure Uncertainty
        (D, Count, Target_Count : Positive; Eps_Value : Long_Float)
      is
         Seed      : U32 := 617;
         Eps       : constant Real := Ops.From_F64 (Eps_Value);
         Spread    : constant Long_Float := (if D = 3 then 0.1 else 1.0);
         Points    : Gr.Point_Array (1 .. Count, 1 .. D);
         Targets   : Gr.Point_Array (1 .. Target_Count, 1 .. D);
         Strengths : Nd.Complex_Array (1 .. Count);
         Std       : Gr.Grid_Std_Dev (Count, Count, D);
      begin
         Fill (Seed, Points, Spread, 0.3);
         Fill (Seed, Targets, Spread, -0.2);
         for C of Strengths loop
            C.Re := Ops.From_F64 (Random (Seed));
            C.Im := Ops.From_F64 (Random (Seed));
         end loop;
         for S of Std.Strengths loop
            S.Re := Ops.From_F64 (0.1 * abs Random (Seed));
            S.Im := Ops.From_F64 (0.2 * abs Random (Seed));
         end loop;
         for I in 1 .. Count loop
            for A in 1 .. D loop
               Std.Points (I, A) := Ops.From_F64 (0.01 * abs Random (Seed));
            end loop;
         end loop;
         declare
            Scratch_Box : constant Scratch_Access :=
              New_Scratch (Points, Targets, Eps);
            Scratch     : Nd.Complex_Array renames Scratch_Box.all;
            Output      : Nd.Complex_Array (1 .. Target_Count) :=
              [others => Zero];
            Plain       : Nd.Complex_Array (1 .. Target_Count) :=
              [others => Zero];
            Variance    : Nd.Variance_Array (1 .. Target_Count) :=
              [others => Ty.Variance_Zero];
         begin
            for Exponent in Sign loop
               exit when D = 3 and then Exponent = Plus;
               Assert
                 (Tg.Nufft3
                    (Points, Strengths, Targets, Exponent, Eps, Plain, Scratch)
                    .Ok,
                  "nufft3");
               Assert
                 (Tg.Nufft3_U
                    (Points,
                     Strengths,
                     Targets,
                     Std,
                     Exponent,
                     Eps,
                     Output,
                     Variance,
                     Scratch)
                    .Ok,
                  "nufft3_u");
               Assert (Output = Plain, "the values have the same bits");
               for K in 1 .. Target_Count loop
                  declare
                     Re  : Long_Float := 0.0;
                     Im  : Long_Float := 0.0;
                     Cov : Long_Float := 0.0;
                  begin
                     for J in 1 .. Count loop
                        declare
                           Angle : Long_Float := 0.0;
                        begin
                           for A in 1 .. D loop
                              Angle :=
                                Angle
                                + Ops.To_F64 (Points (J, A))
                                  * Ops.To_F64 (Targets (K, A));
                           end loop;
                           declare
                              Co    : constant Long_Float := Lf.Cos (Angle);
                              Si    : constant Long_Float :=
                                (if Exponent = Plus
                                 then Lf.Sin (Angle)
                                 else -Lf.Sin (Angle));
                              Sigma : constant Ty.Complex := Std.Strengths (J);
                              A2    : constant Long_Float :=
                                Ops.To_F64 (Sigma.Re)**2;
                              B2    : constant Long_Float :=
                                Ops.To_F64 (Sigma.Im)**2;
                              C     : constant Ty.Complex := Strengths (J);
                              Cr    : constant Long_Float :=
                                Ops.To_F64 (C.Re)
                                * Co
                                - Ops.To_F64 (C.Im) * Si;
                              Ci    : constant Long_Float :=
                                Ops.To_F64 (C.Re)
                                * Si
                                + Ops.To_F64 (C.Im) * Co;
                           begin
                              Re := Re + Co * Co * A2 + Si * Si * B2;
                              Im := Im + Si * Si * A2 + Co * Co * B2;
                              Cov := Cov + Co * Si * (A2 - B2);
                              for A in 1 .. D loop
                                 declare
                                    Scale : constant Long_Float :=
                                      (Ops.To_F64 (Targets (K, A))
                                       * Ops.To_F64 (Std.Points (J, A)))
                                      **2;
                                 begin
                                    Re := Re + Ci * Ci * Scale;
                                    Im := Im + Cr * Cr * Scale;
                                    Cov := Cov - Cr * Ci * Scale;
                                 end;
                              end loop;
                           end;
                        end;
                     end loop;
                     declare
                        function Close (A, B : Long_Float) return Boolean
                        is (abs (A - B)
                            < 10.0 * Eps_Value * Long_Float'Max (abs B, 1.0));
                     begin
                        Assert
                          (Close (Ops.To_F64 (Variance (K).Re), Re)
                           and then Close (Ops.To_F64 (Variance (K).Im), Im)
                           and then Close
                                      (Ops.To_F64 (Variance (K).Covariance),
                                       Cov),
                           "variance against the defining sums");
                     end;
                  end;
               end loop;
            end loop;
         end;
      end Uncertainty;
      --  tests/targets.rs uncertainty_direct_all_dimensions and
      --  uncertainty_fast_1d, uncertainty_fast_2d.

      procedure Input_Errors is
         Eps         : constant Real := Ops.From_F64 (Replay_Eps * 1000.0);
         Points      : constant Gr.Point_Array (1 .. 1, 1 .. 1) := [[0.5]];
         Targets     : constant Gr.Point_Array (1 .. 1, 1 .. 1) := [[0.3]];
         Strength    : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => 1.0, Im => 2.0)];
         Scratch_Box : constant Scratch_Access :=
           New_Scratch (Points, Targets, Eps);
         Scratch     : Nd.Complex_Array renames Scratch_Box.all;
         Sentinel    : constant Ty.Complex := (Re => 23.0, Im => 17.0);
         Output      : Nd.Complex_Array (1 .. 1) := [others => Sentinel];
         None        : Nd.Complex_Array (1 .. 0);
         Empty       : Nd.Complex_Array (1 .. 0);

         function Call
           (P : Gr.Point_Array;
            C : Nd.Complex_Array;
            T : Gr.Point_Array;
            E : Real) return Status
         is (Tg.Nufft3 (P, C, T, Plus, E, Output, Scratch));
      begin
         Assert
           (Named
              (Tg.Nufft3
                 (Points, Strength, Targets, Plus, Eps, Empty, Scratch),
               "out"),
            "an empty output names out");
         Assert
           (Named
              (Tg.Nufft3 (Points, Strength, Targets, Plus, Eps, Output, None),
               "scratch"),
            "an empty scratch names scratch");
         Assert
           (Named (Call (Points, None, Targets, Eps), "strengths"),
            "no strengths name strengths");
         for Which in 1 .. 3 loop
            declare
               Bad : constant Real :=
                 Special
                   (case Which is
                      when 1      => "nan",
                      when 2      => "inf",
                      when others => "-inf");
            begin
               Assert
                 (Named (Call ([[Bad]], Strength, Targets, Eps), "points"),
                  "a bad point names points");
               Assert
                 (Named
                    (Call (Points, [(Re => Bad, Im => 0.0)], Targets, Eps),
                     "strengths"),
                  "a bad strength names strengths");
               Assert
                 (Named (Call (Points, Strength, [[Bad]], Eps), "targets"),
                  "a bad target names targets");
            end;
         end loop;
         for Which in 1 .. 6 loop
            declare
               E : constant Real :=
                 (case Which is
                    when 1      => Ops.From_F64 (0.0),
                    when 2      => Ops.From_F64 (-1.0),
                    when 3      => Ops.From_F64 (0.2),
                    when 4      => Ops.From_F64 (1.0E-13),
                    when 5      => Special ("nan"),
                    when others => Special ("inf"));
            begin
               Assert
                 (Named (Call (Points, Strength, Targets, E), "eps"),
                  "a tolerance out of range names eps");
            end;
         end loop;
         declare
            Wide : constant Gr.Point_Array (1 .. 2, 1 .. 1) :=
              [[-1.0E12], [1.0E12]];
            Cube : constant Gr.Point_Array (1 .. 2, 1 .. 3) :=
              [[-100.0, -100.0, -100.0], [100.0, 100.0, 100.0]];
            Four : constant Gr.Point_Array (1 .. 1, 1 .. 4) :=
              [[0.0, 0.0, 0.0, 0.0]];
         begin
            Assert
              (Named (Tg.Nufft3_Scratch_Len (Four, Four, Eps), "points"),
               "four axes name points");
            Assert
              (Named (Tg.Nufft3_Scratch_Len (Wide, Wide, Eps), "targets"),
               "a wide range names targets");
            Assert
              (Named (Tg.Nufft3_Scratch_Len (Cube, Cube, Eps), "targets"),
               "a big grid names targets");
         end;
         Assert (Output (1) = Sentinel, "the output is unchanged");
      end Input_Errors;
      --  tests/targets.rs input_errors_and_unchanged_buffers.

      procedure Std_Dev_Errors is
         Eps         : constant Real := Ops.From_F64 (Replay_Eps * 1000.0);
         Points      : constant Gr.Point_Array (1 .. 1, 1 .. 1) := [[0.3]];
         Strengths   : constant Nd.Complex_Array (1 .. 1) :=
           [(Re => 1.0, Im => 2.0)];
         Scratch_Box : constant Scratch_Access :=
           New_Scratch (Points, Points, Eps);
         Scratch     : Nd.Complex_Array renames Scratch_Box.all;
         Marker      : constant Ty.Complex := (Re => 3.0, Im => 4.0);
         Output      : Nd.Complex_Array (1 .. 1) := [others => Marker];
         Variance    : Nd.Variance_Array (1 .. 1) :=
           [others => (Re => 1.0, Im => 2.0, Covariance => 3.0)];
         Original    : constant Nd.Variance_Array := Variance;
         Nothing     : Nd.Variance_Array (1 .. 0);

         function Call (Std : Gr.Grid_Std_Dev) return Status
         is (Tg.Nufft3_U
               (Points,
                Strengths,
                Points,
                Std,
                Plus,
                Eps,
                Output,
                Variance,
                Scratch));

         function One (S : Ty.Complex; P : Real) return Gr.Grid_Std_Dev
         is (Strengths_Length => 1,
             Points_Length    => 1,
             Axes             => 1,
             Strengths        => [S],
             Points           => [[P]]);
      begin
         for Which in 1 .. 4 loop
            declare
               Bad : constant Real :=
                 (case Which is
                    when 1      => Ops.From_F64 (-0.1),
                    when 2      => Special ("nan"),
                    when 3      => Special ("inf"),
                    when others => Special ("-inf"));
            begin
               Assert
                 (Named (Call (One ((Re => Bad, Im => 0.0), 0.0)), "std_dev"),
                  "a bad real strength uncertainty");
               Assert
                 (Named (Call (One ((Re => 0.0, Im => Bad), 0.0)), "std_dev"),
                  "a bad imaginary strength uncertainty");
               Assert
                 (Named (Call (One (Zero, Bad)), "std_dev"),
                  "a bad position uncertainty");
            end;
         end loop;
         Assert
           (Named
              (Call
                 ((Strengths_Length => 0,
                   Points_Length    => 1,
                   Axes             => 1,
                   Strengths        => [],
                   Points           => [[0.0]])),
               "std_dev"),
            "no strength uncertainties");
         Assert
           (Named
              (Call
                 ((Strengths_Length => 2,
                   Points_Length    => 1,
                   Axes             => 1,
                   Strengths        => [Zero, Zero],
                   Points           => [[0.0]])),
               "std_dev"),
            "two strength uncertainties for one point");
         Assert
           (Named
              (Call
                 ((Strengths_Length => 1,
                   Points_Length    => 2,
                   Axes             => 1,
                   Strengths        => [Zero],
                   Points           => [[0.0], [0.0]])),
               "std_dev"),
            "two position rows for one point");
         Assert
           (Named
              (Tg.Nufft3_U
                 (Points,
                  Strengths,
                  Points,
                  One (Zero, 0.0),
                  Plus,
                  Eps,
                  Output,
                  Nothing,
                  Scratch),
               "variance"),
            "a short variance names variance");
         Assert (Output (1) = Marker, "the output is unchanged");
         Assert (Variance = Original, "the variance is unchanged");
      end Std_Dev_Errors;
      --  tests/targets.rs std_dev_errors_leave_both_outputs_unchanged.

      procedure Degenerate is
         Eps : constant Real := Ops.From_F64 (Replay_Eps);
      begin
         for Which in 1 .. 5 loop
            declare
               M           : constant Natural :=
                 (case Which is
                    when 1 | 3  => 0,
                    when others => 67);
               T           : constant Natural :=
                 (case Which is
                    when 2 | 3  => 0,
                    when others => 65);
               Value       : constant Long_Float :=
                 (case Which is
                    when 4      => 7.0,
                    when 5      => 1.0E-200,
                    when others => 0.0);
               Other       : constant Long_Float :=
                 (case Which is
                    when 4      => 3.0,
                    when 5      => 1.0E-200,
                    when others => 0.0);
               Points      : constant Gr.Point_Array (1 .. M, 1 .. 1) :=
                 [others => [others => Ops.From_F64 (Value)]];
               Targets     : constant Gr.Point_Array (1 .. T, 1 .. 1) :=
                 [others => [others => Ops.From_F64 (Other)]];
               Str         : constant Nd.Complex_Array (1 .. M) :=
                 [others =>
                    (Re => Ops.From_F64 (0.2), Im => Ops.From_F64 (-0.1))];
               Output      : Nd.Complex_Array (1 .. T) := [others => Zero];
               Scratch_Box : constant Scratch_Access :=
                 New_Scratch (Points, Targets, Eps);
               Scratch     : Nd.Complex_Array renames Scratch_Box.all;
            begin
               Assert
                 (Tg.Nufft3 (Points, Str, Targets, Plus, Eps, Output, Scratch)
                    .Ok,
                  "empty, repeated and degenerate ranges give a value");
            end;
         end loop;
      end Degenerate;
      --  tests/targets.rs empty_repeated_and_degenerate_ranges (the values
      --  of the Rust test are not all checked here, only that no error
      --  occurs).

      procedure Rules is
      begin
         for D in 1 .. 3 loop
            if Many_Eps then
               for K in 1 .. 3 loop
                  if D < 3 then
                     Property
                       (D,
                        67,
                        65,
                        (if D = 1 then 10.0 else 1.0),
                        (case K is
                           when 1      => 0.1,
                           when 2      => 1.0E-6,
                           when others => 1.0E-12));
                  end if;
               end loop;
               if D = 3 then
                  Property (3, 67, 65, 1.0, 1.0E-12);
               end if;
            else
               Property (D, 67, 65, (if D = 1 then 10.0 else 1.0), 1.0E-5);
            end if;
            Uncertainty (D, 13, 11, Replay_Eps);
         end loop;
         Uncertainty (1, 67, 65, Replay_Eps);
         Uncertainty (2, 67, 65, Replay_Eps);
         Input_Errors;
         Std_Dev_Errors;
         Degenerate;
      end Rules;

   end Cases;

   package Double is new Cases (Long_Float, 1.0E-12, True);
   package Single is new Cases (Float, 1.0E-5, False);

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
        (T,
         Check_Replay_Double'Access,
         "Targets replay of the rows, Long_Float");
      Register_Routine
        (T, Check_Replay_Single'Access, "Targets replay of the rows, Float");
      Register_Routine
        (T, Check_Rules_Double'Access, "Targets rules, Long_Float");
      Register_Routine (T, Check_Rules_Single'Access, "Targets rules, Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fourier sums at target frequencies");
   end Name;

end Ricemath_Nufft_Targets_Tests;
