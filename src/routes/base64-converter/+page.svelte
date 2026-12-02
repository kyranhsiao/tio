<script lang="ts">
    import { invalidate } from "$app/navigation";
    import { isTauri } from "@tauri-apps/api/core";
    import { writeText } from "@tauri-apps/plugin-clipboard-manager";
    import { onDestroy, onMount } from "svelte";
    import ToolInstallCard, { type ToolInstallStatus } from "$lib/components/ToolInstallCard.svelte";
    import ToolPageLayout from "$lib/components/ToolPageLayout.svelte";
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import {
        Base64Error,
        detectImageMime,
        formatDataUrl,
        loadBase64Converter,
        mimeToExtension,
        parseDataUrl,
        type Base64Converter,
    } from "$lib/base64-converter";
    import { base64ConverterTool } from "$lib/data/tools";
    import { locale, messages } from "$lib/i18n";
    import {
        installToolPackage,
        loadToolPackage,
        toolInstallationsDependency,
        type ToolInstallProgress,
    } from "$lib/tool-installer";

    const MAX_IMAGE_BYTES = 10 * 1024 * 1024;
    const utf8Encoder = new TextEncoder();

    let converter = $state<Base64Converter | null>(null);
    let installation = $state<ToolInstallStatus>("checking");
    let installationError = $state<"installFailed" | "loadFailed" | null>(null);
    let downloadProgress = $state<ToolInstallProgress | null>(null);

    let activeTab = $state<"text" | "image">("text");
    let textDirection = $state<"encode" | "decode">("encode");
    let imageDirection = $state<"toBase64" | "toImage">("toBase64");

    let textInput = $state("");
    let urlSafe = $state(false);
    let textCopied = $state(false);
    let textCopyFailed = $state(false);
    let textCopyTimer: ReturnType<typeof setTimeout> | undefined;

    let fileInput: HTMLInputElement | undefined = $state();
    let dragging = $state(false);
    let includeDataUrl = $state(true);
    let imageError = $state<"imageTooLarge" | "invalidImageFile" | "encodeFailed" | null>(null);
    let uploadedImage = $state<{
        name: string;
        mime: string;
        size: number;
        base64: string;
        previewUrl: string;
    } | null>(null);
    let imageCopied = $state(false);
    let imageCopyFailed = $state(false);
    let imageCopyTimer: ReturnType<typeof setTimeout> | undefined;

    let imageBase64Input = $state("");
    let decodedImageDimensions = $state<{ width: number; height: number } | null>(null);

    let copy = $derived($messages.base64Converter);
    let number = $derived(new Intl.NumberFormat($locale));

    let textInputBytes = $derived(utf8Encoder.encode(textInput).byteLength);

    let textResult = $derived.by((): { output: string; error: "invalidBase64" | "invalidUtf8" | "conversionFailed" | null } => {
        if (!converter || textInput.length === 0) {
            return { output: "", error: null };
        }
        try {
            const output =
                textDirection === "encode"
                    ? converter.encodeText(textInput, { urlSafe })
                    : converter.decodeText(textInput);
            return { output, error: null };
        } catch (error) {
            if (error instanceof Base64Error) {
                if (error.code === "invalidBase64" || error.code === "invalidUtf8") {
                    return { output: "", error: error.code };
                }
            }
            return { output: "", error: "conversionFailed" };
        }
    });

    let textOutputBytes = $derived(utf8Encoder.encode(textResult.output).byteLength);

    let imageBase64Output = $derived.by(() => {
        if (!uploadedImage) return "";
        return includeDataUrl ? formatDataUrl(uploadedImage.base64, uploadedImage.mime) : uploadedImage.base64;
    });

    let decodedImageResult = $derived.by((): {
        bytes: Uint8Array | null;
        mime: string | null;
        error: "invalidBase64" | "unrecognizedImage" | null;
    } => {
        if (!converter || imageBase64Input.trim().length === 0) {
            return { bytes: null, mime: null, error: null };
        }
        const { mime: declaredMime, base64 } = parseDataUrl(imageBase64Input);
        if (base64.trim().length === 0) {
            return { bytes: null, mime: null, error: "invalidBase64" };
        }
        try {
            const bytes = converter.decodeToBytes(base64);
            if (bytes.byteLength === 0) {
                return { bytes: null, mime: null, error: "invalidBase64" };
            }
            const sniffed = detectImageMime(bytes);
            const resolvedMime = sniffed ?? (declaredMime?.startsWith("image/") ? declaredMime : null);
            if (!resolvedMime) {
                return { bytes: null, mime: null, error: "unrecognizedImage" };
            }
            return { bytes, mime: resolvedMime, error: null };
        } catch {
            return { bytes: null, mime: null, error: "invalidBase64" };
        }
    });

    let decodedImagePreviewUrl = $state<string | null>(null);

    $effect(() => {
        const bytes = decodedImageResult.bytes;
        const mime = decodedImageResult.mime;
        decodedImageDimensions = null;

        if (!bytes || !mime) {
            decodedImagePreviewUrl = null;
            return;
        }

        const safeBytes = new Uint8Array(bytes.byteLength);
        safeBytes.set(bytes);
        const url = URL.createObjectURL(new Blob([safeBytes], { type: mime }));
        decodedImagePreviewUrl = url;

        return () => {
            URL.revokeObjectURL(url);
        };
    });

    onMount(() => {
        void loadInstalledTool();
    });

    onDestroy(() => {
        if (uploadedImage) {
            URL.revokeObjectURL(uploadedImage.previewUrl);
        }
        clearTimeout(textCopyTimer);
        clearTimeout(imageCopyTimer);
    });

    function formatBytes(bytes: number): string {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    }

    async function copyToClipboard(text: string): Promise<void> {
        if (isTauri()) {
            await writeText(text);
        } else {
            await navigator.clipboard.writeText(text);
        }
    }

    async function loadInstalledTool(): Promise<void> {
        if (!isTauri()) {
            installation = "browser";
            return;
        }

        try {
            const bytes = await loadToolPackage("base64-converter");
            if (bytes) converter = await loadBase64Converter(bytes);
        } catch {
            installationError = "loadFailed";
        } finally {
            installation = "idle";
        }
    }

    async function installTool(): Promise<void> {
        installation = "installing";
        installationError = null;
        downloadProgress = null;
        try {
            const bytes = await installToolPackage("base64-converter", (progress) => {
                downloadProgress = progress;
            });
            await invalidate(toolInstallationsDependency);
            converter = await loadBase64Converter(bytes);
        } catch {
            installationError = "installFailed";
        } finally {
            downloadProgress = null;
            installation = "idle";
        }
    }

    function swapTextDirection(): void {
        const nextInput = textResult.output;
        textDirection = textDirection === "encode" ? "decode" : "encode";
        if (nextInput) {
            textInput = nextInput;
        }
        textCopied = false;
        textCopyFailed = false;
    }

    async function copyTextOutput(): Promise<void> {
        if (!textResult.output) return;
        textCopyFailed = false;
        try {
            await copyToClipboard(textResult.output);
            textCopied = true;
            clearTimeout(textCopyTimer);
            textCopyTimer = setTimeout(() => {
                textCopied = false;
            }, 1800);
        } catch {
            textCopyFailed = true;
        }
    }

    async function processImageFile(file: File): Promise<void> {
        if (!converter) return;
        imageError = null;
        imageCopied = false;
        imageCopyFailed = false;

        if (file.size > MAX_IMAGE_BYTES) {
            imageError = "imageTooLarge";
            return;
        }

        try {
            const buffer = await file.arrayBuffer();
            const bytes = new Uint8Array(buffer);
            const sniffed = detectImageMime(bytes);
            const mime = sniffed ?? (file.type.startsWith("image/") ? file.type : null);
            if (!mime) {
                imageError = "invalidImageFile";
                return;
            }

            const base64 = converter.encodeBytes(bytes);
            if (uploadedImage) {
                URL.revokeObjectURL(uploadedImage.previewUrl);
            }
            const previewUrl = URL.createObjectURL(file);
            uploadedImage = {
                name: file.name || `image.${mimeToExtension(mime)}`,
                mime,
                size: file.size,
                base64,
                previewUrl,
            };
        } catch {
            imageError = "encodeFailed";
        }
    }

    function handleFileSelect(event: Event): void {
        const input = event.currentTarget as HTMLInputElement;
        const file = input.files?.[0];
        if (file) {
            void processImageFile(file);
        }
        input.value = "";
    }

    function handleDrop(event: DragEvent): void {
        event.preventDefault();
        dragging = false;
        const file = event.dataTransfer?.files?.[0];
        if (file) {
            void processImageFile(file);
        }
    }

    function handleWindowPaste(event: ClipboardEvent): void {
        if (!converter || activeTab !== "image" || imageDirection !== "toBase64") return;
        const items = event.clipboardData?.items;
        if (!items) return;
        for (const item of items) {
            if (item.type.startsWith("image/")) {
                const file = item.getAsFile();
                if (file) {
                    event.preventDefault();
                    void processImageFile(file);
                    return;
                }
            }
        }
    }

    function clearUploadedImage(): void {
        if (uploadedImage) {
            URL.revokeObjectURL(uploadedImage.previewUrl);
            uploadedImage = null;
        }
        imageError = null;
        imageCopied = false;
        imageCopyFailed = false;
    }

    async function copyImageBase64(): Promise<void> {
        if (!imageBase64Output) return;
        imageCopyFailed = false;
        try {
            await copyToClipboard(imageBase64Output);
            imageCopied = true;
            clearTimeout(imageCopyTimer);
            imageCopyTimer = setTimeout(() => {
                imageCopied = false;
            }, 1800);
        } catch {
            imageCopyFailed = true;
        }
    }

    function downloadDecodedImage(): void {
        if (!decodedImagePreviewUrl || !decodedImageResult.mime) return;
        const ext = mimeToExtension(decodedImageResult.mime);
        const link = document.createElement("a");
        link.href = decodedImagePreviewUrl;
        link.download = `base64-image.${ext}`;
        document.body.appendChild(link);
        link.click();
        link.remove();
    }

    /** Switch between the two converter tabs using the standard navigation keys. */
    function handleTabKeydown(event: KeyboardEvent): void {
        if (event.key === "Home") {
            activeTab = "text";
        } else if (event.key === "End") {
            activeTab = "image";
        } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
            activeTab = activeTab === "text" ? "image" : "text";
        } else {
            return;
        }

        event.preventDefault();
        document.getElementById(`base64-${activeTab}-tab`)?.focus();
    }
