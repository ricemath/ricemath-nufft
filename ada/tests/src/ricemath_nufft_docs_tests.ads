with AUnit.Test_Cases;

package Ricemath_Nufft_Docs_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   procedure Check_Functions (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Each public function has a section in docs/ada.md.
   procedure Check_Alire (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  ada/alire.toml has every field that the Alire index shows.
   procedure Check_Example_Output
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  The output of the example equals the output blocks of docs/ada.md.
   procedure Check_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  The code blocks of docs/ada.md are lines of the example.
   procedure Check_Readme (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  README.md has a line for the Ada port.

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Ricemath_Nufft_Docs_Tests;
