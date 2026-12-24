with AUnit.Test_Cases;

package Ricemath_Nufft_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   function Cargo_Version return String;
   --  The version line of Cargo.toml.

   procedure Check_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Text_Cut (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Ricemath_Nufft_Tests;
