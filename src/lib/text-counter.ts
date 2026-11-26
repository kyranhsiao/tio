const graphemes = new Intl.Segmenter("zh-CN", { granularity: "grapheme" });
const wordSegments = new Intl.Segmenter("zh-CN", { granularity: "word" });
const encoder = new TextEncoder();
const whitespace = /^\p{White_Space}*$/u;
const lineBreak = /\r\n|[\n\r\u0085\u2028\u2029]/u;

/** Measure the text using Unicode graphemes, word boundaries, and UTF-8 bytes. */
export function countText(text: string) {
    let characters = 0;
    let nonWhitespace = 0;
    let words = 0;

    for (const { segment } of graphemes.segment(text)) {
        characters++;
        if (!whitespace.test(segment)) nonWhitespace++;
    }

    for (const { isWordLike } of wordSegments.segment(text)) {
        if (isWordLike) words++;
    }

    const lines = text === "" ? [] : text.split(lineBreak);
    let paragraphs = 0;
    let inParagraph = false;
    for (const line of lines) {
        const hasText = !whitespace.test(line);
        if (hasText && !inParagraph) paragraphs++;
        inParagraph = hasText;
    }

    return {
        characters,
        nonWhitespace,
        words,
        lines: lines.length,
        paragraphs,
        utf8Bytes: encoder.encode(text).byteLength,
    };
}
