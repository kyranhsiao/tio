<script lang="ts">
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";
  import "../app.css";
  import AppHeader from "$lib/components/AppHeader.svelte";
  import { initializeLocale, locale } from "$lib/i18n";
  import { initializeTheme } from "$lib/theme";

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  onMount(() => {
    initializeLocale();
    initializeTheme();
  });

  $effect(() => {
    document.documentElement.lang = $locale;
  });
</script>

<div class="flex min-h-screen flex-col bg-white text-gray-900 dark:bg-gray-950 dark:text-gray-100">
  <AppHeader />
  {@render children()}
</div>
