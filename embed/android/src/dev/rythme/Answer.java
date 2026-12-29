package dev.rythme;

/** What a program answered. */
public final class Answer {
    private final String json;
    private final String value;
    private final String output;
    private final String error;
    private final String warnings;

    Answer(String json) {
        this.json = json;
        String[] parts = new String[4];
        // The first level of the object is enough here; the application reads the rest as it likes.
        int at = 1;
        while (json.charAt(at) != '}') {
            int name = at;
            at = end(json, at);
            String key = json.substring(name + 1, at - 1);
            int start = skip(json, at + 1);
            at = end(json, start);
            String part = json.substring(start, at);
            switch (key) {
                case "value": parts[0] = part; break;
                case "output": parts[1] = unquoted(part); break;
                case "error": parts[2] = part; break;
                case "warnings": parts[3] = part; break;
                default: break;
            }
            at = skip(json, at);
        }
        value = parts[0];
        output = parts[1] == null ? "" : parts[1];
        error = parts[2];
        warnings = parts[3] == null ? "[]" : parts[3];
    }

    /** What the function gave, as JSON; null after an error or for `started()`. */
    public String value() {
        return value;
    }

    /** What the program printed. */
    public String output() {
        return output;
    }

    /** The error, a JSON object; null without one. */
    public String error() {
        return error;
    }

    /** The warnings of the program, a JSON array. */
    public String warnings() {
        return warnings;
    }

    /** The whole answer, as JSON. */
    @Override
    public String toString() {
        return json;
    }

    /** The message of the error, as `rythme` shows it. */
    String text() {
        int at = 1;
        while (error.charAt(at) != '}') {
            int name = at;
            at = end(error, at);
            boolean found = error.regionMatches(name, "\"text\"", 0, 6);
            int start = skip(error, at + 1);
            at = end(error, start);
            if (found) {
                return unquoted(error.substring(start, at)).trim();
            }
            at = skip(error, at);
        }
        return error;
    }

    /** The next place that is not a space or a comma. */
    private static int skip(String s, int at) {
        while (s.charAt(at) == ' ' || s.charAt(at) == ',') {
            at++;
        }
        return at;
    }

    /** The end of the value that starts here. */
    private static int end(String s, int at) {
        int depth = 0;
        do {
            char c = s.charAt(at++);
            if (c == '"') {
                while (s.charAt(at) != '"') {
                    at += s.charAt(at) == '\\' ? 2 : 1;
                }
                at++;
            } else if (c == '{' || c == '[') {
                depth++;
            } else if (c == '}' || c == ']') {
                depth--;
            } else if (depth == 0) {
                while (",}] ".indexOf(s.charAt(at)) < 0) {
                    at++;
                }
            }
        } while (depth > 0);
        return at;
    }

    private static String unquoted(String s) {
        StringBuilder out = new StringBuilder(s.length());
        for (int i = 1; i < s.length() - 1; i++) {
            char c = s.charAt(i);
            if (c != '\\') {
                out.append(c);
                continue;
            }
            c = s.charAt(++i);
            switch (c) {
                case 'n': out.append('\n'); break;
                case 't': out.append('\t'); break;
                case 'r': out.append('\r'); break;
                case 'b': out.append('\b'); break;
                case 'f': out.append('\f'); break;
                case 'u':
                    out.append((char) Integer.parseInt(s.substring(i + 1, i + 5), 16));
                    i += 4;
                    break;
                default: out.append(c); break;
            }
        }
        return out.toString();
    }
}
