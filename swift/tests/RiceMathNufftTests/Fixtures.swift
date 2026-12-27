import Foundation
import XCTest
@testable import RiceMathNufft

/// One row of tests/fixtures/values.tsv.
struct Row {
    let function: String
    let args: [String]
    let value: [Double]
    let scale: Double
}

struct FixtureError: Error, CustomStringConvertible {
    let description: String
}

enum Fixtures {
    /// The root of the repository: this file is swift/tests/RiceMathNufftTests/Fixtures.swift.
    static let root: URL = {
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<4 {
            url.deleteLastPathComponent()
        }
        return url
    }()

    static func rows(_ function: String) throws -> [Row] {
        let path = root.appendingPathComponent("tests/fixtures/values.tsv")
        guard let text = try? String(contentsOf: path, encoding: .utf8) else {
            throw FixtureError(description: "cannot read \(path.path)")
        }
        var out: [Row] = []
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") || line.hasPrefix("function\t") {
                continue
            }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if f.count >= 5 && f[0] == function {
                out.append(Row(function: f[0], args: f[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init),
                               value: nums(f[3]), scale: f[4].isEmpty ? 1.0 : Double(f[4]) ?? 1.0))
            }
        }
        if out.isEmpty {
            throw FixtureError(description: "no fixture rows for \(function)")
        }
        return out
    }

    static func nums(_ text: String) -> [Double] {
        text.isEmpty ? [] : text.split(separator: ",", omittingEmptySubsequences: false).map { Double($0)! }
    }

    static func floats(_ v: [Double]) -> [Float] {
        v.map { Float($0) }
    }

    static func widen(_ v: [Float]) -> [Double] {
        v.map { Double($0) }
    }

    static func shape(_ text: String) -> [Int] {
        nums(text).map { Int($0) }
    }

    static func sign(_ text: String) -> Sign {
        text == "1" ? .plus : .minus
    }

    /// Fails the test when an item differs by more than the tolerance.
    static func close(_ got: [Double], _ expected: [Double], _ tolerance: Double, _ what: String,
                      file: StaticString = #filePath, line: UInt = #line) {
        guard got.count == expected.count else {
            XCTFail("\(what): length \(got.count) instead of \(expected.count)", file: file, line: line)
            return
        }
        for i in 0..<got.count where !(abs(got[i] - expected[i]) <= tolerance) {
            XCTFail("\(what): item \(i) is \(got[i]), expected \(expected[i]) within \(tolerance)", file: file, line: line)
            return
        }
    }
}
