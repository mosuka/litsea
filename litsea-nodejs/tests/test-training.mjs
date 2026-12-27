/** Training, cancellation, and event-loop behaviour. */

import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'

import { CancelToken, Segmenter, trainAdaBoost, trainPos, trainSegmentation } from '../index.js'
import { REPO_ROOT, runCli } from './helpers.mjs'

const CORPUS = join(REPO_ROOT, 'litsea-c', 'tests', 'corpora', 'corpus.txt')
const CORPUS_POS = join(REPO_ROOT, 'litsea-c', 'tests', 'corpora', 'corpus_pos.txt')
const TRAININGS = [trainSegmentation, trainPos, trainAdaBoost]

/**
 * Creates a temporary directory for a test's artifacts.
 *
 * @returns {string} The directory path.
 */
function tempDir() {
  return mkdtempSync(join(tmpdir(), 'litsea-nodejs-'))
}

/**
 * Trains a model with the CLI.
 *
 * @param {string[]} args - The options.
 * @param {string[]} corpora - The corpora.
 * @returns {string} The model.
 */
function trainedByCli(args, corpora) {
  const model = join(tempDir(), 'cli.model')
  runCli(['train', '-l', 'japanese', ...args, ...corpora, model], '')
  return readFileSync(model, 'utf8')
}

/**
 * Checks that the numbers of the metrics fit each other.
 *
 * @param {import('../index.js').MulticlassMetrics} metrics - The metrics.
 */
function assertStage(metrics) {
  const sum = (counts) => Object.values(counts).reduce((a, b) => a + b, 0)
  assert.ok(metrics.numInstances > 0)
  assert.equal(sum(metrics.goldPerClass), metrics.numInstances)
  assert.equal(sum(metrics.predictedPerClass), metrics.numInstances)
  assert.ok(Math.abs(metrics.accuracy - (100 * sum(metrics.correctPerClass)) / metrics.numInstances) < 1e-9)
  assert.ok(metrics.accuracy > 90)
}

// Each option on its own, next to the option of the CLI: one that is dropped,
// or given in the place of another, makes another model.
const OPTIONS = [
  [trainSegmentation, undefined, []],
  [trainSegmentation, { epochs: 3 }, ['--epochs', '3']],
  [trainSegmentation, { tagFree: true }, ['--tag-free']],
  [trainSegmentation, { prune: 40 }, ['--prune', '40']],
  [trainSegmentation, { format: 'tsv' }, ['--format', 'tsv']],
  [trainPos, undefined, ['--pos']],
  [trainPos, { epochs: 3 }, ['--pos', '--epochs', '3']],
  [trainPos, { featureSet: 'full' }, ['--pos', '--stage2-features', 'full']],
  [trainPos, { dominance: 0.8 }, ['--pos', '--dominance', '0.8']],
  [trainAdaBoost, undefined, ['--adaboost']],
  [trainAdaBoost, { iterations: 3 }, ['--adaboost', '--iterations', '3']],
  [trainAdaBoost, { threshold: 0.1 }, ['--adaboost', '--threshold', '0.1']],
  [trainAdaBoost, { tagFree: true }, ['--adaboost', '--tag-free']],
  [trainAdaBoost, { format: 'tsv' }, ['--adaboost', '--format', 'tsv']],
]

for (const [train, options, args] of OPTIONS) {
  test(`${train.name}(${JSON.stringify(options) ?? ''}) makes the model of litsea train ${args.join(' ')}`, async () => {
    const corpora = [train === trainPos ? CORPUS_POS : CORPUS]
    if (options?.format) {
      // One corpus with tabs, where every line of the other is then a word.
      const tabs = join(tempDir(), 'corpus.tsv')
      writeFileSync(tabs, readFileSync(CORPUS, 'utf8').replaceAll(' ', '\t'))
      corpora.push(tabs)
    }
    const model = join(tempDir(), 'node.model')
    await train('japanese', corpora, model, options)
    const trained = readFileSync(model, 'utf8')
    assert.ok(trained === trainedByCli(args, corpora), 'the model is not that of the CLI')
    if (options) {
      await train('japanese', corpora, model)
      assert.ok(readFileSync(model, 'utf8') !== trained, 'the option changes nothing')
    }
  })
}

test('a base model is the one the boosting goes on from', async () => {
  const dir = tempDir()
  const base = join(dir, 'base.model')
  const model = join(dir, 'node.model')
  await trainAdaBoost('ja', CORPUS, base, { iterations: 3 })
  await trainAdaBoost('ja', CORPUS, model, { iterations: 3, baseModel: base })

  const trained = readFileSync(model, 'utf8')
  assert.ok(trained === trainedByCli(['--adaboost', '--iterations', '3', '--load-model', base], [CORPUS]))
  assert.ok(trained.length > readFileSync(base, 'utf8').length)
  await assert.rejects(trainAdaBoost('ja', CORPUS, model, { baseModel: join(dir, 'missing.model') }), { code: 'io' })
})

test('a corpus is a path or an array of them, read in their order', async () => {
  const dir = tempDir()
  const lines = readFileSync(CORPUS, 'utf8').match(/.+\r?\n/g)
  const parts = [join(dir, '1.txt'), join(dir, '2.txt')]
  writeFileSync(parts[0], lines.slice(0, 7).join(''))
  writeFileSync(parts[1], lines.slice(7).join(''))

  /**
   * Trains on a corpus.
   *
   * @param {string | string[]} corpus - The corpus.
   * @returns {Promise<string>} The model.
   */
  async function trained(corpus) {
    const model = join(dir, 'trained.model')
    await trainSegmentation('japanese', corpus, model)
    return readFileSync(model, 'utf8')
  }

  const one = await trained(CORPUS)
  assert.ok((await trained([CORPUS])) === one)
  assert.ok((await trained(parts)) === one)
  assert.ok((await trained(parts.toReversed())) !== one)
})

