<?php
// Records what Doctrine\Deprecations\Deprecation does with drawn sequences
// of calls for the Rust port: tests/data/deprecations.json.
//
//   scripts/record.sh
//
// Each run starts from the class's declared static properties. Each step is
// [method, ...arguments]; after it, the messages given to the error handler
// and to the logger, the counts by link and their sum. The two places in a
// message ("file:line called by file:line") are replaced by "PLACES": the
// upstream tests compare those.

declare(strict_types=1);

namespace Psr\Log {
    // The one method Deprecation calls.
    interface LoggerInterface
    {
        /** @param array<string, mixed> $context */
        public function notice(string $message, array $context = []): void;
    }
}

namespace {
    use Doctrine\Deprecations\Deprecation;
    use Psr\Log\LoggerInterface;

    require dirname(__DIR__, 2) . '/upstream/doctrine/deprecations/src/Deprecation.php';

    $seen = [];
    set_error_handler(static function (int $level, string $message) use (&$seen): bool {
        $places = preg_replace('/\([^()]+:\d+ called by [^()]+:\d+, /', '(PLACES, ', $message);
        $seen[] = ['error', $level, $places];

        return true;
    });
    $logger = new class ($seen) implements LoggerInterface {
        /** @param list<mixed> $seen */
        public function __construct(private array &$seen)
        {
        }

        public function notice(string $message, array $context = []): void
        {
            $this->seen[] = ['notice', $message, $context['package'], $context['link'], array_keys($context)];
        }
    };

    $class = new ReflectionClass(Deprecation::class);
    $defaults = $class->getDefaultProperties();
    $reset = static function () use ($class, $defaults): void {
        foreach ($defaults as $name => $value) {
            $class->getProperty($name)->setValue(null, $value);
        }
    };

    $packages = ['doctrine/orm', 'doctrine/dbal', 'acme/app'];
    // "12" becomes an int key of getTriggeredDeprecations()
    $links = ['https://example.com/1', 'https://example.com/2', '12', ''];
    $draw = static function () use ($packages, $links): array {
        $package = $packages[mt_rand(0, 2)];
        $link = $links[mt_rand(0, 3)];

        return match (mt_rand(0, 13)) {
            0 => ['enableTrackingDeprecations'],
            1 => ['enableWithTriggerError'],
            2 => ['enableWithPsrLogger'],
            3 => ['withoutDeduplication'],
            4 => ['disable'],
            5 => ['ignorePackage', $package],
            6 => ['ignoreDeprecations', $link, $links[mt_rand(0, 3)]],
            default => ['trigger', $package, $link, mt_rand(0, 99)],
        };
    };

    mt_srand(20261224);
    $runs = [];
    for ($i = 0; $i < 80; $i++) {
        $reset();
        $steps = [];
        for ($j = 0; $j < 30; $j++) {
            $seen = [];
            $call = $draw();
            [$method, $arguments] = [$call[0], array_slice($call, 1)];
            match ($method) {
                'enableWithPsrLogger' => Deprecation::enableWithPsrLogger($logger),
                'trigger' => Deprecation::trigger($arguments[0], $arguments[1], 'call %d of %s', $arguments[2], '100%'),
                default => Deprecation::$method(...$arguments),
            };
            $counts = [];
            foreach (Deprecation::getTriggeredDeprecations() as $link => $count) {
                $counts[] = [$link, $count];
            }
            $steps[] = [
                'call' => $call,
                'seen' => $seen,
                'counts' => $counts,
                'sum' => Deprecation::getUniqueTriggeredDeprecationsCount(),
            ];
        }
        $runs[] = $steps;
    }

    echo json_encode(['php' => PHP_VERSION, 'runs' => $runs], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), "\n";
}
