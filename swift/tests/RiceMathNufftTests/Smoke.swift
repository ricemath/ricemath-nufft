import XCTest
@testable import RiceMathNufft
final class Smoke: XCTestCase { func testA() throws { XCTAssertEqual(try Nufft.nufft1(points: [0.0, 1.5707963267948966], strengths: [1,0,0,1], nModes: 3, sign: .plus, eps: 1e-9).count, 6) } }
