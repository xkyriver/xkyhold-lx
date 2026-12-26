<script lang="ts">
  // A line of a `.group` that opens in place, with its explanation.
  import type { Snippet } from 'svelte'
  import Icon from './Icon.svelte'

  let {
    icon,
    label,
    value = '',
    warn = false,
    children,
  }: { icon: Parameters<typeof Icon>[1]['name']; label: string; value?: string; warn?: boolean; children: Snippet } = $props()
</script>

<details>
  <summary class="line">
    <span class="icon" class:warn><Icon name={icon} /></span>
    <span class="text">
      {label}
      {#if value}<span class="value small muted">{value}</span>{/if}
    </span>
    <span class="arrow"><Icon name="next" size={18} /></span>
  </summary>
  <div class="inside stack">{@render children()}</div>
</details>

<style>
  details:not(:first-child) {
    border-top: 1px solid var(--border);
  }

  summary {
    list-style: none;
    cursor: pointer;
  }

  summary:hover {
    background: var(--surface-2);
  }

  .icon {
    display: flex;
    color: var(--accent);
  }

  .icon.warn {
    color: var(--warn);
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  .value {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .arrow {
    display: flex;
    transition: transform 0.12s;
  }

  details[open] .arrow {
    transform: rotate(90deg);
  }

  .inside {
    padding: 4px 16px 16px 50px;
  }
</style>
