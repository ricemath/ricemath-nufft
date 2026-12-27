import XCTest
@testable import RiceMathNufft

/// Replays the rows of tests/fixtures/values.tsv with the tolerances of the Java replay test.
final class ReplayTests: XCTestCase {
    func testReplayFixtures() throws {
        var count = 0
        for prec in [64, 32] {
            let eps = prec == 64 ? 1e-12 : 1e-5
            let fe = Float(eps)
            for r in try Fixtures.rows("type1_1d") {
                let p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
                let n = Int(r.args[1])!, s = Fixtures.sign(r.args[0])
                let got = try prec == 64
                    ? Nufft.nufft1(points: p, strengths: c, nModes: n, sign: s, eps: eps)
                    : Fixtures.widen(Nufft.nufft1(points: Fixtures.floats(p), strengths: Fixtures.floats(c), nModes: n, sign: s, eps: fe))
                Fixtures.close(got, r.value, 10 * eps * r.scale, "type1_1d f\(prec)")
                count += 1
            }
            for r in try Fixtures.rows("type2_1d") {
                let p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
                let s = Fixtures.sign(r.args[0])
                let got = try prec == 64
                    ? Nufft.nufft2(points: p, modes: c, sign: s, eps: eps)
                    : Fixtures.widen(Nufft.nufft2(points: Fixtures.floats(p), modes: Fixtures.floats(c), sign: s, eps: fe))
                Fixtures.close(got, r.value, 10 * eps * r.scale, "type2_1d f\(prec)")
                count += 1
            }
            for d in 2...3 {
                for type in 1...2 {
                    for r in try Fixtures.rows("type\(type)_\(d)d") {
                        let shape = Fixtures.shape(r.args[1])
                        let p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
                        let s = Fixtures.sign(r.args[0])
                        let got: [Double]
                        if prec == 64 {
                            switch (type, d) {
                            case (1, 2): got = try Nufft.nufft12d(points: p, strengths: c, shape: shape, sign: s, eps: eps)
                            case (1, _): got = try Nufft.nufft13d(points: p, strengths: c, shape: shape, sign: s, eps: eps)
                            case (_, 2): got = try Nufft.nufft22d(points: p, modes: c, shape: shape, sign: s, eps: eps)
                            default: got = try Nufft.nufft23d(points: p, modes: c, shape: shape, sign: s, eps: eps)
                            }
                        } else {
                            let fp = Fixtures.floats(p), fc = Fixtures.floats(c)
                            switch (type, d) {
                            case (1, 2): got = Fixtures.widen(try Nufft.nufft12d(points: fp, strengths: fc, shape: shape, sign: s, eps: fe))
                            case (1, _): got = Fixtures.widen(try Nufft.nufft13d(points: fp, strengths: fc, shape: shape, sign: s, eps: fe))
                            case (_, 2): got = Fixtures.widen(try Nufft.nufft22d(points: fp, modes: fc, shape: shape, sign: s, eps: fe))
                            default: got = Fixtures.widen(try Nufft.nufft23d(points: fp, modes: fc, shape: shape, sign: s, eps: fe))
                            }
                        }
                        Fixtures.close(got, r.value, 10 * eps * r.scale, "type\(type)_\(d)d f\(prec)")
                        count += 1
                    }
                }
            }
            for d in 1...3 {
                for r in try Fixtures.rows("type3_\(d)d") {
                    let t = Fixtures.nums(r.args[1]), p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
                    let s = Fixtures.sign(r.args[0])
                    let got: [Double]
                    if prec == 64 {
                        switch d {
                        case 1: got = try Nufft.nufft31d(points: p, strengths: c, targets: t, sign: s, eps: eps)
                        case 2: got = try Nufft.nufft32d(points: p, strengths: c, targets: t, sign: s, eps: eps)
                        default: got = try Nufft.nufft33d(points: p, strengths: c, targets: t, sign: s, eps: eps)
                        }
                    } else {
                        let fp = Fixtures.floats(p), fc = Fixtures.floats(c), ft = Fixtures.floats(t)
                        switch d {
                        case 1: got = Fixtures.widen(try Nufft.nufft31d(points: fp, strengths: fc, targets: ft, sign: s, eps: fe))
                        case 2: got = Fixtures.widen(try Nufft.nufft32d(points: fp, strengths: fc, targets: ft, sign: s, eps: fe))
                        default: got = Fixtures.widen(try Nufft.nufft33d(points: fp, strengths: fc, targets: ft, sign: s, eps: fe))
                        }
                    }
                    Fixtures.close(got, r.value, 10 * eps * r.scale, "type3_\(d)d f\(prec)")
                    count += 1
                }
            }
        }
        XCTAssertGreaterThan(count, 0)
        print("ReplayTests: \(count) fixture rows compared")
    }

