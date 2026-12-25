--  The reader of the tab separated fixture files of tests/fixtures/.
--  Lines that start with # are skipped. The first other line has the column
--  names. A bad row is an error value that names the line.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Ricemath_Nufft_Fixture is

   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        "=" => Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Line    : Positive := 1;
            Message : Unbounded_String;
      end case;
   end record;
   --  The failure Message starts with the file name and the line number.

   function Split
     (Text : String; Separator : Character) return Field_Vectors.Vector;
   --  The fields of Text. An empty Text gives one empty field.

   function Parse (Name, Content : String) return Read_Result;
   --  Reads the text of a fixture file. Name is used in the error text.

   function Read (Path : String) return Read_Result;
   --  Reads a fixture file.

   function Column (Item : Table; Name : String) return Natural;
   --  The index of a column, or 0 when it is absent.

   function Parse_Float
     (Field : String; Value : out Long_Float) return Boolean;
   --  Reads a number. It accepts nan, inf, +inf, -inf and infinity in any
   --  case. False when the field is not a number.

end Ricemath_Nufft_Fixture;
