import type { ToolDefinition } from "../types/tool";

export const textCounterTool = {
    id: "text-counter",
    name: { "zh-CN": "字符串统计", en: "Text Counter" },
    description: {
        "zh-CN": "输入或粘贴文本，实时查看字符数、词数、行数和字节数",
        en: "Type or paste text to count characters, words, lines, and bytes as you go"
    },
    category: "text",
    icon: "/icons/text_counter.svg",
    href: "/text-counter",
    availability: "bundled"
} satisfies ToolDefinition;

export const passwordGeneratorTool = {
    id: "password-generator",
    name: { "zh-CN": "随机口令生成", en: "Random Password Generator" },
    description: {
        "zh-CN": "选择字符组合和长度，在本机生成随机口令",
        en: "Choose a character mix and length to generate a password on this device"
    },
    category: "text",
    icon: "/icons/password_generator.svg",
    href: "/password-generator",
    availability: "downloadable"
} satisfies ToolDefinition;

export const base64ConverterTool = {
    id: "base64-converter",
    name: { "zh-CN": "Base64 编码转换", en: "Base64 Converter" },
    description: {
        "zh-CN": "支持文本与图片向 Base64 的双向离线编码和解码",
        en: "Encode and decode text or images to and from Base64 offline"
    },
    category: "encoding",
    icon: "/icons/base64_converter.svg",
    href: "/base64-converter",
    availability: "downloadable"
} satisfies ToolDefinition;

export const tools = [
    textCounterTool,
    passwordGeneratorTool,
    base64ConverterTool
] satisfies readonly ToolDefinition[];
