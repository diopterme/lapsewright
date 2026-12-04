<script lang="ts">
  import type { Scale } from "./settings";
  import { t } from "./i18n";

  let { value, scale, disabled, onpick }: { value: number; scale: Scale; disabled: boolean; onpick: (value: number) => void } = $props();

  const THUMB = 16;

  /** While dragging: the value under the thumb, applied on release. */
  let dragging = $state<number | null>(null);
  const shown = $derived(dragging ?? value);
  /** C7: the right end is the best quality, whichever way the number runs. */
  const span = $derived(Math.abs(scale.best - scale.worst));
  const sign = $derived(Math.sign(scale.best - scale.worst));
  const at = (v: number) => Math.min(1, Math.max(0, ((v - scale.worst) * sign) / span));
  const fromSlider = (e: Event) => scale.worst + sign * Number((e.currentTarget as HTMLInputElement).value);
  const isWarn = $derived(scale.warnFrom !== undefined && !disabled && shown <= scale.warnFrom);
  const betterText = $derived(sign > 0 ? t("클수록 좋음", "higher is better") : t("작을수록 좋음", "lower is better"));

  function typed(e: Event & { currentTarget: HTMLInputElement }) {
    const n = Number(e.currentTarget.value);
    if (Number.isInteger(n) && n >= scale.min && n <= scale.max) onpick(n);
    else e.currentTarget.value = String(value);
  }
</script>

<div class="quality" class:disabled class:warning={isWarn} style:--thumb="{THUMB}px">
  <div class="head">
    <span>{t("화질", "Quality")}{#if scale.key !== "crf"}<small>&nbsp;· {t("하드웨어", "hardware")}</small>{/if}</span>
    <input class="num" type="number" min={scale.min} max={scale.max} value={shown} {disabled} onchange={typed} aria-label={t(`화질 숫자 (${betterText})`, `Quality number (${betterText})`)} />
  </div>
  <input
    type="range"
    min="0"
    max={span}
    value={span * at(shown)}
    style:--fill={at(shown)}
    {disabled}
    oninput={(e) => (dragging = fromSlider(e))}
    onchange={(e) => {
      dragging = null;
      onpick(fromSlider(e));
    }}
    aria-label={t("화질 (오른쪽이 좋은 화질)", "Quality (better to the right)")}
  />
  <div class="ticks">
    {#each scale.steps as step (step.value)}
      <button class:on={shown === step.value} style:--at={at(step.value)} {disabled} title={t(`화질 ${step.value}`, `Quality ${step.value}`)} onclick={() => onpick(step.value)}
        >{step.label}</button
      >
    {/each}
  </div>
  {#if disabled}<p class="why">{t("ProRes 는 프로파일로 화질이 정해짐", "ProRes quality is set by the profile")}</p>{/if}
  <!-- Level 6.2 is the user's call; this only says what it means. -->
  {#if isWarn}<p class="why warn">{t("오래된 TV · 기기에선 재생 안 될 수 있음", "May not play on older TVs and devices")}</p>{/if}
</div>

<style>
  .quality { display: grid; gap: 2px; }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .head small { color: var(--muted); font-size: 11px; }
  .head input { width: 6ch; text-align: right; }
  .disabled .head span, .disabled .ticks button { color: var(--faint); }
  input[type="range"] { -webkit-appearance: none; appearance: none; width: 100%; height: 20px; margin: 0; background: transparent; }
  input[type="range"]::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent) calc(var(--fill) * 100%), var(--line) 0);
  }
  input[type="range"]:disabled::-webkit-slider-runnable-track { background: var(--line); }
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: var(--thumb);
    height: var(--thumb);
    margin-top: calc((4px - var(--thumb)) / 2);
    border-radius: 50%;
    background: var(--raised);
    border: 1px solid var(--line);
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.25);
  }
  .warning input[type="range"]::-webkit-slider-thumb { background: var(--warn); border-color: var(--warn); }
  /* Centered under the thumb's position for that value. */
  .ticks { position: relative; height: 20px; }
  .ticks button {
    position: absolute;
    left: calc(var(--thumb) / 2 + var(--at) * (100% - var(--thumb)));
    transform: translateX(-50%);
    border: 0;
    background: none;
    padding: 0 2px;
    font-size: 11px;
    color: var(--muted);
  }
  .ticks button:hover:not(:disabled) { color: var(--text); background: none; }
  .ticks .on { color: var(--accent); font-weight: 600; }
</style>
