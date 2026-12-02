<script lang="ts">
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";
  import { page } from "$app/state";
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

<div class="flex min-h-screen flex-col text-ink" class:tio-launcher={page.route.id === "/"}>
  <AppHeader />
  {@render children()}
</div>
