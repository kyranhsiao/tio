export type Base64EncodeOptions = {
    urlSafe?: boolean;
};

export type Base64ErrorCode = "invalidBase64" | "invalidUtf8" | "allocationFailed";

export class Base64Error extends Error {
    readonly code: Base64ErrorCode;

    constructor(code: Base64ErrorCode, message: string) {
        super(message);
        this.name = "Base64Error";
        this.code = code;
    }
}

export type Base64Converter = {
    encodeBytes: (data: Uint8Array, options?: Base64EncodeOptions) => string;
    decodeToBytes: (base64: string) => Uint8Array;
    encodeText: (text: string, options?: Base64EncodeOptions) => string;
    decodeText: (base64: string) => string;
};

type Base64WasmExports = {
    memory: WebAssembly.Memory;
    alloc: (size: number) => number;
    reset: () => void;
    encode_base64: (inPtr: number, inLen: number, outPtr: number, urlSafe: number) => number;
    decode_base64: (inPtr: number, inLen: number, outPtr: number) => number;
};

/** Instantiate the verified Base64 WASM module with linear scratch memory management. */
export async function loadBase64Converter(bytes: number[]): Promise<Base64Converter> {
    const { instance } = await WebAssembly.instantiate(Uint8Array.from(bytes));
    const exports = instance.exports as Partial<Base64WasmExports>;

    if (
        !(exports.memory instanceof WebAssembly.Memory) ||
        typeof exports.alloc !== "function" ||
        typeof exports.reset !== "function" ||
        typeof exports.encode_base64 !== "function" ||
        typeof exports.decode_base64 !== "function"
    ) {
        throw new Error("Invalid Base64 converter module");
    }

    const { memory, alloc, reset, encode_base64: encodeBase64, decode_base64: decodeBase64 } = exports;
    const textEncoder = new TextEncoder();
    const asciiDecoder = new TextDecoder("ascii");
    const utf8Decoder = new TextDecoder("utf-8", { fatal: true });

    function encodeBytes(data: Uint8Array, options?: Base64EncodeOptions): string {
        if (data.byteLength === 0) return "";
        try {
            const inPtr = alloc(data.byteLength);
            if (!inPtr) {
                throw new Base64Error("allocationFailed", "WASM memory allocation failed");
            }
            const maxOutLen = Math.ceil(data.byteLength / 3) * 4;
            const outPtr = alloc(maxOutLen);
            if (!outPtr) {
                throw new Base64Error("allocationFailed", "WASM memory allocation failed");
            }

            // Re-read memory.buffer after all alloc calls in case memory.grow detached the prior buffer.
            new Uint8Array(memory.buffer, inPtr, data.byteLength).set(data);
            const written = encodeBase64(inPtr, data.byteLength, outPtr, options?.urlSafe ? 1 : 0);
            return asciiDecoder.decode(new Uint8Array(memory.buffer, outPtr, written));
        } finally {
            reset();
        }
    }

    function decodeToBytes(base64: string): Uint8Array {
        const inputBytes = textEncoder.encode(base64);
        if (inputBytes.byteLength === 0) return new Uint8Array(0);

        try {
            const inPtr = alloc(inputBytes.byteLength);
            if (!inPtr) {
                throw new Base64Error("allocationFailed", "WASM memory allocation failed");
            }
            const maxOutLen = Math.ceil(inputBytes.byteLength / 4) * 3 + 3;
            const outPtr = alloc(maxOutLen);
            if (!outPtr) {
                throw new Base64Error("allocationFailed", "WASM memory allocation failed");
            }

            new Uint8Array(memory.buffer, inPtr, inputBytes.byteLength).set(inputBytes);
            const decodedLen = decodeBase64(inPtr, inputBytes.byteLength, outPtr);
            if (decodedLen < 0) {
                throw new Base64Error("invalidBase64", "Invalid Base64 input");
            }
            return new Uint8Array(memory.buffer, outPtr, decodedLen).slice();
        } finally {
            reset();
        }
    }

    function encodeText(text: string, options?: Base64EncodeOptions): string {
        return encodeBytes(textEncoder.encode(text), options);
    }

    function decodeText(base64: string): string {
        const decoded = decodeToBytes(base64);
        try {
            return utf8Decoder.decode(decoded);
        } catch {
            throw new Base64Error("invalidUtf8", "Decoded bytes are not valid UTF-8");
        }
    }

    return { encodeBytes, decodeToBytes, encodeText, decodeText };
}

