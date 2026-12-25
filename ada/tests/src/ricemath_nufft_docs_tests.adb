with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Nufft_Example;

package body Ricemath_Nufft_Docs_Tests is

   use AUnit.Assertions;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   Doc_Path     : constant String := "docs/ada.md";
   Example_Path : constant String := "ada/examples/ricemath_nufft_example.adb";

   Api_Names : constant String :=
     "Polar Message Nudft1_Direct Nudft1_Direct_U Nufft_Scratch_Len Nufft1 "
     & "Nufft2 Nudft2_Direct Nufft1_U Nufft2_U Nufft_Grid_Scratch_Len "
     & "Nufft1_2D Nufft1_2D_U Nufft2_2D Nufft2_2D_U Nufft1_3D Nufft1_3D_U "
     & "Nufft2_3D Nufft2_3D_U Nufft3_Scratch_Len Nufft3 Nufft3_U New_Plan "
     & "Set_Points Execute1 Execute2 Execute1_U Execute2_U Nufft1_Batch "
     & "Nufft2_Batch Nufft1_Batch_U Nufft2_Batch_U ";

   type String_Access is access constant String;
   type String_List is array (Positive range <>) of String_Access;

   Labels : constant String_List :=
     [new String'("**In plain words:**"),
      new String'("**Call:**"),
      new String'("**Inputs:**"),
      new String'("| Name | Type | Unit | Meaning | Limits |"),
      new String'("**Result:**"),
      new String'("**Errors:**"),
      new String'("**Example:**"),
      new String'("**Method:**")];

   function Trim (Item : String) return String
   is (Ada.Strings.Fixed.Trim (Item, Ada.Strings.Both));

   function Starts (Item, Prefix : String) return Boolean
   is (Item'Length >= Prefix'Length
       and then Item (Item'First .. Item'First + Prefix'Length - 1) = Prefix);

   function Read (Path : String) return Line_Vectors.Vector;
   --  The lines of a text file.

   function Contains
     (Lines : Line_Vectors.Vector; Text : String) return Boolean;
   --  True when a line holds Text.

   function Has_Heading
     (Lines : Line_Vectors.Vector; Name : String) return Boolean;
   --  True when a line is the heading "### Name".

   procedure Check_Section
     (Doc : Line_Vectors.Vector; Name : String; First : Positive);
   --  The section that starts at line First has every part.

   procedure Check_Spec_Names (Doc : Line_Vectors.Vector);
   --  Every subprogram of the specs is named in the document.

   function Output_Of_Example return Line_Vectors.Vector;
   --  The lines that the example prints.

   function Read (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Image (Value : Natural) return String
   is (Trim (Natural'Image (Value)));

   function Contains
     (Lines : Line_Vectors.Vector; Text : String) return Boolean is
   begin
      for Line of Lines loop
         if Ada.Strings.Fixed.Index (Line, Text) > 0 then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   function Has_Heading
     (Lines : Line_Vectors.Vector; Name : String) return Boolean is
   begin
      for Line of Lines loop
         if Line = "### " & Name then
            return True;
         end if;
      end loop;
      return False;
   end Has_Heading;

   procedure Check_Section
     (Doc : Line_Vectors.Vector; Name : String; First : Positive)
   is
      Last : Positive := First + 1;
   begin
      while Last <= Doc.Last_Index
        and then not Starts (Doc (Last), "## ")
        and then not Starts (Doc (Last), "### ")
      loop
         Last := Last + 1;
      end loop;
      for Label of Labels loop
         declare
            Found : Boolean := False;
         begin
            for I in First .. Last - 1 loop
               if Starts (Doc (I), Label.all) then
                  Found := True;
               end if;
            end loop;
            Assert
              (Found, "docs/ada.md section " & Name & " has no " & Label.all);
         end;
      end loop;
   end Check_Section;

   Kinds : constant String_List :=
     [new String'("   function "), new String'("   procedure ")];

   Headings : constant String_List :=
     [new String'("## Install"),
      new String'("## Quick start"),
      new String'("## Functions"),
      new String'("## Errors"),
      new String'("## Number types"),
      new String'("## Accuracy"),
      new String'("## Release notes"),
      new String'("## Help"),
      new String'("## Technical notes"),
      new String'("<!-- user-page -->"),
      new String'("https://justanyone.com")];

   Keys : constant String_List :=
     [new String'("description"),
      new String'("long-description"),
      new String'("website"),
      new String'("authors"),
      new String'("maintainers"),
      new String'("maintainers-logins"),
      new String'("licenses"),
      new String'("tags")];

   procedure Check_Spec_Names (Doc : Line_Vectors.Vector) is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for Line of Read (Ada.Directories.Full_Name (Item)) loop
            for Kind of Kinds loop
               if Starts (Line, Kind.all) then
                  declare
                     Rest : constant String :=
                       Line (Line'First + Kind.all'Length .. Line'Last);
                     Stop : Natural := Rest'First;
                  begin
                     while Stop <= Rest'Last
                       and then Rest (Stop) not in ' ' | ';' | '('
                     loop
                        Stop := Stop + 1;
                     end loop;
                     Assert
                       (Contains
                          (Doc, "`" & Rest (Rest'First .. Stop - 1) & "`")
                        or else Has_Heading
                                  (Doc, Rest (Rest'First .. Stop - 1)),
                        "docs/ada.md does not name `"
                        & Rest (Rest'First .. Stop - 1)
                        & "` of "
                        & Ada.Directories.Simple_Name (Item));
                  end;
               end if;
            end loop;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
   end Check_Spec_Names;

   procedure Check_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Line_Vectors.Vector := Read (Doc_Path);
      First : Positive := Api_Names'First;
   begin
      while First <= Api_Names'Last loop
         declare
            Stop : constant Natural :=
              Ada.Strings.Fixed.Index (Api_Names, " ", First);
            Name : constant String := Api_Names (First .. Stop - 1);
            Seen : Natural := 0;
         begin
            for I in Doc.First_Index .. Doc.Last_Index loop
               if Doc (I) = "### " & Name then
                  Seen := I;
               end if;
            end loop;
            Assert (Seen > 0, "docs/ada.md has no section ### " & Name);
            Check_Section (Doc, Name, Seen);
            First := Stop + 1;
         end;
      end loop;
      Check_Spec_Names (Doc);
      for Heading of Headings loop
         Assert
           (Contains (Doc, Heading.all), "docs/ada.md has no " & Heading.all);
      end loop;
   end Check_Functions;

   procedure Check_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Alire : constant Line_Vectors.Vector := Read ("ada/alire.toml");

      function Value (Key : String) return String;
      --  The text after "Key = " in alire.toml, or an empty text.

      function Value (Key : String) return String is
      begin
         for Line of Alire loop
            if Starts (Line, Key & " = ") then
               return Trim (Line (Line'First + Key'Length + 3 .. Line'Last));
            end if;
         end loop;
         return "";
      end Value;
   begin
      for Key of Keys loop
         Assert (Value (Key.all) /= "", "alire.toml has no " & Key.all);
      end loop;
      Assert
        (Value ("description")'Length - 2 <= 72,
         "alire.toml description is longer than 72 characters");
      Assert (Value ("authors") = "[""Kevin J. Rice""]", "alire.toml authors");
      Assert
        (Value ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]",
         "alire.toml maintainers");
      Assert
        (Value ("maintainers-logins") = "[""justanyone""]",
         "alire.toml maintainers-logins");
      Assert
        (Contains (Alire, "https://ricemath.com/nufft"),
         "alire.toml long-description has no link to the page");
      declare
         Tags  : constant String := Value ("tags");
         First : Natural := Ada.Strings.Fixed.Index (Tags, """");
      begin
         while First > 0 loop
            declare
               Stop : constant Natural :=
                 Ada.Strings.Fixed.Index (Tags, """", First + 1);
            begin
               Assert
                 (Stop - First - 1 <= 15,
                  "alire.toml tag is longer than 15 characters: "
                  & Tags (First + 1 .. Stop - 1));
               First := Ada.Strings.Fixed.Index (Tags, """", Stop + 1);
            end;
         end loop;
      end;
   end Check_Alire;

   function Output_Of_Example return Line_Vectors.Vector is
      Temp   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Create (Temp, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (Temp);
      begin
         Ricemath_Nufft_Example.Run;
      exception
         when others =>
            Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
            raise;
      end;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Reset (Temp, Ada.Text_IO.In_File);
      while not Ada.Text_IO.End_Of_File (Temp) loop
         Result.Append (Ada.Text_IO.Get_Line (Temp));
      end loop;
      Ada.Text_IO.Close (Temp);
      return Result;
   end Output_Of_Example;

   procedure Check_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc      : constant Line_Vectors.Vector := Read (Doc_Path);
      Printed  : constant Line_Vectors.Vector := Output_Of_Example;
      Position : Natural := 0;
      I        : Positive := Doc.First_Index;
   begin
      while I <= Doc.Last_Index loop
         if Doc (I) = "<!-- expected output of ricemath_nufft_example.adb -->"
         then
            I := I + 2;
            while I <= Doc.Last_Index and then Doc (I) /= "```" loop
               Position := Position + 1;
               Assert
                 (Position <= Printed.Last_Index,
                  "docs/ada.md line " & Image (I) & " is more than printed");
               Assert
                 (Doc (I) = Printed (Position),
                  "docs/ada.md line "
                  & Image (I)
                  & " differs: document """
                  & Doc (I)
                  & """, printed """
                  & Printed (Position)
                  & """");
               I := I + 1;
            end loop;
         end if;
         I := I + 1;
      end loop;
      Assert
        (Position = Natural (Printed.Length),
         "docs/ada.md shows "
         & Image (Position)
         & " output lines, the example prints "
         & Image (Natural (Printed.Length)));
   end Check_Example_Output;

   procedure Check_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc    : constant Line_Vectors.Vector := Read (Doc_Path);
      Source : constant Line_Vectors.Vector := Read (Example_Path);
      I      : Positive := Doc.First_Index;
      Blocks : Natural := 0;

      function Matches (First : Positive; Last : Positive) return Boolean;
      --  True when the doc lines First .. Last follow each other in the
      --  source.

      function Matches (First : Positive; Last : Positive) return Boolean is
      begin
         for Start in Source.First_Index .. Source.Last_Index loop
            if Start + (Last - First) <= Source.Last_Index then
               declare
                  Equal : Boolean := True;
               begin
                  for K in 0 .. Last - First loop
                     if Trim (Source (Start + K)) /= Trim (Doc (First + K))
                     then
                        Equal := False;
                        exit;
                     end if;
                  end loop;
                  if Equal then
                     return True;
                  end if;
               end;
            end if;
         end loop;
         return False;
      end Matches;
   begin
      while I <= Doc.Last_Index loop
         if Doc (I) = "<!-- code of ricemath_nufft_example.adb -->" then
            declare
               First : constant Positive := I + 2;
               Last  : Positive := First;
            begin
               while Doc (Last + 1) /= "```" loop
                  Last := Last + 1;
               end loop;
               Assert
                 (Matches (First, Last),
                  "docs/ada.md line "
                  & Image (First)
                  & " to "
                  & Image (Last)
                  & " is not in "
                  & Example_Path);
               Blocks := Blocks + 1;
               I := Last + 1;
            end;
         end if;
         I := I + 1;
      end loop;
      Assert
        (Blocks >= 30, "docs/ada.md has too few code blocks of the example");
   end Check_Example_Code;

   procedure Check_Readme (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Contains (Read ("README.md"), "docs/ada.md"),
         "README.md has no line for docs/ada.md");
   end Check_Readme;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Functions'Access, "Each function is in docs/ada.md");
      Register_Routine
        (T, Check_Alire'Access, "alire.toml has every index field");
      Register_Routine
        (T, Check_Example_Output'Access, "Example output equals docs/ada.md");
      Register_Routine
        (T, Check_Example_Code'Access, "Example code equals docs/ada.md");
      Register_Routine (T, Check_Readme'Access, "README.md names docs/ada.md");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Nufft_Docs");
   end Name;

end Ricemath_Nufft_Docs_Tests;
