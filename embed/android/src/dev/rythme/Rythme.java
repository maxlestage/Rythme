package dev.rythme;

import java.nio.charset.StandardCharsets;

/**
 * A Rythme program inside an application, for Java and Kotlin.
 *
 * <pre>
 * val program = Rythme("fn hello(name) = \"Hello {name}!\"")
 * val answer = program.call("hello", "[\"Ada\"]")
 * answer.value       // "\"Hello Ada!\"": JSON
 * program.close()
 * </pre>
 *
 * Values travel as JSON. A call waits for its answer: make it from a thread that does not draw
 * the screen (in Kotlin, {@code withContext(Dispatchers.Default)}) if the function may take long.
 * Any thread may call; the calls run one after the other.
 */
public final class Rythme implements AutoCloseable {
    static {
        System.loadLibrary("rythme_embed");
    }

    private long program;
    private int calls;
    private final Answer started;

    /** Checks a program and runs its lines, with no access to the files or the network. */
    public Rythme(String source) throws RythmeException {
        this(source, null);
    }

    /**
     * @param options null, or a JSON object: name, folder, language, files, calls, seed
     *                (docs/EMBED.md)
     */
    public Rythme(String source, String options) throws RythmeException {
        program = open(bytes(source), options == null ? null : bytes(options));
        started = new Answer(text(opened(program)));
        if (started.error() != null) {
            close();
            throw new RythmeException(started);
        }
    }

    /** What the lines of the program printed, and the warnings. */
    public Answer started() {
        return started;
    }

    /** Calls a function of the program without arguments. */
    public Answer call(String function) throws RythmeException {
        return call(function, "[]");
    }

    /**
     * Calls a function of the program.
     *
     * @param arguments a JSON array
     */
    public Answer call(String function, String arguments) throws RythmeException {
        long to;
        synchronized (this) {
            if (program == 0) {
                throw new IllegalStateException("this Rythme program is closed");
            }
            to = program;
            calls++;
        }
        Answer answer;
        try {
            answer = new Answer(text(call(to, bytes(function), bytes(arguments))));
        } finally {
            synchronized (this) {
                calls--;
                notifyAll();
            }
        }
        if (answer.error() != null) {
            throw new RythmeException(answer);
        }
        return answer;
    }

    /** Forgets the program, after the calls in progress. */
    @Override
    public void close() {
        long old;
        synchronized (this) {
            old = program;
            program = 0;
            boolean interrupted = false;
            while (calls > 0) {
                try {
                    wait();
                } catch (InterruptedException e) {
                    interrupted = true;
                }
            }
            if (interrupted) {
                Thread.currentThread().interrupt();
            }
        }
        if (old != 0) {
            close(old);
        }
    }

    private static byte[] bytes(String text) {
        return text.getBytes(StandardCharsets.UTF_8);
    }

    private static String text(byte[] bytes) {
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private static native long open(byte[] source, byte[] options);

    private static native byte[] opened(long program);

    private static native byte[] call(long program, byte[] function, byte[] arguments);

    private static native void close(long program);
}
