// Fails when the window measures the address of a report differently from
// the one crates/app/src/report.rs makes: these are the addresses in its test.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { gmailLength, mailtoLength } from '../src/lib/report.ts'

const rust = readFileSync(new URL('../../crates/app/src/report.rs', import.meta.url), 'utf8')
const expected = (start) => {
  const found = [...rust.matchAll(/^\s+"([^"\s]+)"$/gm)].map((m) => m[1]).filter((a) => a.startsWith(start))
  assert.equal(found.length, 1, `report.rs: one test address should start with ${start}`)
  return found[0].length
}
assert.equal(gmailLength('ana+x@example.com', 'a & b', 'é\n&to=x'), expected('https://mail.google.com/'))
assert.equal(gmailLength(null, 'a & b', 'é\n&to=x'), expected('https://accounts.google.com/'))
assert.equal(mailtoLength('XkyHold-lx 1: a', 'Não & sim\n?cc=x@y.z'), expected('mailto:'))
console.log('report: the window and the app agree on the length of its address')
