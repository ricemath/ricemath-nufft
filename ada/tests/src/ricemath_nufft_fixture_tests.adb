with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft_Fixture;
with Ricemath_Nufft_Replay;

package body Ricemath_Nufft_Fixture_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Nufft_Fixture;

   Data_Rows : constant := 128;
   --  The data rows of values.tsv: the Go reader gives the same number, and
   --  tests/fixtures/MANIFEST names it.

   procedure Check_Row_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Result : constant Read_Result :=
        Read (Ricemath_Nufft_Replay.Values_Path);
   begin
      Assert (Result.Ok, "values.tsv is read");
      Assert
        (Natural (Result.Data.Rows.Length) = Data_Rows,
         "row count equals the Go reader");
      Assert
        (Natural (Result.Data.Columns.Length) = 5
         and then To_String (Result.Data.Columns (1)) = "function"
         and then Column (Result.Data, "scale") = 5
         and then Column (Result.Data, "none") = 0,
         "column names (the comment line is skipped)");
   end Check_Row_Count;

   procedure Check_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab    : constant Character := ASCII.HT;
      Result : constant Read_Result :=
        Parse
          ("x.tsv",
           "# note"
           & ASCII.LF
           & "a"
           & Tab
           & "b"
           & ASCII.LF
           & "1"
           & Tab
           & "2"
           & ASCII.LF
           & "3"
           & ASCII.LF);
      Good   : constant Read_Result :=
        Parse ("x.tsv", "a" & Tab & "b" & ASCII.CR & ASCII.LF & Tab & "2");
   begin
      Assert (not Result.Ok, "a short row is an error");
      Assert (Result.Line = 4, "the error names the line");
      Assert
        (To_String (Result.Message)'Length > 8
         and then To_String (Result.Message) (1 .. 8) = "x.tsv:4:",
         "the message starts with the file and the line");
      Assert
        (Good.Ok
         and then Natural (Good.Data.Rows.Length) = 1
         and then Length (Good.Data.Rows (1) (1)) = 0,
         "an empty field and a CR LF line end");
      Assert (not Read ("tests/fixtures/none.tsv").Ok, "a missing file");
   end Check_Bad_Row;

   function Num (Text : String) return Long_Float;
   --  The number of Text, or 0.0 when Text is no number.

   function Parses (Text : String) return Boolean;
   --  True when Text is a number.

   function Num (Text : String) return Long_Float is
      V : Long_Float;
   begin
      if not Parse_Float (Text, V) then
         return 0.0;
      end if;
      return V;
   end Num;

   function Parses (Text : String) return Boolean is
      V : Long_Float;
   begin
      return Parse_Float (Text, V);
   end Parses;

   procedure Check_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Num ("nan") /= Num ("nan"), "nan");
      Assert (Num ("Inf") > Long_Float'Last, "inf");
      Assert (Num ("-inf") < -Long_Float'Last, "-inf");
      Assert (Num ("-0.5") = -0.5, "plain number");
      Assert (Num ("2.5e-3") = 2.5e-3, "exponent");
      Assert (not Parses ("abc"), "text");
      Assert (not Parses (""), "empty field");
   end Check_Numbers;

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Nufft_Replay;
      Found : constant Rows_Result := Rows ("polar");
      Items : Float_Vectors.Vector;
      More  : Float_Vectors.Vector;
      Worst : Long_Float;
   begin
      Assert (Found.Ok, "rows of polar");
      Assert (not Rows ("no_such_function").Ok, "a function with no row");
      for R of Found.Found loop
         if Length (R.Error) = 0 then
            Assert (List (To_String (R.Value), Items), "list");
            Assert
              (Compare (R, Items, Absolute_Tolerance'Access, Worst) = ""
               and then Worst = 0.0,
               "the expected numbers pass");
            for Item of Items loop
               Item := Item * (1.0 + 1.0e-6);
            end loop;
            Assert
              (Ada.Strings.Fixed.Index
                 (Compare (R, Items, Absolute_Tolerance'Access, Worst),
                  "limit")
               > 0
               or else Items.Is_Empty,
               "a wrong value fails");
            Items.Append (1.0);
            Assert
              (Compare (R, Items, Absolute_Tolerance'Access, Worst) /= "",
               "a wrong length fails");
         end if;
      end loop;
      Assert
        (List ("1.5,,2", More) and then Natural (More.Length) = 2,
         "list skips");
      Assert (not List ("1.5,x", More), "a bad item");
      Assert
        (Error_Matches ("invalid_input:n", "invalid_input", "n")
         and then Error_Matches ("length", "length", "q")
         and then not Error_Matches ("length:x", "length", "q")
         and then not Error_Matches ("write", "length", ""),
         "error kinds and names");
   end Check_Replay;

   generic
      type Real is digits <>;
      with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   procedure Check_Helpers (Bound : Long_Float);
   --  The test values of go/complex_test.go. Bound is the tolerance.

   procedure Check_Helpers (Bound : Long_Float) is
      use Ops;

      function Near (A : Real; B : Long_Float) return Boolean
      is (abs (To_F64 (A) - B) <= Bound * (1.0 + abs B));

      Pi_2 : constant Long_Float := 1.5707963267948966;
      S, C : Real;
   begin
      Assert (Near (Sqrt (9.0), 3.0), "sqrt");
      Assert
        (Near (Cos (0.0), 1.0) and then Near (Cos (1.0), 0.5403023058681398),
         "cos");
      Assert
        (Near (Ln (1.0), 0.0) and then Near (Ln (10.0), 2.302585092994046),
         "ln");
      Assert
        (Near (Exp (0.0), 1.0) and then Near (Exp (1.0), 2.718281828459045),
         "exp");
      Assert (Near (Hypot (3.0, 4.0), 5.0), "hypot");
      Assert (Near (Hypot (0.0, 0.0), 0.0), "hypot of zero");
      Sin_Cos (0.0, S, C);
      Assert (Near (S, 0.0) and then Near (C, 1.0), "sin_cos");
      Sin_Cos (From_F64 (Pi_2), S, C);
      Assert (Near (S, 1.0) and then Near (C, 0.0), "sin_cos at pi/2");
      Assert (Near (Atan2 (1.0, 0.0), Pi_2), "atan2");
      Assert (Near (Atan2 (0.0, -1.0), 2.0 * Pi_2), "atan2 at pi");
      Assert (Near (Atan2 (0.0, 0.0), 0.0), "atan2 of the origin");
      Assert (Round (2.5) = 3.0 and then Round (-2.5) = -3.0, "round, a tie");
      Assert (Round (0.4) = 0.0 and then Round (-1.6) = -2.0, "round");
      Assert (Is_Finite (1.0) and then Is_Finite (Real'Last), "finite");
      Assert
        (From_F64 (0.5) = 0.5 and then To_F64 (From_F64 (0.25)) = 0.25,
         "from_f64 and to_f64");
      Assert
        (Epsilon = Real'Scaling (1.0, 1 - Real'Machine_Mantissa)
         and then Epsilon > 0.0,
         "epsilon");
   end Check_Helpers;

   package Single_Ops is new Ricemath_Nufft.Float_Ops (Float);
   package Double_Ops is new Ricemath_Nufft.Float_Ops (Long_Float);

   procedure Check_Single_Helpers is new Check_Helpers (Float, Single_Ops);
   procedure Check_Double_Helpers is new
     Check_Helpers (Long_Float, Double_Ops);

   procedure Check_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Single_Helpers (1.0e-6);
      Assert (Single_Ops.To_F64 (Single_Ops.Epsilon) = 2.0**(-23), "eps f32");
   end Check_Float;

   procedure Check_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Double_Helpers (1.0e-14);
      Assert (not Double_Ops.Is_Finite (Num ("nan")), "nan is not finite");
      Assert (not Double_Ops.Is_Finite (Num ("-inf")), "inf is not finite");
      Assert (Double_Ops.Epsilon = 2.0**(-52), "eps f64");
      Assert
        (abs (Double_Ops.Hypot (3.0e200, 4.0e200) - 5.0e200) <= 1.0e185,
         "hypot does not overflow");
   end Check_Long_Float;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Row_Count'Access, "Row count equals Go");
      Register_Routine (T, Check_Bad_Row'Access, "A bad row names the line");
      Register_Routine (T, Check_Numbers'Access, "Numbers, nan and inf");
      Register_Routine (T, Check_Replay'Access, "Replay compare rules");
      Register_Routine (T, Check_Float'Access, "Float helpers, Float");
      Register_Routine
        (T, Check_Long_Float'Access, "Float helpers, Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader, replay and float helpers");
   end Name;

end Ricemath_Nufft_Fixture_Tests;
