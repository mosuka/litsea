# frozen_string_literal: true

require 'minitest/autorun'
require 'open3'
require 'tmpdir'
require 'litsea'

# Shared helpers: model paths and the CLI the parity tests compare against.
class LitseaTest < Minitest::Test
  REPO_ROOT = File.expand_path('../..', __dir__)

  # A case for each bundled model of a kind (+'seg'+ for the segmentation
  # models, +'pos'+ for the models that tag): the language, the file name of
  # the model and a sentence.
  #
  # They come from the fixtures of the WebAssembly binding, which have every
  # bundled model, in the order of the languages: a test of the `litsea`
  # crate fails otherwise.
  def self.bundled_cases(mode)
    path = File.join(REPO_ROOT, 'litsea-wasm', 'tests', 'fixtures.tsv')
    rows = File.readlines(path, chomp: true, encoding: 'UTF-8').map { |line| line.split("\t") }
    # The columns: language, model, mode, user words, sentence, output.
    rows.select { |row| row[2] == mode && row[3] == '-' }.map { |row| row.values_at(0, 1, 4) }
  end

  # Absolute path to a bundled model.
  def model_path(name)
    File.join(REPO_ROOT, 'models', name)
  end

  class << self
    # Whether this process has already built the CLI.
    attr_accessor :cli_built
  end

  # Builds the `litsea` CLI once per process and returns the path to the
  # binary.
  #
  # The parity tests compare against the CLI rather than hardcoded output,
  # so the reference implementation decides what is correct. The build
  # always runs, even when a binary exists: one left in target/ (a CI cache
  # restored by its Cargo.lock key, or an older checkout) can predate the
  # source under test, and Cargo makes the build a no-op when it is current.
  def litsea_cli
    binary = File.join(REPO_ROOT, 'target', 'debug', 'litsea')
    unless LitseaTest.cli_built
      _, stderr, status = Open3.capture3('cargo', 'build', '--quiet', '-p', 'litsea-cli', chdir: REPO_ROOT)
      raise "failed to build the litsea CLI: #{stderr}" unless status.success?
      raise "cargo build did not produce #{binary}" unless File.exist?(binary)

      LitseaTest.cli_built = true
    end
    binary
  end

  # Runs the CLI over +input+ and returns its output lines.
  def run_cli(args, input)
    stdout, stderr, status = Open3.capture3(litsea_cli, *args, stdin_data: input)
    raise "the CLI failed: #{stderr}" unless status.success?

    stdout.split("\n").reject(&:empty?)
  end

  # Writes a small corpus, repeated so training has something to learn.
  def write_corpus(path, sentences, repeats: 20)
    File.write(path, "#{(sentences * repeats).join("\n")}\n")
    path
  end

  SENTENCES = [
    'これ は テスト です 。',
    '隣 の 客 は よく 柿 食う 客 だ',
    '東京 都 から 神奈川 県 へ 引っ越し た'
  ].freeze

  POS_SENTENCES = [
    'これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT',
    '隣/NOUN の/ADP 客/NOUN は/ADP よく/ADV 柿/NOUN 食う/VERB 客/NOUN だ/AUX',
    '東京/PROPN 都/NOUN から/ADP 神奈川/PROPN 県/NOUN へ/ADP 引っ越し/VERB た/AUX'
  ].freeze
end
