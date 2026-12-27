<?php

/**
 * Stubs for the litsea PHP extension (Packagist: mosuka/litsea).
 *
 * Generated from the compiled extension by litsea-php/tools/generate-stubs.php;
 * do not edit by hand. Point PHPStan (stubFiles) or Psalm (stubs) at this file.
 * Never include it at runtime next to the real extension: the classes would be
 * declared twice.
 *
 * @generated
 */

namespace Litsea;

function supported_languages(): array {}

function train_adaboost(string $language, mixed $corpus, string $model, int $iterations = 100, float $threshold = 0.01, bool $tag_free = false, ?string $base_model = null, ?string $format = null): BinaryMetrics {}

function train_pos(string $language, mixed $corpus, string $model, int $epochs = 10, ?string $feature_set = null, float $dominance = 0.99, ?string $format = null): TwoStageMetrics {}

function train_segmentation(string $language, mixed $corpus, string $model, int $epochs = 10, bool $tag_free = false, ?int $prune = null, ?string $format = null): MulticlassMetrics {}

function version(): string {}

class BinaryMetrics
{
    /** @var float */
    public $accuracy;

    /** @var int */
    public $falseNegatives;

    /** @var int */
    public $falsePositives;

    /** @var int */
    public $numInstances;

    /** @var float */
    public $precision;

    /** @var float */
    public $recall;

    /** @var int */
    public $trueNegatives;

    /** @var int */
    public $truePositives;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class MulticlassMetrics
{
    /** @var float */
    public $accuracy;

    /** @var float */
    public $macroPrecision;

    /** @var float */
    public $macroRecall;

    /** @var int */
    public $numInstances;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class Segmenter
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public static function fromBytes(string $language, string $data, ?array $user_words = null, ?float $user_words_gate = null, ?array $user_word_tags = null): Segmenter {}

    public static function fromUri(string $language, string $uri, ?array $user_words = null, ?float $user_words_gate = null, ?array $user_word_tags = null): Segmenter {}

    public function hasPos(): bool {}

    public function language(): string {}

    public static function open(string $language, string $path, ?array $user_words = null, ?float $user_words_gate = null, ?array $user_word_tags = null): Segmenter {}

    public function segment(string $text): array {}

    public function segmentBatch(array $texts): array {}

    public function segmentTokens(string $text): array {}

    public function segmentWithPos(string $text): array {}

    public function segmentWithPosBatch(array $texts): array {}
}

class Token implements \Stringable
{
    /** @var int */
    public $end;

    /** @var string|null */
    public $pos;

    /** @var int */
    public $start;

    /** @var string */
    public $surface;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}
}

class TwoStageMetrics
{
    /** @var float */
    public $stage1Accuracy;

    /** @var int */
    public $stage1NumInstances;

    /** @var float */
    public $stage2Accuracy;

    /** @var int */
    public $stage2NumInstances;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class LitseaException extends \Exception
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class InvalidArgumentException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class IoException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class ModelException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class ParseException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class PosUnavailableException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}

class UnsupportedException extends LitseaException
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}
}
