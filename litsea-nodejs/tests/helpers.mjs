/** Shared helpers for the Node.js binding tests. */

import { execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

export const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
export const MODELS_DIR = join(REPO_ROOT, 'models')

/**
 * Returns the path to a bundled model.
 *
 * @param {string} name - The model file name.
 * @returns {string} The absolute path.
 */
export function modelPath(name) {
  return join(MODELS_DIR, name)
}

/**
 * Returns a case for each bundled model of a kind.
 *
 * They come from the fixtures of the WebAssembly binding, which have every
 * bundled model, in the order of the languages: a test of the `litsea` crate
 * fails otherwise.
 *
 * @param {'seg' | 'pos'} mode - The segmentation models, or the models that
 *   tag.
 * @returns {[string, string, string][]} The language, the file name of the
 *   model and a sentence.
 */
export function bundledCases(mode) {
  const fixtures = readFileSync(join(REPO_ROOT, 'litsea-wasm', 'tests', 'fixtures.tsv'), 'utf8')
  // The columns: language, model, mode, user words, sentence, output.
  return fixtures
    .split(/\r?\n/)
    .map((line) => line.split('\t'))
    .filter((row) => row[2] === mode && row[3] === '-')
    .map((row) => [row[0], row[1], row[4]])
}

/** Whether this process has already built the CLI. */
let cliBuilt = false

/**
 * Builds the `litsea` CLI once per process and returns the path to the
 * binary.
 *
 * The parity tests compare against the CLI rather than hardcoded output, so
 * the reference implementation decides what is correct. The build always
 * runs, even when a binary exists: one left in `target/` (a CI cache
 * restored by its `Cargo.lock` key, or an older checkout) can predate the
 * source under test, and Cargo makes the build a no-op when it is current.
 *
 * @returns {string} The absolute path to the CLI binary.
 */
export function litseaCli() {
  const binary = join(REPO_ROOT, 'target', 'debug', 'litsea')
  if (!cliBuilt) {
    execFileSync('cargo', ['build', '--quiet', '-p', 'litsea-cli'], { cwd: REPO_ROOT })
    if (!existsSync(binary)) {
      throw new Error(`cargo build did not produce ${binary}`)
    }
    cliBuilt = true
  }
  return binary
}

/**
 * Runs the CLI over `input` and returns its output lines.
 *
 * @param {string[]} args - Arguments after the binary name.
 * @param {string} input - Text to feed on standard input.
 * @returns {string[]} The output lines.
 */
export function runCli(args, input) {
  const stdout = execFileSync(litseaCli(), args, { input, encoding: 'utf8' })
  return stdout.split('\n').filter((line) => line.length > 0)
}

/** The temporary directories, deleted when the process of the test file ends. */
const tempDirs = []
process.on('exit', () => {
  for (const dir of tempDirs) {
    rmSync(dir, { recursive: true })
  }
})

/**
 * Creates a temporary directory for a test's artifacts, which is deleted when
 * the process of the test file ends.
 *
 * @returns {string} The directory path.
 */
export function tempDir() {
  const dir = mkdtempSync(join(tmpdir(), 'litsea-nodejs-'))
  tempDirs.push(dir)
  return dir
}
