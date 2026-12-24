--  The replay helper: the Ada form of tests/common/mod.rs and of the compare
--  step of go/replay_test.go. A later row adds one replay call for each
--  function.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Nufft_Fixture;

package Ricemath_Nufft_Replay is

   use Ada.Strings.Unbounded;

   Values_Path : constant String := "tests/fixtures/values.tsv";

   package Float_Vectors is new Ada.Containers.Vectors (Positive, Long_Float);

   type Row is record
      Args  : Ricemath_Nufft_Fixture.Field_Vectors.Vector;
      Error : Unbounded_String;
      Value : Unbounded_String;
      Scale : Unbounded_String;
   end record;
   --  One row of values.tsv. Error is empty or the kind of the error.

   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);

   type Rows_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Found : Row_Vectors.Vector;

         when False =>
            Message : Unbounded_String;
      end case;
   end record;

   function Rows
     (Data : Ricemath_Nufft_Fixture.Table; Name : String) return Rows_Result;
   --  The rows of one function. It fails when the function has no row, when a
   --  row has both an error and a value, and when a scale has a semicolon.

   function Rows (Name : String) return Rows_Result;
   --  The same, from Values_Path.

   function List (Text : String; Items : out Float_Vectors.Vector)
      return Boolean;
   --  The numbers of a list with commas. An empty item is skipped.

   type Tolerance is access function (R : Row; Expected : Long_Float)
      return Long_Float;

   function Absolute_Tolerance (R : Row; Expected : Long_Float)
      return Long_Float;
   --  The limit of tests/polar.rs: 1e-14 * (1 + |e|).

   function Scale_Limit
     (Factor, Epsilon : Long_Float; R : Row) return Long_Float;
   --  The limit of tests/nudft.rs: Factor * Epsilon * scale of the row.
   --  A scale that is no number gives a negative limit: no value passes.

   function Compare
     (R     : Row;
      Got   : Float_Vectors.Vector;
      Tol   : Tolerance;
      Worst : out Long_Float) return String;
   --  Checks the numbers of one row. It gives an empty text when they agree.
   --  Worst is the largest ratio of an error to its limit.

   function Error_Matches
     (Spec : String; Kind, Name : String) return Boolean;
   --  True when Kind is the kind of Spec ("kind" or "kind:name") and,
   --  when Spec has a name, the names are equal.

end Ricemath_Nufft_Replay;
