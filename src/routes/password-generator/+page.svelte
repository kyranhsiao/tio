<script lang="ts">
    import { invalidate } from "$app/navigation";
    import { isTauri } from "@tauri-apps/api/core";
    import { writeSecret } from "@tauri-apps/plugin-clipboard-manager";
    import { onMount } from "svelte";
    import ToolInstallCard, { type ToolInstallStatus } from "$lib/components/ToolInstallCard.svelte";
    import ToolPageLayout from "$lib/components/ToolPageLayout.svelte";
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import { passwordGeneratorTool } from "$lib/data/tools";
    import { locale, messages } from "$lib/i18n";
    import {
        loadPasswordGenerator,
        maxPasswordLength,
        minPasswordLength,
        passwordCharacterGroups,
        type PasswordCharacterGroup,
        type PasswordGenerator,
    } from "$lib/password-generator";
    import {
        installToolPackage,
        loadToolPackage,
        toolInstallationsDependency,
        type ToolInstallProgress,
    } from "$lib/tool-installer";

    const characterGroups = Object.keys(passwordCharacterGroups) as PasswordCharacterGroup[];
    const groupSizes: Record<PasswordCharacterGroup, number> = {
        uppercase: 26,
        lowercase: 26,
        digits: 10,
        symbols: 13,
    };
    const lengthPresets = [12, 16, 20, 32] as const;

    let selectedGroups = $state<PasswordCharacterGroup[]>(["uppercase", "lowercase", "digits"]);
    let length = $state<number | undefined>(20);
    let password = $state("");
    let feedback = $state<"copied" | "copyFailed" | "generationFailed" | null>(null);
    let copiedRecently = $state(false);
    let spinning = $state(false);
    let copyTimer: ReturnType<typeof setTimeout> | undefined;
    let spinTimer: ReturnType<typeof setTimeout> | undefined;

    let generator = $state<PasswordGenerator | null>(null);
    let installation = $state<ToolInstallStatus>("checking");
    let installationError = $state<"installFailed" | "loadFailed" | null>(null);
    let downloadProgress = $state<ToolInstallProgress | null>(null);

    let copy = $derived($messages.passwordGenerator);
    let selection = $derived(selectedGroups.reduce((mask, group) => mask | passwordCharacterGroups[group], 0));
    let validLength = $derived(length !== undefined && Number.isInteger(length) && length >= minPasswordLength && length <= maxPasswordLength);
    let sliderLength = $derived(validLength && length !== undefined ? length : minPasswordLength);
    let sliderProgress = $derived((sliderLength - minPasswordLength) / (maxPasswordLength - minPasswordLength) * 100);
    let canGenerate = $derived(installation === "idle" && generator !== null && selection !== 0 && validLength);

    let charsetSize = $derived(selectedGroups.reduce((sum, group) => sum + groupSizes[group], 0));
    let strength = $derived.by(() => {
        if (!validLength || length === undefined || charsetSize === 0) {
            return { level: 0, label: "", barClass: "", textClass: "" };
        }
        const entropy = length * Math.log2(charsetSize);
        if (entropy < 45) {
            return {
                level: 1,
                label: copy.strengthLevels.weak,
                barClass: "bg-rose-600 dark:bg-rose-400",
                textClass: "text-rose-700 dark:text-rose-300",
            };
        }
        if (entropy < 70) {
            return {
                level: 2,
                label: copy.strengthLevels.fair,
                barClass: "bg-muted",
                textClass: "text-muted",
            };
        }
        if (entropy < 100) {
            return {
                level: 3,
                label: copy.strengthLevels.strong,
                barClass: "bg-secondary",
                textClass: "text-secondary",
            };
        }
        return {
            level: 4,
            label: copy.strengthLevels.veryStrong,
            barClass: "bg-tio-600 dark:bg-tio-400",
            textClass: "text-accent",
        };
    });

    let notice = $derived.by((): { text: string; tone: "error" | "success" | "neutral" } => {
        if (selection === 0) return { text: copy.chooseCharacters, tone: "error" };
        if (!validLength) return { text: copy.invalidLength, tone: "error" };
        if (feedback === "copied") return { text: copy.copied, tone: "success" };
        if (feedback === "copyFailed" || feedback === "generationFailed") {
            return { text: copy[feedback], tone: "error" };
        }
        return { text: "", tone: "neutral" };
    });

    onMount(() => {
        void loadInstalledTool();
    });

    $effect(() => generate());

    /** Load the installed module from disk when the desktop route opens. */
    async function loadInstalledTool(): Promise<void> {
        if (!isTauri()) {
            installation = "browser";
            return;
        }

        try {
            const bytes = await loadToolPackage("password-generator");
            if (bytes) generator = await loadPasswordGenerator(bytes);
        } catch {
            installationError = "loadFailed";
        } finally {
            installation = "idle";
        }
    }

    /** Download and load the verified module returned by the native installer. */
    async function installTool(): Promise<void> {
        installation = "installing";
        installationError = null;
        downloadProgress = null;
        try {
            const bytes = await installToolPackage("password-generator", (progress) => {
                downloadProgress = progress;
            });
            await invalidate(toolInstallationsDependency);
            generator = await loadPasswordGenerator(bytes);
        } catch {
            installationError = "installFailed";
        } finally {
            downloadProgress = null;
            installation = "idle";
        }
    }

    /** Refresh the result whenever the valid settings change or the form is submitted. */
    function generate(event?: SubmitEvent): void {
        if (event) {
            event.preventDefault();
            spinning = true;
            clearTimeout(spinTimer);
            spinTimer = setTimeout(() => {
                spinning = false;
            }, 350);
        }
        password = "";
        feedback = null;
        copiedRecently = false;
        if (!generator || !canGenerate || length === undefined) return;

        try {
            password = generator.generate(selection, length);
        } catch {
            feedback = "generationFailed";
        }
    }

    /** Write the current result to the clipboard after an explicit copy action. */
    async function copyPassword(): Promise<void> {
        const value = password;
        try {
            await writeSecret(value);
            if (password === value) {
                feedback = "copied";
                copiedRecently = true;
                clearTimeout(copyTimer);
                copyTimer = setTimeout(() => {
                    copiedRecently = false;
                }, 1800);
            }
        } catch {
            if (password === value) feedback = "copyFailed";
        }
    }

    /** Distinguish digits and symbols in the generated password. */
    function charColorClass(char: string): string {
        if (/[0-9]/.test(char)) return "text-secondary";
        if (/[^A-Za-z0-9]/.test(char)) return "text-accent";
        return "text-ink";
    }
