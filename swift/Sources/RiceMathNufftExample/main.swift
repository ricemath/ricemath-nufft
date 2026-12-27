import RiceMathNufft

func round6(_ x: Double) -> Double {
    (x * 1e6).rounded() / 1e6 + 0.0
}

func show(_ x: Double) -> String {
    let v = round6(x)
    let scaled = Int((abs(v) * 1e6).rounded())
    return (v < 0 && scaled != 0 ? "-" : "") + "\(scaled / 1_000_000)." + String(scaled % 1_000_000).leftPad(6)
}

extension String {
    func leftPad(_ n: Int) -> String {
        String(repeating: "0", count: max(0, n - count)) + self
    }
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
