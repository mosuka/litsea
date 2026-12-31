<?php

declare(strict_types=1);

namespace Litsea\Tests;

use PHPUnit\Framework\TestCase;

/**
 * Shared helpers: model paths and the CLI the parity tests compare against.
 */
abstract class LitseaTestCase extends TestCase
{
    /** Repository root, three levels up from this file. */
    protected static function repoRoot(): string
    {
        return dirname(__DIR__, 2);
    }

    /** Absolute path to a bundled model. */
    protected static function modelPath(string $name): string
    {
        return self::repoRoot() . '/models/' . $name;
    }

    /**
     * A case for each bundled model of a kind, by the name of its language:
     * the language, the file name of the model and a sentence.
     *
     * They come from the fixtures of the WebAssembly binding, which have
     * every bundled model, in the order of the languages: a test of the
     * `litsea` crate fails otherwise.
     *
     * @param string $mode 'seg' for the segmentation models, 'pos' for the
     *                     models that tag
     *
     * @return array<string, array{string, string, string}>
     */
    protected static function bundledCases(string $mode): array
    {
        $lines = file(self::repoRoot() . '/litsea-wasm/tests/fixtures.tsv', FILE_IGNORE_NEW_LINES);
        self::assertIsArray($lines);
        $cases = [];
        foreach ($lines as $line) {
            [$language, $model, $rowMode, $words, $sentence] = explode("\t", $line);
            if ($rowMode === $mode && $words === '-') {
                $cases[$language] = [$language, $model, $sentence];
            }
        }

        return $cases;
    }

    /** Whether this process has already built the CLI. */
    private static bool $cliBuilt = false;

    /**
     * Builds the `litsea` CLI once per process and returns the path to the
     * binary.
     *
     * The parity tests compare against the CLI rather than hardcoded output,
     * so the reference implementation decides what is correct. The build
     * always runs, even when a binary exists: one left in `target/` (a CI
     * cache restored by its `Cargo.lock` key, or an older checkout) can
     * predate the source under test, and Cargo makes the build a no-op when
     * it is current.
     */
    protected static function litseaCli(): string
    {
        $binary = self::repoRoot() . '/target/debug/litsea';
        if (!self::$cliBuilt) {
            exec(
                sprintf('cd %s && cargo build --quiet -p litsea-cli 2>&1', escapeshellarg(self::repoRoot())),
                $output,
                $status
            );
            if ($status !== 0) {
                self::fail("failed to build the litsea CLI: " . implode("\n", $output));
            }
            self::assertFileExists($binary, 'cargo build did not produce the litsea CLI');
            self::$cliBuilt = true;
        }

        return $binary;
    }

    /**
     * Runs the CLI over $input and returns its output lines.
     *
     * @param string[] $args
     * @return string[]
     */
    protected static function runCli(array $args, string $input): array
    {
        $command = escapeshellarg(self::litseaCli());
        foreach ($args as $arg) {
            $command .= ' ' . escapeshellarg($arg);
        }

        $descriptors = [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => ['pipe', 'w']];
        $process = proc_open($command, $descriptors, $pipes);
        self::assertIsResource($process, 'failed to start the CLI');

        fwrite($pipes[0], $input);
        fclose($pipes[0]);
        $stdout = stream_get_contents($pipes[1]);
        $stderr = stream_get_contents($pipes[2]);
        fclose($pipes[1]);
        fclose($pipes[2]);
        $status = proc_close($process);

        self::assertSame(0, $status, "the CLI failed: {$stderr}");

        return array_values(array_filter(explode("\n", $stdout), static fn ($line) => $line !== ''));
    }

    /** @var string[] The temporary directories of the running test. */
    private static array $tempDirs = [];

    /**
     * Creates a temporary directory for a test's artifacts, which is deleted
     * when the test ends.
     */
    protected static function tempDir(): string
    {
        $dir = sys_get_temp_dir() . '/litsea-php-' . bin2hex(random_bytes(6));
        mkdir($dir, 0o700, true);
        self::$tempDirs[] = $dir;

        return $dir;
    }

    /** Deletes the temporary directories of the test, which hold files alone. */
    protected function tearDown(): void
    {
        foreach (self::$tempDirs as $dir) {
            array_map(unlink(...), glob($dir . '/*'));
            rmdir($dir);
        }
        self::$tempDirs = [];
    }
}
