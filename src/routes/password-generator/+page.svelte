<script lang="ts">
    import { invalidate } from "$app/navigation";
    import { resolve } from "$app/paths";
    import { invoke, isTauri } from "@tauri-apps/api/core";
    import { writeSecret } from "@tauri-apps/plugin-clipboard-manager";
    import { onMount } from "svelte";
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import { passwordGeneratorTool } from "$lib/data/tools";
    import { locale, messages } from "$lib/i18n";
    import {
        loadPasswordGenerator,
        maxPasswordLength,
        minPasswordLength,
        passwordCharacterGroups,
        passwordGeneratorInstallation,
        type PasswordCharacterGroup,
        type PasswordGenerator,
    } from "$lib/password-generator";

    const characterGroups = Object.keys(passwordCharacterGroups) as PasswordCharacterGroup[];
    let selectedGroups = $state<PasswordCharacterGroup[]>(["uppercase", "lowercase", "digits"]);
    let length = $state<number | undefined>(20);
    let password = $state("");
    let feedback = $state<"copied" | "copyFailed" | "generationFailed" | null>(null);
    let generator = $state<PasswordGenerator | null>(null);
    let installation = $state<"checking" | "idle" | "installing" | "browser">("checking");
    let installationError = $state<"installFailed" | "loadFailed" | "githubCliMissing" | "githubDownloadFailed" | null>(null);
    let copy = $derived($messages.passwordGenerator);
    let selection = $derived(selectedGroups.reduce((mask, group) => mask | passwordCharacterGroups[group], 0));
    let validLength = $derived(length !== undefined && Number.isInteger(length) && length >= minPasswordLength && length <= maxPasswordLength);
    let canGenerate = $derived(installation === "idle" && generator !== null && selection !== 0 && validLength);
    let notice = $derived.by(() => {
        if (selection === 0) return copy.chooseCharacters;
        if (!validLength) return copy.invalidLength;
        return feedback ? copy[feedback] : "";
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
            const bytes = await invoke<number[] | null>("load_password_generator");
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
        try {
            const bytes = await invoke<number[]>("install_password_generator");
            await invalidate(passwordGeneratorInstallation);
            generator = await loadPasswordGenerator(bytes);
        } catch (error) {
            installationError = error === "githubCliMissing" || error === "githubDownloadFailed" ? error : "installFailed";
        } finally {
            installation = "idle";
        }
    }

    /** Refresh the result whenever the valid settings change or the form is submitted. */
    function generate(event?: SubmitEvent): void {
        event?.preventDefault();
        password = "";
        feedback = null;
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
            if (password === value) feedback = "copied";
        } catch {
            if (password === value) feedback = "copyFailed";
        }
    }
</script>

<svelte:head>
    <title>{passwordGeneratorTool.name[$locale]} · TIO</title>
    <meta name="description" content={passwordGeneratorTool.description[$locale]} />
</svelte:head>

