using RiceMath.Nufft.Tests;

(string, Func<string>)[] tests =
[
    ("loader", OtherTests.Loader),
    ("coverage", OtherTests.Coverage),
    ("errors", OtherTests.Errors),
    ("threads", OtherTests.Threads),
    ("replay", ReplayTest.Run),
    ("example", OtherTests.Example),
];
int failed = 0;
foreach ((string name, Func<string> run) in tests)
{
    try
    {
        Console.WriteLine(run());
    }
    catch (Exception e)
    {
        Console.WriteLine($"FAIL {name}: {e.GetType().Name}: {e.Message}");
        failed++;
    }
}

return failed == 0 ? 0 : 1;
