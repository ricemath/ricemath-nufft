import RiceMathNufft

// Writes a number with 6 digits after the point.
func show(_ x: Double) -> String {
    let scaled = Int(x * 1e6 + (x < 0 ? -0.5 : 0.5))
    let a = scaled < 0 ? -scaled : scaled
    let frac = String(a % 1_000_000)
    return (scaled < 0 ? "-" : "") + "\(a / 1_000_000)." + String(repeating: "0", count: 6 - frac.count) + frac
}

do {
    // Two points on the circle with the strengths 1 and i.
    let points = [0.0, Double.pi / 2]
    let strengths = [1.0, 0.0, 0.0, 1.0]
    let modes = try Nufft.nufft1(points: points, strengths: strengths, nModes: 3, sign: .plus, eps: 1e-9)
    for k in 0..<3 {
        print("mode \(k - 1): \(show(modes[2 * k])) \(show(modes[2 * k + 1]))")
    }
    // A bad tolerance throws an error.
    do {
        _ = try Nufft.nufft1(points: points, strengths: strengths, nModes: 3, sign: .plus, eps: 5.0)
    } catch let e as NufftError {
        print("\(e.kind) \(e.argument): \(e.reason)")
    }
} catch {
    print("failed: \(error)")
}
