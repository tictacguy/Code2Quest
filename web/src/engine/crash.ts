/** What we know about a crash. It is shown to the player and never sent anywhere by the game itself. */
export interface CrashReport {
  message: string;
  details: string;
}

const MAX_STACK = 1500;
const ISSUE_URL = "https://github.com/tictacguy/Code2Quest/issues/new";

/**
 * Replaces every occurrence of the given names with a placeholder. Used so that nothing from the
 * player's save (player, project, folder, function or file names) can leak into a report, even if
 * an error message happens to quote one of them.
 */
export function redact(text: string, names: Iterable<string>): string {
  const unique = [...new Set(names)].filter((n) => n.length >= 3).sort((a, b) => b.length - a.length);
  let out = text;
  for (const name of unique) out = out.split(name).join("[redacted]");
  return out;
}

export function crashReport(
  error: unknown,
  context: { version: string; scene: string; userAgent: string },
  private_: Iterable<string> = [],
): CrashReport {
  const names = [...private_];
  const err = error instanceof Error ? error : null;
  const message = redact((err ? `${err.name}: ${err.message}` : String(error)).slice(0, 300), names);
  const stack = redact((err?.stack ?? "").slice(0, MAX_STACK), names);
  const details = [
    `Code2Quest ${context.version}`,
    `Scene: ${context.scene}`,
    `Browser: ${context.userAgent}`,
    "",
    // Most stacks already start with the message; don't print it twice.
    stack.startsWith(message) ? "" : message,
    stack,
  ]
    .filter((line, i) => line || i === 3)
    .join("\n")
    .trim();
  return { message, details };
}

/** A prefilled "new issue" link. Opening it only shows the form; the player decides whether to post. */
export function issueLink(report: CrashReport): string {
  const params = new URLSearchParams({
    title: `Crash: ${report.message.slice(0, 80)}`,
    body: `What I was doing:\n\n\n\nDetails:\n\`\`\`\n${report.details}\n\`\`\`\n`,
  });
  return `${ISSUE_URL}?${params}`;
}
