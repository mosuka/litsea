<?php

declare(strict_types=1);

namespace Litsea\Tests;

use Litsea\InvalidArgumentException;
use Litsea\IoException;
use Litsea\ParseException;
use Litsea\Segmenter;
use PHPUnit\Framework\Attributes\DataProvider;

use function Litsea\train_adaboost;
use function Litsea\train_pos;
use function Litsea\train_segmentation;

/**
 * Training.
 */
final class TrainingTest extends LitseaTestCase
{
    /** The three trainings. */
    private const TRAININGS = [
        'Litsea\train_segmentation',
        'Litsea\train_pos',
        'Litsea\train_adaboost',
    ];

    /** Absolute path to a corpus of the tests. */
    private static function corpus(string $name = 'corpus.txt'): string
    {
        return self::repoRoot() . '/litsea-c/tests/corpora/' . $name;
    }

    /**
     * Trains a model with the CLI and returns it.
     *
     * @param string[] $args
     * @param string[] $corpora
     */
    private static function trainedByCli(array $args, array $corpora): string
    {
        $model = self::tempDir() . '/cli.model';
        self::runCli(['train', '-l', 'japanese', ...$args, ...$corpora, $model], '');

        return (string) file_get_contents($model);
    }

    /**
     * Each option on its own, next to the option of the CLI: one that is
     * dropped, or given in the place of another, makes another model.
     *
     * @return iterable<string, array{string, array<string, mixed>, string[]}>
     */
    public static function options(): iterable
    {
        $cases = [
            ['Litsea\train_segmentation', [], []],
            ['Litsea\train_segmentation', ['epochs' => 3], ['--epochs', '3']],
            ['Litsea\train_segmentation', ['tag_free' => true], ['--tag-free']],
            ['Litsea\train_segmentation', ['prune' => 40], ['--prune', '40']],
            ['Litsea\train_segmentation', ['format' => 'tsv'], ['--format', 'tsv']],
            ['Litsea\train_pos', [], ['--pos']],
            ['Litsea\train_pos', ['epochs' => 3], ['--pos', '--epochs', '3']],
            ['Litsea\train_pos', ['feature_set' => 'full'], ['--pos', '--stage2-features', 'full']],
            ['Litsea\train_pos', ['dominance' => 0.8], ['--pos', '--dominance', '0.8']],
            ['Litsea\train_adaboost', [], ['--adaboost']],
            ['Litsea\train_adaboost', ['iterations' => 3], ['--adaboost', '--iterations', '3']],
            ['Litsea\train_adaboost', ['threshold' => 0.1], ['--adaboost', '--threshold', '0.1']],
            ['Litsea\train_adaboost', ['tag_free' => true], ['--adaboost', '--tag-free']],
            ['Litsea\train_adaboost', ['format' => 'tsv'], ['--adaboost', '--format', 'tsv']],
        ];
        foreach ($cases as $case) {
            yield $case[0] . ' ' . json_encode($case[1]) => $case;
        }
    }

    /**
     * @param callable-string $train
     * @param array<string, mixed> $options
     * @param string[] $args
     */
    #[DataProvider('options')]
    public function testTrainsTheModelOfTheCli(string $train, array $options, array $args): void
    {
        $dir = self::tempDir();
        $corpora = [self::corpus($train === 'Litsea\train_pos' ? 'corpus_pos.txt' : 'corpus.txt')];
        if (isset($options['format'])) {
            // One corpus with tabs, where every line of the other is then a word.
            $tabs = $dir . '/corpus.tsv';
            file_put_contents($tabs, str_replace(' ', "\t", (string) file_get_contents(self::corpus())));
            $corpora[] = $tabs;
        }
        $model = $dir . '/php.model';

        // The options are named arguments.
        $train('japanese', $corpora, $model, ...$options);

        $trained = file_get_contents($model);
        $this->assertTrue($trained === self::trainedByCli($args, $corpora), 'the model is not that of the CLI');
        if ($options !== []) {
            $train('japanese', $corpora, $model);
            $this->assertTrue($trained !== file_get_contents($model), 'the option changes nothing');
        }
    }

    public function testGoesOnFromABaseModel(): void
    {
        $dir = self::tempDir();
        $base = $dir . '/base.model';
        $model = $dir . '/php.model';
        train_adaboost('ja', self::corpus(), $base, iterations: 3);

        train_adaboost('ja', self::corpus(), $model, iterations: 3, base_model: $base);

        $args = ['--adaboost', '--iterations', '3', '--load-model', $base];
        $this->assertTrue(file_get_contents($model) === self::trainedByCli($args, [self::corpus()]));
        $this->assertGreaterThan(filesize($base), filesize($model));

        $this->expectException(IoException::class);
        train_adaboost('ja', self::corpus(), $model, base_model: $dir . '/missing.model');
    }

    public function testReadsOneCorpusOrSeveral(): void
    {
        $dir = self::tempDir();
        $lines = (array) file(self::corpus());
        $parts = [$dir . '/1.txt', $dir . '/2.txt'];
        file_put_contents($parts[0], implode('', array_slice($lines, 0, 7)));
        file_put_contents($parts[1], implode('', array_slice($lines, 7)));
        $trained = static function (mixed $corpus) use ($dir): string {
            train_segmentation('japanese', $corpus, $dir . '/trained.model');

            return (string) file_get_contents($dir . '/trained.model');
        };

        $one = $trained(self::corpus());
        $this->assertTrue($trained([self::corpus()]) === $one);
        $this->assertTrue($trained($parts) === $one);
        $this->assertTrue($trained(array_reverse($parts)) !== $one);

        // Neither a string nor an array of them.
        foreach ([null, 1, [1]] as $corpus) {
            $this->assertThrows(\TypeError::class, fn () => $trained($corpus), 'corpus');
        }
    }

