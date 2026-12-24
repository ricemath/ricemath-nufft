package body Ricemath_Nufft is

   function To_Text (Item : String) return Text is
      Size   : constant Natural := Natural'Min (Item'Length, Max_Text);
      Result : Text;
   begin
      Result.Size := Size;
      Result.Data (1 .. Size) := Item (Item'First .. Item'First + Size - 1);
      return Result;
   end To_Text;

   function Image (Item : Text) return String
   is (Item.Data (1 .. Item.Size));

   function Number (Item : Natural) return String
   with SPARK_Mode => Off;
   --  Natural'Image has no SPARK contract.

   function Number (Item : Natural) return String with SPARK_Mode => Off is
      Text : constant String := Natural'Image (Item);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Number;

   function Message (Item : Error) return String
   with
     SPARK_Mode => Off
     --  The text is built from Natural'Image.
   is
   begin
      case Item.Kind is
         when Invalid_Input =>
            return Image (Item.Input_Name) & ": " & Image (Item.Input_Reason);

         when Length        =>
            return
              Image (Item.Length_Name)
              & ": length "
              & Number (Item.Found)
              & ", expected "
              & Number (Item.Expected);

         when Overflow      =>
            return Image (Item.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;

end Ricemath_Nufft;
