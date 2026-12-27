/**
 * Train a segmentation model without blocking the event loop.
 *
 * Usage:
 *   node examples/train.mjs corpus.txt out.model
 *
 * The corpus is one sentence per line, with words separated by spaces:
 *
 *   これ は テスト です 。
 */

import { CancelToken, trainSegmentation } from '../index.js'

const [, , corpus, model] = process.argv

if (!corpus || !model) {
  console.error('usage: node examples/train.mjs <corpus> <model>')
  process.exit(2)
}

// Training runs on a worker thread, so timers keep firing and the token can
// stop it. Cancelling is not an error: the partial model is still written.
const cancel = new CancelToken()
const deadline = setTimeout(() => cancel.cancel(), 60_000)
const progress = setInterval(() => process.stdout.write('.'), 500)

console.log(`training on ${corpus} (stops after 60s) ...`)
try {
  const metrics = await trainSegmentation('japanese', corpus, model, { epochs: 20 }, cancel)
  process.stdout.write('\n')
  console.log(`wrote ${model}`)
  console.log(`  accuracy:  ${metrics.accuracy.toFixed(2)}%`)
  console.log(`  precision: ${metrics.macroPrecision.toFixed(2)}%`)
  console.log(`  recall:    ${metrics.macroRecall.toFixed(2)}%`)
  console.log(`  instances: ${metrics.numInstances}`)
  if (cancel.cancelled) {
    console.log('  (training was cancelled; the model is partially trained)')
  }
} finally {
  clearTimeout(deadline)
  clearInterval(progress)
}
