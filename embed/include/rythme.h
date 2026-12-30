/* Rythme inside an application.
 *
 *     char *answer;
 *     RythmeProgram *program = rythme_open("fn hello(name) = \"Hello {name}!\"", NULL, &answer);
 *     rythme_free(answer);
 *     answer = rythme_call(program, "hello", "[\"Ada\"]");   // {"value":"Hello Ada!","output":""}
 *     rythme_free(answer);
 *     rythme_close(program);
 *
 * Every text is UTF-8 and ends with a zero. Values travel as JSON: a record is an
 * object, a list an array, None is null, a symbol its name. A function that gives Ok(x)
 * answers x; one that gives Err(message), an error.
 *
 * An answer is a JSON object:
 *     "value"     what the function gave; absent after an error
 *     "output"    what the program printed, a text
 *     "error"     the error that stopped it: an object with "code", "message", "text" (the
 *                 whole message, as `rythme` shows it), "line" and "column"
 *     "warnings"  for `rythme_open`: a list of objects like "error"
 *
 * A program has a thread of its own. Any thread may call it; the calls run one after
 * the other. A call waits for its answer: not from the thread that draws the screen,
 * if the function may take long.
 */
#ifndef RYTHME_H
#define RYTHME_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RythmeProgram RythmeProgram;

/* Checks a program and runs its lines. Gives NULL if it has an error, which is in the
 * answer. `answer` may be NULL.
 *
 * `options`: NULL, or a JSON object:
 *     "name"      the name of the file, in the messages ("main.ry")
 *     "folder"    the folder where `use` finds the other files
 *     "language"  of the messages: "en", "fr", "es", "de", "pt", "zh", "it" or "ja"
 *     "files"     true: the program may read and write files, and use the network
 *                 (false: it only calculates)
 *     "calls"     the most function calls that it may make for one answer, then it stops with an
 *                 error: a program that never ends does not block the application
 *     "seed"      a whole number: `random` and `shuffle` always draw the same
 */
RythmeProgram *rythme_open(const char *source, const char *options, char **answer);

/* Calls a function of the program. `arguments`: a JSON array, or NULL for none.
 * The result of an `async fn` is waited for. */
char *rythme_call(RythmeProgram *program, const char *function, const char *arguments);

/* Forgets a program, after the calls in progress. */
void rythme_close(RythmeProgram *program);

/* Gives back an answer. */
void rythme_free(char *answer);

/* The version of Rythme: "5.11.0". */
const char *rythme_version(void);

#ifdef __cplusplus
}
#endif

#endif
