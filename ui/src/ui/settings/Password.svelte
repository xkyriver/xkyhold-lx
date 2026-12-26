<script lang="ts">
  import { api } from '../../lib/api'
  import { t } from '../../lib/i18n.svelte'
  import { MIN_PASSWORD, app, explain, refresh } from '../../state/app.svelte'
  import Row from '../Row.svelte'

  const status = $derived(app.status!)
  let changing = $state(false)
  let useRecoveryKey = $state(false)
  let current = $state('')
  let next = $state('')
  let next2 = $state('')
  let busy = $state(false)
  let message = $state<{ ok: boolean; text: string } | null>(null)

  function stop() {
    changing = false
    current = next = next2 = ''
  }

  async function savePassword() {
    busy = true
    message = null
    try {
      await api.changePassword(useRecoveryKey ? { recovery_key: current } : { password: current }, next)
      message = { ok: true, text: t('Your password was changed.') }
      stop()
    } catch (err) {
      message = { ok: false, text: explain(err) }
    } finally {
      busy = false
    }
  }

  async function remember(on: boolean) {
    message = null
    try {
      await api.setRemember(on)
    } catch (err) {
      message = { ok: false, text: explain(err) }
    }
    await refresh()
  }
</script>

{#if message}
  <div class="banner {message.ok ? 'ok' : 'warn'}" role="status"><span>{message.text}</span></div>
{/if}

{#if status.keyring && status.open}
  <div class="group">
    <Row label={t('Open this backup on this computer without the password')} value={t('Automatic backups need this.')} control="remember">
      <input id="remember" type="checkbox" checked={status.remembered} onchange={(e) => remember(e.currentTarget.checked)} />
    </Row>
  </div>
{/if}

{#if !changing}
  <div><button class="btn" onclick={() => ((changing = true), (message = null))} disabled={!status.open}>{t('Change password…')}</button></div>
{:else}
  <section class="card stack">
    <div>
      <label for="cur">{useRecoveryKey ? t('Recovery key') : t('Current password')}</label>
      <input id="cur" type={useRecoveryKey ? 'text' : 'password'} bind:value={current} autocomplete="off" spellcheck="false" />
      <button class="link small" onclick={() => ((useRecoveryKey = !useRecoveryKey), (current = ''))}>
        {useRecoveryKey ? t('Use my password instead') : t('I forgot my password')}
      </button>
    </div>
    <div>
      <label for="new">{t('New password')}</label>
      <input id="new" type="password" bind:value={next} autocomplete="new-password" />
    </div>
    <div>
      <label for="new2">{t('Confirm password')}</label>
      <input id="new2" type="password" bind:value={next2} autocomplete="new-password" />
    </div>
    {#if next && next.length < MIN_PASSWORD}
      <p class="small muted">{t('Use at least {n} characters.', { n: MIN_PASSWORD })}</p>
    {:else if next2 && next !== next2}
      <p class="small muted">{t('The two passwords are different.')}</p>
    {/if}
    <div class="row end">
      <button class="btn" onclick={stop} disabled={busy}>{t('Cancel')}</button>
      <button class="btn primary" onclick={savePassword} disabled={busy || !current || next.length < MIN_PASSWORD || next !== next2}>
        {t('Change password')}
      </button>
    </div>
  </section>
{/if}
