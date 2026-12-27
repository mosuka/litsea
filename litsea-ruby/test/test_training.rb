# frozen_string_literal: true

require_relative 'test_helper'

# Training, cancellation, and GVL behaviour.
class TestTraining < LitseaTest
  CORPUS = File.join(REPO_ROOT, 'litsea-c', 'tests', 'corpora', 'corpus.txt')
  CORPUS_POS = File.join(REPO_ROOT, 'litsea-c', 'tests', 'corpora', 'corpus_pos.txt')
  TRAININGS = %i[train_segmentation train_pos train_adaboost].freeze

  # Each option on its own, next to the option of the CLI: one that is
  # dropped, or given in the place of another, makes another model.
  OPTIONS = [
    [:train_segmentation, {}, []],
    [:train_segmentation, { epochs: 3 }, ['--epochs', '3']],
    [:train_segmentation, { tag_free: true }, ['--tag-free']],
    [:train_segmentation, { prune: 40 }, ['--prune', '40']],
    [:train_segmentation, { format: 'tsv' }, ['--format', 'tsv']],
    [:train_pos, {}, ['--pos']],
    [:train_pos, { epochs: 3 }, ['--pos', '--epochs', '3']],
    [:train_pos, { feature_set: :full }, ['--pos', '--stage2-features', 'full']],
    [:train_pos, { dominance: 0.8 }, ['--pos', '--dominance', '0.8']],
    [:train_adaboost, {}, ['--adaboost']],
    [:train_adaboost, { iterations: 3 }, ['--adaboost', '--iterations', '3']],
    [:train_adaboost, { threshold: 0.1 }, ['--adaboost', '--threshold', '0.1']],
    [:train_adaboost, { tag_free: true }, ['--adaboost', '--tag-free']],
    [:train_adaboost, { format: :tsv }, ['--adaboost', '--format', 'tsv']]
  ].freeze

  # Trains a model with the CLI and returns it.
  def trained_by_cli(args, corpora, dir)
    model = File.join(dir, 'cli.model')
    run_cli(['train', '-l', 'japanese', *args, *corpora, model], '')
    File.read(model)
  end

  # Checks that the numbers of the metrics fit each other.
  def assert_stage(metrics)
    assert_operator metrics.num_instances, :>, 0
    assert_equal metrics.num_instances, metrics.gold_per_class.values.sum
    assert_equal metrics.num_instances, metrics.predicted_per_class.values.sum
    assert_in_delta 100.0 * metrics.correct_per_class.values.sum / metrics.num_instances, metrics.accuracy
    assert_operator metrics.accuracy, :>, 90.0
  end

  OPTIONS.each do |train, options, args|
    define_method("test_#{train}_#{options.keys.first || 'defaults'}_makes_the_model_of_the_cli") do
      Dir.mktmpdir do |dir|
        corpora = [train == :train_pos ? CORPUS_POS : CORPUS]
        if options.key?(:format)
          # One corpus with tabs, where every line of the other is then a word.
          corpora << File.join(dir, 'corpus.tsv')
          File.write(corpora.last, File.read(CORPUS).tr(' ', "\t"))
        end
        model = File.join(dir, 'ruby.model')

        Litsea.public_send(train, :japanese, corpora, model, **options)
        trained = File.read(model)

        assert trained == trained_by_cli(args, corpora, dir), 'the model is not that of the CLI'
        unless options.empty?
          Litsea.public_send(train, :japanese, corpora, model)
          refute trained == File.read(model), 'the option changes nothing'
        end
      end
    end
  end

  def test_a_base_model_is_the_one_the_boosting_goes_on_from
    Dir.mktmpdir do |dir|
      base = File.join(dir, 'base.model')
      model = File.join(dir, 'ruby.model')
      Litsea.train_adaboost(:ja, CORPUS, base, iterations: 3)

      Litsea.train_adaboost(:ja, CORPUS, model, iterations: 3, base_model: base)

      args = ['--adaboost', '--iterations', '3', '--load-model', base]
      assert File.read(model) == trained_by_cli(args, [CORPUS], dir)
      assert_operator File.size(model), :>, File.size(base)
      assert_raises(Litsea::IoError) do
        Litsea.train_adaboost(:ja, CORPUS, model, base_model: File.join(dir, 'missing.model'))
      end
    end
  end

  def test_a_corpus_is_a_path_or_an_array_of_them
    Dir.mktmpdir do |dir|
      lines = File.readlines(CORPUS)
      parts = [File.join(dir, '1.txt'), File.join(dir, '2.txt')]
      File.write(parts[0], lines.first(7).join)
      File.write(parts[1], lines.drop(7).join)
      trained = lambda do |corpus|
        model = File.join(dir, 'trained.model')
        Litsea.train_segmentation(:japanese, corpus, model)
        File.read(model)
      end

      one = trained.call(CORPUS)
      assert trained.call([CORPUS]) == one
      assert trained.call(parts) == one
      refute trained.call(parts.reverse) == one
      [nil, 1, [1]].each { |corpus| assert_raises(TypeError) { trained.call(corpus) } }
    end
  end

  def test_the_metrics_and_the_models
    Dir.mktmpdir do |dir|
      model = File.join(dir, 'japanese.model')
      segmentation = Litsea.train_segmentation(:japanese, CORPUS, model)
      assert_stage segmentation
      assert_equal %w[B O], segmentation.gold_per_class.keys.sort
      seg = Litsea::Segmenter.open(:japanese, model)
      refute seg.has_pos?
      assert_equal 'これはテストです。', seg.segment('これはテストです。').join

      pos = Litsea.train_pos(:japanese, CORPUS_POS, model)
      assert_stage pos.stage1
      assert_stage pos.stage2
      assert_equal %w[B O], pos.stage1.gold_per_class.keys.sort
      assert_includes pos.stage2.gold_per_class.keys, 'NOUN'
      seg = Litsea::Segmenter.open(:japanese, model)
      assert seg.has_pos?
      refute_includes seg.segment_with_pos('これはテストです。').map(&:pos), nil

      boosted = Litsea.train_adaboost(:japanese, CORPUS, model)
      places = %i[true_positives false_positives false_negatives true_negatives].map { |n| boosted.public_send(n) }
      assert_operator boosted.num_instances, :>, 0
      assert_equal boosted.num_instances, places.sum
      assert_operator boosted.accuracy, :>, 90.0
    end
  end

  TRAININGS.each do |train|
    define_method("test_#{train}_refuses_what_it_cannot_train_on") do
      Dir.mktmpdir do |dir|
        model = File.join(dir, 'trained.model')
        missing = File.join(dir, 'missing')
        mixed = File.join(dir, 'mixed.txt')
        text = "これ/PRON は/ADP\nテスト です/AUX\n"
        File.write(mixed, text)
        training = ->(*args, **options) { Litsea.public_send(train, *args, **options) }

        assert_raises(Litsea::IoError) { training.call(:ja, [CORPUS_POS, missing], model) }
        assert_raises(Litsea::IoError) { training.call(:ja, CORPUS_POS, File.join(missing, 'trained.model')) }
        assert_raises(Litsea::ParseError) { training.call(:ja, mixed, model) }
        assert_raises(Litsea::InvalidArgumentError) { training.call(:ja, [], model) }
        error = assert_raises(Litsea::InvalidArgumentError) { training.call(:klingon, CORPUS_POS, model) }
        assert_match(/klingon/, error.message)
        error = assert_raises(Litsea::InvalidArgumentError) { training.call(:ja, CORPUS_POS, model, format: :csv) }
        assert_match(/csv/, error.message)
        assert_raises(ArgumentError) { training.call(:ja, CORPUS_POS, model, epoch: 1) }
        # A file that is no model is not replaced.
        error = assert_raises(Litsea::InvalidArgumentError) { training.call(:ja, CORPUS_POS, mixed) }
        assert_match(/mixed\.txt/, error.message)
        assert_equal text, File.read(mixed)
        refute_path_exists model
      end
    end

    define_method("test_#{train}_cancelled_before_it_has_learned_anything") do
      Dir.mktmpdir do |dir|
        model = File.join(dir, 'cancelled.model')
        token = Litsea::CancelToken.new
        token.cancel

        error = assert_raises(Litsea::Error) { Litsea.public_send(train, :japanese, CORPUS_POS, model, cancel: token) }

        # No subclass: nothing is wrong with the arguments.
        assert_instance_of Litsea::Error, error
        refute_path_exists model
      end
    end
  end

  def test_an_option_out_of_its_range_is_refused
    Dir.mktmpdir do |dir|
      model = File.join(dir, 'trained.model')
      assert_raises(Litsea::InvalidArgumentError) { Litsea.train_segmentation(:ja, CORPUS, model, epochs: 0) }
      assert_raises(RangeError) { Litsea.train_segmentation(:ja, CORPUS, model, epochs: -1) }
      error = assert_raises(Litsea::InvalidArgumentError) do
        Litsea.train_pos(:ja, CORPUS_POS, model, feature_set: 'turbo')
      end
      assert_match(/turbo/, error.message)
      error = assert_raises(Litsea::InvalidArgumentError) { Litsea.train_pos(:ja, CORPUS_POS, model, dominance: 1.5) }
      assert_match(/dominance/, error.message)
      # The corpus has no tags.
      assert_raises(Litsea::InvalidArgumentError) { Litsea.train_pos(:ja, CORPUS, model) }
      refute_path_exists model
    end
  end

  def test_nil_is_the_default_of_an_option
    Dir.mktmpdir do |dir|
      model = File.join(dir, 'ruby.model')
      { train_segmentation: %i[epochs tag_free prune format cancel],
        train_pos: %i[epochs feature_set dominance format cancel],
        train_adaboost: %i[iterations threshold tag_free base_model format cancel] }.each do |train, names|
        Litsea.public_send(train, :japanese, CORPUS_POS, model)
        default = File.read(model)
        Litsea.public_send(train, :japanese, CORPUS_POS, model, **names.to_h { |name| [name, nil] })
        assert default == File.read(model), "nil is not the default of an option of #{train}"
      end
    end
  end

  def test_cancel_token_reset
    token = Litsea::CancelToken.new
    refute token.cancelled?
    token.cancel
    assert token.cancelled?
    token.reset
    refute token.cancelled?
  end

  def test_a_ruby_thread_can_cancel_training_in_flight
    # If training held the GVL, no other Ruby thread could run while it
    # worked: `ticks` would stay at 0, and the cancel would come after it.
    # Neither magnus nor rb-sys wraps `rb_thread_call_without_gvl`, so this
    # is what proves the hand-written FFI in `src/gvl.rs` does its job.
    Dir.mktmpdir do |dir|
      model = File.join(dir, 'cancelled.model')
      token = Litsea::CancelToken.new
      ticks = 0
      cancelled_at = nil
      canceller = Thread.new do
        20.times do
          sleep 0.005
          ticks += 1
        end
        cancelled_at = Time.now
        token.cancel
      end

      started_at = Time.now
      # So many epochs that the training cannot finish before the cancel, and
      # so few that it ends when nothing cancels it.
      metrics = Litsea.train_segmentation(:japanese, CORPUS, model, epochs: 3000, cancel: token)
      finished_at = Time.now
      canceller.join

      assert_operator ticks, :>, 0, 'the GVL was held during training'
      assert token.cancelled?
      # The cancel must land inside the training window, not before or after
      # it -- that is what makes this a test of in-flight cancellation.
      assert_operator cancelled_at, :>, started_at
      assert_operator cancelled_at, :<, finished_at
      # Cancelling is no error: the model is written as far as it was trained.
      assert_stage metrics
      assert_equal 'これはテストです。', Litsea::Segmenter.open(:japanese, model).segment('これはテストです。').join
    end
  end
end
