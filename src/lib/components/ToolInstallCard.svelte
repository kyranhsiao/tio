<script lang="ts">
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import { messages } from "$lib/i18n";
    import type { ToolInstallProgress } from "$lib/tool-installer";

    export type ToolInstallStatus = "checking" | "idle" | "installing" | "browser";

    type Props = {
        icon: string;
        title: string;
        description: string;
        desktopOnlyMessage: string;
        installLabel: string;
        installingLabel: string;
        checkingLabel: string;
        privacyMessage: string;
        status: ToolInstallStatus;
        progress?: ToolInstallProgress | null;
        error?: string | null;
        onInstall: () => void | Promise<void>;
    };

    let {
        icon,
        title,
        description,
        desktopOnlyMessage,
        installLabel,
        installingLabel,
        checkingLabel,
        privacyMessage,
        status,
        progress = null,
        error = null,
        onInstall,
    }: Props = $props();

    let downloadPercent = $derived.by(() => {
        if (!progress || progress.total === null || progress.total <= 0) {
            return null;
        }
        return Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
    });

    function formatBytes(bytes: number): string {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    }
</script>

<section
    class="tio-panel mt-6 max-w-2xl overflow-hidden"
    aria-labelledby="install-tool-title"
>
    <div class="p-5 sm:p-6">
        <div class="flex items-start gap-4">
            <div class="tio-icon-tile size-11">
                <img class="tio-tool-icon size-6" src={icon} alt="" draggable="false" />
            </div>
            <div class="min-w-0 flex-1">
                <h2 id="install-tool-title" class="text-base font-semibold">{title}</h2>
                <p class="mt-1 text-sm leading-6 text-secondary">
                    {status === "browser" ? desktopOnlyMessage : description}
                </p>

                {#if status === "checking"}
                    <p role="status" class="mt-4 inline-flex items-center gap-2 text-sm text-muted">
                        <svg class="size-4 motion-safe:animate-spin" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="3" />
                            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 0 1 8-8v3a5 5 0 0 0-5 5H4Z" />
                        </svg>
                        {checkingLabel}
                    </p>
                {:else if status === "idle" || status === "installing"}
                    <button
                        type="button"
                        class="tio-button tio-primary mt-4 inline-flex min-h-10 items-center gap-2 px-4 text-sm font-medium"
                        disabled={status === "installing"}
                        onclick={onInstall}
                    >
                        {#if status === "installing"}
                            <svg class="size-4 motion-safe:animate-spin" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="3" />
                                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 0 1 8-8v3a5 5 0 0 0-5 5H4Z" />
                            </svg>
                            {installingLabel}
                        {:else}
                            {installLabel}
                        {/if}
                    </button>

                    {#if status === "installing" && progress}
                        <div role="status" class="mt-3 max-w-xs space-y-1.5">
                            {#if downloadPercent !== null}
                                <div class="flex items-center justify-between text-xs text-secondary tabular-nums">
                                    <span>{$messages.downloadingProgress}</span>
                                    <span>{downloadPercent}%</span>
                                </div>
                                <div
                                    role="progressbar"
                                    aria-label={$messages.downloadingProgress}
                                    aria-valuenow={downloadPercent}
                                    aria-valuemin={0}
                                    aria-valuemax={100}
                                    class="h-1.5 w-full overflow-hidden rounded-full bg-recessed"
                                >
                                    <div
                                        class="h-full origin-left rounded-full bg-(--tio-primary-fill) motion-safe:transition-transform motion-safe:duration-150 dark:bg-(--tio-focus)"
                                        style:transform={`scaleX(${downloadPercent / 100})`}
                                    ></div>
                                </div>
                            {:else}
                                <p class="text-xs text-secondary tabular-nums">
                                    {$messages.downloadingBytes} {formatBytes(progress.downloaded)}
                                </p>
                            {/if}
                        </div>
                    {/if}
                {/if}

                {#if error}
                    <p
                        role="status"
                        class="mt-3 flex items-center gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs font-medium text-rose-700 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-300"
                    >
                        <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="12" cy="12" r="10" />
                            <path d="M12 8v4m0 4h.01" />
                        </svg>
                        {error}
                    </p>
                {/if}
            </div>
        </div>
    </div>
    <ToolPrivacyNotice message={privacyMessage} />
</section>
