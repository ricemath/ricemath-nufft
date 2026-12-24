with Ada.Strings.Fixed;

package body Ricemath_Nufft_Replay is

   use Ricemath_Nufft_Fixture;

   function Failed (Text : String) return Rows_Result
   is (Ok => False, Message => To_Unbounded_String (Text));

   function Rows
     (Data : Ricemath_Nufft_Fixture.Table; Name : String) return Rows_Result
   is
      Result : Row_Vectors.Vector;
   begin
      for Fields of Data.Rows loop
         if Fields (1) = Name then
            declare
               R : constant Row :=
                 (Args  => Split (To_String (Fields (2)), ';'),
                  Error => Fields (3),
                  Value => Fields (4),
                  Scale => Fields (5));
            begin
               if Length (R.Error) > 0 and then Length (R.Value) > 0 then
                  return Failed ("bad fixture row of " & Name);
               elsif Ada.Strings.Fixed.Index (To_String (R.Scale), ";") > 0
               then
                  return Failed ("bad fixture scale of " & Name);
               end if;
               Result.Append (R);
            end;
         end if;
      end loop;
      if Result.Is_Empty then
         return Failed ("no fixture rows for " & Name);
      end if;
      return (Ok => True, Found => Result);
   end Rows;

   function Rows (Name : String) return Rows_Result is
      Read : constant Read_Result := Ricemath_Nufft_Fixture.Read (Values_Path);
   begin
      if not Read.Ok then
         return Failed (To_String (Read.Message));
      elsif Natural (Read.Data.Columns.Length) /= 5 then
         return Failed (Values_Path & ": the file needs 5 columns");
      end if;
      return Rows (Read.Data, Name);
   end Rows;

   function List (Text : String; Items : out Float_Vectors.Vector)
      return Boolean
   is
      Value : Long_Float;
   begin
      Items.Clear;
      for Part of Split (Text, ',') loop
         if Length (Part) > 0 then
            if not Parse_Float (To_String (Part), Value) then
               return False;
            end if;
            Items.Append (Value);
         end if;
      end loop;
      return True;
   end List;

   function Absolute_Tolerance (R : Row; Expected : Long_Float)
      return Long_Float
   is
      pragma Unreferenced (R);
   begin
      return 1.0e-14 * (1.0 + abs Expected);
   end Absolute_Tolerance;

   function Scale_Limit
     (Factor, Epsilon : Long_Float; R : Row) return Long_Float
   is
      Scale : Long_Float;
   begin
      if not Parse_Float (To_String (R.Scale), Scale) then
         return -1.0;
      end if;
      return Factor * Epsilon * Scale;
   end Scale_Limit;

   function Compare
     (R     : Row;
      Got   : Float_Vectors.Vector;
      Tol   : Tolerance;
      Worst : out Long_Float) return String
   is
      Expected : Float_Vectors.Vector;
   begin
      Worst := 0.0;
      if not List (To_String (R.Value), Expected) then
         return "value " & To_String (R.Value) & " is no list of numbers";
      elsif Natural (Expected.Length) /= Natural (Got.Length) then
         return
           "length"
           & Got.Length'Image
           & ", expected"
           & Expected.Length'Image;
      end if;
      for I in 1 .. Natural (Got.Length) loop
         declare
            Diff  : constant Long_Float := abs (Got (I) - Expected (I));
            Limit : constant Long_Float := Tol (R, Expected (I));
         begin
            if not (Diff <= Limit) then
               Worst := Long_Float'Last;
               return
                 Long_Float'Image (Got (I))
                 & " "
                 & Long_Float'Image (Expected (I))
                 & " limit "
                 & Long_Float'Image (Limit);
            elsif Diff > 0.0 then
               Worst := Long_Float'Max (Worst, Diff / Limit);
            end if;
         end;
      end loop;
      return "";
   end Compare;

   function Error_Matches
     (Spec : String; Kind, Name : String) return Boolean
   is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Spec, ":");
   begin
      if Colon = 0 then
         return Spec = Kind;
      end if;
      return Spec (Spec'First .. Colon - 1) = Kind
        and then Spec (Colon + 1 .. Spec'Last) = Name;
   end Error_Matches;

end Ricemath_Nufft_Replay;