<main class="flex-1 bg-[#f6f7fa] px-4 py-6 text-gray-900 sm:px-8">
    <div class="mx-auto max-w-6xl">
        <a
            href={resolve("/")}
            class="inline-flex min-h-8 items-center gap-2 rounded-sm text-sm text-gray-600 transition-colors hover:text-tio-700 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-tio-600"
        >
            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 19-7-7 7-7m-7 7h14" />
            </svg>
            {$messages.backToToolbox}
        </a>

        <h1 class="mt-3 text-[32px] leading-10 font-medium sm:text-[36px]">{passwordGeneratorTool.name[$locale]}</h1>
        <p class="mt-2 text-sm leading-5 text-gray-600">{passwordGeneratorTool.description[$locale]}</p>

        {#if generator}
            <form class="mt-6 overflow-hidden rounded-2xl border border-gray-200 bg-white" aria-labelledby="password-result" onsubmit={generate}>
                <div class="p-4 sm:p-5">
                    <h2 id="password-result" class="sr-only">{copy.result}</h2>
                    <div class="flex flex-wrap items-center gap-4 rounded-xl border border-gray-200 bg-gray-50 px-3 py-4 sm:px-4">
                        <div class="flex min-w-0 basis-full flex-col items-start gap-x-3 gap-y-2 sm:flex-1 sm:basis-auto sm:flex-row sm:items-center">
                            {#if password}
                                <span class="shrink-0 rounded-md bg-tio-50 px-2 py-1 text-xs font-medium text-tio-700 tabular-nums">{password.length} {copy.characterUnit}</span>
                                <p id="generated-password" class="w-full min-w-0 font-mono text-base leading-6 break-all text-gray-900 select-all sm:w-auto sm:flex-1 sm:text-lg" dir="ltr">{password}</p>
                            {:else}
                                <p class="text-sm leading-5 text-gray-600">{copy.empty}</p>
                            {/if}
                        </div>
                        <div class="ml-auto flex shrink-0 items-center gap-2">
                            <button
                                type="submit"
                                class="grid size-10 place-items-center rounded-lg border border-gray-200 bg-white text-tio-700 transition-colors enabled:cursor-pointer enabled:hover:bg-tio-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:text-gray-500"
                                title={copy.regenerate}
                                aria-label={copy.regenerate}
                                disabled={!canGenerate}
                            >
                                <svg class="size-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M3 12a9 9 0 1 1 2.64 6.36M3 12V5m0 7h7" />
                                </svg>
                            </button>
                            <button
                                type="button"
                                class="min-h-10 min-w-20 rounded-lg bg-tio-600 px-4 text-sm font-medium text-white transition-colors enabled:cursor-pointer enabled:hover:bg-tio-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:opacity-60"
                                disabled={!password}
                                onclick={copyPassword}
                            >{copy.copy}</button>
                        </div>
                    </div>

                    <div class="mt-4 flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
                        <fieldset class="min-w-0">
                            <legend class="sr-only">{copy.characters}</legend>
                            <div class="flex flex-wrap gap-x-4 gap-y-1">
                                {#each characterGroups as group (group)}
                                    <label class="flex min-h-8 cursor-pointer items-center gap-2 text-sm leading-5 text-gray-700">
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
                        <div class="ml-auto flex flex-wrap items-center gap-2">
                            <label for="password-length" class="text-sm leading-5 text-gray-700">{copy.length}</label>
                            <span id="password-length-range" class="font-mono text-xs text-gray-600 tabular-nums">{minPasswordLength}–{maxPasswordLength}</span>
                            <input
                                id="password-length"
                                class="min-h-10 w-20 rounded-lg border border-gray-200 px-3 font-mono text-sm tabular-nums focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 [&::-webkit-inner-spin-button]:opacity-100"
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

                    <p role="status" class="text-sm leading-5 text-gray-600" class:mt-3={notice.length > 0}>{notice}</p>
                </div>
                <ToolPrivacyNotice message={copy.local} />
            </form>
        {:else}
            <section class="mt-6 max-w-xl overflow-hidden rounded-2xl border border-gray-200 bg-white" aria-labelledby="install-tool-title">
                <div class="p-4 sm:p-5">
                    <h2 id="install-tool-title" class="text-base font-medium">{copy.installTitle}</h2>
                    <p class="mt-2 text-sm leading-5 text-gray-600">
                        {installation === "browser" ? copy.desktopOnly : copy.installDescription}
                    </p>
                    {#if installation === "idle" || installation === "installing"}
                        <button
                            type="button"
                            class="mt-4 min-h-10 rounded-lg bg-tio-600 px-4 text-sm font-medium text-white transition-colors enabled:cursor-pointer enabled:hover:bg-tio-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:opacity-60"
                            disabled={installation === "installing"}
                            onclick={installTool}
                        >{installation === "installing" ? copy.installing : copy.install}</button>
                    {/if}
                    <p role="status" class="mt-2 text-sm leading-5 text-gray-600 empty:mt-0">
                        {installationError ? copy[installationError] : installation === "checking" ? copy.checking : ""}
                    </p>
                </div>
                <ToolPrivacyNotice message={copy.local} />
            </section>
        {/if}
    </div>
</main>