test('the metrics are those of the training, and the models load', async () => {
  const model = join(tempDir(), 'japanese.model')
  const segmentation = await trainSegmentation('japanese', CORPUS, model)
  assertStage(segmentation)
  assert.deepEqual(Object.keys(segmentation.goldPerClass).toSorted(), ['B', 'O'])
  let seg = Segmenter.open('japanese', model)
  assert.equal(seg.hasPos, false)
  assert.equal(seg.segment('これはテストです。').join(''), 'これはテストです。')

  const pos = await trainPos('japanese', CORPUS_POS, model)
  assertStage(pos.stage1)
  assertStage(pos.stage2)
  assert.deepEqual(Object.keys(pos.stage1.goldPerClass).toSorted(), ['B', 'O'])
  assert.ok('NOUN' in pos.stage2.goldPerClass)
  seg = Segmenter.open('japanese', model)
  assert.equal(seg.hasPos, true)
  assert.ok(seg.segmentWithPos('これはテストです。').every((token) => typeof token.pos === 'string'))

  const boosted = await trainAdaBoost('japanese', CORPUS, model)
  const { truePositives, falsePositives, falseNegatives, trueNegatives } = boosted
  assert.ok(boosted.numInstances > 0)
  assert.equal(truePositives + falsePositives + falseNegatives + trueNegatives, boosted.numInstances)
  assert.ok(boosted.accuracy > 90)
})

for (const train of TRAININGS) {
  test(`${train.name} refuses what it cannot train on`, async () => {
    const dir = tempDir()
    const model = join(dir, 'trained.model')
    const mixed = join(dir, 'mixed.txt')
    const text = 'これ/PRON は/ADP\nテスト です/AUX\n'
    writeFileSync(mixed, text)

    // The names are read before the training starts.
    assert.throws(() => train('klingon', CORPUS_POS, model), { code: 'invalid_argument', message: /klingon/ })
    assert.throws(() => train('ja', CORPUS_POS, model, { format: 'csv' }), { code: 'invalid_argument', message: /csv/ })
    await assert.rejects(train('ja', [CORPUS_POS, join(dir, 'missing.txt')], model), { code: 'io' })
    await assert.rejects(train('ja', CORPUS_POS, join(dir, 'missing', 'trained.model')), { code: 'io' })
    await assert.rejects(train('ja', mixed, model), { code: 'parse' })
    await assert.rejects(train('ja', [], model), { code: 'invalid_argument' })
    // A file that is no model is not replaced.
    await assert.rejects(train('ja', CORPUS_POS, mixed), { code: 'invalid_argument', message: /mixed\.txt/ })
    assert.equal(readFileSync(mixed, 'utf8'), text)
    assert.equal(existsSync(model), false)
  })

  test(`${train.name} rejects when it is cancelled before it has learned anything`, async () => {
    const model = join(tempDir(), 'cancelled.model')
    const cancel = new CancelToken()
    cancel.cancel()
    await assert.rejects(train('japanese', CORPUS_POS, model, null, cancel), { code: 'runtime' })
    assert.equal(existsSync(model), false)
  })
}

test('an option out of its range is refused, by its name', async () => {
  const model = join(tempDir(), 'trained.model')
  for (const epochs of [-1, 0.5, NaN]) {
    const expected = { code: 'invalid_argument', message: /epochs/ }
    assert.throws(() => trainSegmentation('ja', CORPUS, model, { epochs }), expected)
    assert.throws(() => trainPos('ja', CORPUS_POS, model, { epochs }), expected)
  }
  assert.throws(() => trainSegmentation('ja', CORPUS, model, { prune: -1 }), { message: /prune/ })
  assert.throws(() => trainAdaBoost('ja', CORPUS, model, { iterations: -1 }), { message: /iterations/ })
  assert.throws(() => trainPos('ja', CORPUS_POS, model, { featureSet: 'turbo' }), { message: /turbo/ })
  await assert.rejects(trainPos('ja', CORPUS_POS, model, { dominance: 1.5 }), {
    code: 'invalid_argument',
    message: /dominance/,
  })
  // The corpus has no tags.
  await assert.rejects(trainPos('ja', CORPUS, model), { code: 'invalid_argument' })
  assert.equal(existsSync(model), false)
})

test('training does not block the event loop, and a cancel token stops it', async () => {
  // If the training ran on the main thread, no timer could fire while it
  // worked: `ticks` would stay at 0, and nothing would cancel it. The number
  // of epochs is bounded, to some seconds without the cancelling, so that a
  // regression fails instead of hanging.
  const model = join(tempDir(), 'cancelled.model')
  const cancel = new CancelToken()
  let ticks = 0
  const timer = setInterval(() => {
    ticks += 1
    if (ticks === 20) {
      cancel.cancel()
    }
  }, 5)

  let metrics
  try {
    metrics = await trainSegmentation('japanese', CORPUS, model, { epochs: 3000 }, cancel)
  } finally {
    clearInterval(timer)
  }

  assert.ok(ticks >= 20, `the event loop was blocked during training (ticks=${ticks})`)
  assert.equal(cancel.cancelled, true)
  // Cancelling is no error: the model is written as far as it was trained.
  assertStage(metrics)
  assert.equal(Segmenter.open('japanese', model).segment('これはテストです。').join(''), 'これはテストです。')
})