    public function testMetricsAndModels(): void
    {
        $model = self::tempDir() . '/japanese.model';
        $segmentation = train_segmentation('japanese', self::corpus(), $model);
        $this->assertGreaterThan(0, $segmentation->numInstances);
        foreach ([$segmentation->accuracy, $segmentation->macroPrecision, $segmentation->macroRecall] as $percent) {
            $this->assertGreaterThan(90.0, $percent);
            $this->assertLessThanOrEqual(100.0, $percent);
        }
        $seg = Segmenter::open('japanese', $model);
        $this->assertFalse($seg->hasPos());
        $this->assertSame('これはテストです。', implode('', $seg->segment('これはテストです。')));

        $pos = train_pos('japanese', self::corpus('corpus_pos.txt'), $model);
        $this->assertGreaterThan(90.0, $pos->stage1Accuracy);
        $this->assertGreaterThan(90.0, $pos->stage2Accuracy);
        // The first stage decides about places, the second about words.
        $this->assertGreaterThan($pos->stage2NumInstances, $pos->stage1NumInstances);
        $this->assertGreaterThan(0, $pos->stage2NumInstances);
        $seg = Segmenter::open('japanese', $model);
        $this->assertTrue($seg->hasPos());
        foreach ($seg->segmentWithPos('これはテストです。') as $token) {
            $this->assertNotNull($token->pos);
        }

        $boosted = train_adaboost('japanese', self::corpus(), $model);
        $this->assertGreaterThan(0, $boosted->numInstances);
        $this->assertSame(
            $boosted->numInstances,
            $boosted->truePositives + $boosted->falsePositives + $boosted->falseNegatives + $boosted->trueNegatives
        );
        $this->assertGreaterThan(90.0, $boosted->accuracy);
    }

    /**
     * Asserts that a call throws an exception of the class.
     *
     * @param class-string<\Throwable> $class
     */
    private function assertThrows(string $class, callable $call, string $message = ''): void
    {
        try {
            $call();
        } catch (\Throwable $e) {
            $this->assertInstanceOf($class, $e);
            $this->assertStringContainsString($message, $e->getMessage());

            return;
        }
        $this->fail("no {$class} was thrown");
    }

    /** @return iterable<string, array{string}> */
    public static function trainings(): iterable
    {
        foreach (self::TRAININGS as $train) {
            yield $train => [$train];
        }
    }

    /** @param callable-string $train */
    #[DataProvider('trainings')]
    public function testRefusesWhatItCannotTrainOn(string $train): void
    {
        $dir = self::tempDir();
        $corpus = self::corpus('corpus_pos.txt');
        $model = $dir . '/trained.model';
        $mixed = $dir . '/mixed.txt';
        $text = "これ/PRON は/ADP\nテスト です/AUX\n";
        file_put_contents($mixed, $text);

        $this->assertThrows(IoException::class, fn () => $train('ja', [$corpus, $dir . '/missing.txt'], $model));
        $this->assertThrows(IoException::class, fn () => $train('ja', $corpus, $dir . '/missing/trained.model'));
        $this->assertThrows(ParseException::class, fn () => $train('ja', $mixed, $model));
        $this->assertThrows(InvalidArgumentException::class, fn () => $train('ja', [], $model));
        $this->assertThrows(InvalidArgumentException::class, fn () => $train('klingon', $corpus, $model), 'klingon');
        $this->assertThrows(InvalidArgumentException::class, fn () => $train('ja', $corpus, $model, format: 'csv'), 'csv');
        // A file that is no model is not replaced.
        $this->assertThrows(InvalidArgumentException::class, fn () => $train('ja', $corpus, $mixed), 'mixed.txt');

        $this->assertSame($text, file_get_contents($mixed));
        $this->assertFileDoesNotExist($model);
    }

    public function testRefusesAnOptionOutOfItsRange(): void
    {
        $model = self::tempDir() . '/trained.model';
        $corpus = self::corpus();
        $tagged = self::corpus('corpus_pos.txt');
        $refused = fn (callable $call, string $message) =>
            $this->assertThrows(InvalidArgumentException::class, $call, $message);

        $refused(fn () => train_segmentation('ja', $corpus, $model, epochs: 0), 'epoch');
        $refused(fn () => train_segmentation('ja', $corpus, $model, epochs: -1), 'epochs');
        $refused(fn () => train_segmentation('ja', $corpus, $model, prune: -1), 'prune');
        $refused(fn () => train_pos('ja', $tagged, $model, epochs: -1), 'epochs');
        $refused(fn () => train_pos('ja', $tagged, $model, feature_set: 'turbo'), 'turbo');
        $refused(fn () => train_pos('ja', $tagged, $model, dominance: 1.5), 'dominance');
        $refused(fn () => train_adaboost('ja', $corpus, $model, iterations: -1), 'iterations');
        // The corpus has no tags.
        $refused(fn () => train_pos('ja', $corpus, $model), 'tag');
        $this->assertFileDoesNotExist($model);
    }
}
