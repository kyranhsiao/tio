import { derived, readonly, writable } from "svelte/store";

export type Locale = "zh-CN" | "en";
export type LocalizedText = Record<Locale, string>;

const storageKey = "tio.locale";
const currentLocale = writable<Locale>("zh-CN");

const translations = {
    "zh-CN": {
        appName: "多合一工具箱",
        home: "返回 TIO 首页",
        backToToolbox: "返回工具箱",
        language: "界面语言",
        search: "搜索工具",
        searchPlaceholder: "输入自然语言搜索工具…",
        recentlyUsed: "最近使用的工具",
        bundled: "内置",
        downloadable: "可下载",
        ready: "就绪",
        categories: { text: "文本" },
        textCounter: {
            input: "文本内容",
            placeholder: "在这里输入或粘贴文本…",
            example: "填入示例",
            clear: "清空",
            local: "文本仅在本机处理",
            results: "统计结果",
            characters: "字符总数",
            nonWhitespace: "字符数（不含空白）",
            words: "词数",
            lines: "行数",
            paragraphs: "段落数",
            utf8Bytes: "UTF-8 字节数",
        },
        passwordGenerator: {
            installTitle: "安装随机口令生成工具",
            installDescription: "下载工具包后即可离线使用",
            install: "下载并安装",
            installing: "正在下载安装…",
            checking: "正在检查安装状态…",
            desktopOnly: "请在 TIO 桌面应用中下载安装此工具",
            installFailed: "工具包安装失败，请重试",
            githubCliMissing: "请先安装 GitHub CLI，并运行 gh auth login 登录",
            githubDownloadFailed: "无法从 GitHub 下载，请检查网络和已登录账号的仓库访问权限",
            loadFailed: "无法加载本地工具，请尝试重新安装",
            uninstall: "卸载",
            uninstalling: "正在卸载…",
            uninstallFailed: "卸载失败，请重试",
            characters: "字符组合",
            length: "口令长度",
            characterUnit: "字符",
            regenerate: "重新生成",
            result: "生成结果",
            empty: "尚未生成口令",
            local: "口令仅在本机生成",
            chooseCharacters: "请至少选择一类字符",
            invalidLength: "请输入范围内的整数长度",
            copy: "复制",
            copied: "已复制到剪贴板",
            copyFailed: "复制失败，可选中口令手动复制",
            generationFailed: "生成失败，请重试",
            characterGroups: {
                uppercase: "大写字母",
                lowercase: "小写字母",
                digits: "数字",
                symbols: "特殊字符",
            }
        }
    },
    en: {
        appName: "Tools In One",
        home: "Return to TIO home page",
        backToToolbox: "Back to toolbox",
        language: "Interface language",
        search: "Search tools",
        searchPlaceholder: "Type natural language to search…",
        recentlyUsed: "Recently Used Tools",
        bundled: "Bundled",
        downloadable: "Downloadable",
        ready: "Ready",
        categories: { text: "Text" },
        textCounter: {
            input: "Text input",
            placeholder: "Type or paste text here…",
            example: "Load example",
            clear: "Clear",
            local: "Text is processed on this device",
            results: "Statistics",
            characters: "Total characters",
            nonWhitespace: "Characters without whitespace",
            words: "Words",
            lines: "Lines",
            paragraphs: "Paragraphs",
            utf8Bytes: "UTF-8 bytes",
        },
        passwordGenerator: {
            installTitle: "Install the password generator",
            installDescription: "Download the module to use the tool offline",
            install: "Download and install",
            installing: "Downloading and installing…",
            checking: "Checking installation…",
            desktopOnly: "Install this tool from the TIO desktop app",
            installFailed: "The module could not be installed. Try again.",
            githubCliMissing: "Install GitHub CLI and sign in with gh auth login",
            githubDownloadFailed: "GitHub download failed. Check your connection and your signed-in account’s repository access.",
            loadFailed: "The local tool could not be loaded. Try installing it again.",
            uninstall: "Uninstall",
            uninstalling: "Uninstalling…",
            uninstallFailed: "Uninstallation failed. Try again.",
            characters: "Character mix",
            length: "Password length",
            characterUnit: "characters",
            regenerate: "Regenerate password",
            result: "Generated password",
            empty: "No password generated yet",
            local: "Passwords are generated on this device",
            chooseCharacters: "Select at least one character type",
            invalidLength: "Enter a whole number within the length range",
            copy: "Copy",
            copied: "Copied to clipboard",
            copyFailed: "Copy failed. Select the password to copy it manually.",
            generationFailed: "Password generation failed. Try again.",
            characterGroups: {
                uppercase: "Uppercase letters",
                lowercase: "Lowercase letters",
                digits: "Digits",
                symbols: "Symbols",
            }
        }
    }
};

export const locale = readonly(currentLocale);
export const messages = derived(locale, ($locale) => translations[$locale]);

/** Restore a supported language, falling back to Chinese if storage is unavailable. */
export function initializeLocale(): void {
    try {
        const savedLocale = localStorage.getItem(storageKey);
        if (savedLocale === "zh-CN" || savedLocale === "en") {
            currentLocale.set(savedLocale);
        }
    } catch {
        // Keep the default language when storage is unavailable.
    }
}

/** Switch the interface language and remember it when storage is available. */
export function setLocale(nextLocale: Locale): void {
    currentLocale.set(nextLocale);
    try {
        localStorage.setItem(storageKey, nextLocale);
    } catch {
        // Language switching remains available without persistent storage.
    }
}