</script>

<svelte:head>
    <title>{passwordGeneratorTool.name[$locale]} · TIO</title>
    <meta name="description" content={passwordGeneratorTool.description[$locale]} />
</svelte:head>

<ToolPageLayout title={passwordGeneratorTool.name[$locale]} description={passwordGeneratorTool.description[$locale]} icon={generator ? passwordGeneratorTool.icon : undefined}>
    {#if generator}
        <form
            class="tio-panel mt-6 overflow-hidden"
            aria-labelledby="password-result"
            onsubmit={generate}
        >
            <div class="p-4 sm:p-6">
                <h2 id="password-result" class="sr-only">{copy.result}</h2>

                <!-- Generated password output box -->
                <div class="flex flex-wrap items-center gap-4 rounded-xl border border-hairline bg-recessed p-4">
                    <div class="flex min-w-0 basis-full flex-col items-start gap-x-3 gap-y-2 sm:flex-1 sm:basis-auto sm:flex-row sm:items-center">
                        {#if password}
                            <span class="shrink-0 rounded-md border border-edge px-2 py-1 text-xs font-medium text-muted tabular-nums">
                                {password.length} {copy.characterUnit}
                            </span>
                            <p
                                id="generated-password"
                                class="w-full min-w-0 font-mono text-base leading-7 tracking-wide break-all select-all sm:w-auto sm:flex-1 sm:text-lg"
                                dir="ltr"
                            >
                                {#each Array.from(password) as ch, idx (idx)}<span class={charColorClass(ch)}>{ch}</span>{/each}
                            </p>
                        {:else}
                            <p class="text-sm leading-5 text-muted">{copy.empty}</p>
                        {/if}
                    </div>

                    <div class="ml-auto flex shrink-0 items-center gap-2">
                        <button
                            type="submit"
                            class="tio-button tio-secondary grid size-10 place-items-center"
                            title={copy.regenerate}
                            aria-label={copy.regenerate}
                            disabled={!canGenerate}
                        >
                            <svg
                                class={["size-[18px] motion-safe:transition-transform motion-safe:duration-300", spinning && "motion-safe:-rotate-180"]}
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.75"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                aria-hidden="true"
                            >
                                <path d="M3 12a9 9 0 1 1 2.64 6.36M3 12V5m0 7h7" />
                            </svg>
                        </button>
                        <button
                            type="button"
                            class={[
                                "tio-button inline-flex min-h-10 min-w-24 items-center justify-center gap-1.5 px-4 text-sm font-medium",
                                copiedRecently ? "tio-confirmed" : "tio-primary"
                            ]}
                            disabled={!password}
                            onclick={copyPassword}
                        >
                            {#if copiedRecently}
                                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M20 6 9 17l-5-5" />
                                </svg>
                                {copy.copiedShort}
                            {:else}
                                {copy.copy}
                            {/if}
                        </button>
                    </div>
                </div>

                <!-- Strength meter -->
                {#if strength.level > 0}
                    <div class="mt-4 flex items-center gap-3">
                        <span class="text-xs font-medium text-secondary">{copy.strength}</span>
                        <div class="grid max-w-44 flex-1 grid-cols-4 gap-1" aria-hidden="true">
                            {#each [1, 2, 3, 4] as segment (segment)}
                                <div
                                    class={[
                                        "h-1.5 rounded-full transition-colors duration-200",
                                        segment <= strength.level ? strength.barClass : "bg-recessed"
                                    ]}
                                ></div>
                            {/each}
                        </div>
                        <span class={["text-xs font-medium", strength.textClass]}>{strength.label}</span>
                    </div>
                {/if}

                <!-- Controls -->
                <div class="mt-5 grid gap-5 border-t border-hairline pt-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-start">
                    <!-- Character groups -->
                    <fieldset class="min-w-0">
                        <legend class="text-xs font-semibold text-secondary">{copy.characters}</legend>
                        <div class="mt-3 flex flex-wrap gap-2">
                            {#each characterGroups as group (group)}
                                <label class="tio-chip tio-button tio-secondary inline-flex min-h-9 items-center gap-2 px-3 text-sm font-medium select-none">
                                    <input
                                        type="checkbox"
                                        name="password-characters"
                                        value={group}
                                        class="peer sr-only"
                                        bind:group={selectedGroups}
                                    />
                                    <span class="grid size-4 shrink-0 place-items-center rounded border border-muted bg-surface text-transparent peer-checked:border-(--tio-primary-fill) peer-checked:bg-(--tio-primary-fill) peer-checked:text-(--tio-primary-ink)" aria-hidden="true">
                                        <svg class="size-3" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="m3.5 8 3 3 6-6" />
                                        </svg>
                                    </span>
                                    {copy.characterGroups[group]}
                                </label>
                            {/each}
                        </div>
                    </fieldset>

                    <!-- Length slider + presets + number input -->
                    <div class="min-w-0">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <div class="flex items-center gap-2">
                                <label for="password-length" class="text-xs font-semibold text-secondary">{copy.length}</label>
                                <span id="password-length-range" class="font-mono text-xs text-muted tabular-nums">{minPasswordLength}–{maxPasswordLength}</span>
                            </div>
                            <div class="tio-segments items-center rounded-lg p-0.5">
                                {#each lengthPresets as preset (preset)}
                                    <button
                                        type="button"
                                        class="tio-segment rounded-md px-2 py-0.5 font-mono text-xs font-medium tabular-nums"
                                        aria-pressed={length === preset}
                                        onclick={() => (length = preset)}
                                    >{preset}</button>
                                {/each}
                            </div>
                        </div>

                        <div class="mt-3 flex items-center gap-3">
                            <input
                                type="range"
                                aria-label={copy.length}
                                min={minPasswordLength}
                                max={maxPasswordLength}
                                step="1"
                                class="tio-slider flex-1"
                                value={sliderLength}
                                style:--slider-progress={`${sliderProgress}%`}
                                oninput={(event) => {
                                    length = Number(event.currentTarget.value);
                                }}
                            />
                            <input
                                id="password-length"
                                class="min-h-9 w-20 shrink-0 rounded-lg border border-edge bg-surface px-2.5 text-center font-mono text-sm font-medium tabular-nums [&::-webkit-inner-spin-button]:opacity-100"
                                type="number"
                                min={minPasswordLength}
                                max={maxPasswordLength}
                                step="1"
                                required
                                aria-describedby="password-length-range"
                                bind:value={length}
                            />
                        </div>
                    </div>
                </div>

                {#if notice.text}
                    <p
                        role="status"
                        class={[
                            "mt-4 flex items-center gap-2 rounded-xl px-3 py-2 text-xs font-medium",
                            notice.tone === "success" && "tio-confirmed-soft",
                            notice.tone === "error" && "bg-rose-50 text-rose-700 dark:bg-rose-500/15 dark:text-rose-300",
                            notice.tone === "neutral" && "bg-recessed text-secondary"
                        ]}
                    >
                        {#if notice.tone === "success"}
                            <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M20 6 9 17l-5-5" />
                            </svg>
                        {:else if notice.tone === "error"}
                            <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <circle cx="12" cy="12" r="10" />
                                <path d="M12 8v4m0 4h.01" />
                            </svg>
                        {/if}
                        {notice.text}
                    </p>
                {:else}
                    <p role="status" class="sr-only"></p>
                {/if}
            </div>
            <ToolPrivacyNotice message={copy.local} />
        </form>
    {:else}
        <ToolInstallCard
            icon={passwordGeneratorTool.icon}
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
