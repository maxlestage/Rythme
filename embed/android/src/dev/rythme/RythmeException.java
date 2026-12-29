package dev.rythme;

/** A program that has an error, or that stopped with one. Its message is the one that `rythme` shows. */
public final class RythmeException extends Exception {
    private static final long serialVersionUID = 1L;

    private final transient Answer answer;

    RythmeException(Answer answer) {
        super(answer.text());
        this.answer = answer;
    }

    /** What the program printed before, and the error as JSON. */
    public Answer answer() {
        return answer;
    }
}
