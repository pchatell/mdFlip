<!-- A Lucide icon (ISC, see LICENSE in this folder), inline SVG drawn with
     the current text colour. Decorative: the control carries the label. -->
<script lang="ts">
  let {
    name,
    size = 16,
  }: { name: "ellipsis" | "chevron-right" | "chevron-down" | "check" | "x"; size?: number } =
    $props();
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.75"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  {#if name === "ellipsis"}
    <circle cx="12" cy="12" r="1" />
    <circle cx="19" cy="12" r="1" />
    <circle cx="5" cy="12" r="1" />
  {:else if name === "chevron-right"}
    <path d="m9 18 6-6-6-6" />
  {:else if name === "x"}
    <path d="M18 6 6 18" />
    <path d="m6 6 12 12" />
  {:else if name === "check"}
    <path d="M20 6 9 17l-5-5" />
  {:else}
    <path d="m6 9 6 6 6-6" />
  {/if}
</svg>
