import XCTest

@testable import Rythme

struct State: Codable, Equatable {
    var n: Int
    var last: String?
}

struct Press: Codable {
    var key: String
}

final class RythmeTests: XCTestCase {
    func testValues() throws {
        let program = try Rythme(
            """
            print("on")
            fn hello(name) = "Hello {name}!"
            fn step(state event) = {n: state.n + 1 last: event.key}
            fn same(x) = x
            fn found(n) = if n > 0 then Some(n) else None
            async fn slow(n) = sum(1..n)
            fn say(x) = print(x)
            """, options: Rythme.Options(language: "en"))
        XCTAssertEqual(program.output, "on\n")
        XCTAssertEqual(try program.call("hello", "Zoé 😀 \"x\""), "Hello Zoé 😀 \"x\"!")
        XCTAssertEqual(try program.call("step", State(n: 1, last: nil), Press(key: "up")), State(n: 2, last: "up"))
        XCTAssertEqual(try program.call("same", [1.5, 2]), [1.5, 2])
        XCTAssertEqual(try program.call("same", Int.max), Int.max)
        XCTAssertNil(try program.call("found", 0) as Int?)
        XCTAssertEqual(try program.call("slow", 10), 55)
        XCTAssertEqual(try program.run("say", ["a"]), "[\"a\"]\n")
    }

    func testErrors() throws {
        let program = try Rythme("fn bad(xs) = xs[9]", options: Rythme.Options(language: "fr"))
        XCTAssertThrowsError(try program.run("bad", [1])) { error in
            let problem = error as! Rythme.Problem
            XCTAssertEqual(problem.code, "E007")
            XCTAssertEqual(problem.line, 1)
            XCTAssertTrue(problem.text.hasPrefix("erreur[E007]"))
        }
        XCTAssertThrowsError(try Rythme("print(1 +"))
        XCTAssertThrowsError(try Rythme("print(1)", options: Rythme.Options(calls: -1)))
    }

    func testThreads() async throws {
        let program = try Rythme("fn add(a b) = a + b")
        try await withThrowingTaskGroup(of: Bool.self) { group in
            for i in 0..<50 {
                group.addTask {
                    let sum: Int = try await program.call("add", i, 1)
                    return sum == i + 1
                }
            }
            for try await right in group {
                XCTAssertTrue(right)
            }
        }
    }
}
