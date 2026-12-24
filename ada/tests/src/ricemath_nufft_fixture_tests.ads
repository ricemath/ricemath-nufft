with AUnit.Test_Cases;

package Ricemath_Nufft_Fixture_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   procedure Check_Row_Count (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Ricemath_Nufft_Fixture_Tests;
