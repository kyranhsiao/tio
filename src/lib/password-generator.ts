export const passwordCharacterGroups = { uppercase: 1, lowercase: 2, digits: 4, symbols: 8 } as const;
export type PasswordCharacterGroup = keyof typeof passwordCharacterGroups;

const legacyModes: Partial<Record<number, number>> = { 7: 0, 15: 1, 5: 2, 6: 3 };
const legacyCharacterSets = [
    [passwordCharacterGroups.uppercase, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"],
    [passwordCharacterGroups.lowercase, "abcdefghijklmnopqrstuvwxyz"],
    [passwordCharacterGroups.digits, "0123456789"],
    [passwordCharacterGroups.symbols, "!@#$%^&*_-+=?"],
] as const;

export type PasswordGenerator = {
    generate: (selection: number, length: number) => string;
};

export const minPasswordLength = 8;
export const maxPasswordLength = 128;
export const passwordGeneratorInstallation = "tio:password-generator";

/** Fill character combinations that the original WASM module cannot generate. */
function generateLegacySelection(selection: number, length: number, randomByte: () => number): string {
    const alphabet = legacyCharacterSets
        .filter(([group]) => (selection & group) !== 0)
        .flatMap(([group, characters]) => Array.from(characters, (character) => ({ character, group })));
    const limit = 256 - (256 % alphabet.length);

    for (;;) {
        let password = "";
        let usedGroups = 0;
        while (password.length < length) {
            const byte = randomByte();
            if (byte >= limit) continue;
            const { character, group } = alphabet[byte % alphabet.length];
            password += character;
            usedGroups |= group;
        }
        // Reject whole candidates to keep valid passwords equally likely.
        if (usedGroups === selection) return password;
    }
}

/** Instantiate the verified module with a single host import for secure random bytes. */
export async function loadPasswordGenerator(bytes: number[]): Promise<PasswordGenerator> {
    const randomBytes = new Uint8Array(maxPasswordLength);
    let offset = randomBytes.length;
    const randomByte = () => {
        if (offset === randomBytes.length) {
            crypto.getRandomValues(randomBytes);
            offset = 0;
        }
        return randomBytes[offset++];
    };
    const { instance } = await WebAssembly.instantiate(Uint8Array.from(bytes), {
        tio: { random_byte: randomByte },
    });

    const { memory, generate, generate_selected: generateSelected } = instance.exports;
    const current = typeof generateSelected === "function" ? generateSelected : null;
    const previous = typeof generate === "function" ? generate : null;
    if (!(memory instanceof WebAssembly.Memory) || (!current && !previous)) {
        throw new Error("Invalid password generator module");
    }

    const decoder = new TextDecoder();

    return {
        generate(selection, length) {
            if (!Number.isInteger(selection) || selection < 1 || selection > 15) {
                throw new RangeError("Invalid character selection");
            }
            if (!Number.isInteger(length) || length < minPasswordLength || length > maxPasswordLength) {
                throw new RangeError("Invalid password length");
            }
            const legacyMode = legacyModes[selection];
            if (!current && legacyMode === undefined) {
                return generateLegacySelection(selection, length, randomByte);
            }

            const address = current ? current(selection, length) : previous?.(legacyMode, length);
            if (!address) throw new Error("Password generation failed");

            const output = new Uint8Array(memory.buffer, address, length);
            const password = decoder.decode(output);
            output.fill(0);
            return password;
        },
    };
}
