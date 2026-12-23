/** Shortcuts on layouts that type something else where a Latin key is. */

export type KeyPress = { key: string; code: string; shiftKey: boolean; ctrlKey: boolean; metaKey: boolean };

const PUNCTUATION: Record<string, string> = { BracketLeft: "[", BracketRight: "]", Comma: ",", Period: "." };

/**
 * `e.key`, or what the key at that position types on a US layout: for anything outside ASCII
 * (Cyrillic and Greek letters, the accented digit row of AZERTY), and for Ctrl/Cmd with a digit.
 */
export function keyOf(e: KeyPress): string {
  const digit = /^Digit(\d)$/.exec(e.code)?.[1];
  if (digit && (e.ctrlKey || e.metaKey) && !e.shiftKey) return digit;
  if (e.key.length !== 1 || e.key.charCodeAt(0) < 128) return e.key;
  if (digit) return digit;
  const letter = /^Key([A-Z])$/.exec(e.code)?.[1];
  if (letter) return e.shiftKey ? letter : letter.toLowerCase();
  return PUNCTUATION[e.code] ?? e.key;
}
