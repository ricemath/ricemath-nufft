import Foundation
import XCTest
@testable import RiceMathNufft

private final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var failures = 0

    func fail() {
        lock.lock()
        failures += 1
        lock.unlock()
    }

    var count: Int {
        lock.lock()
        defer { lock.unlock() }
        return failures
    }
}

/// The same transform on four threads gives the same result on each thread.
final class ThreadTests: XCTestCase {
    func testFourThreads() throws {
        let r = try Fixtures.rows("type1_1d")[0]
        let p = Fixtures.nums(r.args[2]), c = Fixtures.nums(r.args[3])
        let n = Int(r.args[1])!, s = Fixtures.sign(r.args[0])
        let expected = try Nufft.nufft1(points: p, strengths: c, nModes: n, sign: s, eps: 1e-12)
        let tally = Tally()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<200 {
                    guard let got = try? Nufft.nufft1(points: p, strengths: c, nModes: n, sign: s, eps: 1e-12), got == expected else {
                        tally.fail()
                        break
                    }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(tally.count, 0, "a thread got another result")
    }
}
