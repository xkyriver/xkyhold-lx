// Fails when the news, the changelog and the version do not agree, or when
// the notice after an update would show to the wrong people.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { higher, markNewsSeen, NEWS, unseenNews } from '../src/lib/news.ts'

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8')
const { version } = JSON.parse(read('../package.json'))
const headings = [...read('../../CHANGELOG.md').matchAll(/^## (.+)$/gm)].map((m) => m[1])

// The changelog: this version on top, under what is not released yet.
if (headings[0] === 'Unreleased') headings.shift()
const versions = headings.map((h) => {
  const found = /^(\d+\.\d+\.\d+) \(\d{4}-\d\d-\d\d\)$/.exec(h)
  assert(found, `CHANGELOG.md: "## ${h}" is not "## 1.2.3 (2026-12-31)"`)
  return found[1]
})
assert.equal(versions[0], version, 'CHANGELOG.md does not start with the version in package.json')
versions.slice(1).forEach((v, i) => assert(higher(versions[i], v), `CHANGELOG.md: ${v} is out of order`))

// The news: in order, with the dates of the changelog, and never missing
// from a version that brings something new.
NEWS.forEach((n, i) => {
  const [day, month, year] = n.date.split('/')
  assert(headings.includes(`${n.version} (${year}-${month}-${day})`), `news.ts: ${n.version} and its date are not in CHANGELOG.md`)
  assert(n.items.length > 0 && n.items.every((item) => item.en && item['pt-PT']), `news.ts: ${n.version} is not in both languages`)
  if (i) assert(higher(NEWS[i - 1].version, n.version), `news.ts: ${n.version} is out of order`)
})
if (version.endsWith('.0')) assert.equal(NEWS[0].version, version, 'news.ts has nothing about this version')

// The notice.
const news = ['1.10.0', '1.9.0', '1.8.0', '1.7.0'].map((v) => ({ version: v, date: '01/01/2027', items: [] }))
const store = (kept = new Map()) => ({ getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => void kept.set(k, v) })
const unseen = (running, configured, kept) => unseenNews(running, configured, news, kept).map((n) => n.version)
const fresh = store()
assert.deepEqual(unseen('1.10.0', false, fresh), [], 'someone new is told')
assert.deepEqual(unseen('1.10.0', true, fresh), [], 'someone new is told once the backup is set up')
const used = store()
assert.deepEqual(unseen('1.10.0', true, used), ['1.10.0'], 'someone with nothing kept is not told of this version only')
assert.deepEqual(unseen('1.10.0', true, used), ['1.10.0'], 'the notice went away before it was opened or closed')
markNewsSeen('1.10.0', used)
assert.deepEqual(unseen('1.10.1', true, used), [], 'told again, or told of a fix')
const skipped = store()
markNewsSeen('1.8.2', skipped)
assert.deepEqual(unseen('1.10.0', true, skipped), ['1.10.0', '1.9.0'], 'someone who skipped versions is not told of just those')
assert.deepEqual(unseen('1.9.1', true, store()), [], 'someone with nothing kept is told of a fix')

console.log(`news: ${NEWS.length} versions, in both languages and in the changelog`)
