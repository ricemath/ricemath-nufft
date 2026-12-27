import XCTest
@testable import RiceMathNufft

/// A rejected input throws a Swift error and does not stop the process.
final class ErrorTests: XCTestCase {
    private func expectError<R>(_ body: () throws -> R) -> NufftError? {
        do {
            _ = try body()
        } catch let e as NufftError {
            return e
        } catch {
            XCTFail("another error: \(error)")
        }
        return nil
    }

    func testErrors() throws {
        let p = [0.5], c = [1.0, 0.0]
        var e = expectError { try Nufft.nufft1(points: p, strengths: c, nModes: 4, sign: .minus, eps: 1e-30) }
        XCTAssertEqual(e?.kind, .invalidInput)
        XCTAssertEqual(e?.argument, "eps")
        e = expectError { try Nufft.nudft1Direct(points: [0.5, 0.6], strengths: c, nModes: 4, sign: .plus) }
        XCTAssertEqual(e?.kind, .length)
        XCTAssertEqual(e?.argument, "strengths")
        XCTAssertNotEqual(e?.expected, e?.found)
        e = expectError { try Nufft.nufft1(points: [Double.nan], strengths: c, nModes: 4, sign: .plus, eps: 1e-9) }
        XCTAssertEqual(e?.kind, .invalidInput)
        XCTAssertEqual(e?.argument, "points")
        e = expectError { try Nufft.nufft1(points: p, strengths: [1.0], nModes: 4, sign: .plus, eps: 1e-9) }
        XCTAssertEqual(e?.kind, .length)
        e = expectError { try Nufft.nufft12d(points: p, strengths: c, shape: [0, 4], sign: .plus, eps: 1e-9) }
        XCTAssertNotNil(e)
        e = expectError { try Nufft.nufft12d(points: p, strengths: c, shape: [4], sign: .plus, eps: 1e-9) }
        XCTAssertEqual(e?.kind, .length)
        e = expectError { try Nufft.nufft1Batch(points: p, strengths: c, nModes: 4, count: 0, sign: .plus, eps: 1e-9, modeOrder: .fft) }
        XCTAssertEqual(e?.argument, "count")
        e = expectError { try Nufft.nufft1(points: p, strengths: c, nModes: -1, sign: .plus, eps: 1e-9) }
        XCTAssertNotNil(e)
        e = expectError { try Nufft.nufft1(points: p, strengths: c, nModes: 1 << 60, sign: .plus, eps: 1e-9) }
        XCTAssertEqual(e?.kind, .overflow)
        // The process still works after errors.
        XCTAssertEqual(try Nufft.nufft1(points: p, strengths: c, nModes: 4, sign: .plus, eps: 1e-9).count, 8)
    }

    func testFloatErrors() throws {
        let e = expectError { try Nufft.nufft1(points: [Float(0.5)], strengths: [Float(1), 0], nModes: 4, sign: .plus, eps: Float(1e-9)) }
        XCTAssertEqual(e?.kind, .invalidInput)
        XCTAssertEqual(e?.argument, "eps")
        let p = expectError { try Nufft.polar(re: Float.nan, im: 0, varRe: 1, varIm: 1, covariance: 0) }
        XCTAssertNotNil(p)
    }
}