</script>

<svelte:window onpaste={handleWindowPaste} />

<svelte:head>
    <title>{base64ConverterTool.name[$locale]} · TIO</title>
    <meta name="description" content={base64ConverterTool.description[$locale]} />
</svelte:head>

<ToolPageLayout title={base64ConverterTool.name[$locale]} description={base64ConverterTool.description[$locale]} icon={converter ? base64ConverterTool.icon : undefined}>
    {#if converter}
        <div class="mt-6 space-y-4">
            <div
                role="tablist"
                aria-label={copy.modeTabs}
                class="tio-segments"
            >
                <button
                    id="base64-text-tab"
                    type="button"
                    role="tab"
                    aria-selected={activeTab === "text"}
                    aria-controls={activeTab === "text" ? "base64-text-panel" : undefined}
                    tabindex={activeTab === "text" ? 0 : -1}
                    class="tio-segment min-h-8 px-3 text-sm font-medium sm:px-4"
                    onclick={() => (activeTab = "text")}
                    onkeydown={handleTabKeydown}
                >
                    {copy.textTab}
                </button>
                <button
                    id="base64-image-tab"
                    type="button"
                    role="tab"
                    aria-selected={activeTab === "image"}
                    aria-controls={activeTab === "image" ? "base64-image-panel" : undefined}
                    tabindex={activeTab === "image" ? 0 : -1}
                    class="tio-segment min-h-8 px-3 text-sm font-medium sm:px-4"
                    onclick={() => (activeTab = "image")}
                    onkeydown={handleTabKeydown}
                >
                    {copy.imageTab}
                </button>
            </div>

            {#if activeTab === "text"}
                <div id="base64-text-panel" role="tabpanel" aria-labelledby="base64-text-tab" class="tio-panel overflow-hidden">
                    <div class="flex flex-wrap items-center justify-between gap-3 border-b border-hairline px-4 py-3 sm:px-5">
                        <div class="flex flex-wrap items-center gap-2">
                            <div class="tio-segments rounded-lg p-0.5">
                                <button
                                    type="button"
                                    aria-pressed={textDirection === "encode"}
                                    class="tio-segment min-h-7 rounded-md px-3 text-xs font-medium"
                                    onclick={() => (textDirection = "encode")}
                                >
                                    {copy.encode}
                                </button>
                                <button
                                    type="button"
                                    aria-pressed={textDirection === "decode"}
                                    class="tio-segment min-h-7 rounded-md px-3 text-xs font-medium"
                                    onclick={() => (textDirection = "decode")}
                                >
                                    {copy.decode}
                                </button>
                            </div>

                            {#if textDirection === "encode"}
                                <label class="tio-button tio-secondary inline-flex min-h-8 items-center gap-2 px-2.5 text-xs font-medium select-none">
                                    <input
                                        type="checkbox"
                                        class="size-3.5 accent-(--tio-primary-fill)"
                                        bind:checked={urlSafe}
                                    />
                                    {copy.urlSafe}
                                </label>
                            {/if}
                        </div>

                        <div class="flex items-center gap-2">
                            <button
                                type="button"
                                class="tio-button tio-secondary inline-flex min-h-8 items-center gap-1.5 px-3 text-xs font-medium"
                                onclick={swapTextDirection}
                            >
                                <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="m7 16-4-4 4-4M3 12h18m-4-4 4 4-4 4" />
                                </svg>
                                {copy.swap}
                            </button>
                            <button
                                type="button"
                                class="tio-button tio-ghost min-h-8 px-3 text-xs font-medium"
                                disabled={textInput.length === 0}
                                onclick={() => {
                                    textInput = "";
                                    textCopied = false;
                                    textCopyFailed = false;
                                }}
                            >
                                {copy.clear}
                            </button>
                        </div>
                    </div>

                    <div class="grid divide-y divide-hairline md:grid-cols-2 md:divide-x md:divide-y-0">
                        <div class="flex min-w-0 flex-col">
                            <div class="flex min-h-12 flex-wrap items-center justify-between gap-x-2 gap-y-1 border-b border-hairline px-4 py-2 sm:px-5">
                                <label for="base64-text-input" class="text-xs font-medium text-secondary">
                                    {textDirection === "encode" ? copy.plainTextLabel : copy.base64Label}
                                </label>
                                <span class="font-mono text-xs text-muted tabular-nums">
                                    {number.format(textInput.length)} {copy.chars} · {formatBytes(textInputBytes)}
                                </span>
                            </div>
                            <textarea
                                id="base64-text-input"
                                bind:value={textInput}
                                class="tio-editor block min-h-64 w-full flex-auto resize-y px-4 py-4 font-mono text-sm leading-6 sm:px-5"
                                placeholder={textDirection === "encode" ? copy.encodePlaceholder : copy.decodePlaceholder}
                                spellcheck={false}
                                autocomplete="off"
                            ></textarea>
                        </div>

                        <div class="flex min-w-0 flex-col bg-recessed">
                            <div class="flex min-h-12 flex-wrap items-center justify-between gap-x-2 gap-y-1 border-b border-hairline px-4 py-2 sm:px-5">
                                <span class="text-xs font-medium text-secondary">
                                    {textDirection === "encode" ? copy.base64Label : copy.plainTextLabel}
                                </span>
                                <div class="flex items-center gap-2">
                                    <span class="font-mono text-xs text-muted tabular-nums">
                                        {number.format(textResult.output.length)} {copy.chars} · {formatBytes(textOutputBytes)}
                                    </span>
                                    <button
                                        type="button"
                                        class={[
                                            "tio-button tio-secondary inline-flex min-h-7 items-center gap-1 px-2.5 text-xs font-medium",
                                            textCopied && "tio-confirmed-soft"
                                        ]}
                                        disabled={!textResult.output}
                                        onclick={copyTextOutput}
                                    >
                                        {#if textCopied}
                                            <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <path d="M20 6 9 17l-5-5" />
                                            </svg>
                                            {copy.copied}
                                        {:else}
                                            {copy.copy}
                                        {/if}
                                    </button>
                                </div>
                            </div>

                            {#if textResult.error}
                                <div class="p-4 sm:p-5">
                                    <p
                                        role="status"
                                        class="flex items-center gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2.5 text-xs font-medium text-rose-700 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-300"
                                    >
                                        <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <circle cx="12" cy="12" r="10" />
                                            <path d="M12 8v4m0 4h.01" />
                                        </svg>
                                        {copy[textResult.error]}
                                    </p>
                                </div>
                            {:else}
                                <textarea
                                    readonly
                                    aria-label={copy.output}
                                    value={textResult.output}
                                    placeholder={copy.outputPlaceholder}
                                    class="tio-editor block min-h-64 w-full flex-auto resize-y px-4 py-4 font-mono text-sm leading-6 sm:px-5"
                                ></textarea>
                            {/if}

                            {#if textCopyFailed}
                                <p role="status" class="px-4 pb-3 text-xs font-medium text-rose-700 sm:px-5 dark:text-rose-300">
                                    {copy.copyFailed}
                                </p>
                            {/if}
                        </div>
                    </div>

                    <ToolPrivacyNotice message={copy.local} />
                </div>
            {:else}
                <div id="base64-image-panel" role="tabpanel" aria-labelledby="base64-image-tab" class="tio-panel overflow-hidden">
                    <div class="flex flex-wrap items-center justify-between gap-3 border-b border-hairline px-4 py-3 sm:px-5">
                        <div class="tio-segments rounded-lg p-0.5">
                            <button
                                type="button"
                                aria-pressed={imageDirection === "toBase64"}
                                class="tio-segment min-h-7 rounded-md px-3 text-xs font-medium"
                                onclick={() => (imageDirection = "toBase64")}
                            >
                                {copy.imageToBase64}
                            </button>
                            <button
                                type="button"
                                aria-pressed={imageDirection === "toImage"}
                                class="tio-segment min-h-7 rounded-md px-3 text-xs font-medium"
                                onclick={() => (imageDirection = "toImage")}
                            >
                                {copy.base64ToImage}
                            </button>
                        </div>

                        {#if imageDirection === "toBase64"}
                            <div class="flex flex-wrap items-center gap-2">
                                <label class="tio-button tio-secondary inline-flex min-h-8 items-center gap-2 px-2.5 text-xs font-medium select-none">
                                    <input
                                        type="checkbox"
                                        class="size-3.5 accent-(--tio-primary-fill)"
                                        bind:checked={includeDataUrl}
                                    />
                                    {copy.includeDataUrl}
                                </label>
                                <button
                                    type="button"
                                    class="tio-button tio-ghost min-h-8 px-3 text-xs font-medium"
                                    disabled={!uploadedImage}
                                    onclick={clearUploadedImage}
                                >
                                    {copy.clear}
                                </button>
                            </div>
                        {:else}
                            <button
                                type="button"
                                class="tio-button tio-ghost min-h-8 px-3 text-xs font-medium"
                                disabled={imageBase64Input.length === 0}
                                onclick={() => (imageBase64Input = "")}
                            >
                                {copy.clear}
                            </button>
                        {/if}
                    </div>

                    {#if imageDirection === "toBase64"}
                        <div class="space-y-4 p-4 sm:p-5">
                            <input
                                bind:this={fileInput}
                                type="file"
                                accept="image/*"
                                hidden
                                onchange={handleFileSelect}
                            />

                            <div
                                role="button"
                                tabindex="0"
                                class={[
                                    "tio-button flex flex-col items-center justify-center rounded-xl border border-dashed px-6 py-8 text-center",
                                    dragging
                                        ? "border-(--tio-focus) bg-hover"
                                        : "border-edge bg-recessed/60 hover:bg-hover"
                                ]}
                                onclick={() => fileInput?.click()}
                                onkeydown={(event) => {
                                    if (event.key === "Enter" || event.key === " ") {
                                        event.preventDefault();
                                        fileInput?.click();
                                    }
                                }}
                                ondragover={(event) => {
                                    event.preventDefault();
                                    dragging = true;
                                }}
                                ondragleave={() => (dragging = false)}
                                ondrop={handleDrop}
                            >
                                <svg class="size-7 text-secondary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <rect x="3" y="3" width="18" height="18" rx="3" />
                                    <circle cx="8.5" cy="8.5" r="1.5" />
                                    <path d="m21 15-5-5L5 21" />
                                </svg>
                                <p class="mt-3 text-sm font-medium">{copy.dropzoneTitle}</p>
                                <p class="mt-1 text-xs text-muted">{copy.dropzoneHint}</p>
                            </div>

                            {#if imageError}
                                <p
                                    role="status"
                                    class="flex items-center gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs font-medium text-rose-700 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-300"
                                >
                                    <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <circle cx="12" cy="12" r="10" />
                                        <path d="M12 8v4m0 4h.01" />
                                    </svg>
                                    {copy[imageError]}
                                </p>
                            {/if}

                            {#if uploadedImage}
                                <div class="grid gap-4 rounded-xl border border-hairline bg-recessed p-4 sm:grid-cols-[160px_minmax(0,1fr)]">
                                    <div class="tio-checkerboard flex min-h-24 items-center justify-center overflow-hidden rounded-lg border border-hairline p-2">
                                        <img
                                            src={uploadedImage.previewUrl}
                                            alt={uploadedImage.name}
                                            class="max-h-36 max-w-full object-contain"
                                        />
                                    </div>
                                    <div class="flex min-w-0 flex-col justify-between gap-3">
                                        <dl class="grid grid-cols-2 gap-x-4 gap-y-3 text-xs [&>div]:min-w-0">
                                            <div>
                                                <dt class="text-muted">{copy.fileName}</dt>
                                                <dd class="mt-0.5 truncate font-medium text-ink" title={uploadedImage.name}>{uploadedImage.name}</dd>
                                            </div>
                                            <div>
                                                <dt class="text-muted">{copy.mimeType}</dt>
                                                <dd class="mt-0.5 truncate font-mono font-medium text-ink" title={uploadedImage.mime}>{uploadedImage.mime}</dd>
                                            </div>
                                            <div>
                                                <dt class="text-muted">{copy.originalSize}</dt>
                                                <dd class="mt-0.5 font-mono font-medium text-ink tabular-nums">{formatBytes(uploadedImage.size)}</dd>
                                            </div>
                                            <div>
                                                <dt class="text-muted">{copy.base64Size}</dt>
                                                <dd class="mt-0.5 font-mono font-medium text-ink tabular-nums">{formatBytes(imageBase64Output.length)}</dd>
                                            </div>
                                        </dl>

                                        <div class="flex items-center justify-end gap-2">
                                            <button
                                                type="button"
                                                class={[
                                                    "tio-button inline-flex min-h-8 items-center gap-1.5 px-3 text-xs font-medium",
                                                    imageCopied ? "tio-confirmed" : "tio-primary"
                                                ]}
                                                onclick={copyImageBase64}
                                            >
                                                {#if imageCopied}
                                                    <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                        <path d="M20 6 9 17l-5-5" />
                                                    </svg>
                                                    {copy.copied}
                                                {:else}
                                                    {copy.copyBase64}
                                                {/if}
                                            </button>
                                        </div>
                                    </div>
                                </div>

                                <textarea
                                    readonly
                                    aria-label={copy.base64Label}
                                    value={imageBase64Output}
                                    class="tio-editor block min-h-40 w-full resize-y rounded-xl border border-hairline bg-recessed px-4 py-3 font-mono text-xs leading-5 break-all"
                                ></textarea>

                                {#if imageCopyFailed}
                                    <p role="status" class="text-xs font-medium text-rose-700 dark:text-rose-300">
                                        {copy.copyFailed}
                                    </p>
                                {/if}
                            {/if}
                        </div>
                    {:else}
                        <div class="grid divide-y divide-hairline md:grid-cols-2 md:divide-x md:divide-y-0">
                            <div class="flex min-w-0 flex-col">
                                <div class="flex min-h-12 flex-wrap items-center justify-between gap-x-2 gap-y-1 border-b border-hairline px-4 py-2 sm:px-5">
                                    <label for="base64-image-input" class="text-xs font-medium text-secondary">
                                        {copy.imageBase64InputLabel}
                                    </label>
                                    <span class="font-mono text-xs text-muted tabular-nums">
                                        {number.format(imageBase64Input.length)} {copy.chars}
                                    </span>
                                </div>
                                <textarea
                                    id="base64-image-input"
                                    bind:value={imageBase64Input}
                                    placeholder={copy.imageBase64Placeholder}
                                    spellcheck={false}
                                    autocomplete="off"
                                    class="tio-editor block min-h-64 w-full flex-auto resize-y px-4 py-4 font-mono text-xs leading-6 break-all sm:px-5"
                                ></textarea>
                            </div>

                            <div class="flex min-w-0 flex-col bg-recessed p-4 sm:p-5">
                                <div class="flex items-center justify-between gap-2">
                                    <span class="text-xs font-medium text-secondary">{copy.imagePreview}</span>
                                    <button
                                        type="button"
                                        class="tio-button tio-primary inline-flex min-h-8 items-center gap-1.5 px-3 text-xs font-medium"
                                        disabled={!decodedImagePreviewUrl || !decodedImageResult.mime}
                                        onclick={downloadDecodedImage}
                                    >
                                        <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <path d="M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
                                        </svg>
                                        {copy.downloadImage}
                                    </button>
                                </div>

                                {#if decodedImageResult.error}
                                    <p
                                        role="status"
                                        class="mt-4 flex items-center gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2.5 text-xs font-medium text-rose-700 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-300"
                                    >
                                        <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <circle cx="12" cy="12" r="10" />
                                            <path d="M12 8v4m0 4h.01" />
                                        </svg>
                                        {copy[decodedImageResult.error]}
                                    </p>
                                {:else if decodedImagePreviewUrl && decodedImageResult.bytes && decodedImageResult.mime}
                                    <div class="mt-3 flex flex-1 flex-col gap-3">
                                        <div class="tio-checkerboard flex min-h-48 flex-1 items-center justify-center overflow-hidden rounded-xl border border-hairline p-3">
                                            <img
                                                src={decodedImagePreviewUrl}
                                                alt={copy.imagePreview}
                                                class="max-h-72 max-w-full object-contain"
                                                onload={(event) => {
                                                    const img = event.currentTarget as HTMLImageElement;
                                                    decodedImageDimensions = {
                                                        width: img.naturalWidth,
                                                        height: img.naturalHeight,
                                                    };
                                                }}
                                            />
                                        </div>
                                        <dl class="grid grid-cols-3 gap-2 border-t border-hairline px-1 pt-3 text-xs [&>div]:min-w-0">
                                            <div>
                                                <dt class="text-muted">{copy.mimeType}</dt>
                                                <dd class="mt-0.5 truncate font-mono font-medium text-ink" title={decodedImageResult.mime}>{decodedImageResult.mime}</dd>
                                            </div>
                                            <div>
                                                <dt class="text-muted">{copy.dimensions}</dt>
                                                <dd class="mt-0.5 font-mono font-medium text-ink tabular-nums">
                                                    {decodedImageDimensions ? `${decodedImageDimensions.width} × ${decodedImageDimensions.height}` : "—"}
                                                </dd>
                                            </div>
                                            <div>
                                                <dt class="text-muted">{copy.decodedSize}</dt>
                                                <dd class="mt-0.5 font-mono font-medium text-ink tabular-nums">{formatBytes(decodedImageResult.bytes.byteLength)}</dd>
                                            </div>
                                        </dl>
                                    </div>
                                {:else}
                                    <div class="mt-4 flex flex-1 items-center justify-center rounded-xl border border-dashed border-edge px-4 py-12 text-center text-xs text-muted">
                                        {copy.imagePreviewEmpty}
                                    </div>
                                {/if}
                            </div>
                        </div>
                    {/if}

                    <ToolPrivacyNotice message={copy.local} />
                </div>
            {/if}
        </div>
    {:else}
        <ToolInstallCard
            icon={base64ConverterTool.icon}
            title={copy.installTitle}
            description={copy.installDescription}
            desktopOnlyMessage={copy.desktopOnly}
            installLabel={copy.install}
            installingLabel={copy.installing}
            checkingLabel={copy.checking}
            privacyMessage={copy.local}
            status={installation}
            progress={downloadProgress}
            error={installationError ? copy[installationError] : null}
            onInstall={installTool}
        />
    {/if}
</ToolPageLayout>
