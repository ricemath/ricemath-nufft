with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Nufft_Fixture is

   function Split
     (Text : String; Separator : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   function Failure
     (Name : String; Line : Positive; Text : String) return Read_Result
   is (Ok      => False,
       Line    => Line,
       Message =>
         To_Unbounded_String
           (Name
            & ":"
            & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both)
            & ": "
            & Text));

   function Parse (Name, Content : String) return Read_Result is
      Result : Table;
      Number : Natural := 0;
      Start  : Positive := Content'First;

      procedure Add (Raw : String; Bad : out Boolean);
      --  Reads one line. Bad is true when a row has a wrong field count.

      procedure Add (Raw : String; Bad : out Boolean) is
         Text   : constant String :=
           (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
            then Raw (Raw'First .. Raw'Last - 1)
            else Raw);
         Fields : Field_Vectors.Vector;
      begin
         Bad := False;
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         end if;
         Fields := Split (Text, ASCII.HT);
         if Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Natural (Fields.Length) /= Natural (Result.Columns.Length) then
            Bad := True;
         else
            Result.Rows.Append (Fields);
         end if;
      end Add;

      Bad : Boolean;
   begin
      for I in Content'Range loop
         if Content (I) = ASCII.LF then
            Number := Number + 1;
            Add (Content (Start .. I - 1), Bad);
            if Bad then
               return
                 Failure
                   (Name,
                    Number,
                    "the row has a wrong number of fields, expected"
                    & Result.Columns.Length'Image);
            end if;
            Start := I + 1;
         end if;
      end loop;
      if Start <= Content'Last then
         Number := Number + 1;
         Add (Content (Start .. Content'Last), Bad);
         if Bad then
            return
              Failure
                (Name,
                 Number,
                 "the row has a wrong number of fields, expected"
                 & Result.Columns.Length'Image);
         end if;
      end if;
      return (Ok => True, Data => Result);
   end Parse;

   function Read (Path : String) return Read_Result is
      File    : Ada.Text_IO.File_Type;
      Content : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Content, Ada.Text_IO.Get_Line (File));
         Append (Content, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Content));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return Failure (Path, 1, "the file cannot be opened");
   end Read;

   function Column (Item : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (Item.Columns.Length) loop
         if To_String (Item.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Parse_Float (Field : String; Value : out Long_Float) return Boolean
   is
      Lower        : constant String :=
        Ada.Characters.Handling.To_Lower (Field);
      Infinity     : constant Long_Float := To_Float (16#7FF0_0000_0000_0000#);
      Not_A_Number : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
   begin
      Value := 0.0;
      if Lower = "nan" then
         Value := Not_A_Number;
      elsif Lower = "inf" or else Lower = "+inf" or else Lower = "infinity"
      then
         Value := Infinity;
      elsif Lower = "-inf" or else Lower = "-infinity" then
         Value := -Infinity;
      elsif Field'Length = 0
        or else Field (Field'First) = ' '
        or else Field (Field'Last) = ' '
      then
         return False;
      else
         Value := Long_Float'Value (Field);
      end if;
      return True;
   exception
      when Constraint_Error =>
         return False;
   end Parse_Float;

end Ricemath_Nufft_Fixture;
