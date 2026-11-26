<script lang="ts">
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";
  import "../app.css";
  import AppHeader from "$lib/components/AppHeader.svelte";
  import { initializeLocale, locale } from "$lib/i18n";

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  onMount(initializeLocale);

  $effect(() => {
    document.documentElement.lang = $locale;
  });
</script>

<div class="flex min-h-screen flex-col">
  <AppHeader />
  {@render children()}
</div>
