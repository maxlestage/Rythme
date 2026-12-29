import dev.rythme.Answer;
import dev.rythme.Rythme;
import dev.rythme.RythmeException;

/** What the module for Android does, on any Java: `embed/test.sh`, and on a phone in the CI. */
public final class Check {
    static int done;

    static void same(Object got, Object wanted) {
        if (!wanted.equals(got)) {
            throw new AssertionError("got " + got + "\nnot " + wanted);
        }
        done++;
    }

    public static void main(String[] args) throws Exception {
        String source = "print(\"ready \\\"1\\\" é😀\")\n"
            + "fn hello(name) = \"Hello {name}!\"\n"
            + "fn step(state event) = {..state n: state.n + 1 last: event.key}\n"
            + "fn bad(xs) = xs[9]\n"
            + "fn unit() = print(\"a\\tb\")\n"
            + "fn deep(n) = 1 + deep(n + 1)\n"
            + "async fn square(n) = n * n\nfn squares(n) = sum(await_all(map(1..n square)))\n"
            + "fn long(n)\n  s = 0\n  while s < n do s += 1\n  s\nend\n";
        try (Rythme program = new Rythme(source, "{\"language\": \"fr\", \"calls\": 1000000}")) {
            same(program.started().output(), "ready \"1\" é😀\n");
            same(program.call("hello", "[\"Zoé 😀 \\\"x\\\"\"]").value(), "\"Hello Zoé 😀 \\\"x\\\"!\"");
            Answer next = program.call("step", "[{\"n\": 1, \"last\": null}, {\"key\": \"up\"}]");
            same(next.value(), "{\"n\": 2, \"last\": \"up\"}");
            same(program.call("unit").output(), "a\tb\n");
            try {
                program.call("bad", "[[1, 2]]");
                throw new AssertionError("no error");
            } catch (RythmeException e) {
                same(e.getMessage().startsWith("erreur[E007]"), true);
                same(e.getMessage().contains("main.ry:4:"), true);
            }
            try {
                program.call("long", "[1000000000000]");
                throw new AssertionError("no error");
            } catch (RythmeException e) {
                same(e.answer().error().contains("\"message\""), true);
            }
            try {
                program.call("deep", "[0]");
                throw new AssertionError("no error");
            } catch (RythmeException e) {
                same(e.getMessage().startsWith("erreur[E014]"), true);
            }
            same(program.call("squares", "[100]").value(), "338350");
            // Several threads at once.
            Thread[] all = new Thread[8];
            int[] sums = new int[all.length];
            for (int t = 0; t < all.length; t++) {
                int me = t;
                all[t] = new Thread(() -> {
                    try {
                        for (int i = 0; i < 200; i++) {
                            sums[me] += Integer.parseInt(program.call("long", "[" + me + "]").value());
                        }
                    } catch (RythmeException e) {
                        sums[me] = -1;
                    }
                });
                all[t].start();
            }
            for (int t = 0; t < all.length; t++) {
                all[t].join();
                same(sums[t], 200 * t);
            }
            program.close();
            try {
                program.call("unit");
                throw new AssertionError("closed, and it answers");
            } catch (IllegalStateException e) {
                done++;
            }
        }
        try {
            new Rythme("print(1 +\n");
            throw new AssertionError("no error");
        } catch (RythmeException e) {
            same(e.answer().error().contains("\"code\":\"E001\""), true);
        }
        try {
            new Rythme("print(1)", "{\"nothing\": 1}");
            throw new AssertionError("no error");
        } catch (RythmeException e) {
            same(e.getMessage().startsWith("no option `nothing`"), true);
        }
        System.out.println("java: " + done + " ok");
    }
}
