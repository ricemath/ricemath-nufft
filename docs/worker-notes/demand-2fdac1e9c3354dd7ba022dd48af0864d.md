I will inspect the Ada API and its tests for the eleven named C functions.
I will preserve existing Ada names and record name mappings where they apply.
I will implement missing functions in the current Ada style and add replay checks.
I will regenerate the Ada gap list and run focused checks without the full gate.
The initial check found all eleven names in the gap list. Existing Ada functions and replay tests cover them through dimension-generic calls. I added explicit name mappings and an Ada README, then regenerated the gap list.
