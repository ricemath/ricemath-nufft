with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Nufft.Types;

package body Ricemath_Nufft_Tests is

   use AUnit.Assertions;
   use Ricemath_Nufft;

   package Single is new Ricemath_Nufft.Types (Float);
   package Double is new Ricemath_Nufft.Types (Long_Float);
   use type Single.Complex;
   use type Double.Complex;
   use type Single.Complex_Variance;
   use type Double.Complex_Variance;

   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11 and then Line (1 .. 11) = "version = """
            then
               Ada.Text_IO.Close (File);
               return
                 Line (12 .. Ada.Strings.Fixed.Index (Line, """", 12) - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Check_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Cargo_Version = Version, "Version differs from Cargo.toml");
   end Check_Version;

   procedure Check_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("n", "must be positive"))
         = "n: must be positive",
         "invalid input text");
      Assert
        (Message (Length_Error ("x", Expected => 8, Found => 3))
         = "x: length 3, expected 8",
         "length text");
      Assert
        (Message (Length_Error ("x", 0, 0)) = "x: length 0, expected 0",
         "length text with zero");
      Assert
        (Message (Overflow_Error ("nufft1"))
         = "nufft1: the value does not fit",
         "overflow text");
      Assert
        (Message (Write_Error) = "the writer reported an error",
         "write text");
   end Check_Texts;

   procedure Check_Text_Cut (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Long : constant String (1 .. Max_Text + 10) := [others => 'a'];
   begin
      Assert (Image (To_Text (Long))'Length = Max_Text, "long text is cut");
      Assert (Image (To_Text ("")) = "", "empty text");
   end Check_Text_Cut;

   procedure Check_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Single.Complex_Zero = (Re => 0.0, Im => 0.0), "Float complex zero");
      Assert
        (Double.Complex_Zero = (Re => 0.0, Im => 0.0),
         "Long_Float complex zero");
      Assert
        (Single.Variance_Zero = (Re => 0.0, Im => 0.0, Covariance => 0.0),
         "Float variance zero");
      Assert
        (Double.Variance_Zero = (Re => 0.0, Im => 0.0, Covariance => 0.0),
         "Long_Float variance zero");
      Assert (Sign'Pos (Minus) = 0 and Sign'Pos (Plus) = 1, "Sign order");
      Assert
        (Mode_Order'Pos (Rising) = 0 and Mode_Order'Pos (FFT) = 1,
         "Mode_Order order");
      Assert (Status'(Ok => True).Ok, "default status is ok");
   end Check_Constants;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Check_Texts'Access, "Error texts equal Rust");
      Register_Routine (T, Check_Text_Cut'Access, "Text is cut at capacity");
      Register_Routine
        (T, Check_Constants'Access, "Constants for Float and Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Nufft");
   end Name;

end Ricemath_Nufft_Tests;
