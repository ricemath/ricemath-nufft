--  Non-uniform fast Fourier transforms. Part 1: errors and shared types.
--  An error is a value, not an exception.

package Ricemath_Nufft
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.0";
   --  The version of Cargo.toml.

   type Sign is (Minus, Plus);
   --  The sign of the exponent.

   type Mode_Order is (Rising, FFT);
   --  The order of the modes in a vector of modes or of a result.

   type Status_Kind is (Invalid_Input, Length, Overflow, Write);
   --  One kind for each variant of the Rust Error.

   Max_Text : constant := 128;

   type Text is record
      Size : Natural range 0 .. Max_Text := 0;
      Data : String (1 .. Max_Text) := [others => ' '];
   end record;
   --  A short fixed-capacity string. A longer string is cut.

   function To_Text (Item : String) return Text
   with Post => To_Text'Result.Size = Natural'Min (Item'Length, Max_Text);

   function Image (Item : Text) return String
   with Post => Image'Result'Length = Item.Size;

   type Error (Kind : Status_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name   : Text;
            Input_Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => To_Text (Name),
       Input_Reason => To_Text (Reason));

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Expected,
       Found       => Found);

   function Overflow_Error (Name : String) return Error
   is (Kind => Overflow, Function_Name => To_Text (Name));

   function Write_Error return Error
   is (Kind => Write);

   function Message (Item : Error) return String;
   --  The Rust Display text of the error.

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of a function that gives no value.

end Ricemath_Nufft;
