# frozen_string_literal: true

# Train a segmentation model, cancelling it from another thread.
#
# Usage:
#   bundle exec ruby -Ilib examples/train.rb corpus.txt out.model
#
# The corpus is one sentence per line, with words separated by spaces:
#
#   これ は テスト です 。

require 'litsea'

corpus, model = ARGV
if corpus.nil? || model.nil?
  warn 'usage: ruby examples/train.rb <corpus> <model>'
  exit 2
end

# Training releases the GVL, so another thread keeps running and can stop it.
# Cancelling is not an error: the partial model is still written.
cancel = Litsea::CancelToken.new
watchdog = Thread.new do
  sleep 60
  cancel.cancel
end

puts "training on #{corpus} (stops after 60s) ..."
metrics = Litsea.train_segmentation(:japanese, corpus, model, epochs: 20, cancel: cancel)
watchdog.kill

puts "wrote #{model}"
puts format('  accuracy:  %.2f%%', metrics.accuracy)
puts format('  precision: %.2f%%', metrics.macro_precision)
puts format('  recall:    %.2f%%', metrics.macro_recall)
puts "  instances: #{metrics.num_instances}"
puts '  (training was cancelled; the model is partially trained)' if cancel.cancelled?