/** Extract MIME type and Base64 payload from a Data URL, or return raw Base64 as-is. */
export function parseDataUrl(input: string): { mime: string | null; base64: string } {
    const trimmed = input.trim();
    const match = /^data:([^;,]+)?(?:;[^,]*)*;base64,([\s\S]*)$/i.exec(trimmed);
    if (!match) {
        return { mime: null, base64: trimmed };
    }
    return {
        mime: match[1]?.trim().toLowerCase() || null,
        base64: match[2],
    };
}

/** Sniff common raster and vector image MIME types from leading magic bytes. */
export function detectImageMime(bytes: Uint8Array): string | null {
    if (bytes.length >= 8) {
        if (
            bytes[0] === 0x89 &&
            bytes[1] === 0x50 &&
            bytes[2] === 0x4e &&
            bytes[3] === 0x47 &&
            bytes[4] === 0x0d &&
            bytes[5] === 0x0a &&
            bytes[6] === 0x1a &&
            bytes[7] === 0x0a
        ) {
            return "image/png";
        }
    }

    if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
        return "image/jpeg";
    }

    if (
        bytes.length >= 6 &&
        bytes[0] === 0x47 &&
        bytes[1] === 0x49 &&
        bytes[2] === 0x46 &&
        bytes[3] === 0x38 &&
        (bytes[4] === 0x37 || bytes[4] === 0x39) &&
        bytes[5] === 0x61
    ) {
        return "image/gif";
    }

    if (
        bytes.length >= 12 &&
        bytes[0] === 0x52 &&
        bytes[1] === 0x49 &&
        bytes[2] === 0x46 &&
        bytes[3] === 0x46 &&
        bytes[8] === 0x57 &&
        bytes[9] === 0x45 &&
        bytes[10] === 0x42 &&
        bytes[11] === 0x50
    ) {
        return "image/webp";
    }

    if (bytes.length >= 2 && bytes[0] === 0x42 && bytes[1] === 0x4d) {
        return "image/bmp";
    }

    if (bytes.length >= 4 && bytes[0] === 0x00 && bytes[1] === 0x00 && bytes[2] === 0x01 && bytes[3] === 0x00) {
        return "image/x-icon";
    }

    if (bytes.length >= 4) {
        const sample = new TextDecoder("utf-8", { fatal: false })
            .decode(bytes.subarray(0, Math.min(bytes.length, 512)))
            .replace(/^\uFEFF/, "")
            .trimStart();
        if (
            /^<svg[\s>]/i.test(sample) ||
            (/^(?:<\?xml|<!--|<!DOCTYPE)/i.test(sample) && /<svg[\s>]/i.test(sample))
        ) {
            return "image/svg+xml";
        }
    }

    return null;
}

export function formatDataUrl(base64: string, mime: string): string {
    return `data:${mime};base64,${base64}`;
}

export function mimeToExtension(mime: string): string {
    switch (mime.toLowerCase()) {
        case "image/png":
            return "png";
        case "image/jpeg":
            return "jpg";
        case "image/gif":
            return "gif";
        case "image/webp":
            return "webp";
        case "image/bmp":
            return "bmp";
        case "image/x-icon":
        case "image/vnd.microsoft.icon":
            return "ico";
        case "image/svg+xml":
            return "svg";
        default:
            return "bin";
    }
}
