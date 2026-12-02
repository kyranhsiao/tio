export const passwordCharacterGroups = { uppercase: 1, lowercase: 2, digits: 4, symbols: 8 } as const;
export type PasswordCharacterGroup = keyof typeof passwordCharacterGroups;

export type PasswordGenerator = {
    generate: (selection: number, length: number) => string;
};

export const minPasswordLength = 8;
export const maxPasswordLength = 128;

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

    const { memory, generate_selected: generateSelected } = instance.exports;
    if (!(memory instanceof WebAssembly.Memory) || typeof generateSelected !== "function") {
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

            const address = generateSelected(selection, length);
            if (!address) throw new Error("Password generation failed");

            const output = new Uint8Array(memory.buffer, address, length);
            const password = decoder.decode(output);
            output.fill(0);
            return password;
        },
    };
}
