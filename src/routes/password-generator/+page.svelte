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
                barClass: "bg-rose-500",
                textClass: "text-rose-600 dark:text-rose-400",
            };
        }
        if (entropy < 70) {
            return {
                level: 2,
                label: copy.strengthLevels.fair,
                barClass: "bg-amber-500",
                textClass: "text-amber-600 dark:text-amber-400",
            };
        }
        if (entropy < 100) {
            return {
                level: 3,
                label: copy.strengthLevels.strong,
                barClass: "bg-emerald-500",
                textClass: "text-emerald-600 dark:text-emerald-400",
            };
        }
        return {
            level: 4,
            label: copy.strengthLevels.veryStrong,
            barClass: "bg-tio-600 dark:bg-tio-400",
            textClass: "text-tio-700 dark:text-tio-400",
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

    function charColorClass(char: string): string {
        if (/[0-9]/.test(char)) return "text-tio-600 dark:text-tio-400";
        if (/[^A-Za-z0-9]/.test(char)) return "text-amber-600 dark:text-amber-400";
        return "text-gray-900 dark:text-gray-100";
    }
</script>

<svelte:head>
    <title>{passwordGeneratorTool.name[$locale]} · TIO</title>
    <meta name="description" content={passwordGeneratorTool.description[$locale]} />
</svelte:head>

<ToolPageLayout title={passwordGeneratorTool.name[$locale]} description={passwordGeneratorTool.description[$locale]}>
    {#if generator}
        <form
            class="mt-6 overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-xs dark:border-gray-800 dark:bg-gray-900"
            aria-labelledby="password-result"
            onsubmit={generate}
        >
            <div class="p-4 sm:p-6">
                <h2 id="password-result" class="sr-only">{copy.result}</h2>

                <!-- Generated password output box -->
                <div class="flex flex-wrap items-center gap-4 rounded-xl border border-gray-200 bg-gray-50/90 px-3.5 py-4 sm:px-4 dark:border-gray-800 dark:bg-gray-950/70">
                    <div class="flex min-w-0 basis-full flex-col items-start gap-x-3 gap-y-2 sm:flex-1 sm:basis-auto sm:flex-row sm:items-center">
                        {#if password}
                            <span class="shrink-0 rounded-md bg-tio-50 px-2 py-1 text-xs font-medium text-tio-700 tabular-nums dark:bg-tio-500/15 dark:text-tio-400">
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
                            <p class="text-sm leading-5 text-gray-500 dark:text-gray-400">{copy.empty}</p>
                        {/if}
                    </div>

                    <div class="ml-auto flex shrink-0 items-center gap-2">
                        <button
                            type="submit"
                            class="grid size-10 place-items-center rounded-lg border border-gray-200 bg-white text-tio-700 transition-colors enabled:cursor-pointer enabled:hover:bg-tio-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:cursor-not-allowed disabled:opacity-45 dark:border-gray-700 dark:bg-gray-800 dark:text-tio-400 dark:enabled:hover:bg-gray-700"
                            title={copy.regenerate}
                            aria-label={copy.regenerate}
                            disabled={!canGenerate}
                        >
                            <svg
                                class={["size-[18px] transition-transform duration-300", spinning && "-rotate-180"]}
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
                                "inline-flex min-h-10 min-w-24 items-center justify-center gap-1.5 rounded-lg px-4 text-sm font-medium text-white transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:cursor-not-allowed disabled:opacity-50",
                                copiedRecently
                                    ? "bg-emerald-600 enabled:cursor-pointer enabled:hover:bg-emerald-700"
                                    : "bg-tio-600 enabled:cursor-pointer enabled:hover:bg-tio-700"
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
                    <div class="mt-3.5 flex items-center gap-3">
                        <span class="text-xs font-medium text-gray-500 dark:text-gray-400">{copy.strength}</span>
                        <div class="grid flex-1 max-w-44 grid-cols-4 gap-1.5" aria-hidden="true">
                            {#each [1, 2, 3, 4] as segment (segment)}
                                <div
                                    class={[
                                        "h-1.5 rounded-full transition-colors duration-200",
                                        segment <= strength.level ? strength.barClass : "bg-gray-200 dark:bg-gray-800"
                                    ]}
                                ></div>
                            {/each}
                        </div>
                        <span class={["text-xs font-medium", strength.textClass]}>{strength.label}</span>
                    </div>
                {/if}

                <!-- Controls -->
                <div class="mt-5 grid gap-5 border-t border-gray-100 pt-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-start dark:border-gray-800">
                    <!-- Character groups -->
                    <fieldset class="min-w-0">
                        <legend class="text-xs font-medium text-gray-500 dark:text-gray-400">{copy.characters}</legend>
                        <div class="mt-2.5 flex flex-wrap gap-2">
                            {#each characterGroups as group (group)}
                                {@const checked = selectedGroups.includes(group)}
                                <label
                                    class={[
                                        "inline-flex min-h-9 cursor-pointer items-center gap-2 rounded-xl border px-3 py-1.5 text-sm font-medium transition-colors select-none",
                                        checked
                                            ? "border-tio-500/50 bg-tio-50/80 text-tio-700 dark:border-tio-400/50 dark:bg-tio-500/15 dark:text-tio-400"
                                            : "border-gray-200 bg-white text-gray-600 hover:border-gray-300 hover:bg-gray-50 dark:border-gray-700 dark:bg-gray-800/60 dark:text-gray-400 dark:hover:border-gray-600"
                                    ]}
                                >
                                    <input
                                        type="checkbox"
                                        name="password-characters"
                                        value={group}
                                        class="size-4 shrink-0 accent-tio-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600"
                                        bind:group={selectedGroups}
                                    />
                                    {copy.characterGroups[group]}
                                </label>
                            {/each}
                        </div>
                    </fieldset>

                    <!-- Length slider + presets + number input -->
                    <div class="min-w-0">
                        <div class="flex items-center justify-between gap-2">
                            <div class="flex items-center gap-2">
                                <label for="password-length" class="text-xs font-medium text-gray-500 dark:text-gray-400">{copy.length}</label>
                                <span id="password-length-range" class="font-mono text-xs text-gray-400 tabular-nums dark:text-gray-500">{minPasswordLength}–{maxPasswordLength}</span>
                            </div>
                            <div class="flex items-center gap-1">
                                {#each lengthPresets as preset (preset)}
                                    <button
                                        type="button"
                                        class={[
                                            "cursor-pointer rounded-md px-2 py-0.5 font-mono text-xs font-medium tabular-nums transition-colors focus-visible:outline-2 focus-visible:outline-tio-600",
                                            length === preset
                                                ? "bg-tio-600 text-white"
                                                : "bg-gray-100 text-gray-600 hover:bg-gray-200 dark:bg-gray-800 dark:text-gray-300 dark:hover:bg-gray-700"
                                        ]}
                                        onclick={() => (length = preset)}
                                    >{preset}</button>
                                {/each}
                            </div>
                        </div>

                        <div class="mt-2.5 flex items-center gap-3">
                            <input
                                type="range"
                                aria-label={copy.length}
                                min={minPasswordLength}
                                max={maxPasswordLength}
                                step="1"
                                class="tio-slider flex-1"
                                value={validLength && length !== undefined ? length : minPasswordLength}
                                oninput={(event) => {
                                    length = Number(event.currentTarget.value);
                                }}
                            />
                            <input
                                id="password-length"
                                class="min-h-9 w-20 shrink-0 rounded-lg border border-gray-200 bg-white px-2.5 text-center font-mono text-sm font-medium text-gray-900 tabular-nums focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-100 [&::-webkit-inner-spin-button]:opacity-100"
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
                            notice.tone === "success" && "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300",
                            notice.tone === "error" && "bg-rose-50 text-rose-700 dark:bg-rose-500/15 dark:text-rose-300",
                            notice.tone === "neutral" && "bg-gray-50 text-gray-600 dark:bg-gray-800 dark:text-gray-300"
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