    func testReplayDirectSums() throws {
        for r in try Fixtures.rows("type1_1d") {
            let got = try Nufft.nudft1Direct(points: Fixtures.nums(r.args[2]), strengths: Fixtures.nums(r.args[3]),
                                             nModes: Int(r.args[1])!, sign: Fixtures.sign(r.args[0]))
            Fixtures.close(got, r.value, 10 * 1e-9 * r.scale, "nudft1Direct")
            let gotF = Fixtures.widen(try Nufft.nudft1Direct(points: Fixtures.floats(Fixtures.nums(r.args[2])),
                                                             strengths: Fixtures.floats(Fixtures.nums(r.args[3])),
                                                             nModes: Int(r.args[1])!, sign: Fixtures.sign(r.args[0])))
            Fixtures.close(gotF, r.value, 10 * 1e-5 * r.scale, "nudft1Direct float")
        }
        for r in try Fixtures.rows("type2_1d") {
            let got = try Nufft.nudft2Direct(points: Fixtures.nums(r.args[2]), modes: Fixtures.nums(r.args[3]),
                                             sign: Fixtures.sign(r.args[0]))
            Fixtures.close(got, r.value, 10 * 1e-9 * r.scale, "nudft2Direct")
        }
    }

    func testReplayPolar() throws {
        for r in try Fixtures.rows("polar") {
            let a = r.args.map { Double($0)! }
            let pv = try Nufft.polar(re: a[0], im: a[1], varRe: a[2], varIm: a[3], covariance: a[4])
            let got = [pv.amplitude, pv.amplitudeStdDev, pv.phase, pv.phaseStdDev]
            for i in 0..<4 {
                XCTAssertLessThanOrEqual(abs(got[i] - r.value[i]), 1e-14 * (1 + abs(r.value[i])), "polar item \(i)")
            }
        }
    }

    func testReplayStandardDeviation() throws {
        for r in try Fixtures.rows("type1_1d_u") {
            let n = Int(r.args[0])!
            let res = try Nufft.nufft1U(points: Fixtures.nums(r.args[1]), strengths: Fixtures.nums(r.args[2]),
                                        stdStrengths: Fixtures.nums(r.args[3]), stdPoints: Fixtures.nums(r.args[4]),
                                        nModes: n, sign: .plus, eps: 1e-12)
            XCTAssertEqual(res.values.count, 2 * n)
            Fixtures.close(res.variances, r.value, 10 * 1e-12 * r.scale, "type1_1d_u")
        }
    }

    func testBatchAgreesWithSingleCalls() throws {
        let r = try Fixtures.rows("type1_1d")[0]
        let p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
        let n = Int(r.args[1])!
        let got = try Nufft.nufft1Batch(points: p, strengths: c + c, nModes: n, count: 2, sign: .minus, eps: 1e-12, modeOrder: .rising)
        let single = try Nufft.nufft1(points: p, strengths: c, nModes: n, sign: .minus, eps: 1e-12)
        let tol = 100 * 1e-12 * r.scale
        Fixtures.close(Array(got[0..<single.count]), single, tol, "batch vector 0")
        Fixtures.close(Array(got[single.count...]), single, tol, "batch vector 1")
    }
}
