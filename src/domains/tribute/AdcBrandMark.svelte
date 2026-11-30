<script lang="ts">
  import { ADC_TRIBUTE_META, type AdcBrandVariant } from "./tribute-assets";

  interface Props {
    variant?: AdcBrandVariant;
    height?: number;
    alt?: string;
    forceLightInk?: boolean;
    class?: string;
  }

  let {
    variant = "mark",
    height = 24,
    alt = "Avalonia Dev Community (ADC)",
    forceLightInk = false,
    class: className = "",
  }: Props = $props();

  let src = $derived(
    ADC_TRIBUTE_META.brandAssets.find((item) => item.id === variant)?.src ??
      "/adc/adc-mark.jpg",
  );
</script>

<img
  class="adc-brand-mark {forceLightInk ? 'force-light-ink' : ''} {className}"
  {src}
  {alt}
  style={`height:${height}px;`}
  draggable="false"
/>

<style>
  .adc-brand-mark {
    display: block;
    width: auto;
    max-width: 100%;
    object-fit: contain;
    user-select: none;
    pointer-events: none;
    filter: invert(1) brightness(1.05) contrast(1.45);
    mix-blend-mode: screen;
  }

  :global([data-theme="light"]) .adc-brand-mark {
    filter: brightness(1.04) contrast(1.38);
    mix-blend-mode: multiply;
  }

  .adc-brand-mark.force-light-ink {
    filter: invert(1) brightness(1.06) contrast(1.5) !important;
    mix-blend-mode: screen !important;
  }
</style>
